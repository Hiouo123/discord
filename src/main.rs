// Matrix sync's encrypted-event futures exceed rustc's default trait depth.
#![recursion_limit = "256"]
// Opened from Explorer, Yapfast opens no console window beside its own; see
// `has_console`.
#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

#[cfg(feature = "desktop")]
mod autostart;
#[cfg(feature = "desktop")]
mod blur;
mod build_info;
#[cfg(all(feature = "desktop", target_os = "linux"))]
mod color_scheme;
#[cfg(feature = "desktop")]
mod copy;
#[cfg(feature = "desktop")]
mod crash;
#[cfg(feature = "desktop")]
mod desktop;
#[cfg(all(feature = "desktop", target_os = "linux"))]
mod desktop_entry;
#[cfg(feature = "desktop")]
mod drop;
#[cfg(feature = "desktop")]
mod icon;
#[cfg(feature = "desktop")]
mod idle;
#[cfg(feature = "desktop")]
mod instance;
#[cfg(feature = "desktop")]
mod keybinds;
#[cfg(feature = "desktop")]
mod motion;
#[cfg(feature = "desktop")]
mod notify;
#[cfg(feature = "desktop")]
mod paste;
#[cfg(feature = "desktop")]
mod protocol;
#[cfg(all(feature = "desktop", target_os = "linux"))]
mod taskbar;

/// The window's app ID on Linux, and the name of its desktop entry and
/// icon; keybinds' portal session goes by it too.
#[cfg(feature = "desktop")]
pub const APP_ID: &str = "io.github.yapfast.Yapfast";
#[cfg(feature = "desktop")]
mod tray;
#[cfg(feature = "desktop")]
mod update;
#[cfg(all(windows, feature = "desktop"))]
mod window_place;

use anyhow::{Context, Result, bail};
use yapfast_core::{cli, logging, runtime::BackgroundRuntime};
#[cfg(feature = "matrix")]
use yapfast_core::{experiment, voice_demo};

/// glibc maps a block of 128 KiB or more on its own and unmaps it when freed,
/// but each such free raises that threshold to the block's size, up to 32 MiB:
/// after the first decoded picture, every later one stayed in the heap. With a
/// fixed threshold and glibc's own count of arenas, Yapfast held 9.3 MiB less in
/// a call than with two arenas, and 5.1 MiB less after it; see
/// docs/measurements/README.md. The environment's own setting wins.
fn fix_mmap_threshold() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    if std::env::var_os("MALLOC_MMAP_THRESHOLD_").is_none()
        && !std::env::var("GLIBC_TUNABLES")
            .is_ok_and(|tunables| tunables.contains("glibc.malloc.mmap_threshold"))
    {
        const M_MMAP_THRESHOLD: std::ffi::c_int = -3;
        unsafe extern "C" {
            fn mallopt(parameter: std::ffi::c_int, value: std::ffi::c_int) -> std::ffi::c_int;
        }
        // SAFETY: this runs first in main, before Yapfast starts any other thread.
        unsafe { mallopt(M_MMAP_THRESHOLD, 128 * 1024) };
    }
}

