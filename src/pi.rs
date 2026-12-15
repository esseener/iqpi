//! [INPUT]: 启动配置、PATH、子进程、配置文件及 JSONL 传输。
//! [OUTPUT]: 核对接口清单，按助理口吻与会话轮换范围启动 RPC。按需调用 Pi 自带模块。
//! [POS]: 所有 Pi 子进程复用启动配置的环境。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! Installed pi: discovery, version gating and starting `pi --mode rpc`.
//!
//! Everything here blocks; call it from a background task.

pub(crate) mod capabilities;
mod process;
pub(crate) mod registry;
pub(crate) mod sdk;
pub(crate) mod session_import;
pub(crate) mod settings_file;
pub(crate) mod terminal;
pub(crate) mod trust;

pub(crate) use process::{run_captured, run_with_timeout};

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::RwLock;
use std::time::Duration;

use futures::channel::mpsc;

use crate::jsonl::{JsonlMessage, JsonlProcess};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(10);

/// 设置页和模型选择器共用显示名，命令与配置文件始终使用原值。
pub fn thinking_level_name(level: &str) -> String {
    match level {
        "off" => t!("pi-level-off"),
        "minimal" => t!("pi-level-minimal"),
        "low" => t!("pi-level-low"),
        "medium" => t!("pi-level-medium"),
        "high" => t!("pi-level-high"),
        "xhigh" => t!("pi-level-xhigh"),
        "max" => t!("pi-level-max"),
        value => value.to_owned(),
    }
}

/// Where `node` lives when it is not next to pi (mise, fnm, or pi's own
/// installer with the user's node), by pi executable: each setup can run
/// another pi. Looking it up can need a login shell, so `check_installation`
/// does that in the background and spawning pi only reads the answer.
static NODE_DIRECTORY: RwLock<Vec<(PathBuf, NodeDirectory)>> = RwLock::new(Vec::new());

/// The directory of the `node` pi should run with, and where it goes in the
/// child's PATH.
#[derive(Clone, Debug, PartialEq)]
struct NodeDirectory {
    directory: PathBuf,
    /// The inherited PATH entry whose other `node` would win; ours goes right
    /// before it. `None`: no other node is ahead of ours.
    before: Option<PathBuf>,
}

