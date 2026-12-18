//! [INPUT]: 状态目录下 `sessions/*/current.json` 与 Pi v1–v3 JSONL 会话文件。
//! [OUTPUT]: 提供符号链接安全的活动会话指纹发现与只读活动分支解析，并标记超过 64 MiB 的截断。
//! [POS]: `weixin_bridge` 的只读解析子模块。仅读取会话文件，不启动 Pi RPC，也不触碰运行中的桥接守护进程。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::SystemTime;

use serde_json::{Value, json};

use super::{ParsedMirrorSession, SessionFingerprint, read_json};

const SESSION_READ_LIMIT: u64 = 64 * 1024 * 1024;

fn format_model_ref(provider: Option<&str>, model: &str) -> String {
    let model = model.trim();
    let Some(provider) = provider.map(str::trim).filter(|p| !p.is_empty()) else {
        return model.to_string();
    };
    let prefix = format!("{provider}/");
    if model.starts_with(&prefix) {
        model.to_string()
    } else {
        format!("{prefix}{model}")
    }
}

fn valid_session_file_name(file: &str) -> bool {
    !file.is_empty()
        && file.ends_with(".jsonl")
        && !file.contains('/')
        && !file.contains('\\')
        && !file.contains("..")
        && !file.contains(':')
        && !file.contains('\0')
}

/// Finds the newest active session listed by `sessions/*/current.json`.
/// Symlinked or non-regular targets are rejected even when named `*.jsonl`.
pub(super) fn find_active_session_in(state_dir: &Path) -> SessionFingerprint {
    let sessions = state_dir.join("sessions");
    let mut best: Option<(Option<SystemTime>, std::path::PathBuf, u64)> = None;
    let Ok(entries) = std::fs::read_dir(&sessions) else {
        return SessionFingerprint::default();
    };
    for entry in entries.flatten() {
        let directory = entry.path();
        if !directory.is_dir() {
            continue;
        }
        let Some(current) = read_json(&directory.join("current.json")) else {
            continue;
        };
        let Some(file) = current["file"]
            .as_str()
            .filter(|file| valid_session_file_name(file))
        else {
            continue;
        };
        let candidate = directory.join(file);
        let Ok(metadata) = std::fs::symlink_metadata(&candidate) else {
            continue;
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            continue;
        }
        let modified = metadata.modified().ok();
        let len = metadata.len();
        let replace = match &best {
            None => true,
            Some((best_modified, best_path, _)) => {
                modified > *best_modified || (modified == *best_modified && &candidate > best_path)
            }
        };
        if replace {
            best = Some((modified, candidate, len));
        }
    }
    match best {
        Some((modified, path, len)) => SessionFingerprint {
            path: Some(path),
            len,
            modified,
        },
        None => SessionFingerprint::default(),
    }
}

