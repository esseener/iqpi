//! [INPUT]: 当前项目的启动配置、pi::settings_file 提供的带锁读写与 CLI。
//! [OUTPUT]: 按目录读写 Pi 偏好并执行用户指定的包操作。
//! [POS]: 设置弹窗的配置边界，保留非目标字段。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! 所有读写均以选中的配置目录为准。便携、命名、终端配置可以共存。

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value};

use crate::pi::registry::{download_json, npm_name};
pub use crate::pi::settings_file::read as read_settings;
use crate::pi::{Installation, Launch};
use crate::platform;
use crate::sessions;

/// Which Pi configuration directory is being edited / managed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum PiScope {
    /// iqpi's isolated agent directory (`<exe_dir>/agent`, e.g. `D:\iqpi\agent`).
    #[default]
    IqpiAgent,
    /// 用户为当前项目选定的命名配置。
    Setup { name: String, directory: PathBuf },
    /// Global terminal Pi directory (`~/.pi/agent`).
    TerminalGlobal,
}

impl PiScope {
    pub fn for_project(name: Option<&str>, launch: &Launch, project: Option<&Path>) -> Self {
        if let (Some(name), Some(directory)) = (name, launch.agent_directory()) {
            Self::Setup {
                name: name.to_owned(),
                directory: project.map_or_else(|| directory.clone(), |path| path.join(&directory)),
            }
        } else {
            Self::IqpiAgent
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Setup { name, .. } => name.clone(),
            Self::IqpiAgent => t!("pi-scope-iqpi"),
            Self::TerminalGlobal => t!("pi-scope-terminal"),
        }
    }

    pub fn agent_dir(&self) -> Option<PathBuf> {
        match self {
            Self::Setup { directory, .. } => Some(directory.clone()),
            Self::IqpiAgent => Launch::default().agent_directory(),
            Self::TerminalGlobal => {
                sessions::home_directory().map(|home| home.join(".pi").join("agent"))
            }
        }
    }

    pub fn settings_path(&self) -> Option<PathBuf> {
        Some(self.agent_dir()?.join("settings.json"))
    }

    /// True when `IqpiAgent` and `TerminalGlobal` point to two distinct folders.
    pub fn has_distinct_scopes(&self) -> bool {
        match (self.agent_dir(), Self::TerminalGlobal.agent_dir()) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        }
    }
}

/// Official Pi built-in extensions toggled via `-builtin:<name>` in `extensions`.
pub const BUILTIN_EXTENSIONS: [(&str, &str); 4] = [
    ("builtin:mcp", "pi-ext-mcp-desc"),
    ("builtin:codemode", "pi-ext-codemode-desc"),
    ("builtin:tool-search", "pi-ext-tool-search-desc"),
    ("builtin:llama.cpp", "pi-ext-llama-desc"),
];

/// All official Pi built-in tool names configurable in `defaultTools`.
pub const BUILTIN_TOOLS: [&str; 10] = [
    "read",
    "bash",
    "powershell",
    "edit",
    "write",
    "grep",
    "find",
    "ls",
    "codemode",
    "tool_search",
];

/// Tools active by default in Pi when `defaultTools` is omitted.
pub const DEFAULT_ACTIVE_TOOLS: [&str; 4] = ["read", "bash", "edit", "write"];

/// One installed package entry from `settings.json`'s `packages` array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledPackage {
    pub source: String,
    pub filtered: bool,
}

/// One search result from the official Pi package registry (`npm` `keywords:pi-package`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryPackage {
    pub name: String,
    pub version: String,
    pub description: String,
    pub homepage: Option<String>,
    pub npm_source: String,
}

/// Loads `settings.json` for a Pi scope as a JSON object (empty object if absent).
pub fn load_settings(scope: &PiScope) -> Result<(PathBuf, Value), String> {
    let path = scope.settings_path().ok_or_else(|| t!("pi-cfg-no-path"))?;
    let value = read_settings(&path)?;
    Ok((path, value))
}

pub fn edit_settings(
    scope: &PiScope,
    change: impl FnOnce(&mut Value) -> Result<bool, String>,
) -> Result<Value, String> {
    let path = scope.settings_path().ok_or_else(|| t!("pi-cfg-no-path"))?;
    crate::pi::settings_file::edit(&path, change)
}

/// Reads a nested value at `path` (e.g. `&["compaction", "reserveTokens"]`).
pub fn get_nested<'a>(root: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut cursor = root;
    for key in path {
        cursor = cursor.get(*key)?;
    }
    Some(cursor)
}

