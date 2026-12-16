//! [INPUT]: 已校验的 Release、当前进程可执行路径与平台文件系统。
//! [OUTPUT]: 检测便携版/应用包目标、暂存更新文件、原子替换旧版本并重启新程序。
//! [POS]: 仅被 src/updater.rs 调用。Windows 便携版只替换程序与许可文件，不触碰 data 目录。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::pi::Version;

use super::release::{self, Release};

#[cfg(target_os = "macos")]
pub(super) const BUNDLE_ID: &str = "dev.iqpi.app";

/// Windows 便携包内允许随程序一并更新的白名单附加文件（不含 data/）。
#[cfg(target_os = "windows")]
pub(super) const PORTABLE_EXTRA_FILES: &[&str] = &[
    "LICENSE",
    "JetBrainsMono-OFL.txt",
    "THIRD_PARTY_LICENSES.txt",
];

#[cfg(target_os = "windows")]
pub(super) const STAGED_DIR_NAME: &str = ".iqpi.update";

#[cfg(target_os = "windows")]
pub(super) const BACKUP_EXE_NAME: &str = ".iqpi.exe.old";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum InstallTarget {
    /// Windows 便携版目录：`dir/iqpi.exe`，同级保留用户 `data/` 和自定义目录。
    #[cfg(target_os = "windows")]
    PortableWindows { dir: PathBuf, exe: PathBuf },
    /// macOS `.app` 或 Linux `iqpi.app/` 整包目录。
    #[cfg(not(target_os = "windows"))]
    Bundle(PathBuf),
}

impl InstallTarget {
    /// 检测当前进程是否属于可在线更新的发行版安装（开发构建返回 `None`）。
    pub(super) fn detect() -> Option<Self> {
        let exe = crate::platform::canonical(&std::env::current_exe().ok()?).ok()?;
        target_of(&exe)
    }

    /// 启动时清理上次更新因杀毒软件短暂占用而残留的 `.iqpi.exe.old`。
    pub(super) fn cleanup_stale_backup(&self) {
        #[cfg(target_os = "windows")]
        {
            let Self::PortableWindows { dir, .. } = self;
            let backup = dir.join(BACKUP_EXE_NAME);
            if backup.is_file() {
                let _ = std::fs::remove_file(&backup);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = self;
        }
    }
}

/// 判断给定可执行路径是否对应一个可更新的安装目标。
pub(super) fn target_of(executable: &Path) -> Option<InstallTarget> {
    #[cfg(target_os = "windows")]
    {
        let file_name = executable.file_name()?.to_str()?;
        if !file_name.eq_ignore_ascii_case("iqpi.exe") {
            return None;
        }
        if is_dev_build_path(executable) {
            return None;
        }
        let dir = executable.parent()?.to_path_buf();
        Some(InstallTarget::PortableWindows {
            dir,
            exe: executable.to_path_buf(),
        })
    }
    #[cfg(target_os = "macos")]
    {
        let contents = executable.parent()?.parent()?;
        let bundle = contents.parent()?;
        if contents.file_name()? != "Contents" || bundle.extension()? != "app" {
            return None;
        }
        let identifier = plist_value(&contents.join("Info.plist"), "CFBundleIdentifier").ok()?;
        (identifier == BUNDLE_ID).then(|| InstallTarget::Bundle(bundle.to_path_buf()))
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let bin = executable.parent()?;
        let prefix = bin.parent()?;
        (bin.file_name()? == "bin" && prefix.extension()? == "app")
            .then(|| InstallTarget::Bundle(prefix.to_path_buf()))
    }
}

/// 识别 Cargo 开发构建路径（`target/debug`、`target/release`、`target/<triple>/...`、`deps`）。
#[cfg(any(target_os = "windows", test))]
pub(super) fn is_dev_build_path(executable: &Path) -> bool {
    use std::path::Component;

    let parts: Vec<String> = executable
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    if parts.len() < 3 {
        return false;
    }
    let dirs = &parts[..parts.len() - 1];
    for (index, segment) in dirs.iter().enumerate() {
        if segment != "target" {
            continue;
        }
        let rest = &dirs[index + 1..];
        if rest
            .first()
            .is_some_and(|next| next == "debug" || next == "release")
        {
            return true;
        }
        if rest
            .get(1)
            .is_some_and(|next| next == "debug" || next == "release")
        {
            return true;
        }
    }
    false
}

/// 下载发行包、核验 SHA-256 与自报版本号，并暂存到应用同卷等待重启切换。
pub(super) fn stage(
    release: &Release,
    current: Version,
    target: &InstallTarget,
) -> Result<(), String> {
    let cache = crate::sessions::app_cache_directory()
        .ok_or(t!("update-no-home"))?
        .join("updates")
        .join(release.version.to_string());
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).map_err(|error| error.to_string())?;
    let archive = cache.join("update.archive");
    let result = (|| {
        release::download_to(&release.url, current, &archive)?;
        release::verify_archive_checksum(release, &archive, current)?;
        let unpacked = cache.join("unpacked");
        #[cfg(target_os = "windows")]
        {
            let InstallTarget::PortableWindows { dir, .. } = target;
            stage_windows_portable(release, dir, &archive, &unpacked)
        }
        #[cfg(target_os = "macos")]
        {
            let InstallTarget::Bundle(bundle) = target;
            stage_macos(release, bundle, &archive, &unpacked)
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            let InstallTarget::Bundle(bundle) = target;
            stage_linux(release, bundle, &archive, &unpacked)
        }
    })();
    let _ = std::fs::remove_dir_all(&cache);
    result
}