/// Field order makes the derived ordering compare major, then minor, then patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    /// Finds the first `x.y.z` in `text`, ignoring prefixes such as `v` or `pi `.
    pub fn find_in(text: &str) -> Option<Self> {
        text.split(|character: char| !(character.is_ascii_digit() || character == '.'))
            .find_map(|candidate| {
                let mut parts = candidate.split('.');
                let major = parts.next()?.parse().ok()?;
                let minor = parts.next()?.parse().ok()?;
                let patch = parts.next()?.parse().ok()?;
                Some(Self {
                    major,
                    minor,
                    patch,
                })
            })
    }

    pub fn app() -> Self {
        Self {
            major: env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap_or(0),
            minor: env!("CARGO_PKG_VERSION_MINOR").parse().unwrap_or(0),
            patch: env!("CARGO_PKG_VERSION_PATCH").parse().unwrap_or(0),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The oldest pi the app supports. Newer pi versions with the same major are
/// supported too; a new major is not (see docs/APP_PRINCIPLES.md).
pub const MIN_PI: Version = Version {
    major: 1,
    minor: 4,
    patch: 0,
};

/// The newest pi minor the app was tested with. Newer minors of the same
/// major still run, with a note that they are untested.
pub const TESTED_PI: Version = Version {
    major: 1,
    minor: 10,
    patch: 0,
};

/// Whether this app supports `pi`: at least `MIN_PI`, same major.
pub fn supports(pi: Version) -> bool {
    pi >= MIN_PI && pi.major == MIN_PI.major
}

/// Supported, but newer than anything the app was tested with.
pub fn is_untested(pi: Version) -> bool {
    (pi.major, pi.minor) > (TESTED_PI.major, TESTED_PI.minor)
}

/// The app's pi support as JSON, published next to each release so the
/// updater can tell which release fits the installed pi.
pub fn compatibility_json() -> String {
    serde_json::json!({
        "app": env!("CARGO_PKG_VERSION"),
        "pi": {
            "min": MIN_PI.to_string(),
            "major": MIN_PI.major,
            "tested": format!("{}.{}", TESTED_PI.major, TESTED_PI.minor),
        },
    })
    .to_string()
}

/// How a setup runs pi (see `setups.rs`). Empty for the default setup: the
/// pi found on the system, with its own agent directory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Launch {
    /// The pi to run instead of the one found on the system.
    pub executable: Option<PathBuf>,
    /// pi's config directory (accounts, settings, extensions, sessions)
    /// instead of `~/.pi/agent`.
    pub agent_dir: Option<PathBuf>,
    pub env: Vec<(String, String)>,
    /// More arguments for the pi of a session.
    pub args: Vec<String>,
}

/// Isolated `<exe_dir>/agent` directory for iqpi when present next to the
/// executable (ignored in unit tests so environment tests stay deterministic).
fn bundled_agent_directory() -> Option<PathBuf> {
    #[cfg(not(test))]
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent().map(|parent| parent.join("agent"))
        && dir.is_dir()
    {
        return Some(dir);
    }
    None
}

impl Launch {
    /// 与 Pi 的命令行约定一致。独立的 -- 后是消息，不能再覆盖配置。
    pub fn directory_arg(&self, flag: &str) -> Option<PathBuf> {
        let mut args = self.args.iter().take_while(|arg| arg.as_str() != "--");
        let mut result = None;
        while let Some(name) = args.next() {
            if name == flag {
                result = args
                    .next()
                    .filter(|arg| !arg.is_empty())
                    .map(|arg| crate::setups::expand(arg));
            }
        }
        result
    }

    fn explicit_agent_dir(&self) -> Option<PathBuf> {
        self.directory_arg("--agent-dir")
            .or_else(|| self.agent_dir.clone())
    }

    /// Returns `<exe_dir>/agent` when this launch uses iqpi's isolated
    /// default agent directory instead of an explicit `agent_dir` or
    /// `PI_CODING_AGENT_DIR`.
    pub fn isolated_agent_directory(&self) -> Option<PathBuf> {
        if self.explicit_agent_dir().is_some()
            || self
                .variable("PI_CODING_AGENT_DIR")
                .is_some_and(|d| !d.is_empty())
        {
            return None;
        }
        bundled_agent_directory()
    }

    /// The agent directory pi uses with this launch: the setup's, else the
    /// one the environment names, else `<exe_dir>/agent` when present, else
    /// `~/.pi/agent`.
    pub fn agent_directory(&self) -> Option<PathBuf> {
        self.explicit_agent_dir()
            .or_else(|| {
                self.variable("PI_CODING_AGENT_DIR")
                    .filter(|s| !s.is_empty())
                    .map(|s| crate::setups::expand(&s.to_string_lossy()))
            })
            .or_else(bundled_agent_directory)
            .or_else(|| crate::sessions::home_directory().map(|home| home.join(".pi/agent")))
    }

    /// A variable as pi will see it: the setup's own, else the app's.
    pub fn variable(&self, name: &str) -> Option<OsString> {
        self.env
            .iter()
            .rev()
            .find(|(key, _)| key == name || cfg!(windows) && key.eq_ignore_ascii_case(name))
            .map(|(_, value)| OsString::from(value))
            .or_else(|| std::env::var_os(name))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Installation {
    pub executable: PathBuf,
    pub version: Version,
    pub launch: Launch,
    pub capabilities: std::sync::Arc<capabilities::Capabilities>,
    pub stamp: capabilities::Stamp,
}

impl Installation {
    pub fn is_untested(&self) -> bool {
        is_untested(self.version)
    }

    /// pi as this setup runs it: its `PATH`, agent directory and variables.
    /// Every pi the app starts for the setup goes through here.
    pub fn command(&self) -> Command {
        let mut command = command(&self.executable);
        for (name, value) in self.environment() {
            command.env(name, value);
        }
        command
    }

    /// The variables `command` sets, for the places that start pi another
    /// way (the login runs in a pseudo-terminal).
    pub fn environment(&self) -> Vec<(String, OsString)> {
        self.launch.environment(&self.executable)
    }
}

impl Launch {
    fn environment(&self, executable: &Path) -> Vec<(String, OsString)> {
        let mut environment = vec![("PATH".to_string(), path_with_executable_dir(executable))];
        // The variable, not `--agent-dir`: every supported pi reads it.
        let agent_dir = self
            .explicit_agent_dir()
            .or_else(|| self.isolated_agent_directory());
        if let Some(agent_dir) = &agent_dir {
            environment.push(("PI_CODING_AGENT_DIR".to_string(), agent_dir.into()));
        }
        environment.extend(
            self.env
                .iter()
                .filter(|(key, _)| {
                    agent_dir.is_none()
                        || !(key == "PI_CODING_AGENT_DIR"
                            || cfg!(windows) && key.eq_ignore_ascii_case("PI_CODING_AGENT_DIR"))
                })
                .map(|(name, value)| (name.clone(), OsString::from(value))),
        );
        environment
    }
}

#[derive(Clone, Debug)]
pub enum CheckError {
    NotFound,
    VersionUnreadable {
        executable: PathBuf,
        details: String,
    },
    Unsupported {
        // Boxed: an installation is large, and the error travels in a `Result`.
        installation: Box<Installation>,
    },
}

impl fmt::Display for CheckError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::NotFound => formatter.write_str(&t!("pi-not-found")),
            CheckError::VersionUnreadable {
                executable,
                details,
            } => formatter.write_str(&t!(
                "pi-version-unreadable",
                program = executable.display(),
                details = details
            )),
            CheckError::Unsupported { installation } if installation.version < MIN_PI => formatter
                .write_str(&t!(
                    "pi-too-old",
                    version = installation.version,
                    program = installation.executable.display(),
                    needed = MIN_PI
                )),
            CheckError::Unsupported { installation } => formatter.write_str(&t!(
                "pi-too-new",
                version = installation.version,
                program = installation.executable.display(),
                major = MIN_PI.major.to_string()
            )),
        }
    }
}

