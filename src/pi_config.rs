//! Direct manager for Pi CLI configuration (`settings.json`) and Pi
//! packages/extensions (`pi install`, `pi remove`, `pi update --extensions`,
//! built-in extensions, and official `keywords:pi-package` registry search).
//!
//! Supports targeting either:
//! - `PiScope::IqpiAgent`: iqpi's isolated agent directory (`D:\iqpi\agent`)
//! - `PiScope::TerminalGlobal`: the user's terminal Pi directory (`~/.pi/agent`)
//!
//! All edits preserve unknown fields and existing JSON keys safely.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value};

use crate::pi::{Installation, Launch};
use crate::platform;
use crate::sessions;
use crate::settings::strip_jsonc;

/// Which Pi configuration directory is being edited / managed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PiScope {
    /// iqpi's isolated agent directory (`<exe_dir>/agent`, e.g. `D:\iqpi\agent`).
    #[default]
    IqpiAgent,
    /// Global terminal Pi directory (`~/.pi/agent`).
    TerminalGlobal,
}

impl PiScope {
    pub fn agent_dir(self) -> Option<PathBuf> {
        match self {
            Self::IqpiAgent => Launch::default()
                .isolated_agent_directory()
                .or_else(|| {
                    let sibling = sessions::app_data_directory()?.parent()?.join("agent");
                    sibling.is_dir().then_some(sibling)
                })
                .or_else(|| Launch::default().agent_directory()),
            Self::TerminalGlobal => sessions::home_directory().map(|home| home.join(".pi").join("agent")),
        }
    }

    pub fn settings_path(self) -> Option<PathBuf> {
        Some(self.agent_dir()?.join("settings.json"))
    }

