//! [INPUT]: Windows x64 上的显式安装请求、锁定的 Pi 依赖和 Node 官方校验值。
//! [OUTPUT]: 校验、暂存并安装用户级 Pi。给终端和 iqpi 提供同一个 pi.cmd。
//! [POS]: 仅缺少 Pi 时进入。安装文件独立于用户的账户、配置、插件和会话。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use base64::Engine;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use winreg::{RegKey, enums::*, types::ToRegValue};

use super::{Launch, command, discover, run_captured};

pub(crate) const PI_VERSION: &str = "1.10.0";
const PACKAGE: &str = include_str!("../../resources/windows/pi-package.json");
const LOCK: &str = include_str!("../../resources/windows/pi-package-lock.json");
const NODE: &str = "v24.24.0/node-v24.24.0-win-x64.zip";
const NODE_HASH: &str = "97cde0e6f2bfc44422cdb37ea507ca06f257b8bd70852ee532d44684e46561fc";
const KIT_HASH: &str = "c7fd82874afd5a247033bd30442fe7d41cabba6ce82f7bfec1758214e5479453";
const OFFICIAL: &str = "https://registry.npmjs.org/";
const MIRROR: &str = "https://registry.npmmirror.com/";

// 版本文件由 Pi 原生 update --self 切换。只允许数字版本进入路径。
const LAUNCHER: &str = r#"@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "PI_MANAGED_INSTALL_ROOT=%~dp0..\install"
set "PATH=%~dp0..\node;%PATH%"
set "PI_RELEASE="
set /p PI_RELEASE=<"%PI_MANAGED_INSTALL_ROOT%\current-version"
set PI_RELEASE | "%SystemRoot%\System32\findstr.exe" /r /x /c:"PI_RELEASE=[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*" >nul || exit /b 1
"%~dp0..\node\node.exe" "%PI_MANAGED_INSTALL_ROOT%\releases\%PI_RELEASE%\node_modules\@earendil-works\pi-coding-agent\dist\bundle\cli.js" %*
"#;

#[derive(Clone)]
pub(crate) enum Source {
    Official,
    Mirror,
    Offline(PathBuf),
}

#[derive(Clone, Copy)]
pub(crate) enum Phase {
    Download(u64),
    Check,
    Install,
    Verify,
}

fn target() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("Programs/Pi"))
}

// 在已打开的窗口内也能发现刚安装、还没进入本进程 PATH 的 Pi。
pub(super) fn installed_launcher() -> Option<PathBuf> {
    [
        Launch::default()
            .agent_directory()
            .map(|p| p.join("bin/pi.cmd")),
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("npm/pi.cmd")),
        target().map(|p| p.join("bin/pi.cmd")),
    ]
    .into_iter()
    .flatten()
    .find(|file| file.is_absolute() && file.is_file())
}

struct Stage(PathBuf);

