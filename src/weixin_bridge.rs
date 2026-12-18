//! [INPUT]: 本机 `pi-weixin-bridge` 安装位置、状态目录 `config.json`、`daemon/` 进程状态与 `daemon/local-api.json` 回环端点，以及 `sessions/*/current.json` 指向的 Pi v1–v3 JSONL 会话文件。
//! [OUTPUT]: 探测原生微信桥接运行态与回环直连端点、定位活跃镜像会话、只读解析活动分支消息，并在无控制台窗口下执行启动/停止/重启。
//! [POS]: 后台探测与微信专用标签共用同一份只读模型；微信专用标签通过 `local_api` 直连 127.0.0.1，不停止守护进程也不启动 Pi RPC 子进程。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! Native `pi-weixin-bridge` discovery, probing and read-only session mirror
//! parsing. All functions block on the filesystem or subprocess; call them
//! from background tasks.

use std::ffi::OsStr;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

pub mod local_api;
mod parser;

pub use parser::parse_session_file;

const CLI_SCRIPT_EXTENSIONS: [&str; 3] = ["js", "mjs", "cjs"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BridgeState {
    #[default]
    NotInstalled,
    Stopped,
    Starting,
    WaitingLogin,
    Running,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeAction {
    Start,
    Stop,
    Restart,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionFingerprint {
    pub path: Option<PathBuf>,
    pub len: u64,
    pub modified: Option<SystemTime>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BridgeProbe {
    pub installed: bool,
    pub state: BridgeState,
    pub pid: Option<u64>,
    pub workspace: Option<PathBuf>,
    pub model: Option<String>,
    pub log_path: Option<PathBuf>,
    pub session: SessionFingerprint,
    pub local_api: Option<local_api::LocalApiEndpoint>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedMirrorSession {
    pub session_id: Option<String>,
    pub session_name: Option<String>,
    pub model_label: Option<String>,
    pub messages: Vec<Value>,
    /// True when the session exceeded the 64 MiB read limit.
    pub truncated: bool,
}

/// The bridge state folder: `PI_WEIXIN_STATE_DIR` when set, otherwise
/// `~/.pi-weixin-bridge`.
pub fn state_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("PI_WEIXIN_STATE_DIR")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir));
    }
    Some(crate::sessions::home_directory()?.join(".pi-weixin-bridge"))
}

/// True when the state folder already holds a bridge install (`config.json` or
/// a `daemon/` folder). Fast filesystem-only check for early-quit paths.
pub fn has_state_dir_install() -> bool {
    state_dir().is_some_and(|directory| {
        directory.join("config.json").is_file() || directory.join("daemon").is_dir()
    })
}

/// The Node executable and JavaScript entry of the bridge CLI.
pub fn resolve_cli_entry() -> Option<(PathBuf, PathBuf)> {
    let env_bin = std::env::var_os("PI_WEIXIN_BRIDGE_BIN")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    let path = std::env::var_os("PATH");
    let home = crate::sessions::home_directory();
    #[cfg(target_os = "windows")]
    let fallback_node = Some(PathBuf::from(r"C:\Program Files\nodejs\node.exe"));
    #[cfg(not(target_os = "windows"))]
    let fallback_node: Option<PathBuf> = None;
    resolve_cli_entry_with(
        env_bin.as_deref(),
        appdata.as_deref(),
        path.as_deref(),
        home.as_deref(),
        fallback_node.as_deref(),
    )
}

fn is_js_script(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| extension.to_ascii_lowercase())
            .is_some_and(|extension| CLI_SCRIPT_EXTENSIONS.contains(&extension.as_str()))
}

