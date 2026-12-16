//! Google 雲端自動更新：幸運術自用版的更新來源。
//!
//! 雲端「幸運術更新」資料夾放兩個檔案（知道連結可檢視）：
//! `version.json`（`{"build":31,"version":"0.5.1-build31"}`）與
//! `幸運術-windows-x64.zip`（內含 `幸運術/幸運術.exe`）。啟動後與每
//! 6 小時背景檢查 version.json（排程與提示 UI 沿用既有 updates 機制），
//! build 比 [`crate::build_info::BUILD_NUMBER`] 新時通知使用者；按下
//! 「更新並重新啟動」（或開啟自動下載安裝）後下載 zip、解出 exe、
//! 把目前 exe 改名為 `.old`、新 exe 放到原路徑，再重新啟動。
//! 任一步失敗都保留舊程式可繼續用；`.old` 等新版成功開窗才刪
//! （舊程序還沒退出而刪不掉時背景重試，不留著佔空間）。新版連續
//! 兩次啟動都沒開成窗就自動回滾舊版，並記下該 build 不再自動安裝，
//! 避免更新迴圈。version.json 可帶 `sha256`（zip 的雜湊），有就驗。

use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU64, Ordering},
    },
};

use yapfast_core::runtime::BackgroundRuntime;

/// 雲端 version.json 的檔案 ID。
const VERSION_FILE_ID: &str = "1vb1ns-0NtqRjz0Bfc57664ky4C-Wid5j";
/// 雲端更新 zip 的檔案 ID。
const ZIP_FILE_ID: &str = "1jpIe2zul2i1XUWZHrq9za9uNY2_Wu5Jm";

/// 「查看版本資訊」開啟的雲端檔案頁。
pub const PAGE: &str = "https://drive.google.com/file/d/1jpIe2zul2i1XUWZHrq9za9uNY2_Wu5Jm/view";

/// Drive 直接下載連結；`confirm=t` 跳過大檔的病毒掃描確認頁。
fn download_url(id: &str) -> String {
    format!("https://drive.usercontent.google.com/download?id={id}&export=download&confirm=t")
}

/// 雲端 version.json 的內容。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudVersion {
    pub build: u32,
    pub version: String,
    /// zip 的 SHA-256（小寫 hex）；version.json 沒給就 None，不驗。
    pub sha256: Option<String>,
}

impl CloudVersion {
    /// 略過／已通知的識別字，存進 layout。
    pub fn tag(&self) -> String {
        format!("build{}", self.build)
    }

    /// 顯示用名稱，如 `build 31`。
    pub fn label(&self) -> String {
        format!("build {}", self.build)
    }
}

/// 讀 version.json；格式不對就當作沒有更新資訊。
pub fn parse_version(json: &[u8]) -> Result<CloudVersion, String> {
    #[derive(serde::Deserialize)]
    struct Listed {
        build: u32,
        #[serde(default)]
        version: String,
        #[serde(default)]
        sha256: Option<String>,
    }
    let listed: Listed =
        serde_json::from_slice(json).map_err(|_| "雲端版本檔格式不正確。".to_owned())?;
    // 有給 sha256 就必須是 64 位 hex，格式不對視同版本檔損壞，
    // 不能默默跳過驗證。
    let sha256 = match listed.sha256 {
        Some(hash) => {
            let hash = hash.trim().to_ascii_lowercase();
            if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("雲端版本檔的 sha256 格式不正確。".into());
            }
            Some(hash)
        }
        None => None,
    };
    Ok(CloudVersion {
        build: listed.build,
        version: listed.version,
        sha256,
    })
}

/// 檢查結果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    UpToDate,
    Available(CloudVersion),
    Skipped(CloudVersion),
}

/// 雲端 build 比目前新才算有更新；略過過的 build 不再提示。
pub fn decide(found: &CloudVersion, skipped: Option<&str>) -> Outcome {
    if found.build <= crate::build_info::BUILD_NUMBER {
        Outcome::UpToDate
    } else if skipped == Some(found.tag().as_str()) {
        Outcome::Skipped(found.clone())
    } else {
        Outcome::Available(found.clone())
    }
}