impl Stage {
    fn create(parent: &Path) -> io::Result<Self> {
        fs::create_dir_all(parent)?;
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = parent.join(format!(".pi-{}-{nonce}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        // 只清理由 create 独占创建的临时目录。成功后程序已原子移出。
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn verified(file: &Path, expected: &str) -> bool {
    let Ok(mut input) = File::open(file) else {
        return false;
    };
    let mut hash = Sha256::new();
    io::copy(&mut input, &mut hash).is_ok() && format!("{:x}", hash.finalize()) == expected
}

fn isolated_command(exe: &Path, dir: &Path) -> Command {
    let mut cmd = command(exe);
    cmd.current_dir(dir).env_clear();
    // 不继承 NODE_OPTIONS、npm 用户配置、包源凭据或全局安装前缀。
    for key in [
        "SystemRoot",
        "WINDIR",
        "COMSPEC",
        "PATHEXT",
        "OS",
        "SYSTEMDRIVE",
        "TEMP",
        "TMP",
        "NUMBER_OF_PROCESSORS",
        "PROCESSOR_ARCHITECTURE",
        "HTTPS_PROXY",
        "HTTP_PROXY",
        "NO_PROXY",
    ] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    for key in ["USERPROFILE", "HOME", "APPDATA", "LOCALAPPDATA"] {
        cmd.env(key, dir);
    }
    cmd
}

fn system_command(name: &str, dir: &Path) -> Result<Command, String> {
    let system = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| t!("setup-system-tools"))?
        .join("System32");
    let exe = system.join(name);
    if !exe.is_file() {
        return Err(t!("setup-system-tools"));
    }
    let mut cmd = isolated_command(&exe, dir);
    cmd.env("PATH", system);
    Ok(cmd)
}

fn success(command: &mut Command, timeout: u64) -> bool {
    run_captured(command, Duration::from_secs(timeout)).is_ok_and(|result| result.status.success())
}

fn unpack(file: &str, output: &Path, dir: &Path, strip: bool) -> Result<(), String> {
    fs::create_dir_all(output).map_err(|_| t!("setup-install-io"))?;
    let mut tar = system_command("tar.exe", dir)?;
    tar.args(["-xf", file, "-C"]).arg(output);
    if strip {
        tar.args(["--strip-components", "1"]);
    }
    success(&mut tar, 120)
        .then_some(())
        .ok_or_else(|| t!("setup-unpack-failed"))
}

fn fetch(
    source: &Source,
    dir: &Path,
    progress: &impl Fn(Phase),
    cancel: &AtomicBool,
) -> Result<(), String> {
    match source {
        Source::Offline(path) => {
            progress(Phase::Check);
            // 在私有暂存区完成整包验证，再交给系统解压。绝不直接解压用户选择的文件。
            let copy = dir.join("kit.zip");
            let mut input = File::open(path)
                .map_err(|_| t!("setup-kit-invalid"))?
                .take(70_000_000);
            let mut output = File::create(&copy).map_err(|_| t!("setup-install-io"))?;
            io::copy(&mut input, &mut output).map_err(|_| t!("setup-install-io"))?;
            drop(output);
            if !verified(&copy, KIT_HASH) {
                return Err(t!("setup-kit-invalid"));
            }
            unpack("kit.zip", dir, dir, false)?;
        }
        Source::Official | Source::Mirror => {
            progress(Phase::Download(0));
            let url = match source {
                Source::Mirror => format!("https://npmmirror.com/mirrors/node/{NODE}"),
                _ => format!("https://nodejs.org/dist/{NODE}"),
            };
            let mut curl = system_command("curl.exe", dir)?;
            curl.args([
                "-q",
                "-fsSL",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-redirs",
                "5",
                "--connect-timeout",
                "12",
                "--max-time",
                "180",
                "--speed-limit",
                "4096",
                "--speed-time",
                "25",
                "--retry",
                "1",
                "--retry-all-errors",
                "--retry-delay",
                "1",
                "--max-filesize",
                "45000000",
                "--output",
                "node.zip",
                "--",
                &url,
            ]);
            let mut last = Instant::now();
            let mut reported = 0;
            let zip = dir.join("node.zip");
            let download = super::process::capture_bounded(
                &mut curl,
                Duration::from_secs(300),
                None,
                0,
                || {
                    if last.elapsed() >= Duration::from_millis(250) {
                        last = Instant::now();
                        // 大小对应上方固定版本的 Node 压缩包。校验通过才进入下一步。
                        let percent = fs::metadata(&zip)
                            .map_or(0, |meta| (meta.len() * 100 / 37_858_374).min(99));
                        if percent != reported {
                            progress(Phase::Download(percent));
                            reported = percent;
                        }
                    }
                    cancel.load(Ordering::Relaxed)
                },
            );
            if !download.is_ok_and(|out| out.status.success()) {
                return Err(t!("setup-download-failed"));
            }
            progress(Phase::Check);
        }
    }
    if !verified(&dir.join("node.zip"), NODE_HASH) {
        return Err(t!("setup-node-invalid"));
    }
    Ok(())
}

fn lock_for(source: &Source) -> Option<Value> {
    let mut lock: Value = serde_json::from_str(LOCK).ok()?;
    if lock["version"] != PI_VERSION {
        return None;
    }
    for (key, pkg) in lock["packages"].as_object_mut()? {
        if key.is_empty() {
            continue;
        }
        let path = pkg["resolved"].as_str()?.strip_prefix(OFFICIAL)?;
        let hash = pkg["integrity"].as_str()?.strip_prefix("sha512-")?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(hash)
            .ok()?;
        if bytes.len() != 64 || !path.ends_with(".tgz") || path.contains("..") {
            return None;
        }
        pkg["resolved"] = match source {
            Source::Official => continue,
            Source::Mirror => format!("{MIRROR}{path}"),
            Source::Offline(_) => {
                let key: String = bytes[..16]
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect();
                format!("file:../../../../files/{key}.tgz")
            }
        }
        .into();
    }
    Some(lock)
}

fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<(), String> {
    fs::write(path, bytes).map_err(|_| t!("setup-install-io"))
}

fn install_packages(
    dir: &Path,
    runtime: &Path,
    source: &Source,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let node = runtime.join("node");
    unpack("node.zip", &node, dir, true)?;
    let release = runtime.join("install/releases").join(PI_VERSION);
    let lock = lock_for(source).ok_or_else(|| t!("setup-install-io"))?;
    fs::create_dir_all(&release).map_err(|_| t!("setup-install-io"))?;
    write(&release.join("package.json"), PACKAGE)?;
    write(&release.join("package-lock.json"), lock.to_string())?;
    let mut npm = isolated_command(&node.join("node.exe"), dir);
    npm.current_dir(&release)
        .env("PATH", &node)
        .env("NPM_CONFIG_USERCONFIG", dir.join("user.npmrc"))
        .env("NPM_CONFIG_GLOBALCONFIG", dir.join("global.npmrc"))
        .arg(node.join("node_modules/npm/bin/npm-cli.js"))
        .args([
            "ci",
            "--ignore-scripts",
            "--omit=dev",
            "--include=optional",
            "--no-audit",
            "--no-fund",
            "--no-update-notifier",
            "--fetch-retries=1",
            "--fetch-timeout=45000",
            "--replace-registry-host=never",
            "--cache",
        ])
        .arg(dir.join("cache"));
    match source {
        Source::Offline(_) => {
            npm.arg("--offline");
        }
        Source::Mirror => {
            npm.args(["--registry", MIRROR]);
        }
        Source::Official => {
            npm.args(["--registry", OFFICIAL]);
        }
    }
    if cancel.load(Ordering::Relaxed)
        || !super::process::capture_bounded(&mut npm, Duration::from_secs(420), None, 0, || {
            cancel.load(Ordering::Relaxed)
        })
        .is_ok_and(|out| out.status.success())
    {
        return Err(t!("setup-packages-failed"));
    }
    // 文件路径只在离线安装时存在。后续由 Pi 自己的更新器使用官方清单。
    write(&release.join("package-lock.json"), LOCK)
}

fn prepare(
    stage: &Stage,
    dest: &Path,
    source: &Source,
    progress: &impl Fn(Phase),
    cancel: &AtomicBool,
) -> Result<PathBuf, String> {
    let dir = &stage.0;
    let runtime = dir.join("runtime");
    fetch(source, dir, progress, cancel)?;
    progress(Phase::Install);
    install_packages(dir, &runtime, source, cancel)?;
    progress(Phase::Verify);
    let bin = runtime.join("bin");
    fs::create_dir(&bin).map_err(|_| t!("setup-install-io"))?;
    let entry = bin.join("pi.cmd");
    write(&entry, LAUNCHER.replace('\n', "\r\n"))?;
    let install = runtime.join("install");
    write(&install.join("current-version"), format!("{PI_VERSION}\n"))?;
    write(
        &install.join("managed-install.json"),
        json!({
            "kind":"pi-managed-install", "schemaVersion":1, "layout":"releases-v1",
            "entrypoint":{"type":"script","path":dest.join("bin/pi.cmd")}
        })
        .to_string(),
    )?;
    let mut test = isolated_command(&entry, dir);
    let checked = run_captured(
        test.arg("--version").env("PI_OFFLINE", "1"),
        Duration::from_secs(30),
    );
    if !checked.is_ok_and(|out| {
        out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == PI_VERSION
    }) {
        return Err(t!("setup-verify-failed"));
    }
    Ok(runtime)
}

fn extended_path(old: &OsStr, bin: &Path) -> Option<OsString> {
    if std::env::split_paths(old).any(|path| path.as_os_str().eq_ignore_ascii_case(bin.as_os_str()))
    {
        return None;
    }
    let mut new = old.to_os_string();
    if !new.is_empty() && !old.to_string_lossy().ends_with(';') {
        new.push(";");
    }
    new.push(bin);
    Some(new)
}

fn register_bin(bin: &Path) -> io::Result<()> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
    };
    use windows::core::w;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu.open_subkey_with_flags("Environment", KEY_READ | KEY_SET_VALUE)?;
    let old = match key.get_raw_value("Path") {
        Ok(value) if matches!(value.vtype, REG_SZ | REG_EXPAND_SZ) => value,
        Ok(_) => return Err(io::ErrorKind::InvalidData.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => OsString::new().to_reg_value(),
        Err(error) => return Err(error),
    };
    let value = <OsString as winreg::types::FromRegValue>::from_reg_value(&old)?;
    let Some(next) = extended_path(&value, bin) else {
        return Ok(());
    };
    let mut next = next.to_reg_value();
    next.vtype = old.vtype;
    key.set_raw_value("Path", &next)?;
    // Windows 约定广播 Environment 字符串。静态宽字符串在调用期间始终有效。
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("Environment").as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            250,
            None,
        );
    }
    Ok(())
}

