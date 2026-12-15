//! [INPUT]: Pi 配置路径、JSONC 解析与原子文件替换。
//! [OUTPUT]: 读取配置快照，在同一把目录锁内读取、修改并写回。
//! [POS]: 与 Pi 的 FileSettingsStorage 共用锁，避免两端覆盖对方的字段。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::settings::strip_jsonc;

struct SettingsLock(PathBuf);

impl SettingsLock {
    fn acquire(path: &Path) -> Result<Self, String> {
        // Pi 用 proper-lockfile 且 realpath=false。保留原路径和完整扩展名。
        let mut name = path.as_os_str().to_owned();
        name.push(".lock");
        let directory = PathBuf::from(name);
        let start = Instant::now();
        loop {
            match fs::create_dir(&directory) {
                Ok(()) => return Ok(Self(directory)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    // 设置页在 UI 线程调用。只等待短写入，绝不抢占别人的锁。
                    if start.elapsed() >= Duration::from_millis(24) {
                        return Err(t!("pi-cfg-locked"));
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(e) => return Err(format!("{}: {e}", directory.display())),
            }
        }
    }
}

impl Drop for SettingsLock {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.0);
    }
}

fn read_unlocked(path: &Path) -> Result<Value, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(json!({})),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let stripped = strip_jsonc(text.trim_start_matches('\u{feff}'));
    let trimmed = stripped.trim();
    if trimmed.is_empty() {
        return Ok(json!({}));
    }
    let value: Value =
        serde_json::from_str(trimmed).map_err(|e| format!("{}: {e}", path.display()))?;
    if !value.is_object() {
        return Err(t!("settings-not-an-object"));
    }
    Ok(value)
}

pub fn read(path: &Path) -> Result<Value, String> {
    if !path
        .try_exists()
        .map_err(|e| format!("{}: {e}", path.display()))?
    {
        return Ok(json!({}));
    }
    let _lock = SettingsLock::acquire(path)?;
    read_unlocked(path)
}

pub fn edit(
    path: &Path,
    change: impl FnOnce(&mut Value) -> Result<bool, String>,
) -> Result<Value, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let _lock = SettingsLock::acquire(path)?;
    let mut root = read_unlocked(path)?;
    if change(&mut root)? {
        crate::storage::write_json(path, &root).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("iqpi-{}-{tag}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        dir.join("settings.json")
    }

    fn cleanup(path: &Path) {
        fs::remove_file(path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn honors_pi_lock_without_removing_it_or_overwriting_any_fields() {
        let path = config("locked");
        fs::write(&path, "{}").unwrap();
        let directory = path.with_file_name("settings.json.lock");
        fs::create_dir(&directory).unwrap();
        assert!(edit(&path, |_| panic!("未持锁时不可执行修改")).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{}");
        fs::remove_dir(directory).unwrap();
        cleanup(&path);
    }

    #[test]
    fn refreshes_and_merges_inside_the_lock() {
        let path = config("merge");
        let directory = path.with_file_name("settings.json.lock");
        assert_eq!(read(&path).unwrap(), json!({}));
        assert!(!path.exists());
        fs::write(&path, "\u{feff}{// Pi\n\"retry\":{\"enabled\":false}}").unwrap();
        let updated = edit(&path, |root| {
            assert!(directory.is_dir());
            root["retry"]["maxRetries"] = json!(2);
            Ok(true)
        })
        .unwrap();
        assert!(!directory.exists());
        assert_eq!(updated, json!({"retry":{"enabled":false,"maxRetries":2}}));
        assert_eq!(read(&path).unwrap(), updated);
        cleanup(&path);
    }

    #[test]
    fn releases_lock_on_errors_without_touching_invalid_or_unchanged_files() {
        let path = config("invalid");
        for raw in [r#"{"a":"#, "[]", "null"] {
            fs::write(&path, raw).unwrap();
            assert!(edit(&path, |_| Ok(true)).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), raw);
            assert!(!path.with_file_name("settings.json.lock").exists());
        }
        fs::write(&path, "{  }").unwrap();
        assert!(edit(&path, |_| Err("reject".to_owned())).is_err());
        edit(&path, |_| Ok(false)).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{  }");
        cleanup(&path);
    }
}
