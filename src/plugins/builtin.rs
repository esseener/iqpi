//! [INPUT]: 编译进程序的 ask 与 secrets 插件文件，应用数据目录。
//! [OUTPUT]: 把内置插件原子写入 `<数据目录>/builtin-plugins/`，供插件发现流程读取。
//! [POS]: 便携版单文件即带齐官方交互插件。内容戳不变且文件齐全时不重复写盘。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::fs;
use std::path::{Path, PathBuf};

const STAMP_FILE: &str = ".iqpi-builtin-stamp";

/// 相对路径与内容。`ask` 提供选择与问答表单，`secrets` 提供密钥遮罩输入。
const FILES: &[(&str, &[u8])] = &[
    (
        "ask/plugin.json",
        include_bytes!("../../examples/plugins/ask/plugin.json"),
    ),
    (
        "ask/plugin.mjs",
        include_bytes!("../../examples/plugins/ask/plugin.mjs"),
    ),
    (
        "ask/pi-extension.ts",
        include_bytes!("../../examples/plugins/ask/pi-extension.ts"),
    ),
    (
        "secrets/plugin.json",
        include_bytes!("../../examples/plugins/secrets/plugin.json"),
    ),
    (
        "secrets/plugin.mjs",
        include_bytes!("../../examples/plugins/secrets/plugin.mjs"),
    ),
    (
        "secrets/pi-extension.ts",
        include_bytes!("../../examples/plugins/secrets/pi-extension.ts"),
    ),
];

/// 版本号与全部内置文件内容的 FNV-1a 哈希。任何一处变化都会触发重新写出。
fn stamp() -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    };
    feed(env!("CARGO_PKG_VERSION").as_bytes());
    for (path, bytes) in FILES {
        feed(path.as_bytes());
        feed(&[0]);
        feed(bytes);
    }
    format!("{hash:016x}")
}

fn write_atomic(destination: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = destination.with_extension("iqpi-tmp");
    fs::write(&temporary, bytes)?;
    // Windows 的 rename 不会覆盖已有文件。
    let _ = fs::remove_file(destination);
    if let Err(error) = fs::rename(&temporary, destination) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}

fn extract(root: &Path) -> Option<PathBuf> {
    let stamp = stamp();
    let current =
        fs::read_to_string(root.join(STAMP_FILE)).is_ok_and(|saved| saved.trim() == stamp);
    if current && FILES.iter().all(|(path, _)| root.join(path).is_file()) {
        return Some(root.to_path_buf());
    }
    for (path, bytes) in FILES {
        write_atomic(&root.join(path), bytes).ok()?;
    }
    write_atomic(&root.join(STAMP_FILE), stamp.as_bytes()).ok()?;
    Some(root.to_path_buf())
}

/// 返回内置插件所在目录；写盘失败时返回 `None`，应用照常启动，只是缺少内置插件。
pub(super) fn materialize(app_data_dir: &Path) -> Option<PathBuf> {
    let root = app_data_dir.join("builtin-plugins");
    let result = extract(&root);
    if result.is_none() {
        eprintln!(
            "iqpi: could not write built-in plugins to {}",
            root.display()
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_plugins_extract_parse_and_self_heal() {
        let root = std::env::temp_dir().join(format!("iqpi-builtin-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = extract(&root).expect("extract");
        for (id, tool) in [("ask", "ask_user_question"), ("secrets", "request_secret")] {
            let parsed = super::super::parse_manifest(&dir.join(id)).expect(id);
            assert_eq!(parsed.id.as_ref(), id);
            assert_eq!(parsed.pi_extensions.len(), 1);
            assert!(parsed.pi_extensions[0].is_file());
            assert_eq!(parsed.tool_events.len(), 1);
            assert_eq!(parsed.tool_events[0].as_ref(), tool);
        }

        let marker = dir.join("ask/plugin.mjs");
        let modified = fs::metadata(&marker).unwrap().modified().unwrap();
        extract(&root).expect("second extract");
        assert_eq!(
            fs::metadata(&marker).unwrap().modified().unwrap(),
            modified,
            "a current stamp must not rewrite files"
        );

        fs::remove_file(&marker).unwrap();
        extract(&root).expect("heal");
        assert!(marker.is_file());
        fs::remove_dir_all(&root).ok();
    }
}
