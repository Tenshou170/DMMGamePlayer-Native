#[cfg(target_os = "linux")]
use crate::dmm_api::{DmmClient, UserSession};
use crate::logging;
use crate::paths::AppPaths;
#[cfg(target_os = "linux")]
use crate::runner::{RunnerManager, RunnerSettings, proton_data_path};
#[cfg(target_os = "linux")]
use crate::storage;
#[cfg(target_os = "linux")]
use crate::{GameCustomConfig, uri_scheme::UriSchemeHandler};
#[cfg(target_os = "linux")]
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
#[cfg(target_os = "linux")]
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::io::{BufRead, BufReader, Write};
#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};
#[cfg(target_os = "linux")]
use std::sync::{Arc, atomic::AtomicBool};
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
struct LaunchRequest {
    product_id: String,
    game_type: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum NotificationUrgency {
    #[default]
    Low,
    Normal,
    Critical,
}

impl NotificationUrgency {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "low" => Ok(Self::Low),
            "normal" => Ok(Self::Normal),
            "critical" => Ok(Self::Critical),
            other => Err(format!(
                "Invalid urgency: {other} (expected low, normal, or critical)"
            )),
        }
    }

    #[cfg(target_os = "linux")]
    fn as_notify_send_arg(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::Critical => "critical",
        }
    }

    #[cfg(target_os = "linux")]
    fn portal_priority(self) -> crate::portal::NotificationPriority {
        match self {
            Self::Low => crate::portal::NotificationPriority::Low,
            Self::Normal => crate::portal::NotificationPriority::Normal,
            Self::Critical => crate::portal::NotificationPriority::Urgent,
        }
    }
}

#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliLocale {
    Ja,
    En,
    Zh,
}

#[cfg(target_os = "linux")]
impl CliLocale {
    fn from_code(code: &str) -> Option<Self> {
        let code = code.trim().to_ascii_lowercase();
        if code.starts_with("ja") {
            Some(Self::Ja)
        } else if code.starts_with("zh") {
            Some(Self::Zh)
        } else if code.starts_with("en") {
            Some(Self::En)
        } else {
            None
        }
    }

    /// Prefer the app's saved UI language, then the session locale, then English.
    fn detect(paths: &AppPaths) -> Self {
        if let storage::Loaded::Present(value) =
            storage::read_json::<serde_json::Value>(&paths.config_file("ui-state.json"))
            && let Some(locale) = value
                .get("language")
                .and_then(|language| language.as_str())
                .and_then(Self::from_code)
        {
            return locale;
        }
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Some(value) = std::env::var_os(key)
                && let Some(locale) = Self::from_code(&value.to_string_lossy())
            {
                return locale;
            }
        }
        Self::En
    }

    fn launched(self) -> &'static str {
        match self {
            Self::Ja => "ゲームを起動しました",
            Self::En => "Game launched",
            Self::Zh => "游戏已启动",
        }
    }

    fn launch_failed_title(self) -> &'static str {
        match self {
            Self::Ja => "起動に失敗しました",
            Self::En => "Launch failed",
            Self::Zh => "启动失败",
        }
    }

    fn launch_failed_body(self, detail: &str) -> String {
        match self {
            Self::Ja => format!("ゲームの起動に失敗しました: {detail}"),
            Self::En => format!("Could not launch the game: {detail}"),
            Self::Zh => format!("无法启动游戏：{detail}"),
        }
    }

    fn sign_in_title(self) -> &'static str {
        match self {
            Self::Ja => "サインインが必要です",
            Self::En => "Sign-in required",
            Self::Zh => "需要登录",
        }
    }

    fn sign_in_body(self) -> &'static str {
        match self {
            Self::Ja => "ゲームを起動するには、ブラウザで DMM のサインインを完了してください。",
            Self::En => "Complete DMM sign-in in your browser to continue launching the game.",
            Self::Zh => "请在浏览器中完成 DMM 登录以继续启动游戏。",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CliAction {
    Help,
    Version,
    Status {
        json: bool,
    },
    Auth {
        code: Option<String>,
        url: Option<String>,
    },
    ListGames {
        json: bool,
    },
    ListBrowserGames {
        json: bool,
    },
    Launch {
        request: LaunchRequest,
        notify: bool,
        urgency: NotificationUrgency,
    },
    Stop {
        product_id: String,
    },
    Install {
        product_id: String,
        game_type: Option<String>,
        install_dir: Option<String>,
    },
    Uninstall {
        product_id: String,
        game_type: Option<String>,
    },
    HandleProtocol {
        uri: String,
    },
    Logs {
        lines: usize,
    },
    Notifications {
        json: bool,
        unread: bool,
    },
    IpcControl {
        command: String,
        args: serde_json::Value,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct IpcRequest {
    command: String,
    #[serde(default)]
    args: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct IpcResponse {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[cfg(target_os = "linux")]
pub fn ipc_socket_path() -> PathBuf {
    dirs::runtime_dir()
        .unwrap_or_else(|| AppPaths::from_xdg().state)
        .join("dmmgp-native.sock")
}

#[cfg(target_os = "linux")]
pub fn start_ipc_server(app: tauri::AppHandle) {
    let sock_path = ipc_socket_path();
    if let Some(parent) = sock_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if sock_path.exists() {
        if std::os::unix::net::UnixStream::connect(&sock_path).is_ok() {
            return;
        }
        let _ = std::fs::remove_file(&sock_path);
    }

    let std_listener = match std::os::unix::net::UnixListener::bind(&sock_path) {
        Ok(listener) => listener,
        Err(err) => {
            log::warn!("Failed to bind IPC socket {}: {}", sock_path.display(), err);
            return;
        }
    };

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&sock_path, std::fs::Permissions::from_mode(0o600));
    }

    tauri::async_runtime::spawn(async move {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        if let Err(err) = std_listener.set_nonblocking(true) {
            log::warn!("Failed to configure non-blocking IPC socket: {}", err);
            return;
        }
        let listener = match tokio::net::UnixListener::from_std(std_listener) {
            Ok(listener) => listener,
            Err(err) => {
                log::warn!("Failed to attach IPC socket to Tokio runtime: {}", err);
                return;
            }
        };
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                continue;
            };
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let (reader, mut writer) = stream.into_split();
                let mut line = String::new();
                let mut buf = BufReader::new(reader);
                if buf.read_line(&mut line).await.is_err() || line.trim().is_empty() {
                    return;
                }
                let resp = match serde_json::from_str::<IpcRequest>(&line) {
                    Ok(req) => handle_ipc_request(&app, req).await,
                    Err(err) => IpcResponse {
                        ok: false,
                        message: None,
                        data: None,
                        error: Some(format!("Invalid IPC request: {err}")),
                    },
                };
                if let Ok(mut payload) = serde_json::to_string(&resp) {
                    payload.push('\n');
                    let _ = writer.write_all(payload.as_bytes()).await;
                }
            });
        }
    });
}

