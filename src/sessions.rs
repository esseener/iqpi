//! [INPUT]: 项目路径、Pi 启动参数、会话目录偏好及 JSONL 会话文件。
//! [OUTPUT]: 查找会话及占用。提取用户正文，保留图片以外的原文。
//! [POS]: 会话索引、回放和编辑共用正文提取规则。不改动 Pi 日志。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! Read-only access to pi's session files: where they live, short summaries for
//! the sidebar and pi-gui's single-writer leases. Never writes into pi's data.
//!
//! All functions block on the filesystem; call them from a background task.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "windows"))]
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::pi::Launch;

/// pi-gui refreshes its leases every minute and treats them as stale after five.
const LEASE_TTL: Duration = Duration::from_secs(5 * 60);
const TITLE_MAX_CHARS: usize = 80;

#[derive(Clone, Debug)]
pub struct SessionSummary {
    pub path: PathBuf,
    pub title: String,
    pub modified: SystemTime,
}

/// The most recently modified sessions whose header `cwd` is `workspace`.
/// Sessions without a user message and without a name are skipped: pi creates
/// them, but there is nothing to resume.
pub fn list_sessions(workspace: &Path, limit: usize) -> Vec<SessionSummary> {
    let mut seen = HashSet::new();
    let mut candidates = Vec::new();
    for directory in session_directories(workspace) {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_none_or(|extension| extension != "jsonl")
            {
                continue;
            }
            let Ok(modified) = entry.metadata().and_then(|metadata| metadata.modified()) else {
                continue;
            };
            if seen.insert(path.clone()) {
                candidates.push((path, modified));
            }
        }
    }
    candidates.sort_by(|left, right| right.1.cmp(&left.1));

    candidates
        .into_iter()
        .filter_map(|(path, modified)| {
            let title = read_title(&path, workspace)?;
            Some(SessionSummary {
                path,
                title,
                modified,
            })
        })
        .take(limit)
        .collect()
}

/// Pi 优先采用 --session-dir，再看 PI_CODING_AGENT_SESSION_DIR。
/// The project and
/// global `sessionDir` settings, then `<agent dir>/sessions`. Sessions are
/// normally grouped in a per-workspace subdirectory; a custom directory may be
/// flat, so both locations are scanned and filtered by the header `cwd`.
///
/// A project can have sessions from more than one setup (it was moved from
/// one to another, or pi was used in a terminal with another profile), so the
/// folders of every setup are returned, the default one first.
pub fn session_directories(workspace: &Path) -> Vec<PathBuf> {
    let mut launches = vec![Launch::default()];
    if let Ok(setups) = SETUP_LAUNCHES.read() {
        launches.extend(setups.iter().cloned());
    }
    let mut directories = Vec::new();
    for launch in &launches {
        for directory in session_directories_of(workspace, launch) {
            if !directories.contains(&directory) {
                directories.push(directory);
            }
        }
    }
    directories
}

/// How the setups of `settings.json` run pi: where else sessions can be.
static SETUP_LAUNCHES: std::sync::RwLock<Vec<Launch>> = std::sync::RwLock::new(Vec::new());

/// Called when the settings are read.
pub fn set_setup_launches(launches: Vec<Launch>) {
    if let Ok(mut current) = SETUP_LAUNCHES.write() {
        *current = launches;
    }
}

/// Where a pi started with `launch` keeps the sessions of `workspace`.
pub fn session_directories_of(workspace: &Path, launch: &Launch) -> Vec<PathBuf> {
    let agent_directory = launch.agent_directory().map(|dir| workspace.join(dir));

    let base = launch
        .directory_arg("--session-dir")
        .or_else(|| {
            launch
                .variable("PI_CODING_AGENT_SESSION_DIR")
                .filter(|p| !p.is_empty())
                .map(|s| crate::setups::expand(&s.to_string_lossy()))
        })
        .or_else(|| setting_session_dir(&workspace.join(".pi/settings.json")))
        .or_else(|| {
            agent_directory
                .as_ref()
                .and_then(|directory| setting_session_dir(&directory.join("settings.json")))
        })
        .or_else(|| agent_directory.map(|directory| directory.join("sessions")));

    let Some(base) = base else {
        return Vec::new();
    };
    let base = if base.is_relative() {
        workspace.join(base)
    } else {
        base
    };
    vec![base.join(encode_workspace(workspace)), base]
}

