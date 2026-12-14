use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use keyring::Entry;
use matrix_sdk::authentication::matrix::MatrixSession;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const SERVICE: &str = "io.github.yapfast.Yapfast";

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretStorage {
    Keyring,
    PrivateFile,
}

impl SecretStorage {
    pub fn notice(self) -> &'static str {
        match self {
            Self::Keyring => "憑證儲存在作業系統的憑證儲存區中。",
            Self::PrivateFile => {
                "Secret Service 無法使用。憑證存放在僅你的 Linux 使用者可讀取的私人檔案中。"
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ActiveSession {
    version: u32,
    id: Uuid,
    storage: SecretStorage,
}

// Deliberately no Debug implementation: this contains authentication secrets.
#[derive(Serialize, Deserialize)]
pub struct SavedSession {
    pub homeserver: String,
    pub passphrase: String,
    pub session: MatrixSession,
}

/// The process lock covers the entire lifetime of the SDK client and its stores.
pub struct SessionStore {
    root: PathBuf,
    _lock: File,
}

impl SessionStore {
    pub fn open(root: PathBuf) -> Result<Self> {
        private_directory(&root)?;
        let lock_path = root.join("session.lock");
        reject_symlink(&lock_path)?;
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let lock = options
            .open(lock_path)
            .context("無法開啟工作階段鎖定檔")?;
        lock.try_lock()
            .context("另一個 Yapfast 程序正在使用此工作階段目錄")?;
        Ok(Self { root, _lock: lock })
    }

    pub fn load(&self) -> Result<Option<(Uuid, SecretStorage, SavedSession)>> {
        let path = self.root.join("active.json");
        reject_symlink(&path)?;
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => bail!("無法讀取工作階段中繼資料"),
        };
        let active: ActiveSession = serde_json::from_slice(&bytes)
            .context("工作階段中繼資料已損壞；修復前請保留儲存區")?;
        if active.version != 1 {
            bail!("此工作階段由不受支援的 Yapfast 版本寫入")
        }
        let bytes = match active.storage {
            SecretStorage::Keyring => entry(active.id)?.get_secret().map_err(|_| anyhow::anyhow!("作業系統憑證儲存區中沒有工作階段憑證；請解鎖後重試"))?,
            SecretStorage::PrivateFile => {
                #[cfg(not(target_os = "linux"))]
                bail!("私人檔案憑證僅支援 Linux");
                #[cfg(target_os = "linux")]
                {
                    let path = self.secret_path(active.id);
                    check_private_file(&path)?;
                    fs::read(path).context("無法讀取私人工作階段憑證")?
                }
            }
        };
        let saved = serde_json::from_slice(&bytes).map_err(|_| {
            anyhow::anyhow!(
                "工作階段憑證已損壞；修復前請保留加密儲存區"
            )
        })?;
        if !self.sdk_path(active.id).is_dir() {
            bail!("工作階段的加密儲存區遺失；再次登入前請先還原它")
        }
        Ok(Some((active.id, active.storage, saved)))
    }

    pub fn choose_storage(&self) -> Result<SecretStorage> {
        if Entry::store_status().is_ok() {
            return Ok(SecretStorage::Keyring);
        }
        #[cfg(target_os = "linux")]
        {
            Ok(SecretStorage::PrivateFile)
        }
        #[cfg(not(target_os = "linux"))]
        {
            bail!("作業系統憑證儲存區無法使用；登入前請先解鎖它")
        }
    }

    pub fn sdk_path(&self, id: Uuid) -> PathBuf {
        self.root.join("stores").join(id.to_string())
    }
    pub fn prepare_sdk_store(&self, id: Uuid) -> Result<PathBuf> {
        let path = self.sdk_path(id);
        private_directory(&path)?;
        Ok(path)
    }
    fn secret_path(&self, id: Uuid) -> PathBuf {
        self.root.join(format!("{id}.secret"))
    }

    /// Retain the store password separately from revocable login credentials.
    pub fn save_store_key(&self, id: Uuid, storage: SecretStorage, passphrase: &str) -> Result<()> {
        match storage {
            SecretStorage::Keyring => Entry::new(SERVICE, &format!("{id}-store-key"))
                .and_then(|entry| entry.set_password(passphrase))
                .map_err(|_| {
                    anyhow::anyhow!(
                        "無法將加密儲存區密碼保留在作業系統憑證儲存區中"
                    )
                })?,
            SecretStorage::PrivateFile => {
                #[cfg(not(target_os = "linux"))]
                bail!("私人檔案憑證僅支援 Linux");
                #[cfg(target_os = "linux")]
                atomic_write(
                    &self.sdk_path(id).join("store-key.secret"),
                    passphrase.as_bytes(),
                )?;
            }
        }
        atomic_write(
            &self.sdk_path(id).join("store-key.json"),
            &serde_json::to_vec(&ActiveSession {
                version: 1,
                id,
                storage,
            })?,
        )
    }

    pub fn save(&self, id: Uuid, storage: SecretStorage, saved: &SavedSession) -> Result<()> {
        self.save_store_key(id, storage, &saved.passphrase)?;
        let bytes = serde_json::to_vec(saved).context("無法編碼工作階段憑證")?;
        match storage {
            SecretStorage::Keyring => entry(id)?.set_secret(&bytes).map_err(|_| {
                anyhow::anyhow!("無法將憑證儲存到作業系統憑證儲存區")
            })?,
            SecretStorage::PrivateFile => {
                #[cfg(not(target_os = "linux"))]
                bail!("私人檔案憑證僅支援 Linux");
                #[cfg(target_os = "linux")]
                atomic_write(&self.secret_path(id), &bytes)?;
            }
        }
        atomic_write(
            &self.root.join("active.json"),
            &serde_json::to_vec(&ActiveSession {
                version: 1,
                id,
                storage,
            })?,
        )
    }

    /// Keep encrypted SDK stores. Logging out must never silently delete history keys.
    pub fn clear(&self, id: Uuid, storage: SecretStorage) -> Result<()> {
        // Remove credentials first so a failed deletion can be retried using metadata.
        match storage {
            SecretStorage::Keyring => match entry(id)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(_) => {
                    bail!("無法從作業系統憑證儲存區移除工作階段憑證")
                }
            },
            SecretStorage::PrivateFile => match fs::remove_file(self.secret_path(id)) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => bail!("無法移除私人工作階段憑證"),
            },
        }
        fs::remove_file(self.root.join("active.json"))
            .context("無法清除目前工作階段的中繼資料")
    }
}

