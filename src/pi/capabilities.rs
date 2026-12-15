//! [INPUT]: 已通过 --version 检测的本机 Pi 安装及随包协议说明。
//! [OUTPUT]: 核对 npm 与托管安装目录和协议差异。跟踪当前发行版本。
//! [POS]: 随包说明只提供名称和有限选项。启动参数与 RPC 均由壳内代码定义。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::Version;
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const PACKAGE: &str = "@earendil-works/pi-coding-agent";
const UI: &str = "select confirm input editor notify setStatus setWidget setTitle set_editor_text";

// Pi 1.10.0 的协议基线，包含设置架构里的旧字段。操作由会话模块显式映射。
pub const RPC: &str =
    "prompt steer follow_up abort clear_queue new_session get_state get_messages set_model
    cycle_model get_available_models set_thinking_level cycle_thinking_level
    get_available_thinking_levels set_steering_mode set_follow_up_mode compact
    set_auto_compaction set_auto_retry abort_retry bash abort_bash get_session_stats
    export_html switch_session fork clone get_fork_messages get_entries get_tree
    get_last_assistant_text set_session_name
    get_commands";
pub const TERMINAL: &str =
    "settings model thinking scoped-models login logout llama new resume name session tree
    fork clone compact import copy export share bug trust mcp reload hotkeys changelog
    quit";
const FIELDS: &str =
    "$schema autocompleteMaxVisible branchSummary.reserveTokens branchSummary.skipPrompt
    cacheWarming codemode.inlineBudget codemode.mode collapseChangelog compaction.enabled
    compaction.keepRecentTokens compaction.modelOverrides compaction.reserveTokens
    defaultModel defaultProjectTrust defaultProvider defaultThinkingLevel defaultTools
    deviceId doubleEscapeAction editorPaddingX enableAnalytics enabledModels
    enableSkillCommands extensionChangelogVersions extensions externalEditor followUpMode
    fullscreenCopyOnSelect fullscreenExitOutput fullscreenScrollbar
    fullscreenWheelScrollLines hideThinkingBlock httpIdleTimeoutMs httpProxy
    images.autoResize images.blockImages lastChangelogVersion markdown.codeBlockIndent
    markdown.mermaid modelThinkingLevels notices.cacheMisses notices.cacheWarming
    notices.compactionCosts notices.reasoningDrops npmCommand outputPad packages prompts
    queueMode quietStartup radiusIntroShown retry.baseDelayMs retry.enabled
    retry.maxAgentDelayMs retry.maxDelayMs retry.maxRetries retry.provider.timeoutMs
    retry.provider.maxRetries retry.provider.maxRetryDelayMs
    selfUpdateCommand sessionDir sessionShareDestination shellCommandPrefix shellPath
    showCacheMissNotices showHardwareCursor skills steeringMode terminal.clearOnShrink
    terminal.hyperlinks terminal.images terminal.imageWidthCells terminal.showImages
    terminal.showTerminalProgress terminal.trueColor theme themes thinkingBudgets.high
    thinkingBudgets.low thinkingBudgets.medium thinkingBudgets.minimal trackingId transport
    treeFilterMode tuiMode warnings.anthropicExtraUsage websocketConnectTimeoutMs
    websockets";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub terminal: BTreeSet<String>,
    pub rpc: BTreeSet<String>,
    pub ui: BTreeSet<String>,
    pub settings: BTreeSet<String>,
    pub added: Vec<String>,
    pub missing: Vec<&'static str>,
    pub display: Vec<DisplaySetting>,
    pub changelog: Option<PathBuf>,
    pub manifest: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DisplaySetting {
    pub group: &'static str,
    pub name: String,
    pub choices: Vec<Value>,
}

impl DisplaySetting {
    /// 只接收显示分组里的新开关和短枚举。配置值不会转成 RPC 或启动参数。
    fn read(field: &str, schema: &Value) -> Option<Self> {
        let (section, name) = field.split_once('.')?;
        let group = ["terminal", "markdown", "notices", "warnings"]
            .into_iter()
            .find(|g| *g == section)?;
        if !valid_name(name)
            || name.contains(['.', ':'])
            || matches!(name, "constructor" | "prototype")
        {
            return None;
        }
        let spec = &schema["properties"][group]["properties"][name];
        if ["deprecated", "readOnly", "writeOnly"]
            .iter()
            .any(|k| spec[*k] == true)
            || [
                "const", "allOf", "oneOf", "not", "if", "then", "else", "$ref",
            ]
            .iter()
            .any(|k| spec.get(*k).is_some())
        {
            return None;
        }
        let mut choices = Vec::new();
        if spec["type"] == "boolean" && spec.get("enum").is_none() && spec.get("anyOf").is_none() {
            choices = vec![Value::Bool(true), Value::Bool(false)];
        } else {
            let items = spec["enum"]
                .as_array()
                .or_else(|| spec["anyOf"].as_array())?;
            if !(2..=6).contains(&items.len()) {
                return None;
            }
            for item in items {
                let value = item.get("const").unwrap_or(item);
                if spec.get("type").is_some()
                    && !matches!(
                        (spec["type"].as_str(), value),
                        (Some("boolean"), Value::Bool(_)) | (Some("string"), Value::String(_))
                    )
                {
                    return None;
                }
                if !(value.is_boolean()
                    || value
                        .as_str()
                        .is_some_and(|s| s.len() <= 24 && valid_name(s)))
                    || choices.contains(value)
                {
                    return None;
                }
                choices.push(value.clone());
            }
        }
        Some(Self {
            group,
            name: name.to_owned(),
            choices,
        })
    }
}