fn setting_session_dir(settings_path: &Path) -> Option<PathBuf> {
    let settings: Value = serde_json::from_slice(&fs::read(settings_path).ok()?).ok()?;
    settings["sessionDir"]
        .as_str()
        .filter(|p| !p.is_empty())
        .map(crate::setups::expand)
}

/// `/Users/me/project` → `--Users-me-project--`, as documented in pi's session format.
pub(crate) fn encode_workspace(workspace: &Path) -> String {
    let path = workspace.to_string_lossy();
    let trimmed = path.trim_start_matches(['/', '\\']);
    format!("--{}--", trimmed.replace(['/', '\\', ':'], "-"))
}

/// Session name if one was set, otherwise the first user message. Only lines
/// that can matter are parsed as JSON, so large sessions stay cheap to scan.
fn read_title(path: &Path, workspace: &Path) -> Option<String> {
    let mut reader = BufReader::new(File::open(path).ok()?);
    let mut line = Vec::new();

    reader.read_until(b'\n', &mut line).ok()?;
    let header: Value = serde_json::from_slice(trim_line(&line)).ok()?;
    if header["type"] != "session" || !same_directory(header["cwd"].as_str()?, workspace) {
        return None;
    }

    let mut first_user_text: Option<String> = None;
    let mut session_name: Option<String> = None;
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let text = trim_line(&line);
        // 外部 JSONL 的冒号两侧也允许空格。先筛值，再由 JSON 解析核对字段和角色。
        let is_session_info = contains(text, br#""session_info""#);
        let is_user_message = first_user_text.is_none() && contains(text, br#""user""#);
        if !is_session_info && !is_user_message {
            continue;
        }
        let Ok(entry) = serde_json::from_slice::<Value>(text) else {
            continue;
        };
        if entry["type"] == "session_info" {
            // The latest entry wins; an absent name clears an earlier one.
            session_name = entry["name"]
                .as_str()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string);
        } else if entry["type"] == "message" && entry["message"]["role"] == "user" {
            first_user_text = Some(message_text(&entry["message"]));
        }
    }

    let title = session_name.or(first_user_text.map(|text| typed_text(&text)))?;
    Some(one_line(
        &crate::attachments::display_text(&title),
        TITLE_MAX_CHARS,
    ))
}

/// The sidebar title of a session file whose header `cwd` is `workspace`.
pub fn session_title(path: &Path, workspace: &Path) -> Option<String> {
    read_title(path, workspace)
}

/// Who else holds `session` open, according to pi-gui's lease convention.
/// pi itself does not prevent two writers, so this is the only signal we get.
pub fn foreign_lease_holder(session: &Path) -> Option<String> {
    let lease_path = PathBuf::from(format!("{}.lease", session.display()));
    let age = fs::metadata(&lease_path)
        .and_then(|metadata| metadata.modified())
        .ok()?
        .elapsed()
        .unwrap_or_default();
    if age > LEASE_TTL {
        return None;
    }
    let lease: Value = serde_json::from_slice(&fs::read(&lease_path).ok()?).ok()?;
    if let Some(pid) = lease["pid"].as_u64()
        && !process_is_alive(pid)
    {
        return None;
    }
    Some(
        lease["surface"]
            .as_str()
            .map_or_else(|| t!("hub-another-app"), str::to_string),
    )
}

#[cfg(not(target_os = "windows"))]
fn process_is_alive(pid: u64) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(target_os = "windows")]
fn process_is_alive(pid: u64) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    // What GetExitCodeProcess reports while the process has not ended.
    const STILL_ACTIVE: u32 = 259;
    // SAFETY: the handle is closed before returning; the out-pointer is valid.
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid as u32) else {
            return false;
        };
        let mut code = 0;
        let alive = GetExitCodeProcess(process, &mut code).is_ok() && code == STILL_ACTIVE;
        let _ = CloseHandle(process);
        alive
    }
}