fn find_node(
    extra_dirs: &[PathBuf],
    path_env: Option<&OsStr>,
    fallback: Option<&Path>,
) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    const NODE_NAME: &str = "node.exe";
    #[cfg(not(target_os = "windows"))]
    const NODE_NAME: &str = "node";

    for directory in extra_dirs {
        let candidate = directory.join(NODE_NAME);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Some(path_env) = path_env {
        for directory in std::env::split_paths(path_env) {
            let candidate = directory.join(NODE_NAME);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(fallback) = fallback
        && fallback.is_file()
    {
        return Some(fallback.to_path_buf());
    }
    #[cfg(not(target_os = "windows"))]
    for candidate in [
        "/usr/local/bin/node",
        "/opt/homebrew/bin/node",
        "/usr/bin/node",
    ] {
        let candidate = Path::new(candidate);
        if candidate.is_file() {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

fn script_from_cmd(cmd: &Path, directory: &Path) -> Option<PathBuf> {
    let bytes = {
        let file = File::open(cmd).ok()?;
        let mut bytes = Vec::new();
        file.take(64 * 1024).read_to_end(&mut bytes).ok()?;
        bytes
    };
    let text = String::from_utf8_lossy(&bytes);
    for quote in ['"', '\''] {
        let mut rest = text.as_ref();
        while let Some(start) = rest.find(quote) {
            let after = &rest[start + 1..];
            let Some(end) = after.find(quote) else {
                break;
            };
            let token = &after[..end];
            let lower = token.to_ascii_lowercase();
            if CLI_SCRIPT_EXTENSIONS
                .iter()
                .any(|extension| lower.ends_with(&format!(".{extension}")))
            {
                let directory_text = directory.to_string_lossy();
                let expanded = token
                    .replace("%dp0%", &directory_text)
                    .replace("%DP0%", &directory_text)
                    .replace("%~dp0", &directory_text);
                let candidate = PathBuf::from(expanded);
                let candidate = if candidate.is_absolute() {
                    candidate
                } else {
                    directory.join(candidate)
                };
                if is_js_script(&candidate) {
                    return Some(candidate);
                }
            }
            rest = &after[end + 1..];
        }
    }
    None
}

/// Pure resolution helper with explicit environment inputs for unit tests.
fn resolve_cli_entry_with(
    env_bin: Option<&Path>,
    appdata: Option<&Path>,
    path_env: Option<&OsStr>,
    home: Option<&Path>,
    fallback_node: Option<&Path>,
) -> Option<(PathBuf, PathBuf)> {
    if let Some(bin) = env_bin.filter(|path| is_js_script(path)) {
        let extra: Vec<PathBuf> = bin
            .parent()
            .map(|parent| vec![parent.to_path_buf()])
            .unwrap_or_default();
        if let Some(node) = find_node(&extra, path_env, fallback_node) {
            return Some((node, bin.to_path_buf()));
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = home;
        if let Some(npm_dir) = appdata.map(|appdata| appdata.join("npm")) {
            let script = npm_dir
                .join("node_modules")
                .join("pi-weixin-bridge")
                .join("bin")
                .join("pi-weixin-bridge.js");
            if is_js_script(&script) {
                let extra = vec![
                    npm_dir.clone(),
                    script.parent().unwrap_or(&npm_dir).to_path_buf(),
                ];
                if let Some(node) = find_node(&extra, path_env, fallback_node) {
                    return Some((node, script));
                }
            }
        }
        if let Some(path_env) = path_env {
            for directory in std::env::split_paths(path_env) {
                let cmd = directory.join("pi-weixin-bridge.cmd");
                if !cmd.is_file() {
                    continue;
                }
                let sibling = directory
                    .join("node_modules")
                    .join("pi-weixin-bridge")
                    .join("bin")
                    .join("pi-weixin-bridge.js");
                let script = script_from_cmd(&cmd, &directory)
                    .filter(|path| is_js_script(path))
                    .or_else(|| is_js_script(&sibling).then_some(sibling));
                if let Some(script) = script {
                    let extra = vec![
                        directory.clone(),
                        script.parent().unwrap_or(&directory).to_path_buf(),
                    ];
                    if let Some(node) = find_node(&extra, Some(path_env), fallback_node) {
                        return Some((node, script));
                    }
                }
            }
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = appdata;
        if let Some(path_env) = path_env {
            for directory in std::env::split_paths(path_env) {
                let bin = directory.join("pi-weixin-bridge");
                if !bin.is_file() {
                    continue;
                }
                if let Ok(canonical) = bin.canonicalize()
                    && is_js_script(&canonical)
                    && let Some(node) = find_node(&[], Some(path_env), fallback_node)
                {
                    return Some((node, canonical));
                }
                let candidates = [
                    directory.join("../lib/node_modules/pi-weixin-bridge/bin/pi-weixin-bridge.js"),
                    directory.join("node_modules/pi-weixin-bridge/bin/pi-weixin-bridge.js"),
                ];
                for script in candidates {
                    if is_js_script(&script)
                        && let Some(node) = find_node(&[], Some(path_env), fallback_node)
                    {
                        return Some((node, script));
                    }
                }
            }
        }
        let mut roots: Vec<PathBuf> = vec![
            PathBuf::from("/usr/local/lib/node_modules"),
            PathBuf::from("/usr/lib/node_modules"),
            PathBuf::from("/opt/homebrew/lib/node_modules"),
        ];
        if let Some(home) = home {
            roots.push(home.join(".npm-global/lib/node_modules"));
            roots.push(home.join(".local/lib/node_modules"));
        }
        for root in roots {
            let script = root.join("pi-weixin-bridge/bin/pi-weixin-bridge.js");
            if is_js_script(&script)
                && let Some(node) = find_node(&[], path_env, fallback_node)
            {
                return Some((node, script));
            }
        }
        None
    }
}

pub fn is_installed() -> bool {
    if resolve_cli_entry().is_some() {
        return true;
    }
    has_state_dir_install()
}

fn normalize_path(path: &Path) -> String {
    let mut text = path.to_string_lossy().replace('\\', "/");
    while text.ends_with('/') && text.len() > 1 {
        text.pop();
    }
    #[cfg(target_os = "windows")]
    {
        text = text.to_ascii_lowercase();
    }
    text
}

fn is_bridge_session_path_in(state: &Path, path: &Path) -> bool {
    let sessions = normalize_path(&state.join("sessions"));
    let prefix = format!("{sessions}/");
    let matches = |candidate: &Path| normalize_path(candidate).starts_with(&prefix);
    if matches(path) {
        return true;
    }
    match (
        std::fs::canonicalize(path),
        std::fs::canonicalize(state.join("sessions")),
    ) {
        (Ok(path), Ok(sessions)) => {
            let mut sessions = normalize_path(&sessions);
            sessions.push('/');
            normalize_path(&path).starts_with(&sessions)
        }
        _ => false,
    }
}

/// True when `path` is a session file inside the bridge state folder.
pub fn is_bridge_session_path(path: &Path) -> bool {
    state_dir().is_some_and(|state| is_bridge_session_path_in(&state, path))
}

pub(super) fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn read_pid(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let trimmed = text.trim();
    trimmed
        .parse::<u64>()
        .ok()
        .or_else(|| serde_json::from_str::<Value>(trimmed).ok()?.as_u64())
}

pub fn probe() -> BridgeProbe {
    let cli_found = resolve_cli_entry().is_some();
    let Some(directory) = state_dir() else {
        return BridgeProbe::default();
    };
    probe_in(&directory, cli_found)
}

pub fn probe_in(state_dir: &Path, cli_found: bool) -> BridgeProbe {
    let config_path = state_dir.join("config.json");
    let daemon_dir = state_dir.join("daemon");
    let installed = cli_found || config_path.is_file() || daemon_dir.is_dir();

    let config = read_json(&config_path);
    let workspace = config
        .as_ref()
        .and_then(|value| value["workspace"].as_str())
        .map(str::trim)
        .filter(|workspace| !workspace.is_empty())
        .map(PathBuf::from);
    let model = config
        .as_ref()
        .and_then(|value| value["model"].as_str())
        .map(str::trim)
        .filter(|model| !model.is_empty())
        .map(str::to_string);

    let log_file = daemon_dir.join("bridge.log");
    let log_path = (log_file.is_file() || daemon_dir.is_dir()).then_some(log_file);

    let runtime = read_json(&daemon_dir.join("runtime.json"));
    let runtime_state = runtime
        .as_ref()
        .and_then(|value| value["state"].as_str())
        .map(str::to_string);
    let runtime_pid = runtime.as_ref().and_then(|value| value["pid"].as_u64());
    let bridge_pid = read_pid(&daemon_dir.join("bridge.pid")).or(runtime_pid);
    let supervisor_pid = read_pid(&daemon_dir.join("supervisor.pid"));

    let bridge_alive = bridge_pid.is_some_and(crate::sessions::process_is_alive);
    let supervisor_alive = supervisor_pid.is_some_and(crate::sessions::process_is_alive);

    let (state, pid) = if bridge_alive {
        let state = match runtime_state.as_deref() {
            Some("waiting-login") => BridgeState::WaitingLogin,
            Some("running") => BridgeState::Running,
            _ => BridgeState::Starting,
        };
        (state, bridge_pid)
    } else if supervisor_alive {
        (BridgeState::Starting, supervisor_pid)
    } else if installed {
        (BridgeState::Stopped, None)
    } else {
        (BridgeState::NotInstalled, None)
    };

    BridgeProbe {
        installed,
        state,
        pid,
        workspace,
        model,
        log_path,
        session: parser::find_active_session_in(state_dir),
        local_api: bridge_alive
            .then(|| local_api::read_endpoint_in(state_dir))
            .flatten(),
    }
}

pub fn run_action(action: BridgeAction, timeout: Duration) -> Result<String, String> {
    let (node, script) =
        resolve_cli_entry().ok_or_else(|| "pi-weixin-bridge CLI is not installed".to_string())?;
    let subcommand = match action {
        BridgeAction::Start => "start",
        BridgeAction::Stop => "stop",
        BridgeAction::Restart => "restart",
    };
    let mut command = std::process::Command::new(node);
    command.arg(script).args(["daemon", subcommand]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(0x0800_0000);
    }
    crate::pi::run_with_timeout(&mut command, timeout)
}

pub fn stop_daemon_sync(timeout: Duration) {
    if matches!(
        probe().state,
        BridgeState::Running | BridgeState::Starting | BridgeState::WaitingLogin
    ) {
        let _ = run_action(BridgeAction::Stop, timeout);
    }
}

/// Human-readable status label shared by the mirror UI and Settings page.
pub fn status_label(probe: &BridgeProbe) -> String {
    match probe.state {
        BridgeState::Running => match probe.pid {
            Some(pid) => t!("weixin-status-running-pid", pid = pid),
            None => t!("weixin-status-running"),
        },
        BridgeState::WaitingLogin => t!("weixin-status-waiting-login"),
        BridgeState::Starting => t!("weixin-status-starting"),
        BridgeState::Stopped | BridgeState::NotInstalled => t!("weixin-status-stopped"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp_dir(name: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "iqpi-weixin-bridge-test-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn write_json(path: &Path, value: &Value) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
    }

    #[test]
    fn dead_runtime_pid_reports_stopped_and_alive_pid_reports_runtime_state() {
        let directory = temp_dir("runtime");
        std::fs::create_dir_all(directory.join("daemon")).unwrap();

        let mut child = if cfg!(windows) {
            std::process::Command::new("cmd")
                .args(["/C", "exit", "0"])
                .spawn()
                .unwrap()
        } else {
            std::process::Command::new("sh")
                .args(["-c", "exit 0"])
                .spawn()
                .unwrap()
        };
        let dead_pid = u64::from(child.id());
        child.wait().unwrap();
        write_json(
            &directory.join("daemon").join("runtime.json"),
            &json!({ "state": "running", "pid": dead_pid }),
        );
        let probe = probe_in(&directory, false);
        assert!(probe.installed);
        assert_eq!(probe.state, BridgeState::Stopped);
        assert_eq!(probe.pid, None);

        let live_pid = u64::from(std::process::id());
        for (runtime_state, expected) in [
            ("running", BridgeState::Running),
            ("waiting-login", BridgeState::WaitingLogin),
            ("booting", BridgeState::Starting),
        ] {
            write_json(
                &directory.join("daemon").join("runtime.json"),
                &json!({ "state": runtime_state, "pid": live_pid }),
            );
            let probe = probe_in(&directory, false);
            assert_eq!(probe.state, expected);
            assert_eq!(probe.pid, Some(live_pid));
        }
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn config_workspace_and_model_are_trimmed_without_exposing_other_fields() {
        let directory = temp_dir("config");
        write_json(
            &directory.join("config.json"),
            &json!({
                "workspace": "  /tmp/work  ",
                "model": "  provider/model  ",
                "token": "secret-value",
            }),
        );
        let probe = probe_in(&directory, false);
        assert!(probe.installed);
        assert_eq!(probe.workspace, Some(PathBuf::from("/tmp/work")));
        assert_eq!(probe.model.as_deref(), Some("provider/model"));
        assert_eq!(probe.log_path, None);
        assert_eq!(probe.state, BridgeState::Stopped);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn env_cli_entry_resolves_node_next_to_script() {
        let directory = temp_dir("cli");
        let script = directory.join("pi-weixin-bridge.js");
        std::fs::write(&script, b"// fake\n").unwrap();
        #[cfg(target_os = "windows")]
        let node = {
            let node = directory.join("node.exe");
            std::fs::write(&node, b"").unwrap();
            node
        };
        #[cfg(not(target_os = "windows"))]
        let node = {
            let node = directory.join("node");
            std::fs::write(&node, b"").unwrap();
            node
        };
        let resolved =
            resolve_cli_entry_with(Some(&script), None, Some(OsStr::new("")), None, None);
        assert_eq!(resolved, Some((node, script)));
        let _ = std::fs::remove_dir_all(&directory);
    }
}
