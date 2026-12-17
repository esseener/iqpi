//! [INPUT]: Pi 可执行路径、环境变量与安装根目录。
//! [OUTPUT]: 解析 Windows npm/托管 `.cmd` 包装脚本为直连 `node.exe <cli.js>` 参数并合并 PATH。
//! [POS]: `src/pi/` 的启动加速子模块；识别不匹配或存在自定义逻辑时无条件回退原包装执行，不改变任何环境或权限。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DirectNodeShim {
    pub node: PathBuf,
    pub script: PathBuf,
    pub extra_env: Vec<(&'static str, OsString)>,
    pub extra_path_dir: Option<PathBuf>,
}

#[cfg(any(target_os = "windows", test))]
fn is_valid_semver(version: &str) -> bool {
    let mut parts = version.split('.');
    let Some(a) = parts.next() else {
        return false;
    };
    let Some(b) = parts.next() else {
        return false;
    };
    let Some(c) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && ![a, b, c].into_iter().any(str::is_empty)
        && [a, b, c]
            .into_iter()
            .all(|seg| seg.bytes().all(|byte| byte.is_ascii_digit()))
}

#[cfg(any(target_os = "windows", test))]
fn join_relative_components(base: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.contains(['%', '"', ':', '\0']) {
        return None;
    }
    let mut out = base.to_path_buf();
    let mut count = 0usize;
    for part in rel.split(['\\', '/']) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            return None;
        }
        out.push(part);
        count += 1;
    }
    (count > 0).then_some(out)
}

#[cfg(any(target_os = "windows", test))]
fn is_allowed_npm_line(raw_line: &str) -> bool {
    let stripped = raw_line.trim().trim_start_matches('@').trim();
    if stripped.is_empty() {
        return true;
    }
    let lower = stripped.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "echo off"
            | "goto start"
            | ":find_dp0"
            | "set dp0=%~dp0"
            | "set \"dp0=%~dp0\""
            | "exit /b"
            | ":start"
            | "setlocal"
            | "call :find_dp0"
            | "if exist \"%dp0%\\node.exe\" ("
            | "set \"_prog=%dp0%\\node.exe\""
            | "set _prog=%dp0%\\node.exe"
            | ") else ("
            | "set \"_prog=node\""
            | "set _prog=node"
            | "set pathext=%pathext:;.js;=;%"
            | "set \"pathext=%pathext:;.js;=;%\""
            | ")"
    ) {
        return true;
    }
    extract_npm_script_rel_from_line(stripped).is_some()
}

#[cfg(any(target_os = "windows", test))]
fn is_exact_managed_launcher(contents: &str) -> bool {
    const EXPECTED: &[&str] = &[
        "@echo off",
        "setlocal EnableExtensions DisableDelayedExpansion",
        "set \"PI_MANAGED_INSTALL_ROOT=%~dp0..\\install\"",
        "set \"PATH=%~dp0..\\node;%PATH%\"",
        "set \"PI_RELEASE=\"",
        "set /p PI_RELEASE=<\"%PI_MANAGED_INSTALL_ROOT%\\current-version\"",
        "set PI_RELEASE | \"%SystemRoot%\\System32\\findstr.exe\" /r /x /c:\"PI_RELEASE=[0-9][0-9]*\\.[0-9][0-9]*\\.[0-9][0-9]*\" >nul || exit /b 1",
        "\"%~dp0..\\node\\node.exe\" \"%PI_MANAGED_INSTALL_ROOT%\\releases\\%PI_RELEASE%\\node_modules\\@earendil-works\\pi-coding-agent\\dist\\bundle\\cli.js\" %*",
    ];
    let actual: Vec<&str> = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    actual.as_slice() == EXPECTED
}