#[cfg(target_os = "windows")]
fn stage_windows_portable(
    release: &Release,
    dir: &Path,
    archive: &Path,
    unpacked: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(unpacked).map_err(|error| error.to_string())?;
    run(Command::new("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(unpacked))?;

    let root = if unpacked.join("iqpi").join("iqpi.exe").is_file() {
        unpacked.join("iqpi")
    } else if unpacked.join("iqpi.exe").is_file() {
        unpacked.to_path_buf()
    } else {
        return Err(t!("update-no-app-inside"));
    };
    let binary = root.join("iqpi.exe");
    verify_binary_version(&binary, release.version)?;

    let staged = dir.join(STAGED_DIR_NAME);
    let _ = std::fs::remove_dir_all(&staged);
    std::fs::create_dir_all(&staged).map_err(|error| {
        t!(
            "update-cannot-write-move",
            folder = dir.display().to_string(),
            error = error
        )
    })?;
    if let Err(error) = copy_portable_files(&root, &staged) {
        let _ = std::fs::remove_dir_all(&staged);
        return Err(t!(
            "update-cannot-write-move",
            folder = dir.display().to_string(),
            error = error
        ));
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn copy_portable_files(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::copy(from.join("iqpi.exe"), to.join("iqpi.exe"))?;
    for name in PORTABLE_EXTRA_FILES {
        let source = from.join(name);
        if source.is_file() {
            std::fs::copy(source, to.join(name))?;
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn stage_macos(
    release: &Release,
    bundle: &Path,
    archive: &Path,
    unpacked: &Path,
) -> Result<(), String> {
    run(Command::new("ditto")
        .arg("-x")
        .arg("-k")
        .arg(archive)
        .arg(unpacked))?;
    let app = std::fs::read_dir(unpacked)
        .map_err(|error| error.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|extension| extension == "app"))
        .ok_or(t!("update-no-app-inside"))?;

    let plist = app.join("Contents/Info.plist");
    let identifier = plist_value(&plist, "CFBundleIdentifier")?;
    let version = plist_value(&plist, "CFBundleShortVersionString")?;
    if identifier != BUNDLE_ID || Version::find_in(&version) != Some(release.version) {
        return Err(t!(
            "update-wrong-app",
            version = release.version,
            identifier = identifier,
            found = version
        ));
    }

    let staged = staged_bundle_path(bundle)?;
    let _ = std::fs::remove_dir_all(&staged);
    run(Command::new("ditto").arg(&app).arg(&staged)).map_err(|error| {
        t!(
            "update-cannot-write-move",
            folder = bundle
                .parent()
                .map_or_else(String::new, |parent| parent.display().to_string()),
            error = error
        )
    })?;
    Ok(())
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
fn stage_linux(
    release: &Release,
    bundle: &Path,
    archive: &Path,
    unpacked: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(unpacked).map_err(|error| error.to_string())?;
    run(Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(unpacked))?;
    let app = unpacked.join("iqpi.app");
    let binary = app.join("bin/iqpi");
    verify_binary_version(&binary, release.version)?;
    let staged = staged_bundle_path(bundle)?;
    let _ = std::fs::remove_dir_all(&staged);
    run(Command::new("cp").arg("-a").arg(&app).arg(&staged)).map_err(|error| {
        t!(
            "update-cannot-write",
            folder = bundle
                .parent()
                .map_or_else(String::new, |parent| parent.display().to_string()),
            error = error
        )
    })?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn verify_binary_version(binary: &Path, expected: Version) -> Result<(), String> {
    let mut command = Command::new(binary);
    command.arg("--version");
    crate::platform::hide_console(&mut command);
    let output = command
        .output()
        .map_err(|error| t!("update-app-does-not-run", error = error))?;
    if !output.status.success() {
        return Err(t!(
            "update-app-does-not-run",
            error = String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let reported = String::from_utf8_lossy(&output.stdout);
    let trimmed = reported.trim();
    if !trimmed.to_ascii_lowercase().starts_with("iqpi ")
        || Version::find_in(trimmed) != Some(expected)
    {
        return Err(t!(
            "update-wrong-version",
            version = expected,
            found = trimmed
        ));
    }
    Ok(())
}

/// 生成并拉起独立替换与重启脚本；调用方在返回 `Ok(())` 后立即退出当前进程。
pub(super) fn apply_and_relaunch(target: &InstallTarget) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let InstallTarget::PortableWindows { dir, exe } = target;
        let staged = dir.join(STAGED_DIR_NAME);
        if !staged.join("iqpi.exe").is_file() {
            return Err(t!("update-download-gone"));
        }
        let old = dir.join(BACKUP_EXE_NAME);
        let script = build_windows_swap_script(std::process::id(), dir, exe, &staged, &old, true);
        run_powershell(&script).map_err(|error| t!("update-could-not-restart", error = error))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let InstallTarget::Bundle(bundle) = target;
        let old = swap_in_staged_bundle(bundle)?;
        let cleanup = format!("rm -rf {}; ", shell_quote(&old));
        relaunch_after_exit(Some(target), cleanup)
    }
}

/// 仅重启当前程序（不替换文件）。
pub(super) fn relaunch_only(target: Option<&InstallTarget>) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let launch = match target {
            Some(InstallTarget::PortableWindows { exe, .. }) => exe.clone(),
            None => std::env::current_exe()
                .map_err(|error| t!("update-app-not-found", error = error))?,
        };
        let work_dir = launch
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(std::env::temp_dir);
        let script = format!(
            "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; \
             Start-Process -FilePath {launch} -WorkingDirectory {work_dir}",
            pid = std::process::id(),
            launch = powershell_quote(&launch),
            work_dir = powershell_quote(&work_dir),
        );
        run_powershell(&script).map_err(|error| t!("update-could-not-relaunch", error = error))
    }
    #[cfg(not(target_os = "windows"))]
    {
        relaunch_after_exit(target, String::new())
    }
}

/// Windows 便携版替换脚本：等待旧进程退出 → 移走旧 `iqpi.exe` → 移入新 `iqpi.exe`（失败回滚）→
/// 同步许可文件 → 删除 `.iqpi.update` 与旧备份 → 启动新版。绝不触碰 `data/` 与同级用户目录。
#[cfg(target_os = "windows")]
pub(super) fn build_windows_swap_script(
    pid: u32,
    dir: &Path,
    exe: &Path,
    staged: &Path,
    old: &Path,
    relaunch: bool,
) -> String {
    let staged_exe = staged.join("iqpi.exe");
    let launch_cmd = if relaunch {
        format!(
            "Start-Process -FilePath {exe} -WorkingDirectory {dir}; ",
            exe = powershell_quote(exe),
            dir = powershell_quote(dir),
        )
    } else {
        String::new()
    };
    format!(
        "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; \
         Remove-Item -LiteralPath {old} -Force -ErrorAction SilentlyContinue; \
         $moved = $false; \
         foreach ($attempt in 1..24) {{ \
           try {{ Move-Item -LiteralPath {exe} -Destination {old} -ErrorAction Stop; \
                 $moved = $true; break }} \
           catch {{ Start-Sleep -Milliseconds 250 }} }}; \
         $installed = $false; \
         if ($moved) {{ \
           try {{ Move-Item -LiteralPath {staged_exe} -Destination {exe} -ErrorAction Stop; \
                 $installed = $true }} \
           catch {{ Move-Item -LiteralPath {old} -Destination {exe} -ErrorAction SilentlyContinue }} }}; \
         if ($installed) {{ \
           foreach ($name in @('LICENSE','JetBrainsMono-OFL.txt','THIRD_PARTY_LICENSES.txt')) {{ \
             $src = Join-Path {staged} $name; \
             if (Test-Path -LiteralPath $src -PathType Leaf) {{ \
               Move-Item -LiteralPath $src -Destination (Join-Path {dir} $name) -Force -ErrorAction SilentlyContinue }} }}; \
           Remove-Item -LiteralPath {staged} -Recurse -Force -ErrorAction SilentlyContinue }}; \
         {launch_cmd}\
         Start-Sleep -Milliseconds 1000; \
         Remove-Item -LiteralPath {old} -Force -ErrorAction SilentlyContinue",
        pid = pid,
        old = powershell_quote(old),
        exe = powershell_quote(exe),
        staged_exe = powershell_quote(&staged_exe),
        staged = powershell_quote(staged),
        dir = powershell_quote(dir),
        launch_cmd = launch_cmd,
    )
}

#[cfg(not(target_os = "windows"))]
fn swap_in_staged_bundle(bundle: &Path) -> Result<PathBuf, String> {
    let staged = staged_bundle_path(bundle)?;
    if !staged.is_dir() {
        return Err(t!("update-download-gone"));
    }
    let old = bundle.with_file_name(format!(
        ".{}.old",
        bundle
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("app")
    ));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(bundle, &old).map_err(|error| t!("update-could-not-replace", error = error))?;
    if let Err(error) = std::fs::rename(&staged, bundle) {
        let _ = std::fs::rename(&old, bundle);
        return Err(t!("update-could-not-install", error = error));
    }
    Ok(old)
}

#[cfg(not(target_os = "windows"))]
fn staged_bundle_path(bundle: &Path) -> Result<PathBuf, String> {
    let name = bundle
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(t!("update-app-has-no-name"))?;
    Ok(bundle.with_file_name(format!(".{name}.update")))
}

#[cfg(not(target_os = "windows"))]
fn relaunch_after_exit(target: Option<&InstallTarget>, cleanup: String) -> Result<(), String> {
    let launch = match target {
        Some(InstallTarget::Bundle(bundle)) if cfg!(target_os = "macos") => {
            format!("open {}", shell_quote(bundle))
        }
        Some(InstallTarget::Bundle(bundle)) => {
            format!("exec {}", shell_quote(&bundle.join("bin/iqpi")))
        }
        None => {
            let executable = std::env::current_exe()
                .map_err(|error| t!("update-app-not-found", error = error))?;
            format!("exec {}", shell_quote(&executable))
        }
    };
    let script = format!(
        "while kill -0 {pid} 2>/dev/null; do sleep 0.1; done; {cleanup}{launch}",
        pid = std::process::id(),
    );
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| t!("update-could-not-relaunch", error = error))
}

#[cfg(target_os = "macos")]
fn plist_value(plist: &Path, key: &str) -> Result<String, String> {
    let output = Command::new("plutil")
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(plist)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(t!("update-missing-key", key = key));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run(command: &mut Command) -> Result<(), String> {
    crate::platform::hide_console(command);
    let output = command.output().map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

#[cfg(target_os = "windows")]
fn powershell_quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "''"))
}

#[cfg(target_os = "windows")]
fn run_powershell(script: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    use std::process::Stdio;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            script,
        ])
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(drop)
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "windows"))]
fn shell_quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', r"'\''"))
}
