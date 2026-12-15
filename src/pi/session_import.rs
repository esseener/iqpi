//! [INPUT]: 用户指定的本地 JSONL、当前 Pi 会话库和工作目录。
//! [OUTPUT]: 校验会话标识和分支，提供导入预览和独占创建的新文件。
//! [POS]: 确认前只读源文件。确认后使用同一份快照，原会话与源文件保持不变。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{platform, sessions};

const MAX_BYTES: u64 = 128 * 1024 * 1024;

pub struct Preview {
    pub source: PathBuf,
    pub directory: PathBuf,
    pub workspace: PathBuf,
    pub original: String,
    pub messages: usize,
    pub id: String,
    pub relocated: bool,
    data: Vec<u8>,
}

fn valid_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    bytes.len() <= 256
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(b))
}

// 只解析本地绝对目录。Windows 也能用混合斜杠表示共享路径。
fn local_directory(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        path.is_absolute()
            && matches!(path.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(),Prefix::Disk(_)))
    }
    #[cfg(not(windows))]
    {
        path.is_absolute() && !path.as_os_str().as_encoded_bytes().starts_with(b"//")
    }
}

fn parse(bytes: &[u8]) -> Result<(Value, usize, usize), String> {
    let fail = || t!("import-invalid");
    let text = std::str::from_utf8(bytes)
        .map_err(|_| fail())?
        .trim_start_matches('\u{feff}');
    let mut lines = text.split_inclusive('\n');
    let first = lines.next().ok_or_else(fail)?;
    let header: Value = serde_json::from_str(first).map_err(|_| fail())?;
    let version = header.get("version").map_or(Some(1), Value::as_u64);
    if header["type"] != "session"
        || !matches!(version, Some(1..=3))
        || !header["id"].as_str().is_some_and(valid_id)
        || !header["cwd"]
            .as_str()
            .is_some_and(|s| !s.is_empty() && s.len() <= 32768 && !s.chars().any(char::is_control))
    {
        return Err(fail());
    }
    let mut ids = HashSet::new();
    let mut messages = 0;
    for line in lines.filter(|s| !s.trim().is_empty()) {
        let entry: Value = serde_json::from_str(line).map_err(|_| fail())?;
        let kind = entry["type"].as_str().ok_or_else(fail)?;
        if kind == "session" || kind.is_empty() {
            return Err(fail());
        }
        if version != Some(1) {
            let id = entry["id"]
                .as_str()
                .filter(|id| valid_id(id))
                .ok_or_else(fail)?;
            if (!entry["parentId"].is_null()
                && !ids.contains(entry["parentId"].as_str().ok_or_else(fail)?))
                || !ids.insert(id.to_owned())
            {
                return Err(fail());
            }
        }
        if kind == "message" {
            if !entry["message"]["role"].is_string() {
                return Err(fail());
            }
            messages += 1;
        }
    }
    if messages == 0 {
        return Err(fail());
    }
    Ok((header, bytes.len() - text.len() + first.len(), messages))
}