#[cfg(any(target_os = "windows", test))]
fn extract_npm_script_rel_from_line(raw_line: &str) -> Option<&str> {
    let line = raw_line.trim().trim_start_matches('@').trim();
    let lower = line.to_ascii_lowercase();
    let prog_idx = lower.find("\"%_prog%\"")?;
    let prefix = lower[..prog_idx].trim();
    if !(prefix.is_empty() || prefix == "endlocal & goto #_undefined_# 2>nul || title %comspec% &")
    {
        return None;
    }
    let after_prog = line[prog_idx + "\"%_prog%\"".len()..].trim_start();
    let after_prefix = after_prog
        .strip_prefix("\"%dp0%\\")
        .or_else(|| after_prog.strip_prefix("\"%dp0%/"))?;
    let end_quote = after_prefix.find('"')?;
    let rel = &after_prefix[..end_quote];
    let tail = after_prefix[end_quote + 1..].trim();
    if tail == "%*" {
        let rel_lower = rel.to_ascii_lowercase();
        if rel_lower.ends_with(".js") || rel_lower.ends_with(".mjs") || rel_lower.ends_with(".cjs")
        {
            return Some(rel);
        }
    }
    None
}

#[cfg(any(target_os = "windows", test))]
fn extract_unique_npm_script_rel(contents: &str) -> Option<&str> {
    let mut found = None;
    for line in contents.lines() {
        if let Some(rel) = extract_npm_script_rel_from_line(line) {
            if found.is_some() {
                return None;
            }
            found = Some(rel);
        }
    }
    found
}

/// 纯函数解析标准 npm `.cmd` 或 iqpi 托管 `pi.cmd`；不满足严格白名单特征时返回 `None` 安全回退。
#[cfg(any(target_os = "windows", test))]
pub(super) fn parse_windows_shim(
    executable: &Path,
    contents: &str,
    resolve_fallback_node: impl FnOnce() -> Option<PathBuf>,
) -> Option<DirectNodeShim> {
    let ext = executable.extension()?.to_str()?;
    if !(ext.eq_ignore_ascii_case("cmd") || ext.eq_ignore_ascii_case("bat")) {
        return None;
    }
    if contents.len() > 8192 {
        return None;
    }
    let dir = executable.parent()?;

    // 情况 A：严格匹配 iqpi 自建托管版 `bin/pi.cmd`（任何自定义环境变量或改动均回退原脚本）
    if is_exact_managed_launcher(contents) {
        let runtime_dir = dir.parent()?;
        let install_root = runtime_dir.join("install");
        let version_raw = std::fs::read_to_string(install_root.join("current-version")).ok()?;
        let version = version_raw.trim();
        if !is_valid_semver(version) {
            return None;
        }
        let node_dir = runtime_dir.join("node");
        let node = node_dir.join("node.exe");
        let script = install_root
            .join("releases")
            .join(version)
            .join("node_modules")
            .join("@earendil-works")
            .join("pi-coding-agent")
            .join("dist")
            .join("bundle")
            .join("cli.js");
        if !(node.is_file() && script.is_file()) {
            return None;
        }
        return Some(DirectNodeShim {
            node,
            script,
            extra_env: vec![("PI_MANAGED_INSTALL_ROOT", install_root.into_os_string())],
            extra_path_dir: Some(node_dir),
        });
    }

    // 情况 B：npm 标准生成的 `pi.CMD`（整文件逐行严格白名单）
    let lower = contents.to_ascii_lowercase();
    if !(lower.contains("dp0=%~dp0") && lower.contains("if exist \"%dp0%\\node.exe\"")) {
        return None;
    }
    if !contents.lines().all(is_allowed_npm_line) {
        return None;
    }
    let rel = extract_unique_npm_script_rel(contents)?;
    let script = join_relative_components(dir, rel)?;
    if !script.is_file() {
        return None;
    }
    let beside = dir.join("node.exe");
    let node = if beside.is_file() {
        beside
    } else {
        resolve_fallback_node().filter(|path| path.is_file())?
    };
    Some(DirectNodeShim {
        node,
        script,
        extra_env: Vec::new(),
        extra_path_dir: None,
    })
}