/// A `Command` that runs pi without opening a console window.
///
/// On Windows pi is usually the npm shim `pi.cmd`. Rust starts a batch file
/// through `cmd.exe` itself and escapes the arguments the way `cmd.exe` reads
/// them (or refuses the ones it cannot escape), so a folder called `R&D` in a
/// session path is not read as a second command. A hand-written `cmd /c`
/// would get the plain quoting, which `cmd.exe` does not follow.
fn command(executable: &Path) -> Command {
    let mut command = Command::new(executable);
    crate::platform::hide_console(&mut command);
    command
}

/// Finds pi, reads its version and checks that the app supports it.
pub fn check_installation(launch: &Launch) -> Result<Installation, CheckError> {
    let executable = match &launch.executable {
        // A setup names its pi; a wrong path is its own mistake to show.
        Some(executable) if executable.is_file() => executable.clone(),
        Some(executable) => {
            return Err(CheckError::VersionUnreadable {
                executable: executable.clone(),
                details: t!("pi-no-such-file"),
            });
        }
        None => discover().ok_or(CheckError::NotFound)?,
    };
    remember_node_directory(&executable);
    let mut version_command = command(&executable);
    let output = run_with_timeout(
        version_command
            .arg("--version")
            .envs(launch.environment(&executable)),
        COMMAND_TIMEOUT,
    )
    .map_err(|details| CheckError::VersionUnreadable {
        executable: executable.clone(),
        details,
    })?;

    let version = Version::find_in(&output).ok_or_else(|| CheckError::VersionUnreadable {
        executable: executable.clone(),
        details: t!("pi-unexpected-output", output = output.trim()),
    })?;

    let capabilities = capabilities::Capabilities::read(&executable, version);
    let installation = Installation {
        stamp: capabilities::Stamp::read(&executable, capabilities.manifest.as_deref()),
        capabilities: std::sync::Arc::new(capabilities),
        executable,
        version,
        launch: launch.clone(),
    };
    if supports(installation.version) {
        Ok(installation)
    } else {
        Err(CheckError::Unsupported {
            installation: Box::new(installation),
        })
    }
}