impl Preview {
    pub fn read(
        source: &Path,
        workspace: &Path,
        session: Option<&Path>,
        agent_dir: &Path,
    ) -> Result<Self, String> {
        if !source
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("jsonl"))
        {
            return Err(t!("import-invalid"));
        }
        let source = platform::canonical(source).map_err(|_| t!("import-read-error"))?;
        let file = File::open(&source).map_err(|_| t!("import-read-error"))?;
        let meta = file.metadata().map_err(|_| t!("import-read-error"))?;
        if !meta.is_file() || meta.len() > MAX_BYTES {
            return Err(t!("import-size"));
        }
        let mut data = Vec::with_capacity(meta.len() as usize);
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut data)
            .map_err(|_| t!("import-read-error"))?;
        if data.len() as u64 > MAX_BYTES {
            return Err(t!("import-size"));
        }
        let (mut header, offset, messages) = parse(&data)?;
        let id = header["id"].as_str().unwrap().to_owned();
        let original = header["cwd"].as_str().unwrap().to_owned();
        let path = Path::new(&original);
        // 文件头不能在确认前触发对网络共享的探测。
        let existing = local_directory(path)
            .then(|| platform::canonical(path).ok())
            .flatten()
            .filter(|p| local_directory(p) && p.is_dir());
        let relocated = existing.is_none();
        let project = existing.unwrap_or_else(|| workspace.to_owned());
        if relocated || data.starts_with(&[0xef, 0xbb, 0xbf]) {
            if relocated {
                header["cwd"] = Value::String(project.to_string_lossy().into_owned());
            }
            let mut new_header = serde_json::to_vec(&header).map_err(|_| t!("import-invalid"))?;
            new_header.push(b'\n');
            data.splice(..offset, new_header);
        }
        // 会话头绝不能指定写入目标。只认 Pi 当前返回的会话库或当前配置的默认目录。
        let base = agent_dir.join("sessions");
        let default = base.join(sessions::encode_workspace(workspace));
        let directory = session
            .and_then(Path::parent)
            .filter(|p| p.is_absolute() && **p != default)
            .map_or_else(
                || base.join(sessions::encode_workspace(&project)),
                Path::to_owned,
            );
        Ok(Self {
            source,
            directory,
            workspace: project,
            original,
            messages,
            id,
            relocated,
            data,
        })
    }

    pub fn store(&self) -> Result<PathBuf, String> {
        if platform::canonical(&self.workspace).as_ref().ok() != Some(&self.workspace) {
            return Err(t!("chat-command-changed"));
        }
        fs::create_dir_all(&self.directory).map_err(|e| e.to_string())?;
        let name = self
            .source
            .file_stem()
            .ok_or_else(|| t!("import-invalid"))?;
        for serial in 0..=9999 {
            let mut basename = name.to_owned();
            if serial > 0 {
                basename.push(format!("-{serial}"));
            }
            basename.push(".jsonl");
            let path = self.directory.join(basename);
            if !self.relocated
                && platform::canonical(&path).as_ref().ok() == Some(&self.source)
                && fs::read(&path).is_ok_and(|bytes| bytes == self.data)
            {
                return Ok(path);
            }
            let mut options = OpenOptions::new();
            options.create_new(true).write(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt as _;
                options.mode(0o600);
            }
            match options.open(&path) {
                Ok(mut file) => {
                    let result = file.write_all(&self.data).and_then(|_| file.sync_all());
                    drop(file);
                    if let Err(e) = result {
                        let _ = fs::remove_file(path);
                        return Err(e.to_string());
                    }
                    return Ok(path);
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Err(t!("import-name-conflict"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn untrusted_header_is_not_a_network_location_or_arbitrary_size_label() {
        for remote in [
            r"//host/folder",
            r"\\host\folder",
            r"\/host\folder",
            "relative",
        ] {
            assert!(!local_directory(Path::new(remote)));
        }
        assert!(!valid_id(&"x".repeat(257)));
    }

    #[test]
    fn refuses_unrelated_files_cycles_and_invalid_ids() {
        let head = json!({"type":"session","version":3,"cwd":"test","id":"x"});
        let entry = json!({"type":"message","id":"a","parentId":null,"message":{"role":"user"}});
        assert!(parse(format!("{head}\n{entry}\n").as_bytes()).is_ok());
        for data in [
            format!("{head}\n"),
            format!("{head}\n{entry}\n{entry}"),
            format!("{head}\n{entry}\n!"),
            format!("{head}\n{entry}").replace(r#""parentId":null"#, r#""parentId":"a""#),
            format!("{head}\n{entry}").replace(r#""id":"x""#, r#""id":"../x""#),
        ] {
            assert!(parse(data.as_bytes()).is_err());
        }
    }

    #[test]
    fn imports_the_confirmed_snapshot_without_overwriting_files() {
        let root = std::env::temp_dir().join(format!("iqpi-import-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let root = platform::canonical(&root).unwrap();
        let input = root.join("含 空格.jsonl");
        let dir = root.join("store");
        let head = json!({"type":"session","version":3,"cwd":root.join("gone"),"id":"s-42"});
        let entry = json!({"type":"message","id":"a","message":{"role":"user","content":"one"}});
        fs::write(&input, format!("{head}\n{entry}\n")).unwrap();
        let preview = Preview::read(&input, &root, Some(&dir.join("live.jsonl")), &root).unwrap();
        fs::write(&input, "changed").unwrap();
        assert!(preview.relocated);
        assert!(!dir.exists());
        let a = preview.store().unwrap();
        let b = preview.store().unwrap();
        assert_ne!(a, b);
        assert_eq!(fs::read(&a).unwrap(), fs::read(&b).unwrap());
        let (header, _, _) = parse(&fs::read(&b).unwrap()).unwrap();
        assert_eq!(header["cwd"], json!(root));
        assert_eq!(header["id"], "s-42");
        assert_eq!(fs::read_to_string(&input).unwrap(), "changed");
        for path in [input, a, b] {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(dir).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