#[cfg(target_os = "linux")]
async fn handle_ipc_request(app: &tauri::AppHandle, req: IpcRequest) -> IpcResponse {
    use tauri::{Emitter, Manager};
    match req.command.as_str() {
        "ping" | "status" => {
            let state = app.state::<crate::AppState>();
            let client = state.client.read().await;
            let settings = state.settings.lock().await;
            let logged_in = client
                .session
                .access_token
                .as_deref()
                .is_some_and(|t| !t.is_empty());
            let data = serde_json::json!({
                "running": true,
                "pid": std::process::id(),
                "version": env!("CARGO_PKG_VERSION"),
                "logged_in": logged_in,
                "nickname": client.session.nickname,
                "user_id": client.session.user_id,
                "selected_runner_path": settings.selected_runner_path,
                "use_umu": settings.use_umu,
                "dmm_client_version": client.version,
            });
            IpcResponse {
                ok: true,
                message: Some("running".to_string()),
                data: Some(data),
                error: None,
            }
        }
        "show" => {
            crate::show_main_window(app);
            IpcResponse {
                ok: true,
                message: Some("Window shown".to_string()),
                data: None,
                error: None,
            }
        }
        "hide" => {
            crate::hide_main_window(app);
            IpcResponse {
                ok: true,
                message: Some("Window hidden".to_string()),
                data: None,
                error: None,
            }
        }
        "quit" => {
            app.exit(0);
            IpcResponse {
                ok: true,
                message: Some("Exiting".to_string()),
                data: None,
                error: None,
            }
        }
        "navigate" => {
            let target = req.args["target"].as_str().unwrap_or("");
            if !matches!(target, "mygames" | "store" | "settings") {
                return IpcResponse {
                    ok: false,
                    message: None,
                    data: None,
                    error: Some("Target must be one of: mygames, store, settings".to_string()),
                };
            }
            crate::show_main_window(app);
            let _ = app.emit("tray-action", target);
            IpcResponse {
                ok: true,
                message: Some(format!("Navigated to {target}")),
                data: None,
                error: None,
            }
        }
        "uri" => {
            let Some(uri) = req.args["uri"].as_str() else {
                return IpcResponse {
                    ok: false,
                    message: None,
                    data: None,
                    error: Some("Missing uri argument".to_string()),
                };
            };
            let Some(parsed) = UriSchemeHandler::parse(uri) else {
                return IpcResponse {
                    ok: false,
                    message: None,
                    data: None,
                    error: Some("Invalid dmmgameplayer:// URI".to_string()),
                };
            };
            let show_window = parsed.action != "login";
            let _ = app.emit("uri-scheme-opened", parsed);
            if show_window {
                crate::show_main_window(app);
            }
            IpcResponse {
                ok: true,
                message: Some("Dispatched URI to running instance".to_string()),
                data: None,
                error: None,
            }
        }
        other => IpcResponse {
            ok: false,
            message: None,
            data: None,
            error: Some(format!("Unknown IPC command: {other}")),
        },
    }
}

#[cfg(target_os = "linux")]
fn try_ipc_call(command: &str, args: serde_json::Value) -> Option<Result<IpcResponse, String>> {
    let sock_path = ipc_socket_path();
    let mut stream = std::os::unix::net::UnixStream::connect(&sock_path).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));

    let req = IpcRequest {
        command: command.to_string(),
        args,
    };
    let mut payload = match serde_json::to_string(&req) {
        Ok(s) => s,
        Err(err) => return Some(Err(err.to_string())),
    };
    payload.push('\n');
    if let Err(err) = stream.write_all(payload.as_bytes()) {
        return Some(Err(format!("Failed to write IPC request: {err}")));
    }
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    if let Err(err) = reader.read_line(&mut line) {
        return Some(Err(format!("Failed to read IPC response: {err}")));
    }
    match serde_json::from_str::<IpcResponse>(&line) {
        Ok(resp) => Some(Ok(resp)),
        Err(err) => Some(Err(format!("Invalid IPC response: {err}"))),
    }
}

pub fn run_if_requested(args: &[String]) -> Option<i32> {
    let action = match parse_cli_action(args) {
        Some(Ok(action)) => action,
        Some(Err(error)) => {
            report_error(&error);
            return Some(2);
        }
        None => return None,
    };

    match action {
        CliAction::Help => {
            print_help();
            return Some(0);
        }
        CliAction::Version => {
            println!("dmmgp-native {}", env!("CARGO_PKG_VERSION"));
            return Some(0);
        }
        _ => {}
    }

    #[cfg(target_os = "linux")]
    let result = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())
        .and_then(|runtime| runtime.block_on(execute_cli_action(action)));

    #[cfg(not(target_os = "linux"))]
    let result: Result<(), String> = {
        let _ = action;
        Err("The CLI/IPC controller is currently Linux-only".into())
    };

    match result {
        Ok(()) => Some(0),
        Err(error) => {
            report_error(&error);
            Some(1)
        }
    }
}

fn print_help() {
    println!(
        "\
DMM Game Player (Native) {} — CLI & IPC Controller

USAGE:
  dmmgp-native                          Launch the GUI
  dmmgp-native <COMMAND> [OPTIONS]

GAME & LIBRARY COMMANDS:
  status [--json]                       Show GUI/IPC, account, and Proton runner status
  auth [--code <CODE> | --url <URI>]    Authenticate with DMM (prints login URL or exchanges code)
  list-games [--json]                   List owned DMM/FANZA PC games
  list-browser-games [--json]           List owned DMM/FANZA browser games
  install <PRODUCT_ID> [--dir <PATH>] [--type <GCL|ACL>]
                                        Download and install a game headlessly
  launch <PRODUCT_ID> [--notify] [--urgency <low|normal|critical>]
                                        Launch an installed game via Proton/UMU
  stop <PRODUCT_ID>                     Stop running game processes by product ID
  uninstall <PRODUCT_ID> [--type <GCL|ACL>]
                                        Uninstall a game and remove its shortcut
  handle-protocol <dmmgameplayer://...> Handle a dmmgameplayer:// URI
  logs [--lines N]                      Print recent launcher log lines (default 100)
  notifications [--json] [--unread]     List account notifications

IPC CONTROLLER COMMANDS (targets running GUI):
  show                                  Show/focus the running GUI window
  hide                                  Hide the running GUI window to tray
  navigate <mygames|store|settings>     Switch tab in the running GUI
  quit                                  Quit the running GUI instance

INFO:
  -h, --help                            Print help
  -V, --version                         Print version",
        env!("CARGO_PKG_VERSION")
    );
}