pub fn message_text(message: &Value) -> String {
    if let Some(text) = message["content"].as_str() {
        return text.to_string();
    }
    let content = message["content"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if message["role"] == "user"
        && let Some((first, images)) = content.split_first()
        && !images.is_empty()
        && first["type"] == "text"
        && let Some(text) = first["text"].as_str()
        && images.iter().all(|block| block["type"] == "image")
    {
        return image_prompt(text, images.len()).to_owned();
    }
    content
        .iter()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

// Pi 1.10 在压缩或转码后向提问末尾追加坐标提示。仅识别完整的末段，
// 每张图至多一条转码和一条尺寸提示。混有用户文字时保留整段。
fn image_prompt(text: &str, images: usize) -> &str {
    use std::sync::LazyLock;
    static HINT: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(concat!(
            r"^\[Image(?: converted from image/[A-Za-z0-9.+-]+ to image/(?:png|jpeg|webp|gif)\.",
            r"|: original [1-9][0-9]*x[1-9][0-9]*, displayed at [1-9][0-9]*x[1-9][0-9]*\.",
            r" Multiply coordinates by [0-9]+\.[0-9]{2} to map to original image\.)\]$",
        ))
        .unwrap()
    });
    let Some((body, notes)) = text.rsplit_once("\n\n") else {
        return text;
    };
    let (mut converted, mut resized) = (0, 0);
    for line in notes.split('\n') {
        if !HINT.is_match(line) {
            return text;
        }
        if line.starts_with("[Image:") {
            resized += 1;
        } else {
            converted += 1;
        }
        if converted > images || resized > images {
            return text;
        }
    }
    body
}

/// The skills a sent message loads and the text after them. pi keeps a
/// message that used `/skill:name` with the skill's instructions in front,
/// each in a `<skill name="…" location="…">…</skill>` block.
pub fn split_skill_blocks(text: &str) -> (Vec<&str>, &str) {
    let mut names = Vec::new();
    let mut rest = text;
    loop {
        let Some(after) = rest.trim_start().strip_prefix("<skill name=\"") else {
            break;
        };
        let (Some(name_end), Some(block_end)) = (after.find('"'), after.find("\n</skill>")) else {
            break;
        };
        if name_end > block_end {
            break;
        }
        names.push(&after[..name_end]);
        rest = &after[block_end + "\n</skill>".len()..];
    }
    if names.is_empty() {
        (names, text)
    } else {
        (names, rest.trim_start())
    }
}

/// A sent message as it was typed: the skill instructions in front become
/// `/skill:name` again, unless the text already names the skill.
pub fn typed_text(text: &str) -> String {
    let (skills, rest) = split_skill_blocks(text);
    let mut typed = String::new();
    for skill in skills {
        let command = format!("/skill:{skill}");
        if !rest.contains(&command) {
            typed.push_str(&command);
            typed.push(' ');
        }
    }
    typed.push_str(rest);
    typed.trim_end().to_string()
}

pub fn one_line(text: &str, limit: usize) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    match line.char_indices().nth(limit) {
        Some((index, _)) => format!("{}…", &line[..index]),
        None => line.to_string(),
    }
}

/// "now", "5m", "3h", "2d".
pub fn relative_age(modified: SystemTime) -> String {
    let seconds = modified.elapsed().map_or(0, |elapsed| elapsed.as_secs());
    match seconds {
        0..60 => t!("age-now"),
        60..3_600 => t!("age-minutes", count = seconds / 60),
        3_600..86_400 => t!("age-hours", count = seconds / 3_600),
        _ => t!("age-days", count = seconds / 86_400),
    }
}

/// `/Users/me/project` → `~/project`.
pub fn display_path(path: &Path) -> String {
    match home_directory() {
        Some(home) => match path.strip_prefix(&home) {
            Ok(relative_path) => format!("~/{}", relative_path.display()),
            Err(_) => path.display().to_string(),
        },
        None => path.display().to_string(),
    }
}

pub fn home_directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let variable = "USERPROFILE";
    #[cfg(not(target_os = "windows"))]
    let variable = "HOME";
    std::env::var_os(variable).map(PathBuf::from)
}

/// Portable data folder next to the executable when present (`<exe_dir>/data`),
/// or overridden via `IQPI_DATA_DIR`.
fn custom_data_directory() -> Option<PathBuf> {
    #[cfg(not(test))]
    {
        if let Some(dir) = std::env::var_os("IQPI_DATA_DIR")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
        {
            return Some(dir);
        }
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent().map(|parent| parent.join("data"))
            && dir.is_dir()
        {
            return Some(dir);
        }
    }
    None
}