/// 仅在 Windows 解析真实文件大小 `<= 8 KiB` 的 `.cmd`/`.bat` 入口；非 Windows 直接返回 `None`。
pub(super) fn resolve(
    executable: &Path,
    remembered_node_dir: Option<PathBuf>,
    fallback_node: impl FnOnce() -> Option<PathBuf>,
) -> Option<DirectNodeShim> {
    #[cfg(target_os = "windows")]
    {
        let meta = std::fs::metadata(executable).ok()?;
        if !meta.is_file() || meta.len() > 8192 {
            return None;
        }
        let contents = std::fs::read_to_string(executable).ok()?;
        parse_windows_shim(executable, &contents, || {
            remembered_node_dir
                .map(|dir| dir.join("node.exe"))
                .filter(|path| path.is_file())
                .or_else(fallback_node)
        })
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (executable, remembered_node_dir, fallback_node);
        None
    }
}

/// 将必需目录幂等前置到 PATH，不引入重复项。
pub(super) fn prepend_path(existing: Option<&OsStr>, dir: &Path) -> OsString {
    let mut dirs = Vec::new();
    dirs.push(dir.to_path_buf());
    if let Some(raw) = existing {
        for item in std::env::split_paths(raw) {
            let duplicate = if cfg!(windows) {
                item.as_os_str().eq_ignore_ascii_case(dir.as_os_str())
            } else {
                item == dir
            };
            if !duplicate {
                dirs.push(item);
            }
        }
    }
    std::env::join_paths(dirs).unwrap_or_default()
}

