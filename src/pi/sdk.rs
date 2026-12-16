//! [INPUT]: 已验证的 Pi 与同版 Node、会话文件版本、活动分支与用户确认的选项。
//! [OUTPUT]: 读取实际按键、解释轮换模式、管理包资源开关、调用 Pi 的分享、JSONL 导出和故障报告实现。
//! [POS]: 按需运行 Pi 自带模块。快照走标准输入，命令行不包含聊天记录和描述。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};

use super::{Installation, capabilities, process};
use crate::pi_updates;

const ADAPTER: &str = include_str!("../../extensions/pi-sdk.mjs");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Gist,
    Radius,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Attachment {
    None,
    Session,
    Summary,
}

#[derive(Clone)]
pub enum Delivery {
    Share(Target),
    Report {
        hint: String,
        attachment: Attachment,
        upload: bool,
    },
}

impl Delivery {
    pub fn needs_messages(&self) -> bool {
        !matches!(
            self,
            Self::Report {
                attachment: Attachment::None,
                ..
            }
        )
    }

    pub fn online(&self) -> bool {
        !matches!(
            self,
            Self::Report {
                upload: false,
                attachment: Attachment::None | Attachment::Session,
                ..
            }
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    bytes: u64,
    modified_ns: u128,
    pub last: Option<String>,
}

impl Revision {
    pub fn read(path: Option<&Path>) -> Result<Option<Self>, String> {
        let Some(path) = path else { return Ok(None) };
        let changed = || t!("chat-command-changed");
        let mut file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(changed()),
        };
        let meta = file.metadata().map_err(|_| changed())?;
        if !meta.is_file() {
            return Err(changed());
        }
        let bytes = meta.len();
        if bytes == 0 {
            return Ok(None);
        }
        if bytes > 128 * 1024 * 1024 {
            return Err(t!("cmd-too-large"));
        }
        let modified_ns = meta
            .modified()
            .ok()
            .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
            .ok_or_else(changed)?
            .as_nanos();
        // 借助末条 ID 让 get_entries 只回传分支指针。超长末行回退到完整查询。
        let mut tail = vec![0; bytes.min(64 * 1024) as usize];
        file.seek(SeekFrom::End(-(tail.len() as i64)))
            .map_err(|_| changed())?;
        file.read_exact(&mut tail).map_err(|_| changed())?;
        let last = tail
            .rsplit(|b| *b == b'\n')
            .find(|s| !s.trim_ascii().is_empty())
            .and_then(|line| serde_json::from_slice::<Value>(line).ok())
            .filter(|entry| entry["type"] != "session")
            .and_then(|entry| entry["id"].as_str().map(str::to_owned));
        Ok(Some(Self {
            bytes,
            modified_ns,
            last,
        }))
    }
}

#[derive(Clone)]
pub struct Snapshot {
    pub workspace: PathBuf,
    pub file: Option<PathBuf>,
    pub id: Option<String>,
    pub revision: Option<Revision>,
    pub leaf: Option<String>,
    pub model: Option<(String, String)>,
    pub thinking: Option<String>,
}

pub enum Receipt {
    Shared(Vec<String>),
    Exported(PathBuf),
    Reported(String),
}

fn invoke(pi: &Installation, workspace: &Path, mut input: Value) -> Result<Value, String> {
    let missing = || t!("cmd-no-sdk");
    let dir = capabilities::package_dir(&pi.executable, pi.version).ok_or_else(missing)?;
    let manifest = dir.join("package.json");
    if pi.capabilities.manifest.as_ref() != Some(&manifest)
        || pi.stamp != capabilities::Stamp::read(&pi.executable, Some(&manifest))
    {
        return Err(t!("chat-command-changed"));
    }
    let node = pi
        .executable
        .parent()
        .map(|p| p.join(super::node_executable_name()))
        .filter(|p| p.is_file())
        .or_else(|| {
            let root = capabilities::managed_root(&pi.executable)?;
            let node = root
                .parent()?
                .join("node")
                .join(super::node_executable_name());
            node.is_file().then_some(node)
        })
        .or_else(|| super::find_executable("node"))
        .ok_or_else(missing)?;
    let agent = if let Some(override_dir) = input["agentOverride"].as_str() {
        PathBuf::from(override_dir)
    } else {
        workspace.join(
            pi.launch
                .agent_directory()
                .ok_or_else(|| t!("pi-cfg-no-path"))?,
        )
    };
    // 查按键、解释模型列表、资源配置以及普通本地归档无需访问联网服务。
    let network =
        input["action"] == "share" || input["upload"] == true || input["attachment"] == "summary";
    let offline = !network || pi_updates::offline(pi);
    input["agent"] = json!(agent);
    input["workspace"] = json!(workspace);
    input["offline"] = json!(offline);
    let mut command = super::command(&node);
    command
        .current_dir(dir)
        .envs(pi.environment())
        .env("PI_CODING_AGENT_DIR", &agent)
        .env("PI_SKIP_VERSION_CHECK", "1")
        .env("GH_PROMPT_DISABLED", "1")
        .args(["--input-type=module", "--eval", ADAPTER]);
    if offline {
        command.env("PI_OFFLINE", "1");
    }
    let timeout = if input["attachment"] == "summary" {
        155
    } else if input["action"] == "share" || input["upload"] == true {
        65
    } else {
        20
    };
    let bytes = serde_json::to_vec(&input).map_err(|_| missing())?;
    let output = process::capture(&mut command, Duration::from_secs(timeout), Some(bytes))?;
    let result: Value = serde_json::from_slice(&output.stdout).map_err(|_| missing())?;
    match result["error"].as_str() {
        None if output.status.success() => Ok(result),
        Some("offline") => Err(t!("cmd-offline")),
        Some("empty") => Err(t!("cmd-empty")),
        Some("keys") => Err(t!("cmd-bad-keys")),
        Some("model") => Err(t!("cmd-no-summary")),
        Some("changed") => Err(t!("chat-command-changed")),
        Some("github") => Err(t!("share-login-github")),
        Some("radius") => Err(t!("share-login-radius")),
        Some("share") => Err(t!("share-failed")),
        _ => Err(t!("cmd-sdk-error")),
    }
}

pub fn shortcuts(pi: &Installation, workspace: &Path) -> Result<Vec<[String; 3]>, String> {
    let mut data = invoke(pi, workspace, json!({"action":"keys"}))?;
    serde_json::from_value(data["keys"].take()).map_err(|_| t!("cmd-bad-keys"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceItem {
    pub resource_type: String,
    pub path: String,
    pub display_name: String,
    pub enabled: bool,
    pub origin: String,
    pub scope: String,
    pub source: String,
    pub base_dir: Option<String>,
}

impl ResourceItem {
    fn to_json(&self) -> Value {
        json!({
            "resourceType": self.resource_type,
            "path": self.path,
            "displayName": self.display_name,
            "enabled": self.enabled,
            "origin": self.origin,
            "scope": self.scope,
            "source": self.source,
            "baseDir": self.base_dir,
        })
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            resource_type: value["resourceType"].as_str()?.to_string(),
            path: value["path"].as_str()?.to_string(),
            display_name: value["displayName"].as_str()?.to_string(),
            enabled: value["enabled"].as_bool()?,
            origin: value["origin"].as_str()?.to_string(),
            scope: value["scope"].as_str()?.to_string(),
            source: value["source"].as_str()?.to_string(),
            base_dir: value["baseDir"].as_str().map(str::to_string),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceGroup {
    pub label: String,
    pub origin: String,
    pub scope: String,
    pub source: String,
    pub items: Vec<ResourceItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceCatalog {
    pub has_project: bool,
    pub groups: Vec<ResourceGroup>,
}

#[derive(Clone, Debug)]
pub struct ResourceToggleRequest {
    pub write_scope: String,
    pub item: ResourceItem,
    pub enabled: bool,
}

pub fn parse_resource_catalog(data: Value) -> Result<ResourceCatalog, String> {
    let fail = || t!("cmd-sdk-error");
    let has_project = data["hasProject"].as_bool().unwrap_or(false);
    let raw_groups = data["groups"].as_array().ok_or_else(fail)?;
    let mut groups = Vec::with_capacity(raw_groups.len());
    for group in raw_groups {
        let items = group["items"]
            .as_array()
            .ok_or_else(fail)?
            .iter()
            .filter_map(ResourceItem::from_json)
            .collect();
        groups.push(ResourceGroup {
            label: group["label"].as_str().ok_or_else(fail)?.to_string(),
            origin: group["origin"].as_str().ok_or_else(fail)?.to_string(),
            scope: group["scope"].as_str().ok_or_else(fail)?.to_string(),
            source: group["source"].as_str().ok_or_else(fail)?.to_string(),
            items,
        });
    }
    Ok(ResourceCatalog {
        has_project,
        groups,
    })
}

pub fn list_resources(
    pi: &Installation,
    workspace: Option<&Path>,
    agent_dir: &Path,
    project_trusted: bool,
) -> Result<ResourceCatalog, String> {
    let cwd = workspace.unwrap_or(agent_dir);
    let data = invoke(
        pi,
        cwd,
        json!({
            "action": "resources_list",
            "agentOverride": agent_dir,
            "hasProject": workspace.is_some(),
            "projectTrusted": project_trusted,
        }),
    )?;
    parse_resource_catalog(data)
}

pub fn toggle_resource(
    pi: &Installation,
    workspace: Option<&Path>,
    agent_dir: &Path,
    project_trusted: bool,
    req: &ResourceToggleRequest,
) -> Result<ResourceCatalog, String> {
    let cwd = workspace.unwrap_or(agent_dir);
    let data = invoke(
        pi,
        cwd,
        json!({
            "action": "resources_toggle",
            "agentOverride": agent_dir,
            "hasProject": workspace.is_some(),
            "projectTrusted": project_trusted,
            "writeScope": req.write_scope,
            "item": req.item.to_json(),
            "enabled": req.enabled,
        }),
    )?;
    parse_resource_catalog(data)
}

pub fn expand_scope(
    pi: &Installation,
    workspace: &Path,
    patterns: &[String],
    models: Value,
) -> Result<Vec<String>, String> {
    let data = invoke(
        pi,
        workspace,
        json!({"action":"scope","models":models,"patterns":patterns}),
    )?;
    let mut resolved = Vec::new();
    for pair in data["models"]
        .as_array()
        .ok_or_else(|| t!("cmd-sdk-error"))?
    {
        let Some(key) = pair[0].as_str() else {
            continue;
        };
        resolved.push(match pair[1].as_str() {
            Some(level) => format!("{key}:{level}"),
            None => key.to_owned(),
        });
    }
    if let Some(unmatched) = data["unmatched"].as_array() {
        resolved.extend(
            unmatched
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned),
        );
    }
    Ok(resolved)
}

impl Snapshot {
    pub fn deliver(&self, pi: &Installation, delivery: Delivery) -> Result<Receipt, String> {
        if delivery.online() && pi_updates::offline(pi) {
            return Err(t!("cmd-offline"));
        }
        if Revision::read(self.file.as_deref())? != self.revision
            || (delivery.needs_messages() && (self.revision.is_none() || self.leaf.is_none()))
        {
            return Err(t!("chat-command-changed"));
        }
        let mut input = match &delivery {
            Delivery::Share(target) => {
                json!({"action":"share","target":match target {Target::Gist=>"gist",Target::Radius=>"radius"}})
            }
            Delivery::Report {
                hint,
                attachment,
                upload,
            } => json!({
                "action":"report","hint":hint,"upload":upload,
                "attachment":match attachment {Attachment::None=>"none",Attachment::Session=>"session",Attachment::Summary=>"summary"},
            }),
        };
        input["file"] = json!(self.file);
        input["size"] = json!(self.revision.as_ref().map(|stamp| stamp.bytes));
        input["mtime"] = json!(
            self.revision
                .as_ref()
                .map(|stamp| stamp.modified_ns.to_string())
        );
        input["leaf"] = json!(self.leaf);
        input["id"] = json!(self.id);
        input["level"] = json!(self.thinking);
        input["model"] = self
            .model
            .as_ref()
            .map_or(Value::Null, |(p, id)| json!({"provider":p,"id":id}));
        let result = invoke(pi, &self.workspace, input)?;
        receipt(&self.workspace, &delivery, &result)
    }

    /// 按当前活动分支导出标准 JSONL 会话文件（不经过终端）。
    pub fn export_jsonl(&self, pi: &Installation, output: &Path) -> Result<PathBuf, String> {
        let ext_ok = output
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("jsonl"));
        if !output.is_absolute() || !ext_ok {
            return Err(t!("chat-export-formats"));
        }
        if Revision::read(self.file.as_deref())? != self.revision
            || self.revision.is_none()
            || self.leaf.is_none()
        {
            return Err(t!("chat-command-changed"));
        }
        let result = invoke(
            pi,
            &self.workspace,
            json!({
                "action": "export_jsonl",
                "file": self.file,
                "size": self.revision.as_ref().map(|stamp| stamp.bytes),
                "mtime": self.revision.as_ref().map(|stamp| stamp.modified_ns.to_string()),
                "leaf": self.leaf,
                "id": self.id,
                "output": output,
            }),
        )?;
        let exported = result["exported"]
            .as_str()
            .ok_or_else(|| t!("cmd-sdk-error"))?;
        let path = PathBuf::from(exported);
        if path != output || !path.is_file() {
            return Err(t!("cmd-sdk-error"));
        }
        Ok(path)
    }
}

fn receipt(workspace: &Path, delivery: &Delivery, result: &Value) -> Result<Receipt, String> {
    let fail = || t!("cmd-sdk-error");
    match delivery {
        Delivery::Share(_) => {
            let urls: Vec<_> = result["links"]
                .as_array()
                .ok_or_else(fail)?
                .iter()
                .filter_map(Value::as_str)
                .filter(|s| {
                    s.starts_with("https://")
                        && s.len() <= 4096
                        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
                })
                .take(2)
                .map(str::to_owned)
                .collect();
            if urls.is_empty() {
                return Err(t!("share-failed"));
            }
            Ok(Receipt::Shared(urls))
        }
        Delivery::Report { upload: false, .. } => {
            let name = result["zip"]
                .as_str()
                .filter(|v| {
                    v.starts_with("pi-bug-report-")
                        && v.ends_with(".zip")
                        && v.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"-.".contains(&c))
                })
                .ok_or_else(fail)?;
            let path = workspace.join(name);
            if !path.is_file() || path.is_symlink() {
                return Err(fail());
            }
            Ok(Receipt::Exported(path))
        }
        Delivery::Report { upload: true, .. } => {
            let id = result["report"]
                .as_str()
                .filter(|id| !id.is_empty() && id.len() <= 128 && !id.chars().any(char::is_control))
                .ok_or_else(fail)?;
            Ok(Receipt::Reported(id.to_owned()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_reads_the_tip_and_detects_same_length_replacements() {
        let path = std::env::temp_dir().join(format!("iqpi-review-{}.jsonl", std::process::id()));
        let stamp = || Revision::read(Some(&path)).unwrap().unwrap();
        std::fs::write(
            &path,
            "{\"type\":\"session\",\"id\":\"header\"}\r\n{\"id\":\"abc\"}\r\n\r\n",
        )
        .unwrap();
        let first = stamp();
        assert_eq!(first.last.as_deref(), Some("abc"));
        std::fs::write(
            &path,
            "{\"type\":\"session\",\"id\":\"header\"}\r\n{\"id\":\"xyz\"}\r\n\r\n",
        )
        .unwrap();
        assert_ne!(first, stamp());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn outbound_operations_require_network_and_distinct_receipts() {
        let local = Delivery::Report {
            hint: String::new(),
            attachment: Attachment::None,
            upload: false,
        };
        let remote = Delivery::Share(Target::Gist);
        assert!(!local.online());
        assert!(remote.online());
        let cwd = Path::new(".");
        assert!(
            receipt(
                cwd,
                &remote,
                &json!({"links":["javascript:alert(1)","file:///a"]})
            )
            .is_err()
        );
        assert!(
            receipt(
                cwd,
                &remote,
                &json!({"links":["https://example.test/view/123"]})
            )
            .is_ok()
        );
        assert!(receipt(cwd, &local, &json!({"zip":"pi-bug-report-../out.zip"})).is_err());
        assert!(receipt(cwd, &local, &json!({"report":"123"})).is_err());
    }

    #[test]
    fn jsonl_export_rejects_relative_or_non_jsonl_targets() {
        let snapshot = Snapshot {
            workspace: PathBuf::from("."),
            file: None,
            id: None,
            revision: None,
            leaf: None,
            model: None,
            thinking: None,
        };
        let install = Installation {
            executable: PathBuf::from("pi"),
            version: crate::pi::TESTED_PI,
            launch: crate::pi::Launch::default(),
            capabilities: Default::default(),
            stamp: Default::default(),
        };
        assert!(
            snapshot
                .export_jsonl(&install, Path::new("relative.jsonl"))
                .is_err()
        );
        let abs_txt = std::env::temp_dir().join("notes.txt");
        assert!(snapshot.export_jsonl(&install, &abs_txt).is_err());
    }

    #[test]
    fn resource_catalog_parses_grouped_entries() {
        let parsed = parse_resource_catalog(json!({
            "hasProject": true,
            "groups": [{
                "label": "npm:demo (user)",
                "origin": "package",
                "scope": "user",
                "source": "npm:demo",
                "items": [{
                    "resourceType": "extensions",
                    "path": "/ext/a.ts",
                    "displayName": "a.ts",
                    "enabled": true,
                    "origin": "package",
                    "scope": "user",
                    "source": "npm:demo",
                    "baseDir": "/ext"
                }]
            }]
        }))
        .unwrap();
        assert!(parsed.has_project);
        assert_eq!(parsed.groups.len(), 1);
        assert_eq!(parsed.groups[0].items[0].display_name, "a.ts");
    }
}