/// The app's own files (settings, projects, plugins): `<exe_dir>/data` when
/// present, otherwise `~/Library/Application Support/iqpi` on macOS,
/// `%APPDATA%\iqpi` on Windows, `$XDG_CONFIG_HOME/iqpi` (`~/.config/iqpi`)
/// elsewhere.
pub fn app_data_directory() -> Option<PathBuf> {
    if let Some(dir) = custom_data_directory() {
        return Some(dir);
    }
    if cfg!(target_os = "macos") {
        return Some(home_directory()?.join("Library/Application Support/iqpi"));
    }
    if cfg!(target_os = "windows") {
        return std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|path| path.join("iqpi"))
            .or_else(|| Some(home_directory()?.join("AppData/Roaming/iqpi")));
    }
    Some(xdg_directory("XDG_CONFIG_HOME", ".config")?.join("iqpi"))
}

/// Downloads and cache that can be thrown away: `<custom_data_dir>/cache`
/// when portable, otherwise `~/Library/Caches/iqpi` on macOS,
/// `%LOCALAPPDATA%\iqpi\cache` on Windows, `$XDG_CACHE_HOME/iqpi` elsewhere.
pub fn app_cache_directory() -> Option<PathBuf> {
    if let Some(dir) = custom_data_directory() {
        return Some(dir.join("cache"));
    }
    if cfg!(target_os = "macos") {
        return Some(home_directory()?.join("Library/Caches/iqpi"));
    }
    if cfg!(target_os = "windows") {
        return std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|path| path.join("iqpi/cache"))
            .or_else(|| Some(home_directory()?.join("AppData/Local/iqpi/cache")));
    }
    Some(xdg_directory("XDG_CACHE_HOME", ".cache")?.join("iqpi"))
}

/// An XDG base directory; relative values are ignored, as the spec says.
fn xdg_directory(variable: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(home_directory()?.join(fallback)))
}

pub(crate) fn same_directory(cwd: &str, workspace: &Path) -> bool {
    let cwd = Path::new(cwd);
    cwd == workspace || crate::platform::canonical(cwd).is_ok_and(|cwd| cwd == workspace)
}

pub(crate) fn trim_line(line: &[u8]) -> &[u8] {
    let mut end = line.len();
    while end > 0 && matches!(line[end - 1], b'\n' | b'\r') {
        end -= 1;
    }
    &line[..end]
}