/// Sets or removes (`None`) a nested value at `path`, creating intermediate objects
/// as needed and cleaning empty parent objects when removing.
pub fn set_nested(root: &mut Value, path: &[&str], value: Option<Value>) {
    let Some((&last, parents)) = path.split_last() else {
        return;
    };
    if !root.is_object() {
        *root = Value::Object(Map::new());
    }
    match value {
        Some(val) => {
            let mut cursor = root;
            for &segment in parents {
                let obj = cursor.as_object_mut().expect("object");
                cursor = obj
                    .entry(segment.to_string())
                    .or_insert_with(|| Value::Object(Map::new()));
                if !cursor.is_object() {
                    *cursor = Value::Object(Map::new());
                }
            }
            cursor
                .as_object_mut()
                .expect("object")
                .insert(last.to_string(), val);
        }
        None => {
            remove_nested_recursive(root, parents, last);
        }
    }
}

fn remove_nested_recursive(cursor: &mut Value, parents: &[&str], last: &str) {
    let Some(obj) = cursor.as_object_mut() else {
        return;
    };
    if let Some((&first, rest)) = parents.split_first() {
        let mut remove_parent = false;
        if let Some(child) = obj.get_mut(first) {
            remove_nested_recursive(child, rest, last);
            if child.as_object().is_some_and(Map::is_empty) {
                remove_parent = true;
            }
        }
        if remove_parent {
            obj.remove(first);
        }
    } else {
        obj.remove(last);
    }
}

/// 若新版 Pi 改用了另一种结构，不能为写入一个选项而清除同组数据。
fn writable_parents(root: &Value, path: &[&str]) -> bool {
    let Some((_, parents)) = path.split_last() else {
        return false;
    };
    let mut cursor = root;
    for key in parents {
        let Some(child) = cursor.get(*key) else {
            return true;
        };
        if !child.is_object() {
            return false;
        }
        cursor = child;
    }
    true
}

pub fn update_setting(
    scope: &PiScope,
    path: &[&str],
    value: Option<Value>,
) -> Result<Value, String> {
    edit_settings(scope, |root| {
        if get_nested(root, path) == value.as_ref() {
            return Ok(false);
        }
        if !writable_parents(root, path) {
            return Err(t!("pi-cfg-conflict", field = path.join(".")));
        }
        set_nested(root, path, value);
        Ok(true)
    })
}

/// Computes the effective set of enabled built-in tools from `defaultTools`.
pub fn resolved_tools(root: &Value) -> Vec<String> {
    let Some(arr) = root.get("defaultTools").and_then(Value::as_array) else {
        return DEFAULT_ACTIVE_TOOLS
            .iter()
            .map(|s| (*s).to_string())
            .collect();
    };
    // Pi 区分缺少 defaultTools 和显式空数组。
    if arr.is_empty() {
        return Vec::new();
    }
    let entries: Vec<&str> = arr.iter().filter_map(Value::as_str).collect();
    let has_plain = entries
        .iter()
        .any(|e| !e.starts_with('+') && !e.starts_with('-'));
    let mut active: Vec<String> = if has_plain {
        entries
            .iter()
            .filter(|e| !e.starts_with('+') && !e.starts_with('-'))
            .map(|s| (*s).to_string())
            .collect()
    } else {
        DEFAULT_ACTIVE_TOOLS
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    };
    for entry in entries {
        if let Some(name) = entry.strip_prefix('+') {
            if !active.iter().any(|t| t == name) {
                active.push(name.to_string());
            }
        } else if let Some(name) = entry.strip_prefix('-') {
            active.retain(|t| t != name);
        }
    }
    active
}

fn check_selection(root: &Value, field: &str) -> Result<(), String> {
    if let Some(value) = root.get(field)
        && !value
            .as_array()
            .is_some_and(|items| items.iter().all(Value::is_string))
    {
        return Err(t!("pi-cfg-conflict", field = field));
    }
    Ok(())
}