fn parse_cli_action(args: &[String]) -> Option<Result<CliAction, String>> {
    let first = args.first()?.as_str();

    // Ignore GUI-only autostart flag `--hidden` or non-play URI args passed to GUI startup.
    if first == "--hidden" {
        return None;
    }

    #[cfg(target_os = "linux")]
    if args.iter().all(|a| !a.starts_with('-'))
        && let Some(request) = args.iter().find_map(|arg| {
            let parsed = UriSchemeHandler::parse(arg)?;
            if parsed.action != "play" {
                return None;
            }
            Some(match (parsed.product_id, parsed.game_type) {
                (Some(product_id), Some(game_type)) => {
                    validate_launch_request(product_id, Some(game_type))
                }
                _ => Err("The game launch link is incomplete".to_string()),
            })
        })
    {
        return Some(request.map(|request| CliAction::Launch {
            request,
            notify: true,
            urgency: NotificationUrgency::Low,
        }));
    }

    let rest = args.get(1..).unwrap_or_default();
    match first {
        "-h" | "--help" | "help" => Some(Ok(CliAction::Help)),
        "-V" | "--version" | "version" => Some(Ok(CliAction::Version)),
        "status" => Some(Ok(CliAction::Status {
            json: rest.iter().any(|a| a == "--json"),
        })),
        "auth" => Some(parse_auth_args(rest)),
        "list-games" => Some(Ok(CliAction::ListGames {
            json: rest.iter().any(|a| a == "--json"),
        })),
        "list-browser-games" => Some(Ok(CliAction::ListBrowserGames {
            json: rest.iter().any(|a| a == "--json"),
        })),
        "launch" => Some(parse_launch_cmd_args(rest).and_then(
            |(product_id, requested_notification, urgency)| {
                validate_launch_request(product_id, None).map(|request| CliAction::Launch {
                    request,
                    notify: requested_notification || launched_from_desktop_entry(),
                    urgency,
                })
            },
        )),
        "install" => Some(parse_install_args(rest)),
        "stop" => Some(match rest.first() {
            Some(product_id) => validate_product_id(product_id).map(|_| CliAction::Stop {
                product_id: product_id.to_string(),
            }),
            None => Err("Usage: dmmgp-native stop <PRODUCT_ID>".to_string()),
        }),
        "uninstall" => Some(parse_product_cmd_args("uninstall", rest).and_then(
            |(product_id, game_type)| {
                validate_product_id(&product_id)?;
                let gt = match game_type {
                    Some(t) => Some(validate_game_type(&t)?),
                    None => None,
                };
                Ok(CliAction::Uninstall {
                    product_id,
                    game_type: gt,
                })
            },
        )),
        "handle-protocol" => Some(match rest.first() {
            Some(uri) if !uri.trim().is_empty() => Ok(CliAction::HandleProtocol {
                uri: uri.to_string(),
            }),
            _ => Err("Usage: dmmgp-native handle-protocol <dmmgameplayer://...>".to_string()),
        }),
        "logs" => Some(parse_logs_args(rest)),
        "notifications" => Some(parse_notifications_args(rest)),
        "show" | "hide" | "quit" => Some(Ok(CliAction::IpcControl {
            command: first.to_string(),
            args: serde_json::json!({}),
        })),
        "navigate" => Some(match rest.first() {
            Some(target) => Ok(CliAction::IpcControl {
                command: "navigate".to_string(),
                args: serde_json::json!({ "target": target }),
            }),
            None => Err("Usage: dmmgp-native navigate <mygames|store|settings>".to_string()),
        }),
        _ => None,
    }
}

fn parse_logs_args(args: &[String]) -> Result<CliAction, String> {
    let mut lines = 100usize;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--lines" => {
                i += 1;
                let value = args.get(i).ok_or("Missing value for --lines".to_string())?;
                let parsed = value
                    .parse::<usize>()
                    .map_err(|_| "Invalid value for --lines".to_string())?;
                lines = parsed.clamp(1, 10_000);
            }
            other => return Err(format!("Unknown logs option: {other}")),
        }
        i += 1;
    }
    Ok(CliAction::Logs { lines })
}

fn parse_notifications_args(args: &[String]) -> Result<CliAction, String> {
    let mut json = false;
    let mut unread = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            "--unread" => unread = true,
            other => return Err(format!("Unknown notifications option: {other}")),
        }
    }
    Ok(CliAction::Notifications { json, unread })
}

fn parse_auth_args(args: &[String]) -> Result<CliAction, String> {
    let mut code = None;
    let mut url = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--code" => {
                i += 1;
                code = args.get(i).cloned();
            }
            "--url" => {
                i += 1;
                url = args.get(i).cloned();
            }
            other => return Err(format!("Unknown auth option: {other}")),
        }
        i += 1;
    }
    Ok(CliAction::Auth { code, url })
}

fn parse_launch_cmd_args(args: &[String]) -> Result<(String, bool, NotificationUrgency), String> {
    let mut product_id = None;
    let mut notify = false;
    let mut urgency = NotificationUrgency::Low;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--notify" if !notify => notify = true,
            "--urgency" => {
                i += 1;
                let value = args.get(i).ok_or("Missing value for --urgency in launch")?;
                urgency = NotificationUrgency::parse(value)?;
            }
            value if !value.starts_with('-') && product_id.is_none() => {
                product_id = Some(value.to_string())
            }
            other => return Err(format!("Unexpected argument in launch: {other}")),
        }
        i += 1;
    }
    let product_id = product_id.ok_or_else(|| {
        "Usage: dmmgp-native launch <product-id> [--notify] [--urgency <low|normal|critical>]"
            .to_string()
    })?;
    Ok((product_id, notify, urgency))
}

#[cfg(target_os = "linux")]
fn launched_from_desktop_entry() -> bool {
    // Older generated shortcuts do not include --notify, so recognize desktop launch markers too.
    std::env::var_os("GIO_LAUNCHED_DESKTOP_FILE").is_some()
        || std::env::var_os("DESKTOP_STARTUP_ID").is_some()
}

#[cfg(not(target_os = "linux"))]
fn launched_from_desktop_entry() -> bool {
    false
}

fn parse_product_cmd_args(name: &str, args: &[String]) -> Result<(String, Option<String>), String> {
    let mut product_id: Option<String> = None;
    let mut game_type: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--type" => {
                i += 1;
                game_type = Some(
                    args.get(i)
                        .ok_or_else(|| format!("Missing value for --type in {name}"))?
                        .clone(),
                );
            }
            other if !args[i].starts_with('-') && product_id.is_none() => {
                product_id = Some(other.to_string());
            }
            other => return Err(format!("Unexpected argument in {name}: {other}")),
        }
        i += 1;
    }
    let product_id = product_id
        .ok_or_else(|| format!("Usage: dmmgp-native {name} <product-id> [--type <GCL|ACL>]"))?;
    Ok((product_id, game_type))
}

fn parse_install_args(args: &[String]) -> Result<CliAction, String> {
    let mut product_id: Option<String> = None;
    let mut game_type: Option<String> = None;
    let mut install_dir: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                i += 1;
                install_dir = Some(args.get(i).ok_or("Missing value for --dir")?.clone());
            }
            "--type" => {
                i += 1;
                game_type = Some(args.get(i).ok_or("Missing value for --type")?.clone());
            }
            other if !args[i].starts_with('-') && product_id.is_none() => {
                product_id = Some(other.to_string());
            }
            other => return Err(format!("Unexpected argument in install: {other}")),
        }
        i += 1;
    }
    let product_id = product_id
        .ok_or("Usage: dmmgp-native install <product-id> [--dir <path>] [--type <GCL|ACL>]")?;
    validate_product_id(&product_id)?;
    let game_type = match game_type {
        Some(t) => Some(validate_game_type(&t)?),
        None => None,
    };
    Ok(CliAction::Install {
        product_id,
        game_type,
        install_dir,
    })
}