/// Explicit `PI_EXECUTABLE` first, then the general lookup.
fn discover() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("PI_EXECUTABLE") {
        let path = PathBuf::from(explicit);
        return path.is_file().then_some(path);
    }
    find_executable("pi")
}

/// The inherited `PATH`, then the user's login shell. Apps started from Finder
/// do not inherit PATH entries added by shell rc files (nvm, fnm, volta), so
/// the shell lookup can find programs such as `pi` there. Blocking.
pub fn find_executable(name: &str) -> Option<PathBuf> {
    find_on_path(name).or_else(|| find_in_login_shell(name))
}

pub fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let extensions = executable_extensions(name);
    std::env::split_paths(&path).find_map(|directory| {
        extensions
            .iter()
            .map(|extension| directory.join(format!("{name}{extension}")))
            .find(|candidate| candidate.is_file())
    })
}

/// Windows runs programs through one of the extensions in `PATHEXT` (`pi` is
/// really `pi.cmd`); other systems have no extension to add.
#[cfg(target_os = "windows")]
fn executable_extensions(name: &str) -> Vec<String> {
    if Path::new(name).extension().is_some() {
        return vec![String::new()];
    }
    let mut extensions: Vec<String> = Vec::new();
    if let Ok(pathext) = std::env::var("PATHEXT") {
        extensions.extend(
            pathext
                .split(';')
                .filter(|extension| !extension.is_empty())
                .map(str::to_string),
        );
    }
    if extensions.is_empty() {
        extensions.extend([".COM", ".EXE", ".BAT", ".CMD"].map(str::to_string));
    }
    // npm also writes an extensionless `pi` shell script next to `pi.cmd`;
    // Windows cannot start that, so it is only the last resort.
    extensions.push(String::new());
    extensions
}

#[cfg(not(target_os = "windows"))]
fn executable_extensions(_name: &str) -> Vec<String> {
    vec![String::new()]
}

#[cfg(target_os = "windows")]
fn find_in_login_shell(_name: &str) -> Option<PathBuf> {
    // There is no login shell; a windowed app inherits the user's PATH.
    None
}

#[cfg(not(target_os = "windows"))]
fn find_in_login_shell(name: &str) -> Option<PathBuf> {
    // `name` comes from our code or a plugin manifest: only plain names are looked up.
    if !name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character))
    {
        return None;
    }
    let shell = std::env::var_os("SHELL").unwrap_or_else(|| {
        OsString::from(if cfg!(target_os = "macos") {
            "/bin/zsh"
        } else {
            "/bin/bash"
        })
    });
    let output = run_with_timeout(
        Command::new(shell).args(["-ilc", &format!("command -v {name}")]),
        COMMAND_TIMEOUT,
    )
    .ok()?;

    // Interactive shells may print banners; the answer is the last absolute path.
    output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| line.starts_with('/'))
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

#[cfg(target_os = "windows")]
fn node_executable_name() -> &'static str {
    "node.exe"
}

#[cfg(not(target_os = "windows"))]
fn node_executable_name() -> &'static str {
    "node"
}

/// Finds `node` for a pi that has none next to it and keeps its directory for
/// `path_with_executable_dir`. Every check looks again, so "Check again" picks
/// up a node installed or switched since. Blocking.
fn remember_node_directory(executable: &Path) {
    let beside_pi = executable
        .parent()
        .is_some_and(|directory| directory.join(node_executable_name()).is_file());
    let node_directory = if beside_pi {
        None
    } else {
        // The node a terminal would use: the login shell's choice (mise, fnm
        // and others set it up in shell rc files), else the inherited PATH.
        let on_path = find_on_path("node");
        find_in_login_shell("node")
            .or_else(|| on_path.clone())
            .and_then(|node| {
                Some(NodeDirectory {
                    directory: node.parent()?.to_path_buf(),
                    before: on_path
                        .filter(|other| !same_file(other, &node))
                        .and_then(|other| other.parent().map(Path::to_path_buf)),
                })
            })
    };
    if let Ok(mut remembered) = NODE_DIRECTORY.write() {
        remembered.retain(|(known, _)| known != executable);
        if let Some(node_directory) = node_directory {
            remembered.push((executable.to_path_buf(), node_directory));
        }
    }
}