fn limited_read(path: &Path) -> Option<String> {
    const LIMIT: u64 = 512 * 1024;
    let file = std::fs::File::open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut data = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut data).ok()?;
    if data.len() as u64 > LIMIT {
        return None;
    }
    String::from_utf8(data).ok()
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&limited_read(path)?).ok()
}

pub(super) fn managed_root(executable: &Path) -> Option<PathBuf> {
    let bin = executable.parent()?;
    if !bin.ends_with("bin") {
        return None;
    }
    let root = bin.parent()?.join("install");
    root.join("managed-install.json").is_file().then_some(root)
}

pub(super) fn package_dir(executable: &Path, version: Version) -> Option<PathBuf> {
    let parent = executable.parent()?;
    let real = std::fs::canonicalize(executable).unwrap_or_else(|_| executable.to_owned());
    // 支持 Windows npm、项目内 .bin、Unix 链接和独立安装目录。
    let modules = if parent.ends_with(".bin") {
        parent.parent()?.to_owned()
    } else {
        parent.join("node_modules")
    };
    std::iter::once(modules.join(PACKAGE))
        .chain(managed_root(executable).map(|root| {
            root.join("releases")
                .join(version.to_string())
                .join("node_modules")
                .join(PACKAGE)
        }))
        .chain(real.ancestors().skip(1).take(3).map(Path::to_owned))
        .find(|root| {
            read_json(&root.join("package.json"))
                .is_some_and(|v| v["name"] == PACKAGE && v["version"] == version.to_string())
        })
}

pub fn valid_name(s: &str) -> bool {
    (1..=80).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.:".contains(&b))
}

fn slash_names(doc: &str) -> BTreeSet<String> {
    doc.lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix('|')?
                .trim_start()
                .strip_prefix("\x60/")
        })
        .filter_map(|usage| usage.split([' ', '\x60']).next())
        .filter(|name| valid_name(name))
        .take(256)
        .map(str::to_owned)
        .collect()
}

fn rpc_names(doc: &str) -> BTreeSet<String> {
    doc.lines()
        .filter_map(|line| line.strip_prefix("### "))
        .map(|line| line.trim().trim_matches('\x60'))
        .filter(|name| valid_name(name))
        .take(256)
        .map(str::to_owned)
        .collect()
}

fn fields(schema: &Value) -> BTreeSet<String> {
    fn visit(out: &mut BTreeSet<String>, schema: &Value, base: &str, depth: usize) {
        let Some(props) = schema["properties"].as_object() else {
            return;
        };
        for (key, value) in props.iter().take(256) {
            if out.len() >= 512 {
                break;
            }
            if !valid_name(key) && key != "$schema" {
                continue;
            }
            let name = if base.is_empty() {
                key.clone()
            } else {
                format!("{base}.{key}")
            };
            if depth < 4 && value["properties"].is_object() {
                visit(out, value, &name, depth + 1);
            } else {
                out.insert(name);
            }
        }
    }
    let mut result = BTreeSet::new();
    visit(&mut result, schema, "", 0);
    result
}

impl Capabilities {
    pub fn read(path: &Path, version: Version) -> Self {
        let Some(root) = package_dir(path, version) else {
            return Self::default();
        };
        let docs = |name: &str| limited_read(&root.join("docs").join(name)).unwrap_or_default();
        let changelog = root.join("CHANGELOG.md");
        let schema = read_json(&root.join("schemas/settings.schema.json")).unwrap_or_default();
        let mut caps = Self {
            terminal: slash_names(&docs("slash-commands.md")),
            rpc: rpc_names(&docs("rpc-commands.md")),
            ui: rpc_names(&docs("rpc-extension-ui.md")),
            settings: fields(&schema),
            changelog: changelog.is_file().then_some(changelog),
            manifest: Some(root.join("package.json")),
            ..Self::default()
        };
        // 只在探测安装时比对，滚动设置页和流式输出无需重复扫描清单。
        caps.added = caps.additions();
        caps.missing = caps.missing_rpc();
        caps.display = caps
            .added
            .iter()
            .filter_map(|key| DisplaySetting::read(key, &schema))
            .take(16)
            .collect();
        caps
    }

    fn additions(&self) -> Vec<String> {
        let mut result = Vec::new();
        for (keys, known, prefix) in [
            (&self.terminal, TERMINAL, "/"),
            (&self.rpc, RPC, "RPC "),
            (&self.ui, UI, "UI "),
            (&self.settings, FIELDS, ""),
        ] {
            result.extend(
                keys.iter()
                    .filter(|k| !known.split_whitespace().any(|v| v == *k))
                    .map(|k| format!("{prefix}{k}")),
            );
        }
        result
    }