/// 更新請求共用的 client：程式名稱、只走 HTTPS、停滯一分鐘放棄。
pub(crate) fn client() -> Result<reqwest::Client, String> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    reqwest::Client::builder()
        .user_agent(concat!("Yapfast/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .connect_timeout(std::time::Duration::from_secs(20))
        .read_timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|error| error.to_string())
}

/// 向雲端要 version.json：一個小請求，失敗由呼叫端靜默處理。
pub async fn check() -> Result<CloudVersion, String> {
    const LIMIT: u64 = 64 * 1024;
    let mut response = client()?
        .get(download_url(VERSION_FILE_ID))
        .timeout(std::time::Duration::from_secs(20))
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.without_url().to_string())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| error.without_url().to_string())?
    {
        if (bytes.len() + chunk.len()) as u64 > LIMIT {
            return Err("雲端版本檔過大，不可能正確。".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    parse_version(&bytes)
}

/// 更新進行到哪一步，給關於頁的進度列。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Starting,
    Downloading,
    Testing,
    Installing,
    Cancelled,
}

/// 更新工作寫入、關於頁定時讀取的進度。
#[derive(Default)]
pub struct Progress {
    stage: AtomicU8,
    done: AtomicU64,
    total: AtomicU64,
}

impl Progress {
    fn stage(&self, stage: Stage) -> Result<(), String> {
        self.stage
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                (current != Stage::Cancelled as u8).then_some(stage as u8)
            })
            .map(|_| ())
            .map_err(|_| "更新中途停止。".to_owned())
    }

    pub fn cancel(&self) -> bool {
        self.stage
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                (current <= Stage::Downloading as u8).then_some(Stage::Cancelled as u8)
            })
            .is_ok()
    }

    /// 目前階段與下載進度（0 到 1），未知時為 None。
    pub fn read(&self) -> (Stage, Option<f32>) {
        let stage = match self.stage.load(Ordering::Relaxed) {
            1 => Stage::Downloading,
            2 => Stage::Testing,
            3 => Stage::Installing,
            4 => Stage::Cancelled,
            _ => Stage::Starting,
        };
        let total = self.total.load(Ordering::Relaxed);
        let done = self.done.load(Ordering::Relaxed);
        let fraction = (total > 0).then(|| (done as f64 / total as f64).min(1.0) as f32);
        (stage, fraction)
    }
}

/// 目前 exe 所在資料夾是否可寫（更新要把新 exe 放進來）。
fn writable(folder: &Path) -> bool {
    tempfile::Builder::new()
        .prefix(".yapfast-write-test")
        .tempfile_in(folder)
        .is_ok()
}

/// 是否提供「更新並重新啟動」，以及其下方的說明文字。
pub fn install_offer() -> (bool, String) {
    let Ok(program) = std::env::current_exe() else {
        return (false, "找不到幸運術自己的位置，無法自動更新。".into());
    };
    match program.parent() {
        Some(folder) if writable(folder) => {
            (true, "從 Google 雲端下載，完成後幸運術會重新啟動。".into())
        }
        _ => (false, "幸運術無法寫入自己的資料夾，無法自動更新。".into()),
    }
}

/// 更新嘗試紀錄，存在 exe 旁邊：換上新版時寫下，成功開窗後刪掉。
/// 新版啟動（非背景）就把 attempts 加一；連續兩次沒開成窗，第三次
/// 啟動自動回滾，並把 failed 記下，該 build 不再提供安裝，避免
/// 「更新→崩潰→回滾→又更新」的迴圈。紀錄留到更新的 build 出現為止。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Attempt {
    build: u32,
    #[serde(default)]
    attempts: u32,
    #[serde(default)]
    failed: bool,
}

const STATE_FILE: &str = ".yapfast-update-state.json";
const LOCK_FILE: &str = ".yapfast-update.lock";
/// 新版最多試開窗幾次，超過就回滾。
const MAX_ATTEMPTS: u32 = 2;

fn state_path(folder: &Path) -> PathBuf {
    folder.join(STATE_FILE)
}

fn read_attempt(folder: &Path) -> Option<Attempt> {
    std::fs::read(state_path(folder))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}