/// Toggles one tool in `defaultTools`. When the resulting list matches Pi's
/// default 4 tools (`read`, `bash`, `edit`, `write`), removes the key so
/// `settings.json` stays clean.
pub fn toggle_tool(root: &mut Value, tool: &str) -> Result<(), String> {
    check_selection(root, "defaultTools")?;
    let mut active = resolved_tools(root);
    if active.iter().any(|t| t == tool) {
        active.retain(|t| t != tool);
    } else {
        active.push(tool.to_string());
    }
    // Keep canonical order for known tools, then any custom tool names.
    let mut ordered: Vec<String> = BUILTIN_TOOLS
        .iter()
        .filter(|name| active.iter().any(|a| a == *name))
        .map(|s| (*s).to_string())
        .collect();
    for item in active {
        if !ordered.contains(&item) {
            ordered.push(item);
        }
    }
    let is_default = ordered.len() == DEFAULT_ACTIVE_TOOLS.len()
        && DEFAULT_ACTIVE_TOOLS
            .iter()
            .all(|d| ordered.iter().any(|o| o == d));
    if is_default {
        set_nested(root, &["defaultTools"], None);
    } else {
        set_nested(
            root,
            &["defaultTools"],
            Some(Value::Array(
                ordered.into_iter().map(Value::String).collect(),
            )),
        );
    }
    Ok(())
}

/// Returns true unless `extensions` explicitly contains `-<builtin_name>`.
pub fn is_builtin_extension_enabled(root: &Value, builtin: &str) -> bool {
    let disabled_marker = format!("-{builtin}");
    let Some(arr) = root.get("extensions").and_then(Value::as_array) else {
        return true;
    };
    !arr.iter()
        .filter_map(Value::as_str)
        .any(|entry| entry == disabled_marker)
}

/// Toggles an official Pi built-in extension (`builtin:mcp`, etc.) in
/// `extensions` cleanly without disturbing custom user extension paths.
pub fn toggle_builtin_extension(root: &mut Value, builtin: &str) -> Result<(), String> {
    check_selection(root, "extensions")?;
    let disabled_marker = format!("-{builtin}");
    let enabled_marker = format!("+{builtin}");
    let mut list: Vec<Value> = root
        .get("extensions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let currently_disabled = list
        .iter()
        .any(|v| v.as_str() == Some(disabled_marker.as_str()));
    list.retain(|v| {
        v.as_str() != Some(disabled_marker.as_str()) && v.as_str() != Some(enabled_marker.as_str())
    });
    if !currently_disabled {
        list.push(Value::String(disabled_marker));
    }
    if list.is_empty() {
        set_nested(root, &["extensions"], None);
    } else {
        set_nested(root, &["extensions"], Some(Value::Array(list)));
    }
    Ok(())
}

/// Lists packages declared in `settings.json`'s `packages` array.
pub fn installed_packages(root: &Value) -> Vec<InstalledPackage> {
    let Some(arr) = root.get("packages").and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|entry| {
            if let Some(source) = entry.as_str() {
                Some(InstalledPackage {
                    source: source.to_string(),
                    filtered: false,
                })
            } else if let Some(obj) = entry.as_object() {
                let source = obj.get("source")?.as_str()?;
                Some(InstalledPackage {
                    source: source.to_string(),
                    filtered: true,
                })
            } else {
                None
            }
        })
        .collect()
}

/// True when `pkg_name` (e.g. `pi-web-access`) is already installed in `packages`.
pub fn is_npm_package_installed(packages: &[InstalledPackage], pkg_name: &str) -> bool {
    packages.iter().any(|pkg| {
        let Some(spec) = pkg.source.strip_prefix("npm:") else {
            return false;
        };
        let stripped = strip_npm_version(spec);
        stripped == pkg_name
    })
}

fn strip_npm_version(spec: &str) -> &str {
    // Scoped packages start with `@scope/name@1.0.0`.
    if let Some(rest) = spec.strip_prefix('@') {
        if let Some(at) = rest.find('@') {
            return &spec[..at + 1];
        }
        return spec;
    }
    spec.split('@').next().unwrap_or(spec)
}

/// 只同步可移植偏好。保留各目录自己的信任、命令、代理、插件与凭据。
pub fn sync_preferences(from: &PiScope, to: &PiScope) -> Result<(), String> {
    let (_, src) = load_settings(from)?;
    edit_settings(to, |dst| Ok(copy_preferences(&src, dst))).map(|_| ())
}