fn validate_product_id(product_id: &str) -> Result<(), String> {
    if product_id.is_empty()
        || !product_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return Err("The product ID contains unsupported characters".into());
    }
    Ok(())
}

fn validate_game_type(game_type: &str) -> Result<String, String> {
    let normalized = game_type.to_ascii_uppercase();
    if !matches!(normalized.as_str(), "GCL" | "ACL" | "GMAIN" | "AMAIN") {
        return Err("The game type is not supported".into());
    }
    Ok(normalized)
}

fn validate_launch_request(
    product_id: String,
    game_type: Option<String>,
) -> Result<LaunchRequest, String> {
    validate_product_id(&product_id)?;
    let game_type = match game_type {
        Some(gt) => Some(validate_game_type(&gt)?),
        None => None,
    };
    Ok(LaunchRequest {
        product_id,
        game_type,
    })
}

#[cfg(target_os = "linux")]
async fn execute_cli_action(action: CliAction) -> Result<(), String> {
    match action {
        CliAction::Help | CliAction::Version => Ok(()),
        CliAction::IpcControl { command, args } => {
            let resp = try_ipc_call(&command, args)
                .ok_or("No running dmmgp-native GUI instance found on IPC socket")??;
            if !resp.ok {
                return Err(resp
                    .error
                    .unwrap_or_else(|| "IPC command failed".to_string()));
            }
            if let Some(msg) = resp.message {
                println!("{msg}");
            }
            Ok(())
        }
        CliAction::Status { json } => cli_status(json).await,
        CliAction::Auth { code, url } => cli_auth(code, url).await,
        CliAction::ListGames { json } => cli_list_games(json).await,
        CliAction::ListBrowserGames { json } => cli_list_browser_games(json).await,
        CliAction::Launch {
            request,
            notify,
            urgency,
        } => launch(request, notify, urgency).await,
        CliAction::Stop { product_id } => cli_stop(&product_id),
        CliAction::Install {
            product_id,
            game_type,
            install_dir,
        } => cli_install(&product_id, game_type.as_deref(), install_dir.as_deref()).await,
        CliAction::Uninstall {
            product_id,
            game_type,
        } => cli_uninstall(&product_id, game_type.as_deref()).await,
        CliAction::HandleProtocol { uri } => cli_handle_protocol(&uri).await,
        CliAction::Logs { lines } => cli_logs(lines),
        CliAction::Notifications { json, unread } => cli_notifications(json, unread).await,
    }
}

#[cfg(target_os = "linux")]
fn cli_stop(product_id: &str) -> Result<(), String> {
    let count = crate::runner::stop_game_by_id(product_id)?;
    if count == 0 {
        println!("No running process found for {product_id}");
    } else {
        println!("Stopped {count} process(es) for {product_id}");
    }
    Ok(())
}