fn write_attempt(folder: &Path, attempt: &Attempt) -> std::io::Result<()> {
    let waiting = folder.join(".yapfast-update-state.json.tmp");
    std::fs::write(&waiting, serde_json::to_vec(attempt).unwrap_or_default())?;
    std::fs::rename(&waiting, state_path(folder))
}

fn clear_attempt(folder: &Path) {
    let _ = std::fs::remove_file(state_path(folder));
}

/// 已回滾過、不要再安裝的 build（沒有就 None）。
pub fn failed_build() -> Option<u32> {
    // 關於頁每幀都問，紀錄只在啟動回滾時寫，讀一次就好。
    static FAILED: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *FAILED.get_or_init(|| {
        let program = std::env::current_exe().ok()?;
        let attempt = read_attempt(program.parent()?)?;
        attempt.failed.then_some(attempt.build)
    })
}

/// 跨程序更新鎖：多開的視窗同時更新會互相覆蓋 exe 與暫存檔，
/// 一次只准一個視窗下載／換檔／清理殘檔。鎖是檔案鎖，程序結束
/// 自動釋放；拿不到就代表另一個視窗正在更新。
struct UpdateLock(#[allow(dead_code)] std::fs::File);

fn try_lock(folder: &Path) -> Option<UpdateLock> {
    let file = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join(LOCK_FILE))
        .ok()?;
    file.try_lock().ok().map(|()| UpdateLock(file))
}

/// 更新已就緒：新 exe 已放到 `program`，等程式結束後重新啟動它。
#[derive(Debug)]
pub struct Prepared {
    pub program: PathBuf,
}

/// 下載 zip 上限：目前約 52MB，留足成長空間但擋下異常大檔。
const ZIP_LIMIT: u64 = 300 * 1024 * 1024;
/// 解出的 exe 大小合理範圍。
const EXE_MIN: u64 = 10 * 1024 * 1024;
const EXE_MAX: u64 = 600 * 1024 * 1024;

/// 下載雲端 zip、解出 exe 並換上；失敗時舊 exe 原封不動。
pub async fn prepare(
    runtime: &BackgroundRuntime,
    progress: Arc<Progress>,
    found: &CloudVersion,
) -> Result<Prepared, String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let folder = program
        .parent()
        .ok_or("幸運術沒有所在資料夾。")?
        .to_path_buf();
    if !writable(&folder) {
        return Err("幸運術無法寫入自己的資料夾，無法自動更新。".into());
    }
    // 多開時一次只准一個視窗更新；鎖持有到換檔完成（程序結束也會釋放）。
    let _lock = try_lock(&folder)
        .ok_or("另一個幸運術視窗正在更新，請等它完成。")?;
    progress.stage(Stage::Downloading)?;
    // zip 下載到 exe 旁邊，解壓與換檔都在同一磁碟、改名是原子的。
    let zip_part = tempfile::Builder::new()
        .prefix(".yapfast-update-")
        .suffix(".zip.part")
        .tempfile_in(&folder)
        .map_err(|error| error.to_string())?
        .into_temp_path();
    download_zip(&zip_part, &progress, found.sha256.as_deref()).await?;
    progress.stage(Stage::Testing)?;
    let (zip_path, program_path, build) =
        (zip_part.to_path_buf(), program.clone(), found.build);
    let prepared = runtime
        .spawn_blocking(move || extract_and_swap(&zip_path, &program_path, build))
        .await
        .map_err(|_| "更新中途停止。".to_owned())??;
    progress.stage(Stage::Installing)?;
    Ok(prepared)
}

