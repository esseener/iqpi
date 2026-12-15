//! [INPUT]: 当前启动配置、Pi 无会话 RPC 与配置文件元数据。
//! [OUTPUT]: 返回首页模型概览。对连续两次一致的配置变更只报告一次。
//! [POS]: 首页不进入项目目录，不加载项目扩展。进入会话后以该会话的 RPC 为准。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::{Installation, process};

const PROBE: &[u8] = br#"{"type":"get_state","id":"home-state"}
{"type":"get_commands","id":"home-commands"}
{"type":"get_available_thinking_levels","id":"home-thinking"}
{"type":"get_available_models","id":"home-models"}
"#;

// 多个账户的模型列表可能超过普通命令的 512 KiB 上限。
const PROFILE_LIMIT: u64 = 8 * 1024 * 1024;

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub model: Option<String>,
    pub available: usize,
    pub thinking_levels: Option<usize>,
    pub commands: Option<usize>,
}

// 只保留显示名与数量。服务地址、请求头和完整响应不进入界面状态。
fn summary(stdout: &[u8]) -> Option<Summary> {
    let mut current = None;
    let mut available = None;
    let mut thinking_levels = None;
    let mut commands = None;
    for line in stdout.split(|byte| *byte == b'\n') {
        let Ok(mut reply) = serde_json::from_slice::<Value>(line) else {
            continue;
        };
        if reply["success"] != true || reply["type"] != "response" {
            continue;
        }
        if reply["id"] == "home-state" && reply["command"] == "get_state" {
            current = Some(reply.get_mut("data")?.take());
        } else if reply["id"] == "home-models" && reply["command"] == "get_available_models" {
            available = Some(reply.get_mut("data")?.take());
        } else if reply["id"] == "home-thinking"
            && reply["command"] == "get_available_thinking_levels"
        {
            thinking_levels = reply["data"]["levels"].as_array().map(Vec::len);
        } else if reply["id"] == "home-commands" && reply["command"] == "get_commands" {
            commands = reply["data"]["commands"].as_array().map(Vec::len);
        }
    }
    let current = current?;
    let list = available?;
    let models = list["models"].as_array()?;
    let count = models
        .iter()
        .filter(|m| m["id"].is_string() && m["provider"].is_string())
        .count();
    if !models.is_empty() && count == 0 {
        return None;
    }
    let active = &current["model"];
    let model = active["id"]
        .as_str()
        .filter(|_| {
            active["provider"].is_string()
                && models
                    .iter()
                    .any(|m| m["id"] == active["id"] && m["provider"] == active["provider"])
        })
        .map(|id| {
            active["name"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(id)
                .to_owned()
        });
    Some(Summary {
        model,
        available: count,
        thinking_levels,
        commands,
    })
}

pub fn probe(pi: &Installation, directory: &Path) -> Option<Summary> {
    let mut command = pi.command();
    // 只传探测参数。用户的启动参数可能包括提示词、项目扩展或会话文件。
    command
        .args(["--mode", "rpc", "--no-session", "--no-extensions"])
        .env("PI_CODING_AGENT_DIR", directory)
        .env("PI_OFFLINE", "1")
        .env("PI_SKIP_VERSION_CHECK", "1");
    if let Some(home) = crate::sessions::home_directory() {
        command.current_dir(home);
    }
    // 仅复制会影响查询的静态选项。无会话探测不得执行用户的消息参数。
    for flag in ["--provider", "--model", "--thinking", "--models"] {
        let mut args = pi.launch.args.iter().take_while(|s| *s != "--");
        if let Some(value) = args.find(|arg| *arg == flag).and_then(|_| args.next())
            && !value.is_empty()
            && !value.starts_with(['-', '@'])
        {
            command.arg(flag).arg(value);
        }
    }
    if pi
        .launch
        .args
        .iter()
        .take_while(|s| *s != "--")
        .any(|s| matches!(s.as_str(), "--no-skills" | "-ns"))
    {
        command.arg("--no-skills");
    }
    let result = process::capture_bounded(
        &mut command,
        Duration::from_secs(20),
        Some(PROBE.to_vec()),
        PROFILE_LIMIT,
        || false,
    )
    .ok()?;
    if !result.status.success() || result.stdout.len() as u64 >= PROFILE_LIMIT {
        return None;
    }
    summary(&result.stdout)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stamp([Option<(SystemTime, u64)>; 4]);

impl Stamp {
    // 只看文件是否增删、大小和写入时间。模型缓存由 Pi 自己写入，不能触发重载。
    pub fn read(directory: &Path, project: Option<&Path>) -> Self {
        let stamp = |file| {
            let meta = std::fs::metadata(file).ok()?;
            Some((meta.modified().ok()?, meta.len()))
        };
        Self([
            stamp(directory.join("models.json")),
            // 首次启动时 Pi 会自行新建空的 {}，没有账户变更。
            stamp(directory.join("auth.json")).filter(|(_, bytes)| *bytes > 2),
            stamp(directory.join("settings.json")),
            project.and_then(|p| stamp(p.join(".pi/settings.json"))),
        ])
    }
}

#[derive(Default)]
pub struct Watch {
    applied: Option<Stamp>,
    candidate: Option<Stamp>,
}

impl Watch {
    pub fn changed(&mut self, next: Stamp) -> bool {
        if *self.applied.get_or_insert(next) == next {
            self.candidate = None;
            return false;
        }
        if self.candidate.replace(next) != Some(next) {
            return false;
        }
        self.applied = self.candidate.take();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_requires_matching_replies_and_drops_unavailable_defaults() {
        let state = r#"{"type":"response","id":"home-state","command":"get_state","success":true,"data":{"model":{"provider":"test","id":"id","name":"Name"}}}"#;
        let list = r#"{"type":"response","id":"home-models","command":"get_available_models","success":true,"data":{"models":[{"provider":"test","id":"id","headers":{"private":"discard"}}]}}"#;
        assert_eq!(summary(state.as_bytes()), None);
        let out = format!("log\n{list}\r\n{state}\n");
        let result = summary(out.as_bytes()).unwrap();
        assert_eq!(result.model.as_deref(), Some("Name"));
        assert_eq!(result.available, 1);
        assert!(!format!("{result:?}").contains("discard"));
        assert_eq!(
            summary(out.replace("home-models", "unrelated").as_bytes()),
            None
        );
        assert_eq!(
            summary(out.replacen("test", "other", 1).as_bytes())
                .unwrap()
                .model,
            None
        );
    }

    #[test]
    fn optional_commands_and_thinking_levels_do_not_block_the_model_list() {
        let out = br#"{"type":"response","id":"home-state","command":"get_state","success":true,"data":{}}
{"type":"response","id":"home-models","command":"get_available_models","success":true,"data":{"models":[]}}
{"type":"response","id":"home-commands","command":"get_commands","success":true,"data":{"commands":[{},{}]}}
{"type":"response","id":"home-thinking","command":"get_available_thinking_levels","success":true,"data":{"levels":["off","low","high"]}}"#;
        let result = summary(out).unwrap();
        assert_eq!(result.available, 0);
        assert_eq!(result.commands, Some(2));
        assert_eq!(result.thinking_levels, Some(3));
        let bad = String::from_utf8_lossy(out).replace(r#""models":[]"#, r#""models":[{}]"#);
        assert_eq!(summary(bad.as_bytes()), None);
    }

    #[test]
    fn pi_creating_a_blank_account_store_is_not_a_profile_change() {
        let dir = std::env::temp_dir().join(format!("iqpi-watch-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let initial = Stamp::read(&dir, None);
        let path = dir.join("auth.json");
        std::fs::write(&path, b"{}").unwrap();
        assert_eq!(initial, Stamp::read(&dir, None));
        std::fs::write(&path, br#"{"test":{}}"#).unwrap();
        assert_ne!(initial, Stamp::read(&dir, None));
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn changes_are_coalesced_and_deletions_count() {
        let a = Stamp::default();
        let mut b = a;
        b.0[0] = Some((SystemTime::UNIX_EPOCH, 2));
        let mut c = b;
        c.0[0] = Some((SystemTime::UNIX_EPOCH, 3));
        let mut watch = Watch::default();
        let changes = [a, b, a, b, c, c, c, a, a].map(|s| watch.changed(s));
        assert_eq!(
            changes,
            [false, false, false, false, false, true, false, false, true]
        );
    }
}