    fn missing_rpc(&self) -> Vec<&'static str> {
        // 无文档的单文件安装不能凭空判定命令消失。
        let mut missing = Vec::new();
        if self.rpc.contains("get_state") || self.rpc.contains("prompt") {
            missing.extend(RPC.split_whitespace().filter(|k| !self.rpc.contains(*k)));
        }
        if self.ui.contains("select") || self.ui.contains("notify") {
            missing.extend(UI.split_whitespace().filter(|k| !self.ui.contains(*k)));
        }
        missing
    }
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Stamp {
    exe: Option<SystemTime>,
    package: Option<SystemTime>,
    release: Option<SystemTime>,
}

impl Stamp {
    pub fn read(exe: &Path, manifest: Option<&Path>) -> Self {
        let modified = |path: &Path| std::fs::metadata(path).ok()?.modified().ok();
        Self {
            exe: modified(exe),
            package: manifest.and_then(modified),
            release: managed_root(exe).and_then(|root| modified(&root.join("current-version"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn future_controls_only_use_finite_display_values() {
        let schema = serde_json::json!({"properties":{
            "terminal":{"properties":{
                "brightness":{"enum":["light","dark"]},
                "hints":{"type":"boolean"},
                "mode":{"anyOf":[{"const":true},{"const":"auto"}]},
                "script":{"enum":["one","cmd /c"]},
                "private":{"type":"boolean","writeOnly":true},
                "retired":{"type":"boolean","deprecated":true},
                "nested.flag":{"type":"boolean"},
                "wide":{"enum":[true,false,"x","y","z","a","b"]},
                "constructor":{"type":"boolean"}
            }},
            "danger":{"properties":{"execute":{"type":"boolean"}}}
        }});
        let read = |key: &str| DisplaySetting::read(key, &schema).map(|s| s.choices);
        assert_eq!(
            read("terminal.brightness").unwrap(),
            [Value::from("light"), Value::from("dark")]
        );
        assert_eq!(read("terminal.hints").unwrap(), [true, false]);
        assert_eq!(
            read("terminal.mode").unwrap(),
            [Value::Bool(true), Value::from("auto")]
        );
        for bad in [
            "danger.execute",
            "terminal.nested.flag",
            "terminal.private",
            "terminal.retired",
            "terminal.script",
            "terminal.wide",
            "terminal.constructor",
            "terminal.nope",
            "/something",
            "RPC future",
        ] {
            assert!(read(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn new_extension_dialogs_are_detected_without_assuming_support() {
        let caps = Capabilities {
            ui: rpc_names(
                "### select\n### notify\n### newDialog\n### Value response (select, input, editor)\n",
            ),
            ..Default::default()
        };
        assert_eq!(caps.additions(), ["UI newDialog"]);
        assert!(caps.missing_rpc().contains(&"setStatus"));
        assert!(!caps.missing_rpc().contains(&"prompt"));
    }

    #[test]
    fn new_descriptions_only_supply_names_and_never_arguments() {
        let doc = "| \x60/model [provider/model]\x60 | ok |\n| \x60/new-cmd <file>\x60 | x |\n| \x60/a&b\x60 |\n| \x60/../../url\x60 |\n| \x60/--opt\x60 |";
        let caps = Capabilities {
            terminal: slash_names(doc),
            rpc: rpc_names("### get_state\n### new_action\n### read a file\n## not_a_command\n"),
            settings: fields(
                &serde_json::json!({"properties":{"shellPath":{},"retry":{"properties":{"future":{},"enabled":{}}}}}),
            ),
            ..Default::default()
        };
        assert_eq!(
            caps.additions(),
            ["/new-cmd", "RPC new_action", "retry.future"]
        );
        assert!(caps.missing_rpc().contains(&"prompt"));
        assert!(!caps.missing_rpc().contains(&"get_state"));
        assert!(Capabilities::default().missing_rpc().is_empty());
        assert_eq!(RPC.split_whitespace().count(), 33);
        assert_eq!(TERMINAL.split_whitespace().count(), 26);
    }

    #[test]
    fn ignores_docs_from_a_different_installation_or_version() {
        let dir = std::env::temp_dir().join(format!(
            "iqpi-cap-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let root = dir.join("node_modules").join(PACKAGE);
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::fs::write(
            root.join("docs/rpc-commands.md"),
            "### get_state\n### hello",
        )
        .unwrap();
        let exe = dir.join("pi.cmd");
        for (package, version, found) in [
            (PACKAGE, "1.10.1", false),
            ("other", "1.10.0", false),
            (PACKAGE, "1.10.0", true),
        ] {
            std::fs::write(
                root.join("package.json"),
                serde_json::json!({"name":package,"version":version}).to_string(),
            )
            .unwrap();
            let caps = Capabilities::read(&exe, super::super::TESTED_PI);
            assert_eq!(caps.rpc.contains("hello"), found);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