/// 构造无控制台子进程命令：命中标准/托管 `.cmd` 包装时直连 `node` 并合并环境，否则保留原始调用路径。
pub(super) fn build_command(
    executable: &Path,
    remembered_node_dir: Option<PathBuf>,
    fallback_node: impl FnOnce() -> Option<PathBuf>,
    mut envs: Vec<(String, OsString)>,
) -> Command {
    let resolved = resolve(executable, remembered_node_dir, fallback_node);
    let mut command = match &resolved {
        Some(shim) => {
            let mut cmd = Command::new(&shim.node);
            cmd.arg(&shim.script);
            cmd
        }
        None => Command::new(executable),
    };
    crate::platform::hide_console(&mut command);

    if let Some(shim) = resolved {
        if let Some(dir) = shim.extra_path_dir {
            if let Some((_, value)) = envs
                .iter_mut()
                .find(|(name, _)| name.eq_ignore_ascii_case("PATH"))
            {
                *value = prepend_path(Some(value.as_os_str()), &dir);
            } else {
                let inherited = std::env::var_os("PATH");
                envs.push(("PATH".to_string(), prepend_path(inherited.as_deref(), &dir)));
            }
        }
        for (extra_key, extra_val) in shim.extra_env {
            if !envs
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(extra_key))
            {
                envs.push((extra_key.to_string(), extra_val));
            }
        }
    }
    for (name, value) in envs {
        command.env(name, value);
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "iqpi-shim-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    const NPM_SHIM: &str = r#"@ECHO off
GOTO start
:find_dp0
SET dp0=%~dp0
EXIT /b
:start
SETLOCAL
CALL :find_dp0

IF EXIST "%dp0%\node.exe" (
  SET "_prog=%dp0%\node.exe"
) ELSE (
  SET "_prog=node"
  SET PATHEXT=%PATHEXT:;.JS;=;%
)

endLocal & goto #_undefined_# 2>NUL || title %COMSPEC% & "%_prog%"  "%dp0%\node_modules\@earendil-works\pi-coding-agent\dist\bundle\cli.js" %*
"#;

    #[test]
    fn parses_standard_npm_shim_with_sibling_or_fallback_node() {
        let root = temp_dir("npm");
        let shim = root.join("pi.CMD");
        let script = root
            .join("node_modules")
            .join("@earendil-works")
            .join("pi-coding-agent")
            .join("dist")
            .join("bundle")
            .join("cli.js");
        fs::create_dir_all(script.parent().unwrap()).unwrap();
        fs::write(&script, "// cli").unwrap();
        fs::write(&shim, NPM_SHIM).unwrap();

        let fallback = root.join("fallback-node.exe");
        fs::write(&fallback, "node").unwrap();

        let via_fallback =
            parse_windows_shim(&shim, NPM_SHIM, || Some(fallback.clone())).expect("fallback");
        assert_eq!(via_fallback.node, fallback);
        assert_eq!(via_fallback.script, script);
        assert!(via_fallback.extra_env.is_empty());

        let sibling = root.join("node.exe");
        fs::write(&sibling, "node").unwrap();
        let via_sibling =
            parse_windows_shim(&shim, NPM_SHIM, || panic!("sibling should win")).expect("sibling");
        assert_eq!(via_sibling.node, sibling);

        // 含自定义环境变量（含 @SET / set/a）或额外命令时必须回退原 cmd，不能绕过。
        let custom = format!("SET MY_TOKEN=secret\n{NPM_SHIM}");
        assert_eq!(
            parse_windows_shim(&shim, &custom, || Some(fallback.clone())),
            None
        );
        let at_custom = format!("@SET MY_TOKEN=secret\n{NPM_SHIM}");
        assert_eq!(
            parse_windows_shim(&shim, &at_custom, || Some(fallback.clone())),
            None
        );
        let set_arith = format!("set/a FLAG=1\n{NPM_SHIM}");
        assert_eq!(
            parse_windows_shim(&shim, &set_arith, || Some(fallback.clone())),
            None
        );
        // 同行前置串联命令或多条调用行必须回退原 cmd，不能绕过。
        let chained = NPM_SHIM.replace(
            "endLocal & goto #_undefined_# 2>NUL || title %COMSPEC% &",
            "SET \"HTTPS_PROXY=http://127.0.0.1:7890\" &",
        );
        assert_eq!(
            parse_windows_shim(&shim, &chained, || Some(fallback.clone())),
            None
        );
        let duplicate_call = format!(
            "{NPM_SHIM}\n\"%_prog%\" \"%dp0%\\node_modules\\@earendil-works\\pi-coding-agent\\dist\\bundle\\cli.js\" %*\n"
        );
        assert_eq!(
            parse_windows_shim(&shim, &duplicate_call, || Some(fallback)),
            None
        );
        // 非 .cmd 扩展名不走解析。
        assert_eq!(
            parse_windows_shim(&root.join("pi"), NPM_SHIM, || None),
            None
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn parses_managed_installer_shim_and_rejects_bad_versions() {
        let root = temp_dir("managed");
        let bin = root.join("bin");
        let install = root.join("install");
        let node_dir = root.join("node");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&install).unwrap();
        fs::create_dir_all(&node_dir).unwrap();

        let shim = bin.join("pi.cmd");
        let node = node_dir.join("node.exe");
        fs::write(&node, "node").unwrap();
        let script = install
            .join("releases")
            .join("1.10.0")
            .join("node_modules")
            .join("@earendil-works")
            .join("pi-coding-agent")
            .join("dist")
            .join("bundle")
            .join("cli.js");
        fs::create_dir_all(script.parent().unwrap()).unwrap();
        fs::write(&script, "// managed cli").unwrap();
        fs::write(install.join("current-version"), "1.10.0\n").unwrap();

        let managed_cmd = r#"@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "PI_MANAGED_INSTALL_ROOT=%~dp0..\install"
set "PATH=%~dp0..\node;%PATH%"
set "PI_RELEASE="
set /p PI_RELEASE=<"%PI_MANAGED_INSTALL_ROOT%\current-version"
set PI_RELEASE | "%SystemRoot%\System32\findstr.exe" /r /x /c:"PI_RELEASE=[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*" >nul || exit /b 1
"%~dp0..\node\node.exe" "%PI_MANAGED_INSTALL_ROOT%\releases\%PI_RELEASE%\node_modules\@earendil-works\pi-coding-agent\dist\bundle\cli.js" %*
"#;
        let resolved = parse_windows_shim(&shim, managed_cmd, || None).expect("managed shim");
        assert_eq!(resolved.node, node);
        assert_eq!(resolved.script, script);
        assert_eq!(resolved.extra_path_dir, Some(node_dir));
        assert_eq!(
            resolved.extra_env,
            vec![("PI_MANAGED_INSTALL_ROOT", install.clone().into_os_string())]
        );

        // 自定义变量或附加命令必须回退原脚本。
        let customized_managed =
            format!("@set \"HTTPS_PROXY=http://127.0.0.1:7890\"\n{managed_cmd}");
        assert_eq!(
            parse_windows_shim(&shim, &customized_managed, || None),
            None
        );

        // 路径穿越或非法版本号必须拒绝。
        fs::write(install.join("current-version"), "../evil\n").unwrap();
        assert_eq!(parse_windows_shim(&shim, managed_cmd, || None), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prepend_path_avoids_duplicate_entries() {
        let dir = Path::new("/opt/node");
        let existing = std::env::join_paths(["/opt/node", "/usr/bin"]).unwrap();
        let joined = prepend_path(Some(&existing), dir);
        let items: Vec<_> = std::env::split_paths(&joined).collect();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0], dir);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn build_command_injects_managed_path_for_empty_and_mixed_case_envs() {
        let root = temp_dir("build-cmd");
        let bin = root.join("bin");
        let install = root.join("install");
        let node_dir = root.join("node");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&install).unwrap();
        fs::create_dir_all(&node_dir).unwrap();

        let shim = bin.join("pi.cmd");
        let node = node_dir.join("node.exe");
        fs::write(&node, "node").unwrap();
        let script = install
            .join("releases")
            .join("1.10.0")
            .join("node_modules")
            .join("@earendil-works")
            .join("pi-coding-agent")
            .join("dist")
            .join("bundle")
            .join("cli.js");
        fs::create_dir_all(script.parent().unwrap()).unwrap();
        fs::write(&script, "// managed cli").unwrap();
        fs::write(install.join("current-version"), "1.10.0\n").unwrap();
        fs::write(
            &shim,
            concat!(
                "@echo off\n",
                "setlocal EnableExtensions DisableDelayedExpansion\n",
                "set \"PI_MANAGED_INSTALL_ROOT=%~dp0..\\install\"\n",
                "set \"PATH=%~dp0..\\node;%PATH%\"\n",
                "set \"PI_RELEASE=\"\n",
                "set /p PI_RELEASE=<\"%PI_MANAGED_INSTALL_ROOT%\\current-version\"\n",
                "set PI_RELEASE | \"%SystemRoot%\\System32\\findstr.exe\" /r /x /c:\"PI_RELEASE=[0-9][0-9]*\\.[0-9][0-9]*\\.[0-9][0-9]*\" >nul || exit /b 1\n",
                "\"%~dp0..\\node\\node.exe\" \"%PI_MANAGED_INSTALL_ROOT%\\releases\\%PI_RELEASE%\\node_modules\\@earendil-works\\pi-coding-agent\\dist\\bundle\\cli.js\" %*\n",
            ),
        )
        .unwrap();

        for initial in [
            Vec::new(),
            vec![("Path".to_string(), OsString::from(r"C:\Windows\System32"))],
            vec![("PATH".to_string(), OsString::from(r"C:\Windows\System32"))],
        ] {
            let cmd = build_command(&shim, None, || None, initial);
            assert_eq!(cmd.get_program(), node.as_os_str());
            let envs: Vec<(String, OsString)> = cmd
                .get_envs()
                .filter_map(|(k, v)| Some((k.to_string_lossy().into_owned(), v?.to_os_string())))
                .collect();
            let path_val = envs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("PATH"))
                .map(|(_, v)| v.clone())
                .expect("PATH should be injected");
            let first_path = std::env::split_paths(&path_val)
                .next()
                .expect("PATH first entry");
            assert_eq!(first_path, node_dir);
            let root_val = envs
                .iter()
                .find(|(k, _)| k == "PI_MANAGED_INSTALL_ROOT")
                .map(|(_, v)| v.clone())
                .expect("PI_MANAGED_INSTALL_ROOT should be injected");
            assert_eq!(root_val, install.clone().into_os_string());
        }
        let _ = fs::remove_dir_all(&root);
    }
}