pub(crate) fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn explicit_session_dir_wins_over_env_and_only_before_end_of_options() {
        let root = std::env::temp_dir().join("iqpi-session-options");
        let launch = Launch {
            args: ["--session-dir", "local", "--", "--session-dir", "other"]
                .map(str::to_owned)
                .into(),
            env: vec![("PI_CODING_AGENT_SESSION_DIR".into(), "env".into())],
            ..Default::default()
        };
        let dirs = session_directories_of(&root, &launch);
        assert_eq!(dirs[1], root.join("local"));
        assert!(dirs[0].starts_with(root.join("local")));
    }

    #[test]
    fn keep_user_text_around_image_hints_and_non_user_blocks() {
        let hint = "[Image: original 3000x2000, displayed at 1500x1000. Multiply coordinates by 2.00 to map to original image.]";
        let text = format!("请看\n\n[Image converted from image/bmp to image/png.]\n{hint}");
        let mut msg = serde_json::json!({"role":"user", "content":[{"type":"text","text":text}]});
        assert_eq!(message_text(&msg), text);
        msg["content"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"type":"image"}));
        assert_eq!(message_text(&msg), "请看");
        msg["role"] = serde_json::json!("toolResult");
        assert_eq!(message_text(&msg), text);
        let repeated = format!("请看\n\n{hint}\n{hint}");
        assert_eq!(image_prompt(&repeated, 1), repeated);
        assert_eq!(image_prompt(&repeated, 2), "请看");
        for input in [
            format!("{text}\n保留这句"),
            "请看\n\n[Image: original caption]".to_string(),
        ] {
            assert_eq!(image_prompt(&input, 1), input);
        }
    }

    #[test]
    fn skill_blocks_come_off_a_sent_message() {
        let block = |name: &str| {
            format!(
                "<skill name=\"{name}\" location=\"/s/{name}/SKILL.md\">\nReferences are relative to /s/{name}.\n\nDo it.\n</skill>"
            )
        };
        // pi's form: the instructions, then the request.
        let stored = format!("{}\n\nfix the tests", block("commit"));
        assert_eq!(
            split_skill_blocks(&stored),
            (vec!["commit"], "fix the tests")
        );
        assert_eq!(typed_text(&stored), "/skill:commit fix the tests");
        // The app's form keeps the names in the message.
        let stored = format!(
            "{}\n\n{}\n\nfix it, then /skill:commit like /skill:plain",
            block("commit"),
            block("plain")
        );
        assert_eq!(split_skill_blocks(&stored).0, ["commit", "plain"]);
        assert_eq!(
            typed_text(&stored),
            "fix it, then /skill:commit like /skill:plain"
        );
        // A skill alone, and text without skills.
        assert_eq!(typed_text(&block("commit")), "/skill:commit");
        assert_eq!(
            split_skill_blocks("plain <skill> text"),
            (vec![], "plain <skill> text")
        );
        assert_eq!(typed_text("plain"), "plain");
    }

    #[test]
    fn workspace_encoding_matches_pi() {
        assert_eq!(
            encode_workspace(Path::new("/Users/me/projects/pi-gpui")),
            "--Users-me-projects-pi-gpui--"
        );
        // Windows, with the path as `platform::canonical` gives it.
        assert_eq!(
            encode_workspace(Path::new(r"C:\Users\JC")),
            "--C--Users-JC--"
        );
    }

    #[test]
    fn title_prefers_latest_session_name() {
        let directory = std::env::temp_dir().join(format!("pi-gpui-test-{}", std::process::id()));
        fs::create_dir_all(&directory).expect("temp dir");
        let workspace = crate::platform::canonical(&directory).expect("canonical");
        let session = workspace.join("session.jsonl");
        let mut file = File::create(&session).expect("session file");
        // serde_json escapes the backslashes Windows paths contain.
        let header = serde_json::json!({
            "type": "session",
            "version": 3,
            "id": "x",
            "cwd": workspace.to_string_lossy(),
        });
        writeln!(file, "{header}").expect("write");
        writeln!(file, r#"{{"type": "message","id":"a","message":{{"role" : "user","content":"  \nFirst question\nsecond line"}}}}"#).expect("write");
        drop(file);
        assert_eq!(
            read_title(&session, &workspace).as_deref(),
            Some("First question")
        );

        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&session)
            .expect("append");
        writeln!(
            file,
            r#"{{"type" : "session_info","id":"b","name":"Refactoring"}}"#
        )
        .expect("write");
        drop(file);
        assert_eq!(
            read_title(&session, &workspace).as_deref(),
            Some("Refactoring")
        );

        assert_eq!(read_title(&session, Path::new("/elsewhere")), None);
        fs::remove_dir_all(&directory).ok();
    }

    /// `session_directories` as 0.2.24 had it, before setups.
    fn session_directories_0_2_24(workspace: &Path) -> Vec<PathBuf> {
        let agent_directory = std::env::var_os("PI_CODING_AGENT_DIR")
            .map(PathBuf::from)
            .or_else(|| home_directory().map(|home| home.join(".pi/agent")));
        let base = std::env::var_os("PI_CODING_AGENT_SESSION_DIR")
            .map(PathBuf::from)
            .or_else(|| setting_session_dir(&workspace.join(".pi/settings.json")))
            .or_else(|| {
                agent_directory
                    .as_ref()
                    .and_then(|directory| setting_session_dir(&directory.join("settings.json")))
            })
            .or_else(|| agent_directory.map(|directory| directory.join("sessions")));
        let Some(base) = base else {
            return Vec::new();
        };
        let base = if base.is_relative() {
            workspace.join(base)
        } else {
            base
        };
        vec![base.join(encode_workspace(workspace)), base]
    }

    /// Set only in the child processes of
    /// `the_environment_still_decides_the_default_setup`.
    const CHILD: &str = "PI_GPUI_TEST_DEFAULT_SETUP";

    /// The environment can only be changed safely in a process of its own,
    /// so each case runs `default_setup_in_this_environment` in a child.
    #[test]
    fn the_environment_still_decides_the_default_setup() {
        let home =
            std::env::temp_dir().join(format!("pi-gpui-default-setup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let plain = home.join("code/plain");
        let custom = home.join("code/custom");
        fs::create_dir_all(&plain).unwrap();
        fs::create_dir_all(custom.join(".pi")).unwrap();
        fs::write(
            custom.join(".pi/settings.json"),
            r#"{ "sessionDir": "here" }"#,
        )
        .unwrap();
        let other = home.join("other-agent");
        fs::create_dir_all(&other).unwrap();
        let global = home.join("global-sessions");
        fs::write(
            other.join("settings.json"),
            serde_json::json!({ "sessionDir": global }).to_string(),
        )
        .unwrap();
        let agent = home.join(".pi/agent");
        let path = |path: &Path| path.as_os_str().to_os_string();

        // The variables of a case, its project and the session folder it expects.
        type Case<'a> = (Vec<(&'a str, std::ffi::OsString)>, &'a Path, PathBuf);
        let cases: Vec<Case> = vec![
            (vec![], &plain, agent.join("sessions")),
            (vec![], &custom, custom.join("here")),
            (
                vec![("PI_CODING_AGENT_DIR", path(&other))],
                &plain,
                global.clone(),
            ),
            (
                vec![("PI_CODING_AGENT_DIR", path(&other))],
                &custom,
                custom.join("here"),
            ),
            (
                vec![("PI_CODING_AGENT_SESSION_DIR", path(&home.join("s")))],
                &custom,
                home.join("s"),
            ),
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                let pi = home.join("bin/pi");
                fs::create_dir_all(pi.parent().unwrap()).unwrap();
                fs::write(&pi, format!("#!/bin/sh\necho {}\n", crate::pi::MIN_PI)).unwrap();
                fs::set_permissions(&pi, fs::Permissions::from_mode(0o755)).unwrap();
                (
                    vec![("PI_EXECUTABLE", path(&pi))],
                    &plain,
                    agent.join("sessions"),
                )
            },
        ];

        for (variables, workspace, base) in cases {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            child
                .args([
                    "sessions::tests::default_setup_in_this_environment",
                    "--exact",
                    "--ignored",
                    "--test-threads=1",
                ])
                .env_remove("PI_EXECUTABLE")
                .env_remove("PI_CODING_AGENT_DIR")
                .env_remove("PI_CODING_AGENT_SESSION_DIR")
                .env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, &home)
                .env(CHILD, "1")
                .env("PI_GPUI_TEST_WORKSPACE", workspace)
                .env("PI_GPUI_TEST_BASE", &base);
            for (name, value) in &variables {
                child.env(name, value);
            }
            let output = child.output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed"),
                "{variables:?}\n{stdout}\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        fs::remove_dir_all(&home).ok();
    }

    #[test]
    #[ignore = "runs in a child process of the_environment_still_decides_the_default_setup"]
    fn default_setup_in_this_environment() {
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        let workspace = PathBuf::from(std::env::var_os("PI_GPUI_TEST_WORKSPACE").unwrap());
        let base = PathBuf::from(std::env::var_os("PI_GPUI_TEST_BASE").unwrap());

        // Without setups: the folders 0.2.24 read, and nothing else.
        let directories = session_directories(&workspace);
        assert_eq!(directories, session_directories_0_2_24(&workspace));
        assert_eq!(directories, [base.join(encode_workspace(&workspace)), base]);

        // A setup adds its own folders after those.
        let work = home_directory().unwrap().join(".pi/work");
        set_setup_launches(vec![Launch {
            agent_dir: Some(work.clone()),
            ..Launch::default()
        }]);
        let with_setup = session_directories(&workspace);
        set_setup_launches(Vec::new());
        assert!(with_setup.starts_with(&directories), "{with_setup:?}");
        let own = session_directories_of(
            &workspace,
            &Launch {
                agent_dir: Some(work),
                ..Launch::default()
            },
        );
        assert!(own.iter().all(|directory| with_setup.contains(directory)));

        // PI_EXECUTABLE names the default pi, which gets only PATH from the app.
        if let Some(executable) = std::env::var_os("PI_EXECUTABLE") {
            let installation = crate::pi::check_installation(&Launch::default()).unwrap();
            assert_eq!(installation.executable, PathBuf::from(executable));
            let names: Vec<String> = installation
                .environment()
                .into_iter()
                .map(|(name, _)| name)
                .collect();
            assert_eq!(names, ["PATH"]);
        }
    }
}