/// Whether two paths are the same file, through symlinks too.
fn same_file(left: &Path, right: &Path) -> bool {
    left == right
        || matches!(
            (left.canonicalize(), right.canonicalize()),
            (Ok(left), Ok(right)) if left == right
        )
}

/// pi is usually a `#!/usr/bin/env node` script, so the child needs `node` on
/// PATH: the executable's directory comes first (nvm puts `node` there), then
/// the inherited PATH with the remembered node's directory (see
/// `child_path`). Does not block.
pub fn path_with_executable_dir(executable: &Path) -> OsString {
    // Another program (a plugin) gets the node of the pi checked last, as
    // before setups. The executable's own directory stays first either way.
    let node_directory = NODE_DIRECTORY.read().ok().and_then(|remembered| {
        remembered
            .iter()
            .find(|(known, _)| known == executable)
            .or(remembered.last())
            .map(|(_, node_directory)| node_directory.clone())
    });
    child_path(
        executable,
        std::env::var_os("PATH").as_deref(),
        node_directory.as_ref(),
    )
}

/// The node directory moves as little as it can, so the other tools on the
/// PATH (the agent's shell commands use it too) keep their order: right
/// before the entry whose node it must beat, or at the end when it only
/// fills a gap.
fn child_path(
    executable: &Path,
    inherited: Option<&OsStr>,
    node: Option<&NodeDirectory>,
) -> OsString {
    let mut directories: Vec<PathBuf> = executable
        .parent()
        .map(|directory| vec![directory.to_path_buf()])
        .unwrap_or_default();
    let inherited = inherited.map(std::env::split_paths).into_iter().flatten();
    match node {
        Some(NodeDirectory {
            directory,
            before: Some(before),
        }) => {
            let mut placed = false;
            for entry in inherited {
                if !placed && entry == *before {
                    directories.push(directory.clone());
                    placed = true;
                }
                // Its old place further down would be a duplicate.
                if entry != *directory {
                    directories.push(entry);
                }
            }
            if !placed {
                directories.push(directory.clone());
            }
        }
        Some(NodeDirectory {
            directory,
            before: None,
        }) => {
            directories.extend(inherited);
            if !directories.contains(directory) {
                directories.push(directory.clone());
            }
        }
        None => directories.extend(inherited),
    }
    std::env::join_paths(directories).unwrap_or_default()
}

/// 只约定交流方式，沿用 Pi 和项目的工具权限、行为与事实来源。
const ASSISTANT_VOICE: &str = "Use a warm, calm personal assistant voice. Reply in the language the user uses. Lead with the result, keep simple answers short and offer detail when useful. Ask one focused question when essential information is missing. Distinguish completed work from plans. Never imply access to a calendar, reminders, files or services you have not actually checked.";

fn apply_voice(command: &mut Command, enabled: bool, args: &[String]) {
    let custom = args.iter().any(|arg| {
        matches!(
            arg.split('=').next(),
            Some("--system-prompt" | "--append-system-prompt")
        )
    });
    if enabled && !custom {
        command.arg("--append-system-prompt").arg(ASSISTANT_VOICE);
    }
}