fn entry(id: Uuid) -> Result<Entry> {
    Entry::new(SERVICE, &id.to_string())
        .map_err(|_| anyhow::anyhow!("無法存取作業系統憑證儲存區"))
}

fn reject_symlink(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            bail!("工作階段路徑是符號連結；請選擇私人目錄")
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => bail!("無法檢查工作階段路徑"),
    }
}

fn private_directory(path: &Path) -> Result<()> {
    reject_symlink(path)?;
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(path)
        .context("無法建立工作階段目錄")?;
    #[cfg(unix)]
    check_private_file(path)?;
    Ok(())
}

#[cfg(unix)]
fn check_private_file(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    reject_symlink(path)?;
    let metadata = fs::metadata(path).context("私人工作階段檔案遺失")?;
    if metadata.permissions().mode() & 0o077 != 0 {
        bail!(
            "工作階段檔案僅能由其擁有者讀取；繼續前請修正權限"
        )
    }
    Ok(())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    reject_symlink(path)?;
    let parent = path.parent().context("工作階段路徑沒有目錄")?;
    let mut file = tempfile::NamedTempFile::new_in(parent)
        .context("無法建立私人工作階段檔案")?;
    file.write_all(bytes)
        .context("無法寫入工作階段資料")?;
    file.as_file()
        .sync_all()
        .context("無法將工作階段資料寫入磁碟")?;
    file.persist(path)
        .map_err(|_| anyhow::anyhow!("無法取代工作階段資料"))?;
    #[cfg(unix)]
    File::open(parent)?.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn another_process_cannot_open_the_same_crypto_store() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("session");
        let store = SessionStore::open(root.clone()).unwrap();
        assert!(SessionStore::open(root.clone()).is_err());
        drop(store);
        assert!(SessionStore::open(root).is_ok());
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn private_session_round_trip_keeps_tokens_out_of_metadata() {
        use matrix_sdk::{SessionMeta, authentication::SessionTokens, ruma::user_id};
        let dir = tempfile::tempdir().unwrap();
        let store = SessionStore::open(dir.path().join("session")).unwrap();
        let id = Uuid::new_v4();
        store.prepare_sdk_store(id).unwrap();
        let saved = SavedSession {
            homeserver: "http://localhost:18008".into(),
            passphrase: "test-store-password".into(),
            session: MatrixSession {
                meta: SessionMeta {
                    user_id: user_id!("@alice:synapse").to_owned(),
                    device_id: "TEST".into(),
                },
                tokens: SessionTokens {
                    access_token: "test-access-token".into(),
                    refresh_token: None,
                },
            },
        };
        store.save(id, SecretStorage::PrivateFile, &saved).unwrap();
        let metadata = fs::read_to_string(store.root.join("active.json")).unwrap();
        assert!(!metadata.contains("test-access-token"));
        assert!(!metadata.contains("test-store-password"));
        let (_, _, restored) = store.load().unwrap().unwrap();
        assert_eq!(restored.session, saved.session);
        check_private_file(&store.secret_path(id)).unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(store.secret_path(id), fs::Permissions::from_mode(0o644)).unwrap();
        assert!(store.load().is_err());
        fs::set_permissions(store.secret_path(id), fs::Permissions::from_mode(0o600)).unwrap();
        fs::remove_file(store.secret_path(id)).unwrap();
        assert!(store.load().is_err());
        store.save(id, SecretStorage::PrivateFile, &saved).unwrap();
        store.clear(id, SecretStorage::PrivateFile).unwrap();
        assert!(store.load().unwrap().is_none());
        assert!(store.sdk_path(id).is_dir());
        assert_eq!(
            fs::read_to_string(store.sdk_path(id).join("store-key.secret")).unwrap(),
            saved.passphrase
        );
    }
    #[test]
    fn damaged_metadata_never_becomes_a_new_session() {
        let dir = tempfile::tempdir().unwrap();
        let store = SessionStore::open(dir.path().join("session")).unwrap();
        atomic_write(&store.root.join("active.json"), b"broken").unwrap();
        assert!(store.load().is_err());
        assert_eq!(fs::read(store.root.join("active.json")).unwrap(), b"broken");
    }
}