    /// True when `IqpiAgent` and `TerminalGlobal` point to two distinct folders.
    pub fn has_distinct_scopes() -> bool {
        match (Self::IqpiAgent.agent_dir(), Self::TerminalGlobal.agent_dir()) {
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
pub fn load_settings(scope: PiScope) -> Result<(PathBuf, Value), String> {
    let path = scope
        .settings_path()
        .ok_or_else(|| t!("pi-cfg-no-path"))?;
    if !path.exists() {
        return Ok((path, Value::Object(Map::new())));
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let stripped = strip_jsonc(&text);
    let trimmed = stripped.trim();
    if trimmed.is_empty() {
        return Ok((path, Value::Object(Map::new())));
    }
    let value: Value =
        serde_json::from_str(trimmed).map_err(|e| format!("{}: {e}", path.display()))?;
    if !value.is_object() {
        return Err(t!("settings-not-an-object"));
    }
    Ok((path, value))
}

/// Writes `settings.json` atomically-friendly with pretty 2-space formatting.
pub fn save_settings(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let formatted =
        serde_json::to_string_pretty(value).map_err(|e| format!("JSON serialize: {e}"))?;
    fs::write(path, format!("{formatted}\n")).map_err(|e| format!("{}: {e}", path.display()))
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

/// Mutates a single nested setting in `scope`'s `settings.json` and writes disk.
pub fn update_setting(scope: PiScope, path: &[&str], value: Option<Value>) -> Result<Value, String> {
    let (file, mut root) = load_settings(scope)?;
    set_nested(&mut root, path, value);
    save_settings(&file, &root)?;
    Ok(root)
}

/// Computes the effective set of enabled built-in tools from `defaultTools`.
pub fn resolved_tools(root: &Value) -> Vec<String> {
    let Some(arr) = root.get("defaultTools").and_then(Value::as_array) else {
        return DEFAULT_ACTIVE_TOOLS
            .iter()
            .map(|s| (*s).to_string())
            .collect();
    };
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

/// Toggles one tool in `defaultTools`. When the resulting list matches Pi's
/// default 4 tools (`read`, `bash`, `edit`, `write`), removes the key so
/// `settings.json` stays clean.
pub fn toggle_tool(root: &mut Value, tool: &str) {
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
            Some(Value::Array(ordered.into_iter().map(Value::String).collect())),
        );
    }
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
pub fn toggle_builtin_extension(root: &mut Value, builtin: &str) {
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
        v.as_str() != Some(disabled_marker.as_str())
            && v.as_str() != Some(enabled_marker.as_str())
    });
    if !currently_disabled {
        list.push(Value::String(disabled_marker));
    }
    if list.is_empty() {
        set_nested(root, &["extensions"], None);
    } else {
        set_nested(root, &["extensions"], Some(Value::Array(list)));
    }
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

/// Copies general Pi preference keys from `from` scope to `to` scope without
/// overwriting `packages`, `extensions`, `skills`, `prompts`, `themes`, or
/// `lastChangelogVersion`.
pub fn sync_preferences(from: PiScope, to: PiScope) -> Result<(), String> {
    const EXCLUDED: [&str; 6] = [
        "packages",
        "extensions",
        "skills",
        "prompts",
        "themes",
        "lastChangelogVersion",
    ];
    let (_, src) = load_settings(from)?;
    let (dst_path, mut dst) = load_settings(to)?;
    let Some(src_obj) = src.as_object() else {
        return Ok(());
    };
    if !dst.is_object() {
        dst = Value::Object(Map::new());
    }
    let dst_obj = dst.as_object_mut().expect("object");
    for (key, value) in src_obj {
        if EXCLUDED.contains(&key.as_str()) {
            continue;
        }
        dst_obj.insert(key.clone(), value.clone());
    }
    save_settings(&dst_path, &dst)
}

/// Builds a hidden `pi` CLI command bound to the chosen scope (`PI_CODING_AGENT_DIR`).
fn scoped_pi_command(installation: &Installation, scope: PiScope) -> Result<Command, String> {
    let agent_dir = scope
        .agent_dir()
        .ok_or_else(|| t!("pi-cfg-no-path"))?;
    let mut cmd = installation.command();
    cmd.env("PI_CODING_AGENT_DIR", &agent_dir);
    platform::hide_console(&mut cmd);
    Ok(cmd)
}

/// Runs `pi install <source>` silently in the chosen scope.
pub fn run_install_package(
    installation: &Installation,
    scope: PiScope,
    source: &str,
) -> Result<String, String> {
    let source = source.trim();
    if source.is_empty() {
        return Err(t!("pi-pkg-empty-source"));
    }
    let mut cmd = scoped_pi_command(installation, scope)?;
    cmd.args(["install", source]);
    run_and_summarize(cmd)
}

/// Runs `pi remove <source>` silently in the chosen scope for a clean uninstall.
pub fn run_remove_package(
    installation: &Installation,
    scope: PiScope,
    source: &str,
) -> Result<String, String> {
    let mut cmd = scoped_pi_command(installation, scope)?;
    cmd.args(["remove", source]);
    run_and_summarize(cmd)
}

/// Runs `pi update --extensions` silently in the chosen scope.
pub fn run_update_packages(installation: &Installation, scope: PiScope) -> Result<String, String> {
    let mut cmd = scoped_pi_command(installation, scope)?;
    cmd.args(["update", "--extensions"]);
    run_and_summarize(cmd)
}

fn run_and_summarize(mut cmd: Command) -> Result<String, String> {
    let output = cmd
        .output()
        .map_err(|e| format!("failed to run pi: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (false, false) => format!("{stdout}\n{stderr}"),
        (false, true) => stdout,
        (true, false) => stderr,
        (true, true) => String::new(),
    };
    let clean = strip_ansi(&combined);
    if output.status.success() {
        Ok(clean)
    } else {
        Err(if clean.is_empty() {
            format!("pi exited with {}", output.status)
        } else {
            clean
        })
    }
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

    let mut cmd = Command::new("curl");
    cmd.args(["-fsSL", "--max-time", "12", &url]);
    platform::hide_console(&mut cmd);
    let output = cmd
        .output()
        .map_err(|e| t!("update-could-not-run-curl", error = e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("curl exited with {}", output.status)
        } else {
            stderr
        });
    }
    parse_npm_search_response(&output.stdout)
}

pub fn parse_npm_search_response(bytes: &[u8]) -> Result<Vec<RegistryPackage>, String> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid registry response: {e}"))?;
    let objects = value["objects"]
        .as_array()
        .ok_or_else(|| "missing objects in registry response".to_string())?;
    let mut out = Vec::with_capacity(objects.len());
    for entry in objects {
        let pkg = &entry["package"];
        let Some(name) = pkg["name"].as_str() else {
            continue;
        };
        let version = pkg["version"].as_str().unwrap_or("").to_string();
        let description = pkg["description"].as_str().unwrap_or("").to_string();
        let homepage = pkg["links"]["homepage"]
            .as_str()
            .or_else(|| pkg["links"]["repository"].as_str())
            .or_else(|| pkg["links"]["npm"].as_str())
            .map(str::to_string);
        out.push(RegistryPackage {
            npm_source: format!("npm:{name}"),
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

fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nested_settings_set_and_remove_cleanly() {
        let mut root = json!({ "defaultProvider": "magpie" });
        set_nested(&mut root, &["compaction", "reserveTokens"], Some(json!(24000)));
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
    fn default_tools_toggle_and_restore_clean_default() {
        let mut root = json!({});
        assert_eq!(resolved_tools(&root), vec!["read", "bash", "edit", "write"]);
        toggle_tool(&mut root, "grep");
        assert!(resolved_tools(&root).contains(&"grep".to_string()));
        toggle_tool(&mut root, "grep");
        // Restoring the exact 4 defaults removes the override key.
        assert!(root.get("defaultTools").is_none());
    }

    #[test]
    fn builtin_extension_toggle_preserves_other_extensions() {
        let mut root = json!({ "extensions": ["./custom.ts"] });
        assert!(is_builtin_extension_enabled(&root, "builtin:mcp"));
        toggle_builtin_extension(&mut root, "builtin:mcp");
        assert!(!is_builtin_extension_enabled(&root, "builtin:mcp"));
        assert_eq!(
            root["extensions"],
            json!(["./custom.ts", "-builtin:mcp"])
        );
        toggle_builtin_extension(&mut root, "builtin:mcp");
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