/// 串流下載更新 zip 到 `to`，邊下邊報進度；超過上限或不是 zip 就放棄。
async fn download_zip(
    to: &Path,
    progress: &Progress,
    expected_sha256: Option<&str>,
) -> Result<(), String> {
    let mut response = client()?
        .get(download_url(ZIP_FILE_ID))
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.without_url().to_string())?;
    if response
        .content_length()
        .is_some_and(|length| length > ZIP_LIMIT)
    {
        return Err("雲端更新檔過大，不可能正確。".into());
    }
    progress.total.store(
        response.content_length().unwrap_or(0),
        Ordering::Relaxed,
    );
    progress.done.store(0, Ordering::Relaxed);
    let mut file = std::fs::File::create(to).map_err(|error| error.to_string())?;
    let mut written: u64 = 0;
    let mut magic = [0u8; 2];
    let mut hasher = expected_sha256.map(|_| {
        use sha2::Digest as _;
        sha2::Sha256::new()
    });
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| error.without_url().to_string())?
    {
        progress.stage(Stage::Downloading)?;
        if written == 0 && chunk.len() >= 2 {
            magic.copy_from_slice(&chunk[..2]);
        }
        written += chunk.len() as u64;
        if written > ZIP_LIMIT {
            return Err("雲端更新檔過大，不可能正確。".into());
        }
        if let Some(hasher) = &mut hasher {
            use sha2::Digest as _;
            hasher.update(&chunk);
        }
        file.write_all(&chunk).map_err(|error| error.to_string())?;
        progress.done.store(written, Ordering::Relaxed);
    }
    file.sync_all().map_err(|error| error.to_string())?;
    // Drive 若回了確認頁 HTML 而不是 zip，這裡擋下。
    if &magic != b"PK" {
        return Err("雲端下載的不是更新檔，請稍後再試。".into());
    }
    if let (Some(hasher), Some(expected)) = (hasher, expected_sha256) {
        use sha2::Digest as _;
        let actual: String = hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if actual != expected {
            return Err("雲端更新檔的 sha256 驗證失敗，已取消更新。".into());
        }
    }
    Ok(())
}

/// 從 zip 解出 exe（串流寫檔、驗證大小與 MZ 檔頭），再與目前 exe 換位：
/// 目前 exe 改名 `.old`（被其他視窗占用時退用 `.old-<pid>`），新 exe
/// 放到原路徑；換位失敗把舊 exe 改回來。
fn extract_and_swap(zip_path: &Path, program: &Path, build: u32) -> Result<Prepared, String> {
    let folder = program.parent().ok_or("幸運術沒有所在資料夾。")?;
    let staging = tempfile::Builder::new()
        .prefix(".yapfast-update-")
        .suffix(".exe.new")
        .tempfile_in(folder)
        .map_err(|error| error.to_string())?
        .into_temp_path();
    extract_exe(zip_path, &staging)?;
    // 先寫嘗試紀錄再換檔：新版開窗前崩潰，下次啟動才知道要計數／回滾。
    write_attempt(
        folder,
        &Attempt {
            build,
            attempts: 0,
            failed: false,
        },
    )
    .map_err(|error| format!("無法寫入更新紀錄：{error}"))?;
    let old = old_path(program);
    std::fs::rename(program, &old).map_err(|error| format!("無法備份目前版本：{error}"))?;
    if let Err(error) = std::fs::rename(&staging, program) {
        // 回滾：把舊 exe 改回原路徑，安裝保持可用，嘗試紀錄一併清掉。
        clear_attempt(folder);
        let _ = std::fs::rename(&old, program);
        return Err(format!("無法換上新版本，已還原舊版：{error}"));
    }
    // staging 已改名成 program，不要讓 TempPath 把它刪掉。
    let _ = staging.keep();
    Ok(Prepared {
        program: program.to_path_buf(),
    })
}

/// 舊 exe 的備份路徑：優先 `.old`，被占用（多開的其他視窗還在跑舊版）
/// 時用帶 pid 的名字，新版啟動後一併清理。
fn old_path(program: &Path) -> PathBuf {
    let plain = with_suffix(program, ".old");
    if !plain.exists() || std::fs::remove_file(&plain).is_ok() {
        return plain;
    }
    with_suffix(program, &format!(".old-{}", std::process::id()))
}

/// `幸運術.exe` 加後綴成 `幸運術.exe.old` 這類路徑。
fn with_suffix(program: &Path, suffix: &str) -> PathBuf {
    let mut name = program.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    program.with_file_name(name)
}