fn main() -> Result<()> {
    yapfast_core::startup::began();
    fix_mmap_threshold();
    // A stream worker starts nothing else: no UI, runtime or TLS.
    #[cfg(feature = "discord")]
    if std::env::args().nth(1).as_deref() == Some(yapfast_core::stream_worker::ARGUMENT) {
        logging::init_to_stderr();
        return yapfast_core::stream_worker::run();
    }
    #[cfg(feature = "desktop")]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(crash::ARGUMENT)) {
        yapfast_iced::show_crash_dialog(
            std::env::args_os()
                .nth(2)
                .as_deref()
                .map(std::path::Path::new),
        );
        return Ok(());
    }
    let mut arguments: Vec<_> = std::env::args().skip(1).collect();
    // `yapfast theme check | install | new | export`: a theme's tools, with
    // no window.
    #[cfg(feature = "desktop")]
    if arguments
        .first()
        .is_some_and(|argument| argument == "theme")
    {
        // A Windows build has no console of its own, so a theme maker in
        // PowerShell or cmd would see nothing: join the one it was run from
        // first, as a window start does for its log.
        #[cfg(all(windows, feature = "desktop"))]
        let _ = has_console();
        logging::init_to_stderr();
        std::process::exit(yapfast_iced::theme_cli::run(&arguments[1..]));
    }
    // First, so nothing a desktop handed over with the link is read as an option.
    let handed = handed_link(&mut arguments);
    let profile = profile_argument(&mut arguments)?;
    let renderer = renderer_argument(&mut arguments)?;
    let background = flag_argument(&mut arguments, "--background");
    // Safe mode must be read before anything opens the plugin store or helper.
    #[cfg(feature = "plugins")]
    yapfast_core::cli::parse_no_plugins(&mut arguments);
    #[cfg(not(feature = "plugins"))]
    let _ = flag_argument(&mut arguments, NO_PLUGINS);
    let default_theme = flag_argument(&mut arguments, "--default-theme");
    let theme_dev = theme_dev_argument(&mut arguments)?;
    let mut links: Vec<String> = handed.clone().ok().flatten().into_iter().collect();
    if !arguments
        .first()
        .is_some_and(|argument| argument == "session")
    {
        links.extend(link_arguments(&mut arguments));
    }
    if links.len() > 1 {
        bail!("請只指定一個 Discord 連結");
    }

    #[cfg(all(windows, feature = "desktop"))]
    let console = has_console();
    #[cfg(all(not(windows), feature = "desktop"))]
    let console = true;
    #[cfg(feature = "plugins")]
    if cli::plugins_allowed() {
        build_info::build_plugin_helper_for_cargo_run()?;
    }
    let window = match arguments.as_slice() {
        [] => Some((None, false)),
        [argument] if argument == "--preview" => Some((None, true)),
        [argument, path] if argument == "--data-dir" => Some((Some(path), false)),
        [preview, argument, path] if preview == "--preview" && argument == "--data-dir" => {
            Some((Some(path), true))
        }
        _ => None,
    };
    let open_link = links.last().and_then(|link| written_link(link));
    let link_notice = (handed.err(), !links.is_empty() && open_link.is_none());
    if let Some((path, preview)) = window {
        let root = match (path, &profile) {
            (Some(path), _) => path.into(),
            (None, Some(name)) => {
                yapfast_core::profiles::root(&yapfast_core::default_directory()?, name)
            }
            (None, None) => yapfast_core::default_directory()?,
        };
        if let Some(name) = &profile {
            #[cfg(feature = "discord")]
            yapfast_core::yapfast_discord::token::set_profile(name);
            // The window reads it back for the account menu, and a restart
            // or a spawned window inherits the same profile.
            // SAFETY: still single-threaded, before the runtime starts.
            unsafe { std::env::set_var("YAPFAST_PROFILE", name) };
        }
        let start = Start {
            #[cfg(feature = "desktop")]
            console,
            renderer,
            background,
            default_theme,
            theme_dev,
            arguments: &arguments,
            open_link,
        };
        return launch(root, preview, start, link_notice);
    }

    logging::init();
    log_link_notice(link_notice);
    let runtime = start_runtime()?;
    match arguments.as_slice() {
        #[cfg(feature = "matrix")]
        [command, rest @ ..] if command == "session" => runtime.block_on(cli::session(rest)),
        #[cfg(feature = "desktop")]
        [argument] if argument == RELEASE_DISCORD_LINKS => {
            protocol::set_discord_enabled(&yapfast_core::default_directory()?, false)
                .context("無法交還 Discord 連結的開啟方式")
        }
        [argument] if argument == "--smoke-test" => {
            runtime.block_on(runtime.spawn(yapfast_core::check_build()))?;
            println!(
                "幸運術 build {}：Tokio、LiveKit{}{} 建置檢查通過。",
                build_info::BUILD_NUMBER,
                if cfg!(feature = "matrix") {
                    "、Matrix SDK、MatrixRTC"
                } else {
                    ""
                },
                if cfg!(feature = "discord") {
                    "、Discord 語音"
                } else {
                    ""
                },
            );
            Ok(())
        }
        #[cfg(feature = "matrix")]
        [argument] if argument == "--voice-demo" => {
            runtime.block_on(voice_demo::provision()).map(|_| ())
        }
        [argument] if argument == "--audio-devices" => cli::audio_devices(),
        #[cfg(feature = "matrix")]
        [argument] if argument == "--call-experiment" => runtime.block_on(experiment::run()),
        #[cfg(feature = "matrix")]
        [argument, resume, path] if argument == "--call-experiment" && resume == "--resume" => {
            runtime.block_on(experiment::resume(path.into()))
        }
        [argument] if argument == "--version" || argument == "-V" => {
            println!("{}", build_info::current().summary());
            Ok(())
        }
        [argument] if argument == "--help" || argument == "-h" => {
            println!("{}", help());

            Ok(())
        }
        _ => bail!("未知參數；請執行 yapfast --help"),
    }
}