pub fn parse_session_file(path: &Path) -> Result<ParsedMirrorSession, String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("could not read session metadata: {error}"))?;
    let truncated = metadata.len() > SESSION_READ_LIMIT;
    let file = File::open(path).map_err(|error| format!("could not open session: {error}"))?;
    let mut bytes = Vec::new();
    file.take(SESSION_READ_LIMIT)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("could not read session: {error}"))?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let last_index = lines.len().saturating_sub(1);

    let mut session_id = None;
    let mut entries = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        match serde_json::from_str::<Value>(line) {
            Ok(value) => {
                if value["type"] == "session" {
                    if let Some(id) = value["id"].as_str() {
                        session_id = Some(id.to_string());
                    }
                } else {
                    entries.push(value);
                }
            }
            Err(_) if index == last_index => {
                // A concurrent writer may be halfway through appending this line.
                break;
            }
            Err(error) => {
                return Err(format!(
                    "invalid session JSON on line {}: {error}",
                    index + 1
                ));
            }
        }
    }

    let has_ids = entries.iter().any(|entry| entry["id"].is_string());
    let branch_entries: Vec<Value> = if has_ids {
        if let Some(last_id) = entries
            .iter()
            .rev()
            .find_map(|entry| entry["id"].as_str())
            .map(str::to_string)
        {
            let mut by_id: HashMap<&str, &Value> = HashMap::new();
            for entry in &entries {
                if let Some(id) = entry["id"].as_str() {
                    by_id.insert(id, entry);
                }
            }
            let mut chain = Vec::new();
            let mut visited = HashSet::new();
            let mut current = Some(last_id);
            while let Some(id) = current {
                if !visited.insert(id.clone()) {
                    break;
                }
                let Some(entry) = by_id.get(id.as_str()).copied() else {
                    break;
                };
                chain.push(entry.clone());
                current = entry["parentId"]
                    .as_str()
                    .filter(|parent| !parent.is_empty())
                    .map(str::to_string);
            }
            chain.reverse();
            chain
        } else {
            entries
        }
    } else {
        entries
    };

    let mut session_name = None;
    let mut model_label = None;
    let mut messages = Vec::new();
    for entry in &branch_entries {
        match entry["type"].as_str().unwrap_or_default() {
            "message" => {
                let message = &entry["message"];
                if message["role"].is_string() {
                    messages.push(message.clone());
                    if message["role"] == "assistant"
                        && let Some(model) = message["model"]
                            .as_str()
                            .map(str::trim)
                            .filter(|model| !model.is_empty())
                    {
                        model_label = Some(format_model_ref(message["provider"].as_str(), model));
                    }
                }
            }
            "compaction" if entry["summary"].is_string() => {
                messages.push(json!({
                    "role": "compactionSummary",
                    "type": "compaction",
                    "summary": entry["summary"].clone(),
                    "tokensBefore": entry["tokensBefore"].clone(),
                    "estimatedTokensAfter": entry["estimatedTokensAfter"].clone(),
                }));
            }
            "branch_summary" if entry["summary"].is_string() => {
                messages.push(json!({
                    "role": "branchSummary",
                    "summary": entry["summary"].clone(),
                }));
            }
            "custom_message" => {
                messages.push(json!({
                    "role": "custom",
                    "customType": entry["customType"].clone(),
                    "display": entry["display"].clone(),
                    "content": entry["content"].clone(),
                }));
            }
            "session_info" => {
                if let Some(name) = entry["name"]
                    .as_str()
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                {
                    session_name = Some(name.to_string());
                }
            }
            "model_change" => {
                if let Some(model) = entry["modelId"]
                    .as_str()
                    .map(str::trim)
                    .filter(|model| !model.is_empty())
                {
                    model_label = Some(format_model_ref(entry["provider"].as_str(), model));
                }
            }
            _ => {}
        }
    }

    Ok(ParsedMirrorSession {
        session_id,
        session_name,
        model_label,
        messages,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

    fn temp_dir(name: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "iqpi-weixin-bridge-parser-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn write_json(path: &Path, value: &Value) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
    }

    #[test]
    fn current_json_path_traversal_is_rejected() {
        let directory = temp_dir("traversal");
        let conv = directory.join("sessions").join("conv");
        std::fs::create_dir_all(&conv).unwrap();
        std::fs::write(directory.join("sessions").join("escape.jsonl"), b"{}\n").unwrap();
        std::fs::create_dir_all(conv.join("sub")).unwrap();
        std::fs::write(conv.join("sub").join("a.jsonl"), b"{}\n").unwrap();
        std::fs::create_dir_all(conv.join("C:")).unwrap();
        std::fs::write(conv.join("C:").join("evil.jsonl"), b"{}\n").unwrap();
        std::fs::write(conv.join("bad.txt"), b"{}").unwrap();
        for file in [
            "../escape.jsonl",
            "sub/a.jsonl",
            r"C:\evil.jsonl",
            "bad.txt",
        ] {
            write_json(&conv.join("current.json"), &json!({ "file": file }));
            assert_eq!(
                find_active_session_in(&directory),
                SessionFingerprint::default(),
                "{file} should be rejected"
            );
        }
        std::fs::write(conv.join("valid.jsonl"), b"{}\n").unwrap();
        write_json(
            &conv.join("current.json"),
            &json!({ "file": "valid.jsonl" }),
        );
        let fingerprint = find_active_session_in(&directory);
        assert_eq!(fingerprint.path, Some(conv.join("valid.jsonl")));
        assert_eq!(fingerprint.len, 3);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn symlinked_session_target_is_rejected() {
        let directory = temp_dir("symlink");
        let conv = directory.join("sessions").join("conv");
        std::fs::create_dir_all(&conv).unwrap();
        let target = directory.join("target.jsonl");
        std::fs::write(&target, b"{}\n").unwrap();
        let link = conv.join("link.jsonl");
        let created = {
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(&target, &link).is_ok()
            }
            #[cfg(windows)]
            {
                std::os::windows::fs::symlink_file(&target, &link).is_ok()
            }
            #[cfg(not(any(unix, windows)))]
            {
                false
            }
        };
        if !created {
            // Windows without symlink privilege (Developer Mode): skip.
            let _ = std::fs::remove_dir_all(&directory);
            return;
        }
        write_json(&conv.join("current.json"), &json!({ "file": "link.jsonl" }));
        assert_eq!(
            find_active_session_in(&directory),
            SessionFingerprint::default(),
            "symlinked session targets must be rejected"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn newest_valid_conversation_session_is_selected() {
        let directory = temp_dir("multi");
        let old_time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let new_time = old_time + Duration::from_secs(60);

        let old_conv = directory.join("sessions").join("conversation-old");
        let old_file = old_conv.join("old.jsonl");
        std::fs::create_dir_all(&old_conv).unwrap();
        std::fs::write(&old_file, b"old\n").unwrap();
        File::options()
            .write(true)
            .open(&old_file)
            .unwrap()
            .set_modified(old_time)
            .unwrap();
        write_json(
            &old_conv.join("current.json"),
            &json!({ "file": "old.jsonl" }),
        );

        let new_conv = directory.join("sessions").join("conversation-new");
        let new_file = new_conv.join("new.jsonl");
        std::fs::create_dir_all(&new_conv).unwrap();
        std::fs::write(&new_file, b"newer\n").unwrap();
        File::options()
            .write(true)
            .open(&new_file)
            .unwrap()
            .set_modified(new_time)
            .unwrap();
        write_json(
            &new_conv.join("current.json"),
            &json!({ "file": "new.jsonl" }),
        );

        // A newer invalid conversation must not win over a valid one.
        let invalid_conv = directory.join("sessions").join("conversation-invalid");
        std::fs::create_dir_all(&invalid_conv).unwrap();
        std::fs::write(invalid_conv.join("bad.txt"), b"x").unwrap();
        write_json(
            &invalid_conv.join("current.json"),
            &json!({ "file": "bad.txt" }),
        );

        let fingerprint = find_active_session_in(&directory);
        assert_eq!(fingerprint.path, Some(new_file));
        assert_eq!(fingerprint.len, 6);
        assert_eq!(fingerprint.modified, Some(new_time));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn branched_jsonl_follows_active_branch_and_converts_entries() {
        let directory = temp_dir("branched");
        let path = directory.join("session.jsonl");
        let lines = [
            json!({"type": "session", "version": 3, "id": "sess-1", "cwd": "/tmp/ws"}).to_string(),
            json!({"type":"message","id":"u1","parentId":null,"message":{"role":"user","content":"hi"}}).to_string(),
            json!({"type":"message","id":"a1","parentId":"u1","message":{"role":"assistant","content":[{"type":"text","text":"first"}],"model":"claude-old"}}).to_string(),
            json!({"type":"message","id":"x1","parentId":"u1","message":{"role":"user","content":"abandoned user"}}).to_string(),
            json!({"type":"message","id":"x2","parentId":"x1","message":{"role":"assistant","content":"abandoned reply"}}).to_string(),
            json!({"type":"session_info","id":"info1","parentId":"a1","name":"  My Chat  "}).to_string(),
            json!({"type":"model_change","id":"m1","parentId":"info1","modelId":"model-new"}).to_string(),
            json!({"type":"compaction","id":"c1","parentId":"m1","summary":"sum","tokensBefore":100,"estimatedTokensAfter":20}).to_string(),
            json!({"type":"branch_summary","id":"b1","parentId":"c1","summary":"branch"}).to_string(),
            json!({"type":"custom_message","id":"cm1","parentId":"b1","customType":"note","display":true,"content":"hello"}).to_string(),
            json!({"type":"message","id":"a2","parentId":"cm1","message":{"role":"assistant","content":[{"type":"text","text":"final"}]}}).to_string(),
        ];
        let mut text = lines.join("\n");
        text.push('\n');
        text.push_str(r#"{"type":"message","id":"partial"#);
        std::fs::write(&path, format!("\u{feff}{text}")).unwrap();

        let parsed = parse_session_file(&path).unwrap();
        assert_eq!(parsed.session_id.as_deref(), Some("sess-1"));
        assert_eq!(parsed.session_name.as_deref(), Some("My Chat"));
        assert_eq!(parsed.model_label.as_deref(), Some("model-new"));
        assert_eq!(parsed.messages.len(), 6);
        assert_eq!(parsed.messages[0]["role"], "user");
        assert_eq!(parsed.messages[1]["role"], "assistant");
        assert_eq!(parsed.messages[2]["role"], "compactionSummary");
        assert_eq!(parsed.messages[2]["type"], "compaction");
        assert_eq!(parsed.messages[2]["summary"], "sum");
        assert_eq!(parsed.messages[2]["tokensBefore"], 100);
        assert_eq!(parsed.messages[2]["estimatedTokensAfter"], 20);
        assert_eq!(parsed.messages[3]["role"], "branchSummary");
        assert_eq!(parsed.messages[3]["summary"], "branch");
        assert_eq!(parsed.messages[4]["role"], "custom");
        assert_eq!(parsed.messages[4]["customType"], "note");
        assert_eq!(parsed.messages[4]["display"], true);
        assert_eq!(parsed.messages[4]["content"], "hello");
        assert_eq!(parsed.messages[5]["role"], "assistant");
        assert!(!parsed.truncated);
        let serialized = serde_json::to_string(&parsed.messages).unwrap();
        assert!(!serialized.contains("abandoned"));
        assert!(!serialized.contains("partial"));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn cycle_guard_terminates_on_circular_parent_ids() {
        let directory = temp_dir("cycle");
        let path = directory.join("cycle.jsonl");
        let lines = [
            json!({"type":"session","version":3,"id":"cycle-sess"}).to_string(),
            json!({"type":"message","id":"a","parentId":"b","message":{"role":"user","content":"A"}}).to_string(),
            json!({"type":"message","id":"b","parentId":"a","message":{"role":"user","content":"B"}}).to_string(),
        ];
        std::fs::write(&path, lines.join("\n")).unwrap();
        let parsed = parse_session_file(&path).unwrap();
        assert_eq!(parsed.messages.len(), 2);
        assert_eq!(parsed.messages[0]["content"], "A");
        assert_eq!(parsed.messages[1]["content"], "B");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn linear_v1_jsonl_keeps_all_entries_in_order() {
        let directory = temp_dir("linear");
        let path = directory.join("v1.jsonl");
        let lines = [
            json!({"type":"session","version":1,"id":"v1-sess"}).to_string(),
            json!({"type":"message","message":{"role":"user","content":"one"}}).to_string(),
            json!({"type":"message","message":{"role":"assistant","content":"two"}}).to_string(),
        ];
        std::fs::write(&path, lines.join("\n")).unwrap();
        let parsed = parse_session_file(&path).unwrap();
        assert_eq!(parsed.session_id.as_deref(), Some("v1-sess"));
        assert_eq!(parsed.messages.len(), 2);
        assert_eq!(parsed.messages[0]["content"], "one");
        assert_eq!(parsed.messages[1]["content"], "two");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn parser_preserves_provider_prefix_for_models_and_keeps_legacy_fallback() {
        let directory = temp_dir("provider-prefix");
        let path = directory.join("provider.jsonl");
        let lines = [
            json!({"type":"session","version":3,"id":"prov-sess"}).to_string(),
            json!({"type":"message","id":"u1","parentId":null,"message":{"role":"user","content":"hi"}}).to_string(),
            json!({"type":"message","id":"a1","parentId":"u1","message":{"role":"assistant","provider":"magpie","model":"group/guomo","content":[{"type":"text","text":"ok"}]}}).to_string(),
            json!({"type":"model_change","id":"m1","parentId":"a1","provider":"magpie","modelId":"group/gongyi-gpt"}).to_string(),
        ];
        std::fs::write(&path, lines.join("\n")).unwrap();
        let parsed = parse_session_file(&path).unwrap();
        assert_eq!(
            parsed.model_label.as_deref(),
            Some("magpie/group/gongyi-gpt")
        );

        let legacy_path = directory.join("legacy.jsonl");
        let legacy = [
            json!({"type":"session","version":3,"id":"leg-sess"}).to_string(),
            json!({"type":"model_change","id":"m1","parentId":null,"modelId":"model-new"})
                .to_string(),
        ];
        std::fs::write(&legacy_path, legacy.join("\n")).unwrap();
        let parsed_legacy = parse_session_file(&legacy_path).unwrap();
        assert_eq!(parsed_legacy.model_label.as_deref(), Some("model-new"));
        let _ = std::fs::remove_dir_all(&directory);
    }
}
