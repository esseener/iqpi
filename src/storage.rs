//! [INPUT]: 依赖标准库文件系统和 serde_json。
//! [OUTPUT]: 原子替换同目录内的配置文件。
//! [POS]: 设置、壁纸和工作区共用写入边界。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::Value;

/// 界面只替换尚未写出的快照。后台串行落盘，防止旧任务晚完成覆盖新设置。
#[derive(Clone, Default)]
pub struct PendingSave {
    next: Arc<Mutex<Option<(PathBuf, Value)>>>,
    writing: Arc<Mutex<()>>,
}

impl PendingSave {
    pub fn replace(&self, path: PathBuf, value: Value) {
        *self.next.lock().unwrap_or_else(|p| p.into_inner()) = Some((path, value));
    }

    pub fn flush(&self) -> io::Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(|p| p.into_inner());
        let snapshot = self.next.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some((path, value)) = snapshot
            && let Err(error) = write_json(&path, &value)
        {
            // 短暂的文件占用不应丢掉最后一次修改。优先保留写入期间到达的新快照。
            self.next
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .get_or_insert((path, value));
            return Err(error);
        }
        Ok(())
    }
}

pub fn write_json(path: &Path, value: &Value) -> io::Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    write(path, &bytes)
}

/// 只在临时文件写完后替换目标，失败时保留旧配置和用户的符号链接。
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let resolved;
    let path = if path.is_symlink() {
        resolved = fs::canonicalize(path)?;
        &resolved
    } else {
        path
    };
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let (temporary, mut file) = loop {
        let sequence = SERIAL.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(".iqpi-{}-{sequence}.tmp", std::process::id()));
        match options.open(&temporary) {
            Ok(file) => break (temporary, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = file.write_all(bytes);
    drop(file);
    let result = result.and_then(|_| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_snapshot_wins_even_if_an_old_task_runs_last() {
        let path = std::env::temp_dir().join(format!("iqpi-save-{}.json", std::process::id()));
        let save = PendingSave::default();
        save.replace(path.clone(), Value::from(1));
        let older = save.clone();
        save.replace(path.clone(), Value::from(2));
        save.flush().unwrap();
        older.flush().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "2\n");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn transient_write_failure_can_be_retried_on_quit() {
        let path = std::env::temp_dir().join(format!("iqpi-retry-{}.json", std::process::id()));
        fs::create_dir(&path).unwrap();
        let save = PendingSave::default();
        save.replace(path.clone(), Value::from(3));
        assert!(save.flush().is_err());
        fs::remove_dir(&path).unwrap();
        save.flush().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "3\n");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn replaces_complete_files_and_cleans_failed_writes() {
        let dir = std::env::temp_dir().join(format!("iqpi-write-{}", std::process::id()));
        let path = dir.join("settings.json");
        write(&path, b"old").unwrap();
        write(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        let directory = dir.join("occupied");
        fs::create_dir_all(&directory).unwrap();
        assert!(write(&directory, b"cannot replace a directory").is_err());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_file(path).unwrap();
        fs::remove_dir(directory).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