fn start_runtime() -> Result<BackgroundRuntime> {
    yapfast_core::init_tls()?;
    BackgroundRuntime::new().context("無法啟動背景執行緒")
}

fn log_link_notice((refused, unsupported): (Option<usize>, bool)) {
    if let Some(refused) = refused {
        tracing::warn!(
            refused,
            "a handed link came as several arguments; starting without it"
        );
    }
    if unsupported {
        tracing::info!("Yapfast has no place for the link it was handed; starting without it");
    }
}

/// Whether Yapfast's output reaches someone: a file or pipe it was given, or
/// the console it was started from, which it joins. A Windows program
/// without a console of its own gets neither when opened from Explorer.
#[cfg(all(windows, feature = "desktop"))]
fn has_console() -> bool {
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE},
    };
    // SAFETY: neither call takes a pointer; Yapfast's other threads haven't started.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        (!output.is_null() && output != INVALID_HANDLE_VALUE)
            || AttachConsole(ATTACH_PARENT_PROCESS) != 0
    }
}

/// What `--help` prints: the commands, and what a start without them opens
/// in this build's window.
fn help() -> String {
    let window = if cfg!(feature = "desktop") {
        "不帶參數時，開啟 幸運術 視窗並還原已儲存的工作階段。\n\
         --renderer 為本次啟動選擇 tiny-skia（software）或 wgpu（gpu），優先於設定。\n\
         若 wgpu 啟動失敗，幸運術 會以 tiny-skia 重新啟動。\n\
         --background 以已儲存的工作階段在系統匣中啟動，如同登入時自動啟動。\n\
         --profile NAME 以獨立的帳號設定檔（資料夾與登入）開啟，可多開不同帳號；也可用 YAPFAST_PROFILE 環境變數。\n\
         --no-plugins 本次啟動不載入外掛系統，並保留下次啟用的外掛設定。\n\
         LINK 在 幸運術 中開啟 Discord 伺服器、頻道、訊息、個人檔案或邀請連結。\n\
         --release-discord-links 將 discord:// 連結交還原本處理的應用程式，如同解除安裝時。\n"
    } else {
        "此建置沒有視窗；只能執行下方不需要視窗的指令。\n"
    };
    let links = if cfg!(feature = "desktop") {
        " | --release-discord-links"
    } else {
        ""
    };
    format!(
        "用法：yapfast [--preview] [--data-dir PATH] [--profile NAME] [--renderer gpu|software] [--background] [--no-plugins] [--default-theme] [--theme-dev FOLDER] [LINK]\n\
         \x20      yapfast [--smoke-test | --version | --help{links}]\n\
         \x20      yapfast --call-experiment [--resume PATH]\n\
         \x20      yapfast [--voice-demo | --audio-devices]\n\
         \x20      yapfast theme check FOLDER [--marketplace]\n\
         \x20      yapfast theme install FOLDER [--data-dir PATH]\n\
         \x20      yapfast theme new NAME [--light] [--from THEME] [--author NAME]\n\
         \x20      yapfast theme export CUSTOM-THEME FOLDER\n\
         \x20      yapfast session login --homeserver URL --user USER --password-stdin [--data-dir PATH]\n\
         \x20      yapfast session status [--data-dir PATH]\n\
         \x20      yapfast session recover --key-stdin [--data-dir PATH]\n\
         \x20      yapfast session logout [--data-dir PATH]\n\
         \n\
         {window}\
         --theme-dev FOLDER 顯示 FOLDER 中的主題，並在其中檔案每次儲存時重新顯示。\n\
         --default-theme 以預設外觀啟動，並保留所選主題；幸運術 執行時按 Ctrl+Shift+T 可關閉主題。\n\
         --preview 開啟本機範例對話，不連接 Matrix。\n\
         --smoke-test 檢查連結的技術堆疊，不登入也不開啟音訊裝置。\n\
         --version 印出此建置的資訊：build 號、屬於穩定版、每夜版或開發版，以及其 commit。\n\
         --call-experiment 建立可拋棄的本機帳號並檢查加密合成音訊。請先執行 scripts/test-stack up。\n\
         --voice-demo 建立兩個本機帳號，以及一個具有加密文字與語音頻道的伺服器。\n\
         --audio-devices 列出原生音訊裝置與相機，不進行錄製。\n\
         theme check FOLDER [--marketplace] 對主題資料夾執行安裝檢查，加上 --marketplace 時則執行市集刊登檢查。\n\
         theme install FOLDER [--data-dir FOLDER] 安裝已檢查的本機主題。\n\
         theme new NAME [--light] [--from THEME] [--author NAME] [--id ID] [--dir FOLDER] [--data-dir FOLDER] 從範本或另一個主題建立主題資料夾。\n\
         theme export THEME FOLDER [--author NAME] [--data-dir FOLDER] 將你自己的主題寫出為套件。請參閱 docs/themes.md。\n\
         session 指令支援密碼登入。機密資料從 stdin 讀取。"
    )
}