fn copy_preferences(src: &Value, dst: &mut Value) -> bool {
    const PORTABLE: &[&str] = &[
        "defaultModel",
        "defaultProvider",
        "defaultThinkingLevel",
        "thinkingBudgets.minimal",
        "thinkingBudgets.low",
        "thinkingBudgets.medium",
        "thinkingBudgets.high",
        "hideThinkingBlock",
        "steeringMode",
        "followUpMode",
        "doubleEscapeAction",
        "cacheWarming",
        "compaction.enabled",
        "compaction.reserveTokens",
        "compaction.keepRecentTokens",
        "branchSummary.reserveTokens",
        "branchSummary.skipPrompt",
        "quietStartup",
        "tuiMode",
        "outputPad",
        "editorPaddingX",
        "autocompleteMaxVisible",
        "showHardwareCursor",
        "fullscreenCopyOnSelect",
        "fullscreenScrollbar",
        "fullscreenExitOutput",
        "fullscreenWheelScrollLines",
        "treeFilterMode",
        "terminal.hyperlinks",
        "terminal.images",
        "terminal.trueColor",
        "terminal.clearOnShrink",
        "terminal.imageWidthCells",
        "terminal.showImages",
        "terminal.showTerminalProgress",
        "images.autoResize",
        "images.blockImages",
        "markdown.mermaid",
        "markdown.codeBlockIndent",
        "transport",
        "httpIdleTimeoutMs",
        "websocketConnectTimeoutMs",
        "retry.enabled",
        "retry.maxRetries",
        "retry.baseDelayMs",
        "retry.maxAgentDelayMs",
        "retry.provider.timeoutMs",
        "retry.provider.maxRetries",
        "retry.provider.maxRetryDelayMs",
        "collapseChangelog",
        "notices.cacheMisses",
        "notices.cacheWarming",
        "notices.compactionCosts",
        "notices.reasoningDrops",
        "warnings.anthropicExtraUsage",
    ];
    let mut changed = false;
    for key in PORTABLE {
        let path: Vec<_> = key.split('.').collect();
        if let Some(value) = get_nested(src, &path)
            && matches!(value, Value::String(_) | Value::Number(_) | Value::Bool(_))
            && writable_parents(dst, &path)
            && get_nested(dst, &path) != Some(value)
        {
            set_nested(dst, &path, Some(value.clone()));
            changed = true;
        }
    }
    changed
}

/// Builds a hidden `pi` CLI command bound to the chosen scope (`PI_CODING_AGENT_DIR`).
fn scoped_pi_command(installation: &Installation, scope: PiScope) -> Result<Command, String> {
    let agent_dir = scope.agent_dir().ok_or_else(|| t!("pi-cfg-no-path"))?;
    let mut cmd = installation.command();
    cmd.env("PI_CODING_AGENT_DIR", &agent_dir);
    platform::hide_console(&mut cmd);
    Ok(cmd)
}

fn validate_source(source: &str) -> Result<&str, String> {
    let source = source.trim();
    if source.is_empty() {
        return Err(t!("pi-pkg-empty-source"));
    }
    if source.starts_with('-') || source.chars().any(char::is_control) {
        return Err(t!("pi-pkg-invalid-source"));
    }
    Ok(source)
}

pub fn run_install_package(
    installation: &Installation,
    scope: PiScope,
    source: &str,
) -> Result<(), String> {
    run_package(installation, scope, ["install", validate_source(source)?])
}

pub fn run_remove_package(
    installation: &Installation,
    scope: PiScope,
    source: &str,
) -> Result<(), String> {
    run_package(installation, scope, ["remove", validate_source(source)?])
}

pub fn run_update_packages(installation: &Installation, scope: PiScope) -> Result<(), String> {
    run_package(installation, scope, ["update", "--extensions"])
}

fn run_package(installation: &Installation, scope: PiScope, args: [&str; 2]) -> Result<(), String> {
    let mut cmd = scoped_pi_command(installation, scope)?;
    crate::pi::run_with_timeout(cmd.args(args), std::time::Duration::from_secs(180))
        .map(|_| ())
        .map_err(|_| t!("pi-pkg-command-failed"))
}

/// Queries the official npm registry behind `pi.dev/packages` (`keywords:pi-package`).
pub fn search_official_packages(query: &str) -> Result<Vec<RegistryPackage>, String> {
    let query = query.trim();
    let text = if query.is_empty() {
        "keywords:pi-package".to_string()
    } else {
        format!("keywords:pi-package {}", query)
    };
    let encoded = url_encode(&text);
    let url = format!("https://registry.npmjs.org/-/v1/search?text={encoded}&size=12");

    parse_npm_search_response(&download_json(&url, "524288")?)
}

