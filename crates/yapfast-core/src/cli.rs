#[cfg(feature = "matrix")]
use std::{
    collections::BTreeMap,
    io::{self, BufRead, IsTerminal},
    path::PathBuf,
};

#[cfg(feature = "matrix")]
use crate::session::Session;
use anyhow::Result;
#[cfg(feature = "matrix")]
use anyhow::{Context, bail};

/// List native audio devices without creating or publishing a microphone track.
pub fn audio_devices() -> Result<()> {
    let audio = livekit::PlatformAudio::new().map_err(|_| {
        anyhow::anyhow!("音訊裝置無法使用；請檢查音訊服務與權限")
    })?;
    println!("麥克風：");
    for device in audio.recording_devices() {
        println!("{}", device.name);
    }
    println!("喇叭：");
    for device in audio.playout_devices() {
        println!("{}", device.name);
    }
    println!("相機：");
    for device in crate::camera::list() {
        println!("{}", device.name);
    }
    println!("未建立或發布任何麥克風音軌，也未使用相機拍攝。");
    Ok(())
}

/// The argument that keeps the plugin system off for this run.
#[cfg(feature = "plugins")]
pub const NO_PLUGINS: &str = "--no-plugins";

/// What `--help` says about [`NO_PLUGINS`], in the manner of the other flags.
#[cfg(feature = "plugins")]
pub const NO_PLUGINS_HELP: &str = "--no-plugins 本次啟動時不載入外掛系統，但保留外掛的啟用狀態供下次使用。";

/// Whether this run asked for no plugins, from [`parse_no_plugins`].
#[cfg(feature = "plugins")]
static ASKED_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Takes `--no-plugins` out of the arguments Yapfast was started with, and
/// records it: a flag read before anything else is opened can't be left for the
/// window to find, since the window isn't there yet.
///
/// The application asks [`plugins_allowed`] once, at startup, and opens no
/// plugin state when this run asked for none.
#[cfg(feature = "plugins")]
pub fn parse_no_plugins(arguments: &mut Vec<String>) -> bool {
    let asked = arguments.iter().any(|argument| argument == NO_PLUGINS);
    arguments.retain(|argument| argument != NO_PLUGINS);
    ASKED_OFF.store(asked, std::sync::atomic::Ordering::Relaxed);
    asked
}

/// Whether a plugin may run in this process at all: false when this run was
/// started with [`NO_PLUGINS`], and true otherwise, whether or not any plugin
/// is enabled.
#[cfg(feature = "plugins")]
pub fn plugins_allowed() -> bool {
    !ASKED_OFF.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(feature = "matrix")]
pub async fn session(arguments: &[String]) -> Result<()> {
    let (command, arguments) = arguments
        .split_first()
        .context("請選擇工作階段指令；執行 yapfast --help 查看說明")?;
    let mut options = BTreeMap::new();
    let mut flags = Vec::new();
    let mut arguments = arguments.iter();
    while let Some(option) = arguments.next() {
        match option.as_str() {
            "--password-stdin" | "--key-stdin" => {
                if flags.contains(option) {
                    bail!("工作階段選項重複")
                }
                flags.push(option.clone());
            }
            "--data-dir" | "--homeserver" | "--user" => {
                let value = arguments
                    .next()
                    .context("工作階段選項缺少值")?;
                if value.starts_with("--")
                    || options.insert(option.clone(), value.clone()).is_some()
                {
                    bail!("工作階段選項無效或重複")
                }
            }
            _ => bail!("未知的工作階段選項；執行 yapfast --help 查看說明"),
        }
    }
    let root = match options.remove("--data-dir") {
        Some(path) => PathBuf::from(path),
        None => crate::default_directory()?,
    };
    match command.as_str() {
        "login" => {
            let homeserver = options
                .remove("--homeserver")
                .context("登入需要 --homeserver")?;
            let user = options.remove("--user").context("登入需要 --user")?;
            if !options.is_empty() || flags != ["--password-stdin"] {
                bail!("登入需要 --password-stdin；執行 yapfast --help 查看說明")
            }
            let password = read_secret()?;
            let session = Session::login(root, &homeserver, &user, &password).await?;
            session.synchronize().await?;
            status(&session).await
        }
        "status" | "logout" | "recover" => {
            let expected: Vec<String> = if command == "recover" {
                vec!["--key-stdin".into()]
            } else {
                vec![]
            };
            if !options.is_empty() || flags != expected {
                bail!("此工作階段指令的選項無效；執行 yapfast --help 查看說明")
            }
            let session = Session::restore(root).await?;
            match command.as_str() {
                "logout" => {
                    session.logout().await?;
                    println!("已登出。加密的 SDK 儲存區已保留。");
                    Ok(())
                }
                "recover" => {
                    session.recover(&read_secret()?).await?;
                    status(&session).await
                }
                _ => {
                    session.synchronize().await?;
                    status(&session).await
                }
            }
        }
        _ => bail!("未知的工作階段指令；執行 yapfast --help 查看說明"),
    }
}

#[cfg(feature = "matrix")]
fn read_secret() -> Result<String> {
    if io::stdin().is_terminal() {
        bail!(
            "請透過 stdin 從隱藏式提示或密碼管理器提供密鑰；不要把它放在指令參數中"
        )
    }
    let mut secret = String::new();
    io::stdin()
        .lock()
        .read_line(&mut secret)
        .context("無法從 stdin 讀取密鑰")?;
    while secret.ends_with(['\r', '\n']) {
        secret.pop();
    }
    if secret.is_empty() {
        bail!("stdin 中沒有密鑰")
    }
    Ok(secret)
}

#[cfg(feature = "matrix")]
async fn status(session: &Session) -> Result<()> {
    println!(
        "帳號：{}",
        session.client.user_id().context("尚未登入")?
    );
    println!(
        "裝置：{}",
        session.client.device_id().context("尚未登入")?
    );
    println!(
        "裝置信任狀態：{}",
        if session.device_is_trusted().await? {
            "已交叉簽署並驗證"
        } else {
            "需要復原或裝置驗證"
        }
    );
    Ok(())
}
