//! [INPUT]: 当前可执行文件路径、`winreg` 注册表句柄与开发路径识别函数。
//! [OUTPUT]: 管理 Windows `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 静默开机自启条目。
//! [POS]: 仅对便携正式版生效（拒绝把 target 调试二进制写入系统自启），启动命令附带 `--minimized`。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::Path;

#[cfg(target_os = "windows")]
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(target_os = "windows")]
const ENTRY_NAME: &str = "iqpi";

/// 生成注册表启动命令行，使用双引号包裹路径并附带 `--minimized` 标志。
pub fn build_command(exe: &Path) -> String {
    format!("\"{}\" --minimized", exe.display())
}

/// 判断已写入注册表的命令行是否指向当前可执行文件。
pub fn matches_command(stored: &str, exe: &Path) -> bool {
    let trimmed = stored.trim();
    let candidate = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        trimmed.split_whitespace().next().unwrap_or("")
    };
    normalize_path(candidate) == normalize_path(&exe.to_string_lossy())
}

fn normalize_path(raw: &str) -> String {
    raw.trim().replace('/', "\\").to_ascii_lowercase()
}

/// 仅当位于便携正式路径（非 `target/debug` 或 `target/release` 开发产物）时允许注册开机自启。
pub fn available() -> bool {
    #[cfg(target_os = "windows")]
    {
        std::env::current_exe()
            .ok()
            .is_some_and(|exe| exe.is_file() && !crate::updater::install::is_dev_build_path(&exe))
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn is_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        if crate::updater::install::is_dev_build_path(&exe) {
            return false;
        }
        let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        let Ok(run) = hkcu.open_subkey_with_flags(RUN_SUBKEY, winreg::enums::KEY_READ) else {
            return false;
        };
        let Ok(value) = run.get_value::<String, _>(ENTRY_NAME) else {
            return false;
        };
        matches_command(&value, &exe)
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::{RegKey, enums::*};

        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        if enabled && (!exe.is_file() || crate::updater::install::is_dev_build_path(&exe)) {
            return Err("Autostart is only available for installed portable builds.".to_string());
        }
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if enabled {
            let (run, _) = hkcu
                .create_subkey(RUN_SUBKEY)
                .map_err(|error| error.to_string())?;
            run.set_value(ENTRY_NAME, &build_command(&exe))
                .map_err(|error| error.to_string())?;
        } else if let Ok(run) = hkcu.open_subkey_with_flags(RUN_SUBKEY, KEY_WRITE) {
            match run.delete_value(ENTRY_NAME) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_quotes_spaces_and_matches_case_insensitively() {
        let exe = Path::new("D:/My Apps/iqpi/iqpi.exe");
        let cmd = build_command(exe);
        assert!(cmd.starts_with('"'));
        assert!(cmd.ends_with("\" --minimized"));
        assert!(matches_command(
            r#""d:\my apps\iqpi\IQPI.EXE" --minimized"#,
            exe
        ));
        assert!(matches_command(
            r"d:\my apps\iqpi\iqpi.exe",
            Path::new(r"D:\my")
        ));
        assert!(!matches_command(r#""D:\other\iqpi.exe" --minimized"#, exe));
    }
}