pub fn parse_npm_search_response(bytes: &[u8]) -> Result<Vec<RegistryPackage>, String> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid registry response: {e}"))?;
    let objects = value["objects"]
        .as_array()
        .ok_or_else(|| "missing objects in registry response".to_string())?;
    let mut out = Vec::with_capacity(objects.len().min(12));
    for entry in objects.iter().take(12) {
        let pkg = &entry["package"];
        let Some(name) = pkg["name"].as_str() else {
            continue;
        };
        let version = pkg["version"].as_str().unwrap_or("").to_string();
        let description = pkg["description"].as_str().unwrap_or("").to_string();
        let npm_source = format!("npm:{name}");
        if npm_name(&npm_source).is_none() {
            continue;
        }
        let homepage = ["homepage", "repository", "npm"]
            .into_iter()
            .filter_map(|key| pkg["links"][key].as_str())
            .find(|url| {
                url.starts_with("https://")
                    && !url.contains(char::is_whitespace)
                    && !url.contains(char::is_control)
            })
            .map(str::to_string);
        out.push(RegistryPackage {
            npm_source,
            name: name.to_string(),
            version,
            description,
            homepage,
        });
    }
    Ok(out)
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b':' => {
                out.push(byte as char);
            }
            b' ' => out.push_str("%20"),
            other => {
                use std::fmt::Write as _;
                let _ = write!(&mut out, "%{other:02X}");
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn selected_profile_never_writes_to_a_different_directory() {
        let root = std::env::temp_dir().join(format!("iqpi-profile-{}", std::process::id()));
        let launch = Launch {
            agent_dir: Some(root.join("work")),
            ..Launch::default()
        };
        let profile = PiScope::for_project(Some("work"), &launch, Some(&root));
        let another = PiScope::for_project(
            Some("other"),
            &Launch {
                agent_dir: Some(root.join("other")),
                ..Launch::default()
            },
            Some(&root),
        );
        assert_eq!(
            profile.settings_path().unwrap(),
            root.join("work/settings.json")
        );
        assert_eq!(profile.label(), "work");
        update_setting(
            &profile,
            &["defaultModel"],
            Some(serde_json::json!("private-model")),
        )
        .unwrap();
        assert_eq!(
            load_settings(&profile).unwrap().1["defaultModel"],
            "private-model"
        );
        assert!(
            load_settings(&another)
                .unwrap()
                .1
                .get("defaultModel")
                .is_none()
        );
        assert!(!another.settings_path().unwrap().exists());
        std::fs::remove_file(profile.settings_path().unwrap()).unwrap();
        std::fs::remove_dir(root.join("work")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn nested_settings_set_and_remove_cleanly() {
        let mut root = json!({ "defaultProvider": "magpie" });
        set_nested(
            &mut root,
            &["compaction", "reserveTokens"],
            Some(json!(24000)),
        );
        assert_eq!(
            get_nested(&root, &["compaction", "reserveTokens"]).and_then(Value::as_u64),
            Some(24000)
        );
        set_nested(&mut root, &["compaction", "reserveTokens"], None);
        // Empty parent object is pruned cleanly.
        assert!(root.get("compaction").is_none());
        assert_eq!(root["defaultProvider"].as_str(), Some("magpie"));
    }

    #[test]
    fn empty_selection_stays_empty_after_the_last_tool_is_disabled() {
        let mut root = json!({"defaultTools": ["read"]});
        toggle_tool(&mut root, "read").unwrap();
        assert_eq!(root["defaultTools"], json!([]));
        assert!(resolved_tools(&root).is_empty());
        toggle_tool(&mut root, "find").unwrap();
        assert_eq!(resolved_tools(&root), vec!["find"]);
    }

    #[test]
    fn unexpected_selection_shapes_are_never_replaced() {
        let mut root = json!({"defaultTools":{"v2":["x"]},"extensions":["x",{"source":"y"}]});
        let before = root.clone();
        assert!(toggle_tool(&mut root, "read").is_err());
        assert!(toggle_builtin_extension(&mut root, "builtin:mcp").is_err());
        assert_eq!(root, before);
    }

    #[test]
    fn future_groups_and_nonportable_values_survive_sync() {
        let src = json!({"terminal":{"hyperlinks":true},"retry":{"provider":{"maxRetries":2}},"theme":"other","notices":{"cacheWarming":true}});
        let mut dst = json!({"terminal":"custom","retry":{"provider":[1]}});
        assert!(!writable_parents(&dst, &["terminal", "hyperlinks"]));
        assert!(!writable_parents(
            &dst,
            &["retry", "provider", "maxRetries"]
        ));
        assert!(copy_preferences(&src, &mut dst));
        assert_eq!(
            dst,
            json!({"terminal":"custom","retry":{"provider":[1]},"notices":{"cacheWarming":true}})
        );
    }

    #[test]
    fn syncing_keeps_local_commands_trust_plugins_and_unknown_preferences() {
        let src = json!({
            "defaultModel":"new", "defaultProjectTrust":"always", "selfUpdateCommand":["custom"],
            "shellCommandPrefix":"local", "httpProxy":"local", "packages":["a"],
            "retry":{"maxRetries":2,"unknown":"source"}, "custom":true
        });
        let mut dst = json!({"packages":["b"],"retry":{"unknown":"target"}});
        assert!(copy_preferences(&src, &mut dst));
        assert_eq!(
            dst,
            json!({"defaultModel":"new","packages":["b"],"retry":{"unknown":"target","maxRetries":2}})
        );
        assert!(!copy_preferences(&src, &mut dst));
    }

    #[test]
    fn default_tools_toggle_and_restore_clean_default() {
        let mut root = json!({});
        assert_eq!(resolved_tools(&root), vec!["read", "bash", "edit", "write"]);
        toggle_tool(&mut root, "grep").unwrap();
        assert!(resolved_tools(&root).contains(&"grep".to_string()));
        toggle_tool(&mut root, "grep").unwrap();
        // Restoring the exact 4 defaults removes the override key.
        assert!(root.get("defaultTools").is_none());
    }

    #[test]
    fn builtin_extension_toggle_preserves_other_extensions() {
        let mut root = json!({ "extensions": ["./custom.ts"] });
        assert!(is_builtin_extension_enabled(&root, "builtin:mcp"));
        toggle_builtin_extension(&mut root, "builtin:mcp").unwrap();
        assert!(!is_builtin_extension_enabled(&root, "builtin:mcp"));
        assert_eq!(root["extensions"], json!(["./custom.ts", "-builtin:mcp"]));
        toggle_builtin_extension(&mut root, "builtin:mcp").unwrap();
        assert!(is_builtin_extension_enabled(&root, "builtin:mcp"));
        assert_eq!(root["extensions"], json!(["./custom.ts"]));
    }

    #[test]
    fn npm_package_matching_handles_versions_and_scopes() {
        let installed = vec![
            InstalledPackage {
                source: "npm:pi-web-access@0.48.0".into(),
                filtered: false,
            },
            InstalledPackage {
                source: "npm:@scope/pi-tool@1.2.3".into(),
                filtered: true,
            },
        ];
        assert!(is_npm_package_installed(&installed, "pi-web-access"));
        assert!(is_npm_package_installed(&installed, "@scope/pi-tool"));
        assert!(!is_npm_package_installed(&installed, "pi-subagents"));
    }

    #[test]
    fn sources_are_arguments_and_registry_links_are_web_only() {
        for bad in ["", " --help", "npm:test\n--global", "git:one\0other"] {
            assert!(validate_source(bad).is_err());
        }
        assert_eq!(
            validate_source("C:/My Folder/pkg").unwrap(),
            "C:/My Folder/pkg"
        );
        let results = parse_npm_search_response(br#"{"objects":[
            {"package":{"name":"ok","links":{"homepage":"file:///local.txt"}}},
            {"package":{"name":"bad/name"}},
            {"package":{"name":"@org/tool","links":{"homepage":"local:app","npm":"https://example.org/tool"}}}
        ]}"#).unwrap();
        assert_eq!(results.len(), 2);
        assert!(results[0].homepage.is_none());
        assert_eq!(
            results[1].homepage.as_deref(),
            Some("https://example.org/tool")
        );
    }

    #[test]
    fn parses_npm_registry_search_payload() {
        let sample = br#"{
            "objects": [{
                "package": {
                    "name": "pi-web-access",
                    "version": "0.48.0",
                    "description": "Web search & fetch",
                    "links": { "homepage": "https://example.com" }
                }
            }]
        }"#;
        let pkgs = parse_npm_search_response(sample).unwrap();
        assert_eq!(pkgs.len(), 1);
        assert_eq!(pkgs[0].npm_source, "npm:pi-web-access");
        assert_eq!(pkgs[0].homepage.as_deref(), Some("https://example.com"));
    }
}