/// Set only for a process that replaces a failed GPU start.
#[cfg(feature = "desktop")]
const GPU_FALLBACK_REASON: &str = "YAPFAST_GPU_FALLBACK_REASON";

/// How Yapfast starts its window, besides its folder and the preview.
#[cfg_attr(
    not(feature = "desktop"),
    allow(dead_code, reason = "only the window uses it")
)]
struct Start<'a> {
    #[cfg(feature = "desktop")]
    console: bool,
    renderer: Option<&'static str>,
    background: bool,
    /// `--default-theme`: this start shows the default look, keeping the
    /// theme chosen.
    default_theme: bool,
    /// `--theme-dev FOLDER`: a theme maker's folder, shown and shown again
    /// as it's saved.
    theme_dev: Option<std::path::PathBuf>,
    /// The arguments left once `--renderer`, `--background`, the theme
    /// flags and a link are taken out; a restart starts with
    /// [`Start::restart_arguments`].
    arguments: &'a [String],
    /// A link handed to this start, as one word.
    open_link: Option<String>,
}

impl Start<'_> {
    /// What a restart starts with: the arguments, and `--default-theme` and
    /// `--theme-dev FOLDER` again, so a renderer fallback or a restart from
    /// Settings neither brings back the theme this start escaped nor stops
    /// watching the theme maker's folder. `--renderer`, `--background` and
    /// a link stay out: a restart follows the setting and shows the window.
    #[cfg_attr(
        not(feature = "desktop"),
        allow(dead_code, reason = "only the desktop window restarts the application")
    )]
    fn restart_arguments(&self) -> Vec<String> {
        let mut arguments = Vec::new();
        if self.default_theme {
            arguments.push("--default-theme".to_owned());
        }
        if let Some(folder) = &self.theme_dev {
            arguments.push("--theme-dev".to_owned());
            arguments.push(folder.to_string_lossy().into_owned());
        }
        arguments.extend(self.arguments.iter().cloned());
        arguments
    }
}