/// 從 zip 解出 exe 到 `to`：優先同名檔案，否則最大的 `.exe`；
/// 大小不在合理範圍或檔頭不是 MZ 就拒絕。
fn extract_exe(zip_path: &Path, to: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|error| error.to_string())?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|_| "雲端更新檔損壞，無法解壓。".to_owned())?;
    let wanted = to
        .parent()
        .and_then(|_| {
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.file_name().map(|name| name.to_string_lossy().into_owned()))
        })
        .unwrap_or_default();
    let mut best: Option<(usize, u64)> = None;
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|_| "雲端更新檔損壞，無法解壓。".to_owned())?;
        let name = entry.name().replace('\\', "/");
        let base = name.rsplit('/').next().unwrap_or_default();
        if !base.to_lowercase().ends_with(".exe") {
            continue;
        }
        if base == wanted {
            best = Some((index, entry.size()));
            break;
        }
        if best.is_none_or(|(_, size)| entry.size() > size) {
            best = Some((index, entry.size()));
        }
    }
    let best = best.map(|(index, _)| index);
    let index = best.ok_or("雲端更新檔裡找不到幸運術主程式。")?;
    let mut entry = archive
        .by_index(index)
        .map_err(|_| "雲端更新檔損壞，無法解壓。".to_owned())?;
    if !(EXE_MIN..=EXE_MAX).contains(&entry.size()) {
        return Err("雲端更新檔裡的主程式大小不正確，已取消更新。".into());
    }
    let mut out = std::fs::File::create(to).map_err(|error| error.to_string())?;
    let mut limited = (&mut entry).take(EXE_MAX + 1);
    let written = std::io::copy(&mut limited, &mut out).map_err(|error| error.to_string())?;
    out.sync_all().map_err(|error| error.to_string())?;
    if !(EXE_MIN..=EXE_MAX).contains(&written) {
        return Err("雲端更新檔裡的主程式大小不正確，已取消更新。".into());
    }
    let mut head = [0u8; 2];
    std::fs::File::open(to)
        .and_then(|mut file| file.read_exact(&mut head))
        .map_err(|error| error.to_string())?;
    if &head != b"MZ" {
        return Err("雲端更新檔裡的不是 Windows 主程式，已取消更新。".into());
    }
    Ok(())
}

/// 新 exe 啟動失敗時回滾：把新 exe 改名 `.failed`，`.old` 改回原路徑。
/// 成功回傳 true，呼叫端接著啟動還原的舊版。
pub fn rollback(program: &Path) -> bool {
    let old = with_suffix(program, ".old");
    if !old.is_file() {
        return false;
    }
    let failed = with_suffix(program, ".failed");
    let _ = std::fs::remove_file(&failed);
    if std::fs::rename(program, &failed).is_err() {
        return false;
    }
    std::fs::rename(&old, program).is_ok()
}

/// 新版啟動時檢查嘗試紀錄：這個 build 還沒成功開過窗就計一次；
/// 超過上限代表新版一開就崩，回滾舊版並記下 failed，呼叫端接著
/// 重新啟動還原的舊版（回傳 true）。背景（系統匣）啟動不計數，
/// 沒開窗不算失敗。舊版視窗（build 比紀錄小）不動紀錄，那是
/// 多開的其他視窗還在跑舊版。
pub fn rollback_unconfirmed(background: bool) -> bool {
    if background {
        return false;
    }
    let Ok(program) = std::env::current_exe() else {
        return false;
    };
    let Some(folder) = program.parent() else {
        return false;
    };
    // 另一個視窗正在更新就別碰紀錄與 exe。
    let Some(_lock) = try_lock(folder) else {
        return false;
    };
    let Some(mut attempt) = read_attempt(folder) else {
        return false;
    };
    if attempt.failed || attempt.build != crate::build_info::BUILD_NUMBER {
        if attempt.build < crate::build_info::BUILD_NUMBER && !attempt.failed {
            clear_attempt(folder);
        }
        return false;
    }
    attempt.attempts += 1;
    if attempt.attempts <= MAX_ATTEMPTS {
        let _ = write_attempt(folder, &attempt);
        return false;
    }
    tracing::error!(
        build = attempt.build,
        "the new build never opened a window; rolling back"
    );
    if rollback(&program) {
        attempt.failed = true;
        let _ = write_attempt(folder, &attempt);
        true
    } else {
        // 回滾不了（.old 被其他視窗占用等）就照常啟動，下次再試。
        let _ = write_attempt(folder, &attempt);
        false
    }
}