/// Starts `pi --mode rpc` in `workspace`: a new session, or `session` resumed.
pub fn spawn_pi(
    installation: &Installation,
    workspace: &Path,
    session: Option<&Path>,
    extensions: &[PathBuf],
    session_models: Option<&[String]>,
    assistant_voice: bool,
) -> std::io::Result<(JsonlProcess, mpsc::Receiver<JsonlMessage>)> {
    let mut command = installation.command();
    command.args(["--mode", "rpc"]);
    apply_voice(&mut command, assistant_voice, &installation.launch.args);
    apply_skill_scope(&mut command, installation);
    if let Some(bridge) = bridge_extension() {
        command.arg("--extension").arg(bridge);
    }
    // Tools that plugins ship for the agent, e.g. one whose calls a plugin draws.
    for extension in extensions {
        command.arg("--extension").arg(extension);
    }
    if let Some(session) = session {
        command.arg("--session").arg(session);
    }
    let args = &installation.launch.args;
    if let Some(models) = session_models {
        let end = args
            .iter()
            .position(|arg| arg == "--")
            .unwrap_or(args.len());
        command
            .args(&args[..end])
            .arg("--models")
            .arg(models.join(","))
            .args(&args[end..]);
    } else {
        command.args(args);
    }
    command.current_dir(workspace);
    JsonlProcess::spawn(&mut command)
}

fn apply_skill_scope(command: &mut Command, installation: &Installation) {
    if let Some(agent_dir) = installation.launch.isolated_agent_directory()
        && !installation
            .launch
            .args
            .iter()
            .any(|arg| matches!(arg.as_str(), "--no-skills" | "-ns" | "--skill"))
    {
        // Keep iqpi isolated from ~/.agents/skills and ~/.pi/agent/skills;
        // only load skills explicitly placed under <exe_dir>/agent/skills.
        command.arg("--no-skills");
        let skills_dir = agent_dir.join("skills");
        if skills_dir.is_dir() {
            command.arg("--skill").arg(skills_dir);
        }
    }
}

/// The app's own extension (session tree navigation, see
/// `extensions/pi-gpui-bridge.ts`). It is embedded in the binary and written
/// to the app's data directory, then loaded with `--extension` for our pi
/// processes only. `None` if it cannot be written; tree navigation is then
/// unavailable but everything else works.
pub fn bridge_extension() -> Option<&'static Path> {
    static PATH: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        const SOURCE: &str = include_str!("../extensions/pi-gpui-bridge.ts");
        let dir = crate::sessions::app_data_directory()?.join("extensions");
        let path = dir.join("pi-gpui-bridge.ts");
        // Left over from when the app was called Pi GPU UI.
        let _ = std::fs::remove_file(dir.join("pi-gpu-ui-bridge.ts"));
        if std::fs::read_to_string(&path).ok().as_deref() != Some(SOURCE) {
            let written =
                std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, SOURCE));
            if let Err(error) = written {
                eprintln!("iqpi: could not write the bridge extension: {error}");
                return None;
            }
        }
        Some(path)
    })
    .as_deref()
}

/// Names a session that is not open: starts pi on it just long enough to send
/// `set_session_name`, so pi itself writes the change.
pub async fn rename_session(
    installation: Installation,
    workspace: PathBuf,
    session: PathBuf,
    name: String,
) -> Result<(), String> {
    use futures::StreamExt as _;
    let (process, mut receiver) =
        spawn_pi(&installation, &workspace, Some(&session), &[], None, false)
            .map_err(|error| error.to_string())?;
    process
        .send(serde_json::json!({ "id": "rename", "type": "set_session_name", "name": name }))?;
    let mut result = Err(t!("pi-exited-before-rename"));
    while let Some(message) = receiver.next().await {
        match message {
            JsonlMessage::Record(record)
                if record["type"] == "response" && record["id"] == "rename" =>
            {
                result = if record["success"].as_bool() == Some(true) {
                    Ok(())
                } else {
                    Err(record["error"]
                        .as_str()
                        .map_or_else(|| t!("pi-rename-failed"), str::to_string))
                };
                break;
            }
            JsonlMessage::Exited { stderr_tail, .. } => {
                if !stderr_tail.trim().is_empty() {
                    result = Err(stderr_tail.trim().to_string());
                }
                return result;
            }
            _ => {}
        }
    }
    // Closing stdin ends pi; wait for it so the session file is complete.
    drop(process);
    while let Some(message) = receiver.next().await {
        if matches!(message, JsonlMessage::Exited { .. }) {
            break;
        }
    }
    result
}

/// The bridge's command; hidden from the command menu.
pub const NAVIGATE_COMMAND: &str = "pi-gpui-navigate";

#[cfg(test)]
mod tests;