/// Starts the program a cloud update put in place (the new exe already
/// sits at the old path, the old one beside it as `.old`). The arguments
/// carry `--data-dir` and friends; the profile rides in `YAPFAST_PROFILE`,
/// which the new process inherits. If the new program can't start, the
/// old one is put back and started instead.
#[cfg(feature = "desktop")]
fn finish_update(prepared: update::Prepared, arguments: &[String]) -> Result<()> {
    match relaunch_program(&prepared.program, arguments, None, None) {
        Ok(()) => Ok(()),
        Err(error) => {
            tracing::error!(%error, "new version could not start; rolling back");
            if update::rollback(&prepared.program) {
                relaunch_program(&prepared.program, arguments, None, None)
            } else {
                Err(error)
            }
        }
    }
}

/// The window system allows one renderer per process, so a failed GPU start,
/// or a changed renderer setting, continues in a new process after this one
/// released its session and runtime. `arguments` are
/// [`Start::restart_arguments`].
#[cfg(feature = "desktop")]
fn relaunch(arguments: &[String], gpu_failure: Option<&str>, link: Option<&str>) -> Result<()> {
    let program = std::env::current_exe().context("找不到 幸運術，無法重新啟動")?;
    relaunch_program(&program, arguments, gpu_failure, link)
}

/// [`relaunch`] with another file, such as the AppImage an update replaced the
/// running one with, whose old path inside its mount is gone.
#[cfg(feature = "desktop")]
fn relaunch_program(
    program: &std::path::Path,
    arguments: &[String],
    gpu_failure: Option<&str>,
    link: Option<&str>,
) -> Result<()> {
    let mut command = std::process::Command::new(program);
    command.args(arguments);
    #[cfg(feature = "plugins")]
    if yapfast_core::plugins::safe_mode() {
        command.arg(NO_PLUGINS);
    }
    match gpu_failure {
        Some(reason) => command
            .args(["--renderer", "software"])
            .env(GPU_FALLBACK_REASON, reason),
        None => command.env_remove(GPU_FALLBACK_REASON),
    };
    // Last, as nothing after it is read.
    if let Some(link) = link {
        command.args([OPEN_LINK, link]);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(command.exec()).context("無法重新啟動 幸運術")
    }
    #[cfg(not(unix))]
    {
        // Waiting for the replacement would keep this process and its stopped
        // window alive until the new client closes.
        command.spawn().context("無法重新啟動 幸運術")?;
        std::process::exit(0);
    }
}