/// 新版成功開窗：這版能用，刪掉 `.old` 備份與嘗試紀錄。
/// 另一個視窗正在更新時等它結束再刪，且不刪它剛換上的備份
/// （紀錄 build 比目前新就跳過）。
pub fn confirm_started() {
    let Ok(program) = std::env::current_exe() else {
        return;
    };
    let (Some(folder), Some(name)) = (program.parent(), program.file_name()) else {
        return;
    };
    let (folder, name) = (folder.to_path_buf(), name.to_string_lossy().into_owned());
    if name.contains(".old") {
        return;
    }
    std::thread::spawn(move || {
        // 等其他視窗的更新結束（最多約 5 分鐘），再確認要刪的是
        // 自己這版的備份，不是別人剛換上的。
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(300);
        loop {
            if let Some(_lock) = try_lock(&folder) {
                if read_attempt(&folder)
                    .is_some_and(|attempt| attempt.build > crate::build_info::BUILD_NUMBER)
                {
                    return;
                }
                clear_attempt(&folder);
                let remaining = remove_stale(stale_files(&folder, &name));
                if !remaining.is_empty() {
                    retry_remove(remaining);
                }
                return;
            }
            if std::time::Instant::now() >= deadline {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    });
}

/// 啟動時清理更新殘檔（`.failed` 與下載暫存），但 `.old` 只在
/// 沒有待確認的新版時才刪——新版成功開窗前，`.old` 是回滾的
/// 唯一退路。另一個視窗正在更新（拿不到鎖）就整批跳過，
/// 不刪它進行中的下載與備份。
pub fn cleanup_old() {
    let Ok(program) = std::env::current_exe() else {
        return;
    };
    let (Some(folder), Some(name)) = (program.parent(), program.file_name()) else {
        return;
    };
    let name = name.to_string_lossy();
    if name.contains(".old") {
        return;
    }
    let Some(_lock) = try_lock(folder) else {
        return;
    };
    let pending = read_attempt(folder).is_some_and(|attempt| {
        !attempt.failed && attempt.build >= crate::build_info::BUILD_NUMBER
    });
    let stale: Vec<_> = stale_files(folder, &name)
        .into_iter()
        .filter(|path| {
            !pending
                || !path
                    .file_name()
                    .is_some_and(|file| file.to_string_lossy().contains(".old"))
        })
        .collect();
    let remaining = remove_stale(stale);
    if !remaining.is_empty() {
        std::thread::spawn(move || retry_remove(remaining));
    }
}

/// 資料夾裡屬於更新殘檔的路徑：`.old`／`.old-<pid>`／`.failed`
/// 與下載／解壓的暫存檔。
fn stale_files(folder: &Path, name: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            let file = entry.file_name();
            let file = file.to_string_lossy();
            file.strip_prefix(name)
                .is_some_and(|rest| rest.starts_with(".old") || rest == ".failed")
                || (file.starts_with(".yapfast-update-")
                    && (file.ends_with(".zip.part") || file.ends_with(".exe.new")))
        })
        .map(|entry| entry.path())
        .collect()
}

/// 刪掉殘檔，回傳還刪不掉的（多半是舊程序尚未退出被鎖住）。
fn remove_stale(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths
        .into_iter()
        .filter(|path| path.exists() && std::fs::remove_file(path).is_err())
        .collect()
}