#[cfg(target_os = "linux")]
async fn cli_status(json: bool) -> Result<(), String> {
    if let Some(Ok(resp)) = try_ipc_call("status", serde_json::json!({}))
        && resp.ok
        && let Some(data) = resp.data
    {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?
            );
        } else {
            println!("GUI IPC: running (PID {})", data["pid"]);
            println!("Version: {}", data["version"].as_str().unwrap_or("unknown"));
            println!(
                "Session: {}",
                if data["logged_in"].as_bool().unwrap_or(false) {
                    data["nickname"].as_str().unwrap_or("logged in")
                } else {
                    "not logged in"
                }
            );
            let runner = data["selected_runner_path"].as_str().unwrap_or("");
            println!(
                "Proton:  {}",
                if runner.is_empty() {
                    "(auto-detect)"
                } else {
                    runner
                }
            );
            println!(
                "DMM client: {}",
                data["dmm_client_version"].as_str().unwrap_or("unknown")
            );
        }
        return Ok(());
    }

    let paths = AppPaths::from_xdg();
    let client = DmmClient::new();
    let settings = read_settings(&paths).unwrap_or_default();
    let logged_in = client
        .session
        .access_token
        .as_deref()
        .is_some_and(|t| !t.is_empty());
    let proton = RunnerManager::resolve_proton_runner(&settings.selected_runner_path).ok();
    if json {
        let data = serde_json::json!({
            "running": false,
            "version": env!("CARGO_PKG_VERSION"),
            "dmm_client_version": client.version,
            "logged_in": logged_in,
            "nickname": client.session.nickname,
            "user_id": client.session.user_id,
            "proton_runner": proton,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?
        );
    } else {
        println!("GUI IPC: not running");
        println!("Version: {}", env!("CARGO_PKG_VERSION"));
        println!(
            "Session: {}",
            if logged_in {
                client.session.nickname.as_deref().unwrap_or("logged in")
            } else {
                "not logged in"
            }
        );
        println!("Proton:  {}", proton.as_deref().unwrap_or("not found"));
        println!("DMM client: {}", client.version);
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn cli_logs(lines: usize) -> Result<(), String> {
    let paths = AppPaths::from_xdg();
    let text = logging::read_tail(&paths, lines)?;
    if text.is_empty() {
        println!("No log entries yet.");
    } else {
        println!("{text}");
    }
    Ok(())
}

#[cfg(target_os = "linux")]
async fn cli_notifications(json: bool, unread: bool) -> Result<(), String> {
    let paths = AppPaths::from_xdg();
    let mut client = authenticated_client(&paths).await?;
    let items = client.get_notifications().await?;
    let items: Vec<crate::dmm_api::NotificationItem> = if unread {
        items.into_iter().filter(|item| !item.is_read).collect()
    } else {
        items
    };
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?
        );
    } else if items.is_empty() {
        println!("No notifications.");
    } else {
        for item in &items {
            let tag = if item.is_read { "read" } else { "unread" };
            println!(
                "[{}] {} - {} (id {})",
                tag,
                item.title,
                item.created_at.as_deref().unwrap_or(""),
                item.id
            );
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
async fn cli_auth(code: Option<String>, url: Option<String>) -> Result<(), String> {
    let mut client = DmmClient::new();
    let auth_code = if let Some(c) = code {
        c
    } else if let Some(u) = url {
        UriSchemeHandler::parse(&u)
            .and_then(|p| p.auth_code)
            .ok_or("Could not extract auth code from URI")?
    } else {
        let login_url = client.get_login_url().await?;
        println!("Open this URL in your browser to sign in:\n  {login_url}");
        print!("Paste the callback dmmgameplayer:// URL or auth code: ");
        let _ = std::io::stdout().flush();
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|e| format!("Failed to read input: {e}"))?;
        let trimmed = input.trim();
        if trimmed.starts_with("dmmgameplayer://") {
            UriSchemeHandler::parse(trimmed)
                .and_then(|p| p.auth_code)
                .ok_or("Could not extract auth code from callback URI")?
        } else {
            trimmed.to_string()
        }
    };

    if auth_code.is_empty() {
        return Err("Empty authorization code".to_string());
    }
    client.issue_token(&auth_code).await?;
    println!(
        "Signed in as {}",
        client.session.nickname.as_deref().unwrap_or("DMM User")
    );
    Ok(())
}

#[cfg(target_os = "linux")]
async fn cli_list_games(json: bool) -> Result<(), String> {
    let paths = AppPaths::from_xdg();
    let client = authenticated_client(&paths).await?;
    let games = client.get_my_games().await.map_err(String::from)?;
    let configs = read_game_configs(&paths)?;
    if json {
        let rows: Vec<serde_json::Value> = games
            .iter()
            .map(|g| {
                let installed = configs
                    .get(&g.product_id)
                    .and_then(|c| c.install_path.as_deref())
                    .is_some_and(|p| Path::new(p).exists());
                serde_json::json!({
                    "product_id": g.product_id,
                    "title": g.title,
                    "game_type": g.game_type,
                    "is_adult": g.is_adult,
                    "installed": installed,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
        );
    } else {
        println!("List of games ({}):", games.len());
        for (idx, g) in games.iter().enumerate() {
            let installed = configs
                .get(&g.product_id)
                .and_then(|c| c.install_path.as_deref())
                .is_some_and(|p| Path::new(p).exists());
            let mut flags = Vec::new();
            if installed {
                flags.push("INSTALLED");
            }
            if g.is_adult {
                flags.push("R18");
            }
            let suffix = if flags.is_empty() {
                String::new()
            } else {
                format!(" [{}]", flags.join(", "))
            };
            println!(
                "{}. {} - {} ({}){}",
                idx + 1,
                g.title,
                g.product_id,
                g.game_type,
                suffix
            );
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
async fn cli_list_browser_games(json: bool) -> Result<(), String> {
    let paths = AppPaths::from_xdg();
    let client = authenticated_client(&paths).await?;
    let games = client.get_my_browser_games().await?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&games).map_err(|e| e.to_string())?
        );
    } else {
        println!("Browser games ({}):", games.len());
        for (idx, g) in games.iter().enumerate() {
            let tag = if g.is_adult { " [R18]" } else { "" };
            println!("{}. {} - {}{}", idx + 1, g.title, g.product_id, tag);
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
async fn resolve_game_type_for_product(
    client: &DmmClient,
    product_id: &str,
    explicit: Option<&str>,
) -> Result<String, String> {
    if let Some(gt) = explicit {
        return Ok(gt.to_string());
    }
    let games = client.get_my_games().await.map_err(String::from)?;
    games
        .into_iter()
        .find(|g| g.product_id.eq_ignore_ascii_case(product_id))
        .map(|g| g.game_type)
        .ok_or_else(|| format!("Could not find {product_id} in My Games; pass --type <GCL|ACL>"))
}

#[cfg(target_os = "linux")]
async fn cli_install(
    product_id: &str,
    explicit_type: Option<&str>,
    install_dir: Option<&str>,
) -> Result<(), String> {
    let paths = AppPaths::from_xdg();
    paths.ensure_dirs().map_err(|e| e.to_string())?;
    let client = authenticated_client(&paths).await?;
    let settings = read_settings(&paths)?;
    let game_type = resolve_game_type_for_product(&client, product_id, explicit_type).await?;
    let mut configs = read_game_configs(&paths)?;

    let target_dir = install_dir
        .map(PathBuf::from)
        .or_else(|| {
            configs
                .get(product_id)
                .and_then(|c| c.install_path.as_deref())
                .filter(|p| !p.trim().is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| {
            if settings.default_install_root.trim().is_empty() {
                paths.games_root().join(product_id)
            } else {
                PathBuf::from(&settings.default_install_root).join(product_id)
            }
        });

    let install_info = client.get_install_info(product_id, &game_type).await?;
    let file_list = client.get_file_list_info(product_id, &game_type).await?;
    let manifest = client.get_manifest(&file_list.file_list_url).await?;

    println!(
        "Installing {} ({}) into {}...",
        install_info.title,
        product_id,
        target_dir.display()
    );
    let outcome = crate::downloader::Downloader::download_game(
        None,
        product_id.to_string(),
        install_info.title.clone(),
        target_dir.clone(),
        manifest,
        file_list.sign,
        false,
        settings.download_speed_limit_kbps,
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    )
    .await?;

    if matches!(outcome, crate::downloader::DownloadOutcome::Cancelled) {
        return Err("Download cancelled".to_string());
    }

    let entry = configs
        .entry(product_id.to_string())
        .or_insert_with(|| GameCustomConfig {
            product_id: product_id.to_string(),
            install_path: None,
            launch_executable_path: None,
            runner_path: None,
            wine_prefix: None,
            custom_wrapper: None,
            extra_env: HashMap::new(),
            performance_options: None,
            discrete_gpu: false,
            installed_version: None,
            playtime_seconds: 0,
            last_played_at: None,
        });
    entry.install_path = Some(target_dir.to_string_lossy().to_string());
    entry.installed_version = Some(install_info.latest_version);
    storage::write_json(&paths.config_file("game_configs.json"), &configs, false)
        .map_err(|e| e.to_string())?;
    println!("Installed {} successfully.", install_info.title);
    Ok(())
}

#[cfg(target_os = "linux")]
async fn cli_uninstall(product_id: &str, game_type: Option<&str>) -> Result<(), String> {
    let paths = AppPaths::from_xdg();
    let mut configs = read_game_configs(&paths)?;
    let cfg = configs
        .get(product_id)
        .ok_or("install_information_not_found")?;
    let install_path = cfg
        .install_path
        .clone()
        .ok_or("no_install_location_is_recorded")?;

    if let Some(gt) = game_type {
        let client = DmmClient::new();
        let _ = client.get_uninstall_info(product_id, gt).await;
    }
    if let Some(target) =
        crate::download_commands::resolve_uninstall_target(Path::new(&install_path), &paths)?
    {
        std::fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
    }
    crate::desktop_entry::remove_game_entry(product_id);
    configs.remove(product_id);
    storage::write_json(&paths.config_file("game_configs.json"), &configs, false)
        .map_err(|e| e.to_string())?;
    println!("Uninstalled {product_id}.");
    Ok(())
}

#[cfg(target_os = "linux")]
async fn cli_handle_protocol(uri: &str) -> Result<(), String> {
    let parsed = UriSchemeHandler::parse(uri).ok_or("Invalid dmmgameplayer:// URI")?;
    if parsed.action == "play" {
        let product_id = parsed
            .product_id
            .ok_or("The game launch link is incomplete")?;
        let game_type = parsed.game_type;
        return launch(
            LaunchRequest {
                product_id,
                game_type,
            },
            true,
            NotificationUrgency::Low,
        )
        .await;
    }
    if parsed.action == "login"
        && let Some(code) = parsed.auth_code
    {
        if let Some(Ok(resp)) = try_ipc_call("uri", serde_json::json!({ "uri": uri }))
            && resp.ok
        {
            println!("Dispatched login callback to running GUI.");
            return Ok(());
        }
        return cli_auth(Some(code), None).await;
    }

    if let Some(Ok(resp)) = try_ipc_call("uri", serde_json::json!({ "uri": uri })) {
        if resp.ok {
            println!("Dispatched URI to running GUI.");
            return Ok(());
        }
        return Err(resp
            .error
            .unwrap_or_else(|| "IPC URI dispatch failed".to_string()));
    }
    Err("This URI requires a running dmmgp-native GUI instance".to_string())
}

#[cfg(target_os = "linux")]
async fn launch(
    request: LaunchRequest,
    notify: bool,
    urgency: NotificationUrgency,
) -> Result<(), String> {
    let locale = CliLocale::detect(&AppPaths::from_xdg());
    let mut process_started = false;
    let mut game_title: Option<String> = None;
    let result = launch_process(
        &request,
        notify,
        urgency,
        locale,
        &mut process_started,
        &mut game_title,
    )
    .await;
    if let Err(error) = &result
        && notify
        && !process_started
    {
        notify_launch_failure(
            &request.product_id,
            game_title.as_deref(),
            error,
            urgency,
            locale,
        )
        .await;
    }
    result
}

#[cfg(target_os = "linux")]
async fn launch_process(
    request: &LaunchRequest,
    notify: bool,
    urgency: NotificationUrgency,
    locale: CliLocale,
    process_started: &mut bool,
    game_title_out: &mut Option<String>,
) -> Result<(), String> {
    let paths = AppPaths::from_xdg();
    paths.ensure_dirs().map_err(|error| error.to_string())?;
    let client = authenticated_client(&paths).await?;
    let game_type =
        resolve_game_type_for_product(&client, &request.product_id, request.game_type.as_deref())
            .await?;
    let settings = read_settings(&paths)?;
    let game_configs = read_game_configs(&paths)?;
    let config = game_configs.get(&request.product_id);

    let runner_path = config
        .and_then(|game| game.runner_path.clone())
        .filter(|path| !path.trim().is_empty())
        .unwrap_or(settings.selected_runner_path);
    let wine_prefix = RunnerManager::resolve_prefix(
        config
            .and_then(|game| game.wine_prefix.as_deref())
            .filter(|prefix| !prefix.trim().is_empty())
            .unwrap_or(&settings.default_wine_prefix),
    );
    let custom_wrapper = config
        .and_then(|game| game.custom_wrapper.clone())
        .filter(|wrapper| !wrapper.trim().is_empty())
        .unwrap_or(settings.custom_wrapper);
    let mut extra_env = settings.extra_env;
    let performance_options = config
        .and_then(|game| game.performance_options.clone())
        .unwrap_or_else(|| settings.performance_options.clone());
    if let Some(config) = config {
        extra_env.extend(config.extra_env.clone());
    }
    let game_dir = config
        .and_then(|game| game.install_path.as_deref())
        .filter(|path| !path.trim().is_empty() && Path::new(path).exists())
        .map(PathBuf::from)
        .unwrap_or_else(|| paths.games_root().join(&request.product_id));
    if !game_dir.is_dir() {
        return Err(format!(
            "Game install directory does not exist: {}",
            game_dir.display()
        ));
    }

    let runner_path = RunnerManager::resolve_proton_runner(&runner_path)?;
    let is_proton = true;
    let effective_prefix = RunnerManager::effective_prefix(&runner_path, &wine_prefix);

    let launch = client.launch_game(&request.product_id, &game_type).await?;
    let game_title = launch
        .title
        .clone()
        .unwrap_or_else(|| request.product_id.clone());
    *game_title_out = Some(game_title.clone());

    if let Some(token) = &launch.drm_auth_token {
        RunnerManager::write_drm_token(&request.product_id, token, &effective_prefix, is_proton)?;
    }

    #[cfg(target_os = "linux")]
    let (concurrent_prefix_launch, launch_lock) =
        if is_proton && settings.use_umu && RunnerManager::find_umu_run().is_some() {
            let prefix = proton_data_path(&wine_prefix);
            let lock_prefix = prefix.clone();
            let lock = tokio::task::spawn_blocking(move || {
                crate::runner::PrefixLaunchLock::acquire(&lock_prefix)
            })
            .await
            .map_err(|error| error.to_string())??;
            let ready_prefix = prefix.clone();
            let ready = tokio::task::spawn_blocking(move || {
                crate::runner::umu_prefix_is_ready(&ready_prefix)
            })
            .await
            .map_err(|error| error.to_string())?;
            (ready, Some((prefix, lock)))
        } else {
            (false, None)
        };

    let (mut child, launch_executable) = RunnerManager::spawn_game(
        &runner_path,
        is_proton,
        &wine_prefix,
        &game_dir,
        &launch.exec_file_name,
        &launch.execute_args,
        &custom_wrapper,
        &extra_env,
        settings.use_umu,
        concurrent_prefix_launch,
        config.is_some_and(|game| game.discrete_gpu),
        &performance_options,
        Some(&request.product_id),
    )?;
    *process_started = true;
    let pid = child.id();

    {
        let product_id = request.product_id.clone();
        let executable_for_icon = launch_executable.clone();
        tokio::task::spawn_blocking(move || {
            let _ = crate::desktop_entry::refresh_game_icon(&product_id, &executable_for_icon);
        });
    }

    println!("Launched {game_title} (PID: {pid})");
    let notification_task = notify.then(|| {
        let product_id = request.product_id.clone();
        let title = game_title.clone();
        tokio::spawn(async move {
            notify_launch_success(&product_id, &title, urgency, locale).await;
        })
    });

    #[cfg(target_os = "linux")]
    crate::window_identity::watch_game_windows(
        pid,
        request.product_id.clone(),
        launch_executable.clone(),
    );

    #[cfg(target_os = "linux")]
    if let Some((prefix, lock)) = launch_lock {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        while !crate::runner::umu_prefix_is_ready(&prefix)
            && tokio::time::Instant::now() < deadline
            && matches!(child.try_wait(), Ok(None))
        {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        drop(lock);
    }

    let presence_enabled = settings.discord_rich_presence_enabled;
    let presence_product_id = request.product_id.clone();
    let status_result = tokio::task::spawn_blocking(move || {
        let _presence = presence_enabled.then(|| {
            crate::discord_presence::PresenceGuard::start(&presence_product_id, &game_title)
        });
        child.wait()
    })
    .await;
    if let Some(handle) = notification_task {
        let _ = handle.await;
    }
    let status = status_result
        .map_err(|error| error.to_string())?
        .map_err(|error| format!("Could not wait for game process: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "Game {} exited with status {status}",
            request.product_id
        ))
    }
}

#[cfg(target_os = "linux")]
async fn authenticated_client(paths: &AppPaths) -> Result<DmmClient, String> {
    let client = DmmClient::new();
    if client
        .session
        .access_token
        .as_deref()
        .is_some_and(|token| !token.is_empty())
    {
        return Ok(client);
    }

    let auth_lock_path = paths.state.join("bootstrap-auth");
    let auth_lock = tokio::task::spawn_blocking(move || {
        crate::runner::PrefixLaunchLock::acquire(&auth_lock_path)
    })
    .await
    .map_err(|error| error.to_string())??;
    let client = DmmClient::new();
    if client
        .session
        .access_token
        .as_deref()
        .is_some_and(|token| !token.is_empty())
    {
        return Ok(client);
    }

    let login_url = client.get_login_url().await?;
    Command::new("xdg-open")
        .arg(login_url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not open the sign-in page: {error}"))?;
    log::info!("Bootstrap sign-in required; opened the browser and waiting for the app callback");
    let locale = CliLocale::detect(paths);
    show_notification(
        "dmmgp-signin",
        locale.sign_in_title(),
        locale.sign_in_body(),
        None,
        NotificationUrgency::Normal,
    )
    .await;

    const AUTH_TIMEOUT: Duration = Duration::from_secs(180);
    let deadline = Instant::now() + AUTH_TIMEOUT;
    let session_file = paths.config_file("session.json");
    loop {
        if let storage::Loaded::Present(session) = storage::read_json::<UserSession>(&session_file)
            && session
                .access_token
                .as_deref()
                .is_some_and(|token| !token.is_empty())
        {
            drop(auth_lock);
            return Ok(DmmClient::new());
        }
        if Instant::now() >= deadline {
            return Err("Sign-in was not completed before the launcher timed out".into());
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
}

#[cfg(target_os = "linux")]
fn read_settings(paths: &AppPaths) -> Result<RunnerSettings, String> {
    match storage::read_json(&paths.config_file("settings.json")) {
        storage::Loaded::Present(settings) => Ok(settings),
        storage::Loaded::Missing => Ok(RunnerSettings::default()),
        storage::Loaded::Corrupt => Err("The saved game settings could not be read".into()),
        storage::Loaded::Newer => Err("The saved game settings require a newer app version".into()),
    }
}

#[cfg(target_os = "linux")]
fn read_game_configs(paths: &AppPaths) -> Result<HashMap<String, GameCustomConfig>, String> {
    match storage::read_json(&paths.config_file("game_configs.json")) {
        storage::Loaded::Present(configs) => Ok(configs),
        storage::Loaded::Missing => Ok(HashMap::new()),
        storage::Loaded::Corrupt => Err("The saved game configurations could not be read".into()),
        storage::Loaded::Newer => {
            Err("The saved game configurations require a newer app version".into())
        }
    }
}

fn report_error(error: &str) {
    log::error!("Bootstrap CLI failed: {error}");
    eprintln!("{error}");
}

#[cfg(target_os = "linux")]
const NOTIFY_SEND_TIMEOUT: Duration = Duration::from_secs(2);

#[cfg(target_os = "linux")]
const NOTIFICATION_PORTAL_TIMEOUT: Duration = Duration::from_secs(2);

#[cfg(target_os = "linux")]
fn launch_icon_path(product_id: &str) -> Option<PathBuf> {
    let icon_path = crate::desktop_entry::game_icon_path(product_id);
    icon_path.is_file().then_some(icon_path)
}

#[cfg(target_os = "linux")]
async fn notify_launch_success(
    product_id: &str,
    game_title: &str,
    urgency: NotificationUrgency,
    locale: CliLocale,
) {
    let notification_id = format!("dmmgp-launch-{:x}", Md5::digest(product_id.as_bytes()));
    let icon = launch_icon_path(product_id);
    show_notification(
        &notification_id,
        game_title,
        locale.launched(),
        icon.as_deref(),
        urgency,
    )
    .await;
}

#[cfg(target_os = "linux")]
async fn notify_launch_failure(
    product_id: &str,
    game_title: Option<&str>,
    error: &str,
    urgency: NotificationUrgency,
    locale: CliLocale,
) {
    let notification_id = format!("dmmgp-launch-{:x}", Md5::digest(product_id.as_bytes()));
    let (title, body) = match game_title {
        Some(title) => (title.to_string(), locale.launch_failed_body(error)),
        None => (locale.launch_failed_title().to_string(), error.to_string()),
    };
    let icon = launch_icon_path(product_id);
    show_notification(&notification_id, &title, &body, icon.as_deref(), urgency).await;
}

/// Show one desktop notification: `notify-send` first, then the portal fallback.
#[cfg(target_os = "linux")]
async fn show_notification(
    notification_id: &str,
    title: &str,
    body: &str,
    icon_path: Option<&Path>,
    urgency: NotificationUrgency,
) {
    let title_for_send = title.to_string();
    let body_for_send = body.to_string();
    let icon_for_send = icon_path.map(|path| path.to_string_lossy().to_string());
    let urgency_arg = urgency.as_notify_send_arg();
    match tokio::task::spawn_blocking(move || {
        send_notification_with_program_and_icon(
            "notify-send",
            &title_for_send,
            &body_for_send,
            icon_for_send.as_deref(),
            urgency_arg,
        )
    })
    .await
    {
        Ok(Ok(())) => return,
        Ok(Err(error)) => log::warn!("notify-send notification failed: {error}"),
        Err(error) => log::warn!("notify-send notification task failed: {error}"),
    }

    match tokio::time::timeout(
        NOTIFICATION_PORTAL_TIMEOUT,
        crate::portal::notify_with_icon(
            notification_id,
            title,
            body,
            icon_path,
            Some(urgency.portal_priority()),
        ),
    )
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(error)) => log::warn!("Portal notification fallback failed: {error}"),
        Err(_) => log::warn!("Portal notification fallback timed out"),
    }
}

#[cfg(target_os = "linux")]
fn send_notification_with_program_and_icon(
    program: impl AsRef<std::ffi::OsStr>,
    title: &str,
    message: &str,
    icon: Option<&str>,
    urgency: &str,
) -> Result<(), String> {
    let icon = icon.unwrap_or("dmmgp-native");
    let icon_arg = format!("--icon={icon}");
    let urgency_arg = format!("--urgency={urgency}");
    let mut child = Command::new(program)
        .args([
            "--app-name=DMM Game Player",
            &icon_arg,
            "--hint=string:desktop-entry:dmmgp-native",
            &urgency_arg,
            title,
            message,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    let deadline = Instant::now() + NOTIFY_SEND_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!("notify-send exited with status {status}"))
                };
            }
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("notify-send timed out".to_string());
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_subcommand_accepts_product_id_without_type() {
        let action = parse_cli_action(&["launch".into(), "my_game-1".into()])
            .unwrap()
            .unwrap();
        assert_eq!(
            action,
            CliAction::Launch {
                request: LaunchRequest {
                    product_id: "my_game-1".to_string(),
                    game_type: None,
                },
                notify: false,
                urgency: NotificationUrgency::Low,
            }
        );
        assert!(
            parse_cli_action(&[
                "launch".into(),
                "my_game-1".into(),
                "--type".into(),
                "GCL".into()
            ])
            .unwrap()
            .is_err()
        );
    }

    #[test]
    fn launch_subcommand_can_request_a_desktop_notification() {
        let action = parse_cli_action(&["launch".into(), "my_game-1".into(), "--notify".into()])
            .unwrap()
            .unwrap();
        assert!(matches!(
            action,
            CliAction::Launch {
                notify: true,
                urgency: NotificationUrgency::Low,
                ..
            }
        ));
        assert!(
            parse_cli_action(&[
                "launch".into(),
                "my_game-1".into(),
                "--notify".into(),
                "--notify".into()
            ])
            .unwrap()
            .is_err()
        );
    }

    #[test]
    fn launch_subcommand_accepts_urgency_and_rejects_bad_values() {
        let action = parse_cli_action(&[
            "launch".into(),
            "my_game-1".into(),
            "--notify".into(),
            "--urgency".into(),
            "critical".into(),
        ])
        .unwrap()
        .unwrap();
        assert_eq!(
            action,
            CliAction::Launch {
                request: LaunchRequest {
                    product_id: "my_game-1".to_string(),
                    game_type: None,
                },
                notify: true,
                urgency: NotificationUrgency::Critical,
            }
        );
        assert!(
            parse_cli_action(&[
                "launch".into(),
                "my_game-1".into(),
                "--urgency".into(),
                "urgent".into()
            ])
            .unwrap()
            .is_err()
        );
        assert!(
            parse_cli_action(&["launch".into(), "my_game-1".into(), "--urgency".into()])
                .unwrap()
                .is_err()
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn notification_invokes_notify_send_with_app_identity_title_and_message() {
        use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

        let directory = std::env::temp_dir().join(format!(
            "dmmgp-notify-send-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&directory).unwrap();
        let mock_notify_send = directory.join("notify-send");
        fs::write(
            &mock_notify_send,
            "#!/bin/sh\n[ \"$#\" -eq 6 ] && [ \"$1\" = \"--app-name=DMM Game Player\" ] && [ \"$2\" = \"--icon=dmmgp-native\" ] && [ \"$3\" = \"--hint=string:desktop-entry:dmmgp-native\" ] && [ \"$4\" = \"--urgency=low\" ] && [ \"$5\" = \"Test title\" ] && [ \"$6\" = \"Message with spaces\" ]\n",
        )
        .unwrap();
        fs::set_permissions(&mock_notify_send, fs::Permissions::from_mode(0o755)).unwrap();

        let result = send_notification_with_program_and_icon(
            PathBuf::from(&mock_notify_send),
            "Test title",
            "Message with spaces",
            None,
            "low",
        );
        fs::remove_dir_all(directory).unwrap();
        assert!(
            result.is_ok(),
            "mock notify-send rejected the arguments: {result:?}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn launch_notification_uses_the_game_icon_when_available() {
        use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

        let directory = std::env::temp_dir().join(format!(
            "dmmgp-notify-icon-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&directory).unwrap();
        let mock_notify_send = directory.join("notify-send");
        fs::write(
            &mock_notify_send,
            "#!/bin/sh\n[ \"$2\" = \"--icon=/tmp/Game Icon.png\" ] && [ \"$4\" = \"--urgency=low\" ]\n",
        )
        .unwrap();
        fs::set_permissions(&mock_notify_send, fs::Permissions::from_mode(0o755)).unwrap();

        let result = send_notification_with_program_and_icon(
            PathBuf::from(&mock_notify_send),
            "Game title",
            "Game launched",
            Some("/tmp/Game Icon.png"),
            "low",
        );
        fs::remove_dir_all(directory).unwrap();
        assert!(
            result.is_ok(),
            "mock notify-send rejected the game icon: {result:?}"
        );
    }

    #[test]
    fn cli_rejects_path_like_product_ids_and_unknown_types() {
        assert!(validate_launch_request("../other".into(), Some("GCL".into())).is_err());
        assert!(validate_launch_request("game".into(), Some("UNKNOWN".into())).is_err());
        assert!(parse_cli_action(&["--bootstrap-launch".into()]).is_none());
        assert!(parse_cli_action(&["-list-games".into()]).is_none());
    }

    #[test]
    fn game_protocol_links_dispatch_to_the_bootstrapper() {
        let args = vec!["dmmgameplayer://play/GCL/umamusume/cl/win".to_string()];
        let action = parse_cli_action(&args).unwrap().unwrap();
        assert_eq!(
            action,
            CliAction::Launch {
                request: LaunchRequest {
                    product_id: "umamusume".to_string(),
                    game_type: Some("GCL".to_string()),
                },
                notify: true,
                urgency: NotificationUrgency::Low,
            }
        );
        assert!(parse_cli_action(&["--hidden".into()]).is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cli_locale_maps_language_codes() {
        assert_eq!(CliLocale::from_code("ja_JP.UTF-8"), Some(CliLocale::Ja));
        assert_eq!(CliLocale::from_code("zh-CN"), Some(CliLocale::Zh));
        assert_eq!(CliLocale::from_code("en_US.UTF-8"), Some(CliLocale::En));
        assert_eq!(CliLocale::from_code("C"), None);
    }

    #[test]
    fn cli_supports_logs_and_notifications_commands() {
        assert_eq!(
            parse_cli_action(&["logs".into(), "--lines".into(), "25".into()])
                .unwrap()
                .unwrap(),
            CliAction::Logs { lines: 25 }
        );
        assert_eq!(
            parse_cli_action(&["logs".into()]).unwrap().unwrap(),
            CliAction::Logs { lines: 100 }
        );
        assert!(
            parse_cli_action(&["logs".into(), "--lines".into()])
                .unwrap()
                .is_err()
        );
        assert_eq!(
            parse_cli_action(&["notifications".into(), "--json".into(), "--unread".into()])
                .unwrap()
                .unwrap(),
            CliAction::Notifications {
                json: true,
                unread: true,
            }
        );
        assert!(
            parse_cli_action(&["notifications".into(), "--bogus".into()])
                .unwrap()
                .is_err()
        );
    }

    #[test]
    fn cli_supports_subcommands_and_ipc_commands() {
        assert_eq!(
            parse_cli_action(&["list-games".into(), "--json".into()])
                .unwrap()
                .unwrap(),
            CliAction::ListGames { json: true }
        );
        assert_eq!(
            parse_cli_action(&[
                "install".into(),
                "gakumas".into(),
                "--dir".into(),
                "/tmp/gakumas".into()
            ])
            .unwrap()
            .unwrap(),
            CliAction::Install {
                product_id: "gakumas".to_string(),
                game_type: None,
                install_dir: Some("/tmp/gakumas".to_string()),
            }
        );
        assert_eq!(
            parse_cli_action(&["navigate".into(), "mygames".into()])
                .unwrap()
                .unwrap(),
            CliAction::IpcControl {
                command: "navigate".to_string(),
                args: serde_json::json!({ "target": "mygames" }),
            }
        );
    }
}