/// Opens the window (docs/client/window.md) with the desktop around it
/// (`desktop`): one Yapfast for each data folder, the desktop entry,
/// starting at sign-in and Discord's links kept up to date.
#[cfg(feature = "desktop")]
fn launch(
    root: std::path::PathBuf,
    preview: bool,
    start: Start<'_>,
    link_notice: (Option<usize>, bool),
) -> Result<()> {
    let config = std::fs::read(root.join("layout.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    let multiple_windows = config
        .as_ref()
        .and_then(|layout| layout.get("multiple_windows")?.as_bool())
        .unwrap_or(false);
    let log_level = config
        .and_then(|mut layout| layout.as_object_mut()?.remove("log_level"))
        .and_then(|level| serde_json::from_value(level).ok());
    // Before the single-instance check, so what it says is kept.
    logging::init_desktop(&root, start.console, log_level);
    if !preview {
        // 新版連續啟動都沒開成窗：已回滾舊版，重新啟動它。
        if update::rollback_unconfirmed(start.background) {
            let program =
                std::env::current_exe().context("找不到 幸運術，無法重新啟動舊版")?;
            return relaunch_program(&program, &start.restart_arguments(), None, None);
        }
        // 清理更新殘檔；待確認新版的 .old 備份留到成功開窗才刪。
        update::cleanup_old();
    }
    log_link_notice(link_notice);
    let instance = if preview {
        instance::Instance::default()
    } else {
        match instance::claim(
            &root,
            !multiple_windows,
            start.background,
            start.open_link.clone(),
        ) {
            instance::Start::Run(instance) => instance,
            instance::Start::Handed => return Ok(()),
        }
    };
    let result = crash::run(&root, || {
        run_desktop(root.clone(), preview, start, instance)
    });
    if result.is_err() && logging::desktop_level() == logging::LogLevel::Off {
        std::process::exit(1);
    }
    result
}

#[cfg(feature = "desktop")]
fn run_desktop(
    root: std::path::PathBuf,
    preview: bool,
    start: Start<'_>,
    instance: instance::Instance,
) -> Result<()> {
    let runtime = start_runtime()?;
    // Before the window maps, as the desktop looks up its icon then.
    #[cfg(target_os = "linux")]
    if !preview {
        desktop_entry::install();
    }
    if !preview {
        if protocol::SUPPORTED {
            protocol::refresh(&root);
        }
        autostart::refresh();
    }
    yapfast_core::keep_discord_files(&root);
    let runtime = std::sync::Arc::new(runtime);
    let shell = desktop::Shell::new(runtime.clone(), preview, instance);
    let ran = yapfast_iced::run(
        runtime,
        root,
        yapfast_iced::Options {
            preview,
            renderer: start.renderer.map(|renderer| renderer == "gpu"),
            gpu_failure: std::env::var(GPU_FALLBACK_REASON).ok(),
            background: start.background,
            default_theme: start.default_theme,
            theme_dev: start.theme_dev.clone(),
            open_link: start.open_link.clone(),
            desktop: shell.clone(),
            build: {
                let build = build_info::current();
                yapfast_iced::Build {
                    headline: build.headline(),
                    channel: build.channel().label().to_owned(),
                    details: build.details(),
                    tone: build.channel().tone(),
                    summary: build.summary(),
                    version: build.version().to_owned(),
                }
            },
        },
    );
    shell.closed();
    let restart = start.restart_arguments();
    match ran? {
        yapfast_iced::Exit::Closed => Ok(()),
        yapfast_iced::Exit::Update => match shell.take_prepared() {
            Some(prepared) => finish_update(prepared, &restart),
            None => Ok(()),
        },
        // The GPU failed before anything opened the link: the next start does.
        yapfast_iced::Exit::UseSoftware(reason) => {
            relaunch(&restart, Some(&reason), start.open_link.as_deref())
        }
        yapfast_iced::Exit::Restart => relaunch(&restart, None, None),
    }
}

#[cfg(not(feature = "desktop"))]
fn launch(_: std::path::PathBuf, _: bool, _: Start<'_>, _: (Option<usize>, bool)) -> Result<()> {
    bail!(
        "此建置沒有桌面介面；請執行 --help 查看無介面指令，或以預設功能重新建置"
    )
}

/// Whether `flag` was given, taking it out of `arguments`.
fn flag_argument(arguments: &mut Vec<String>, flag: &str) -> bool {
    let before = arguments.len();
    arguments.retain(|argument| argument != flag);
    arguments.len() != before
}

/// Starts in safe mode, without plugins.
const NO_PLUGINS: &str = "--no-plugins";

/// Comes before the link a desktop hands Yapfast, as its registrations
/// write it: `yapfast --open-link LINK`.
const OPEN_LINK: &str = "--open-link";

/// Gives `discord:` back to the app that had it; the uninstaller runs it.
#[cfg(feature = "desktop")]
const RELEASE_DISCORD_LINKS: &str = "--release-discord-links";

/// The link after `--open-link`, taking both, and anything after them, out
/// of `arguments`. Windows writes a link into the registered command line
/// as it comes, so one holding a quote splits into more arguments there:
/// none of them is ever read as an option, and with more than one the link
/// goes too, `Err` holding how many were refused. Without a link, as a
/// desktop entry's `%u` is when the menu starts it, there's none.
fn handed_link(arguments: &mut Vec<String>) -> Result<Option<String>, usize> {
    let Some(index) = arguments.iter().position(|argument| argument == OPEN_LINK) else {
        return Ok(None);
    };
    let mut handed = arguments.split_off(index);
    match handed.len() {
        1 => Ok(None),
        2 => Ok(handed.pop()),
        count => Err(count - 1),
    }
}

/// Links given as arguments, taking them out of `arguments`: anything
/// under `discord:` or `yapfast:`, whether or not Yapfast has a place for
/// it, and Discord's web links that it has.
fn link_arguments(arguments: &mut Vec<String>) -> Vec<String> {
    arguments
        .extract_if(.., |argument| {
            argument.split_once(':').is_some_and(|(scheme, _)| {
                scheme.eq_ignore_ascii_case("discord") || scheme.eq_ignore_ascii_case("yapfast")
            }) || written_link(argument).is_some()
        })
        .collect()
}

/// A link as one word, when it names a place this Yapfast can open.
fn written_link(link: &str) -> Option<String> {
    #[cfg(feature = "desktop")]
    return yapfast_core::discord::discord_link(link);
    #[cfg(not(feature = "desktop"))]
    {
        let _ = link;
        None
    }
}

/// `--theme-dev FOLDER`, taken out of `arguments`.
fn theme_dev_argument(arguments: &mut Vec<String>) -> Result<Option<std::path::PathBuf>> {
    let Some(index) = arguments
        .iter()
        .position(|argument| argument == "--theme-dev")
    else {
        return Ok(None);
    };
    // An option after it is a forgotten folder, not a folder named `--…`.
    let Some(folder) = arguments
        .get(index + 1)
        .filter(|folder| !folder.starts_with("--"))
        .cloned()
    else {
        bail!("--theme-dev 需要主題資料夾");
    };
    arguments.drain(index..index + 2);
    Ok(Some(folder.into()))
}

/// `--profile NAME`, taken out of `arguments`, or `YAPFAST_PROFILE`: the
/// multi-open profile this start runs, with its own folder and logins.
fn profile_argument(arguments: &mut Vec<String>) -> Result<Option<String>> {
    let name = match arguments.iter().position(|argument| argument == "--profile") {
        Some(index) => {
            let Some(name) = arguments
                .get(index + 1)
                .filter(|name| !name.starts_with("--"))
                .cloned()
            else {
                bail!("--profile 需要設定檔名稱");
            };
            arguments.drain(index..index + 2);
            if arguments.iter().any(|argument| argument == "--profile") {
                bail!("--profile 只能指定一次");
            }
            Some(name)
        }
        None => std::env::var("YAPFAST_PROFILE").ok().filter(|name| !name.is_empty()),
    };
    match name {
        Some(name) if yapfast_core::profiles::valid_name(&name) => Ok(Some(name)),
        Some(_) => bail!("--profile 名稱只能用英文字母、數字、- 與 _，最多 32 字"),
        None => Ok(None),
    }
}

/// The renderer `--renderer` asks for; without it, the setting decides.
fn renderer_argument(arguments: &mut Vec<String>) -> Result<Option<&'static str>> {
    let Some(index) = arguments
        .iter()
        .position(|argument| argument == "--renderer")
    else {
        return Ok(None);
    };
    let renderer = match arguments.get(index + 1).map(String::as_str) {
        Some("gpu") => "gpu",
        Some("software") => "software",
        _ => bail!("--renderer 需要 gpu 或 software"),
    };
    arguments.drain(index..index + 2);
    if arguments.iter().any(|argument| argument == "--renderer") {
        bail!("--renderer 只能指定一次");
    }
    Ok(Some(renderer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restart_keeps_the_theme_flags_and_drops_the_one_start_ones() {
        let arguments = strings(&["--preview", "--data-dir", "folder"]);
        let start = Start {
            #[cfg(feature = "desktop")]
            console: true,
            renderer: Some("software"),
            background: true,
            default_theme: true,
            theme_dev: Some("my theme".into()),
            arguments: &arguments,
            open_link: Some("https://discord.com/channels/1/2".into()),
        };
        let restart = start.restart_arguments();
        assert_eq!(
            restart,
            [
                "--default-theme",
                "--theme-dev",
                "my theme",
                "--preview",
                "--data-dir",
                "folder"
            ]
        );
        // What the restart reads back is what this start had.
        let mut read = restart;
        assert!(flag_argument(&mut read, "--default-theme"));
        assert_eq!(
            theme_dev_argument(&mut read).unwrap(),
            Some("my theme".into())
        );
        assert_eq!(read, arguments);
    }

    #[test]
    fn theme_dev_wants_a_folder_not_the_next_option() {
        let mut arguments = strings(&["--theme-dev", "--preview"]);
        assert!(theme_dev_argument(&mut arguments).is_err());
        let mut arguments = strings(&["--theme-dev"]);
        assert!(theme_dev_argument(&mut arguments).is_err());
    }

    fn strings(arguments: &[&str]) -> Vec<String> {
        arguments
            .iter()
            .map(|&argument| argument.to_owned())
            .collect()
    }

    #[test]
    fn a_handed_link_is_never_read_as_an_option() {
        let mut arguments = strings(&["--data-dir", "folder", OPEN_LINK, "--preview"]);
        assert_eq!(handed_link(&mut arguments), Ok(Some("--preview".into())));
        assert_eq!(arguments, ["--data-dir", "folder"]);
        // `discord://-/channels/1/2" --data-dir "\\host\share`, put
        // into `"yapfast.exe" --open-link "%1"` as Windows does.
        let mut arguments = strings(&[
            OPEN_LINK,
            "discord://-/channels/1/2",
            "--data-dir",
            r"\\host\share",
        ]);
        assert_eq!(handed_link(&mut arguments), Err(3));
        assert!(arguments.is_empty());
        let mut arguments = strings(&["--background", OPEN_LINK]);
        assert_eq!(handed_link(&mut arguments), Ok(None));
        assert_eq!(arguments, ["--background"]);
    }

    #[test]
    fn every_link_argument_is_taken_out() {
        let mut arguments = strings(&[
            "--data-dir",
            "folder",
            "discord://-/library",
            "YAPFAST://channels/@me",
            "https://example.com/channels/10/11",
        ]);
        assert_eq!(
            link_arguments(&mut arguments),
            ["discord://-/library", "YAPFAST://channels/@me"]
        );
        assert_eq!(
            arguments,
            ["--data-dir", "folder", "https://example.com/channels/10/11"]
        );
        let mut arguments = strings(&["session", "status"]);
        assert!(link_arguments(&mut arguments).is_empty());
        assert_eq!(arguments, ["session", "status"]);
    }

    #[cfg(feature = "desktop")]
    #[test]
    fn a_discord_web_link_is_taken_out_and_written_as_one_word() {
        let mut arguments = strings(&["https://discord.com/channels/10/11?a b"]);
        let links = link_arguments(&mut arguments);
        assert!(arguments.is_empty());
        assert_eq!(
            written_link(&links[0]).as_deref(),
            Some("https://discord.com/channels/10/11?a%20b")
        );
        assert_eq!(written_link("discord://-/settings/account"), None);
    }
}