pub(crate) fn install(
    source: Source,
    cancel: &AtomicBool,
    progress: impl Fn(Phase),
) -> Result<Option<String>, String> {
    if discover().is_some() || std::env::var_os("PI_EXECUTABLE").is_some() {
        return Ok(None);
    }
    let dest = target().ok_or_else(|| t!("setup-install-io"))?;
    if dest.exists() || dest.to_string_lossy().contains([';', '%']) {
        return Err(t!("setup-install-conflict"));
    }
    let parent = dest.parent().ok_or_else(|| t!("setup-install-io"))?;
    let stage = Stage::create(parent).map_err(|_| t!("setup-install-io"))?;
    let runtime = prepare(&stage, &dest, &source, &progress, cancel)?;
    if cancel.load(Ordering::Relaxed) || discover().is_some() {
        return Ok(None);
    }
    if dest.exists() {
        return Err(t!("setup-install-conflict"));
    }
    fs::rename(&runtime, &dest).map_err(|_| t!("setup-install-io"))?;
    Ok(register_bin(&dest.join("bin"))
        .err()
        .map(|_| t!("setup-path-failed", path = dest.join("bin").display())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_source_pins_the_same_release_and_package_hashes() {
        let official = lock_for(&Source::Official).unwrap();
        let package: Value = serde_json::from_str(PACKAGE).unwrap();
        assert_eq!(
            package["dependencies"][super::super::capabilities::PACKAGE],
            PI_VERSION
        );
        let mirror = lock_for(&Source::Mirror).unwrap();
        let local = lock_for(&Source::Offline("ignored".into())).unwrap();
        let entries = official["packages"].as_object().unwrap();
        assert!(entries.len() > 1);
        for (name, entry) in entries.iter().filter(|(name, _)| !name.is_empty()) {
            let other = &mirror["packages"][name];
            let offline = &local["packages"][name];
            assert_eq!(entry["integrity"], other["integrity"]);
            assert_eq!(entry["integrity"], offline["integrity"]);
            assert!(other["resolved"].as_str().unwrap().starts_with(MIRROR));
            let path = offline["resolved"]
                .as_str()
                .unwrap()
                .strip_prefix("file:../../../../files/")
                .unwrap();
            assert_eq!(path.len(), 36);
            assert!(path[..32].bytes().all(|b| b.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn user_path_is_appended_once_without_expanding_or_dropping_entries() {
        let bin = Path::new(r"D:\我的应用\Pi\bin");
        let old = OsStr::new(r"%USERPROFILE%\bin;C:\Program Files\tools;");
        let next = extended_path(old, bin).unwrap();
        assert_eq!(
            next,
            OsStr::new(r"%USERPROFILE%\bin;C:\Program Files\tools;D:\我的应用\Pi\bin")
        );
        assert!(extended_path(&next, Path::new(r"d:\我的应用\pi\BIN")).is_none());
    }

    #[test]
    fn an_unknown_archive_never_reaches_the_extractor() {
        let stage = Stage::create(&std::env::temp_dir()).unwrap();
        let file = stage.0.join("untrusted.zip");
        fs::write(&file, b"wrong contents").unwrap();
        assert!(
            fetch(
                &Source::Offline(file),
                &stage.0,
                &|_| {},
                &AtomicBool::new(false)
            )
            .is_err()
        );
        assert!(!stage.0.join("node.zip").exists());
    }

    // 只在指定的测试目录安装到暂存区。绝不写注册表或替换用户文件。
    #[test]
    #[ignore = "requires a verified offline kit or explicit network source"]
    fn stage_a_real_pi_and_check_its_rpc() {
        let source = match std::env::var("IQPI_TEST_PI_SOURCE").unwrap().as_str() {
            "official" => Source::Official,
            "mirror" => Source::Mirror,
            kit => Source::Offline(kit.into()),
        };
        let parent = std::env::temp_dir().join("iqpi 临时安装验证");
        let stage = Stage::create(&parent).unwrap();
        let dest = stage.0.join("Pi");
        let runtime = prepare(&stage, &dest, &source, &|_| {}, &AtomicBool::new(false)).unwrap();
        fs::rename(runtime, &dest).unwrap();
        let dir = stage.0.join("test-agent");
        fs::create_dir(&dir).unwrap();
        let launch = Launch {
            executable: Some(dest.join("bin/pi.cmd")),
            agent_dir: Some(dir.clone()),
            env: vec![("PI_OFFLINE".into(), "1".into())],
            ..Default::default()
        };
        let pi = super::super::check_installation(&launch).unwrap();
        assert_eq!(pi.version.to_string(), PI_VERSION);
        assert!(pi.capabilities.manifest.is_some());
        assert!(super::super::profile::probe(&pi, &dir).is_some());
        assert!(!dir.join("sessions").exists());
    }
}