/// 背景重試刪殘檔：間隔由 200ms 倍增至 5 秒，最多約 5 分鐘。
/// 一條睡著的執行緒，效能影響可忽略；逾時就留待下次啟動清理。
fn retry_remove(mut remaining: Vec<PathBuf>) {
    let mut delay = std::time::Duration::from_millis(200);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(300);
    while !remaining.is_empty() && std::time::Instant::now() < deadline {
        std::thread::sleep(delay);
        remaining = remove_stale(remaining);
        delay = (delay * 2).min(std::time::Duration::from_secs(5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_json_reads_build_and_version() {
        let found = parse_version(br#"{"build":31,"version":"0.5.1-build31"}"#).unwrap();
        assert_eq!(found.build, 31);
        assert_eq!(found.tag(), "build31");
        assert_eq!(found.label(), "build 31");
        // sha256 可選；有給就驗格式並正規化小寫。
        let hash = "AB".repeat(32);
        let found = parse_version(
            format!(r#"{{"build":31,"sha256":"{hash}"}}"#).as_bytes(),
        )
        .unwrap();
        assert_eq!(found.sha256.as_deref(), Some("ab".repeat(32).as_str()));
        assert!(parse_version(br#"{"build":31,"sha256":"xyz"}"#).is_err());
        assert!(parse_version(b"not json").is_err());
        assert!(parse_version(br#"{"version":"x"}"#).is_err());
    }

    #[test]
    fn only_a_newer_unskipped_build_is_offered() {
        let current = crate::build_info::BUILD_NUMBER;
        let same = CloudVersion {
            build: current,
            version: String::new(),
            sha256: None,
        };
        assert_eq!(decide(&same, None), Outcome::UpToDate);
        let newer = CloudVersion {
            build: current + 1,
            version: String::new(),
            sha256: None,
        };
        assert_eq!(decide(&newer, None), Outcome::Available(newer.clone()));
        assert_eq!(
            decide(&newer, Some(&newer.tag())),
            Outcome::Skipped(newer.clone())
        );
        // 略過舊 build 不擋更新的 build。
        assert_eq!(
            decide(&newer, Some("build1")),
            Outcome::Available(newer)
        );
    }

    #[test]
    fn a_cancelled_update_cannot_begin_installing() {
        let progress = Progress::default();
        assert!(progress.stage(Stage::Downloading).is_ok());
        assert!(progress.cancel());
        assert!(progress.stage(Stage::Installing).is_err());
    }

    #[test]
    fn rollback_restores_the_old_program() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("幸運術.exe");
        std::fs::write(&program, b"new").unwrap();
        std::fs::write(with_suffix(&program, ".old"), b"old").unwrap();
        assert!(rollback(&program));
        assert_eq!(std::fs::read(&program).unwrap(), b"old");
        assert_eq!(
            std::fs::read(with_suffix(&program, ".failed")).unwrap(),
            b"new"
        );
        // 沒有 .old 就不動。
        assert!(!rollback(&program));
    }

    #[test]
    fn cleanup_removes_update_leftovers_only() {
        let folder = tempfile::tempdir().unwrap();
        for name in [
            "幸運術.exe",
            "幸運術.exe.old",
            "幸運術.exe.old-1234",
            "幸運術.exe.failed",
            ".yapfast-update-abc.zip.part",
            ".yapfast-update-def.exe.new",
            "使用說明.txt",
        ] {
            std::fs::write(folder.path().join(name), b"x").unwrap();
        }
        let remaining = remove_stale(stale_files(folder.path(), "幸運術.exe"));
        assert!(remaining.is_empty());
        assert!(folder.path().join("幸運術.exe").exists());
        assert!(folder.path().join("使用說明.txt").exists());
        for name in [
            "幸運術.exe.old",
            "幸運術.exe.old-1234",
            "幸運術.exe.failed",
            ".yapfast-update-abc.zip.part",
            ".yapfast-update-def.exe.new",
        ] {
            assert!(!folder.path().join(name).exists(), "{name} 應被清掉");
        }
    }
    #[test]
    fn attempt_record_round_trips() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(read_attempt(folder.path()), None);
        let attempt = Attempt {
            build: 35,
            attempts: 2,
            failed: true,
        };
        write_attempt(folder.path(), &attempt).unwrap();
        assert_eq!(read_attempt(folder.path()), Some(attempt));
        clear_attempt(folder.path());
        assert_eq!(read_attempt(folder.path()), None);
    }

    #[test]
    fn update_lock_excludes_another_window() {
        let folder = tempfile::tempdir().unwrap();
        let held = try_lock(folder.path()).expect("first lock");
        assert!(try_lock(folder.path()).is_none());
        drop(held);
        assert!(try_lock(folder.path()).is_some());
    }
}
