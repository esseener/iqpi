//! [INPUT]: agent_dir 与项目目录的 mcp.json、Pi 安装信息与用户配置动作。
//! [OUTPUT]: 读写全局/项目 MCP 配置，调用 pi mcp list --json 探测实时状态并执行 OAuth 登入手续。
//! [POS]: 仅服务 src/hub/mcp_page.rs，配置格式严格对齐 Pi 1.10 mcp.schema.json。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::{Installation, process};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpScope {
    Global,
    Project,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpExposure {
    Codemode,
    Deferred,
    Direct,
    Hidden,
}

impl McpExposure {
    pub const ALL: [Self; 4] = [Self::Codemode, Self::Deferred, Self::Direct, Self::Hidden];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Codemode => "codemode",
            Self::Deferred => "deferred",
            Self::Direct => "direct",
            Self::Hidden => "hidden",
        }
    }

    pub fn from_str(raw: &str) -> Option<Self> {
        match raw.trim() {
            "codemode" | "codemode-deferred" => Some(Self::Codemode),
            "deferred" => Some(Self::Deferred),
            "direct" => Some(Self::Direct),
            "hidden" => Some(Self::Hidden),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpTransport {
    Stdio {
        command: String,
        args: Vec<String>,
        cwd: Option<String>,
        env: BTreeMap<String, String>,
    },
    Http {
        url: String,
        headers: BTreeMap<String, String>,
        bearer_token_env_var: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpServerConfig {
    pub name: String,
    pub scope: McpScope,
    pub enabled: bool,
    pub exposure: McpExposure,
    pub description: Option<String>,
    pub transport: McpTransport,
    pub is_project_override: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpRuntimeStatus {
    pub state: String,
    pub tool_count: usize,
    pub tools: Vec<String>,
    pub error: Option<String>,
    pub needs_auth: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpOverview {
    pub servers: Vec<(McpServerConfig, Option<McpRuntimeStatus>)>,
    pub errors: Vec<String>,
    pub global_path: PathBuf,
    pub project_path: Option<PathBuf>,
}

pub fn global_config_path(agent_dir: &Path) -> PathBuf {
    agent_dir.join("mcp.json")
}

pub fn project_config_path(project_dir: &Path) -> PathBuf {
    project_dir.join(".pi").join("mcp.json")
}

fn valid_server_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn read_mcp_file(path: &Path) -> Result<Map<String, Value>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let clean = text.strip_prefix('\u{FEFF}').unwrap_or(&text);
    let parsed: Value =
        serde_json::from_str(clean).map_err(|e| format!("{}: {e}", path.display()))?;
    parsed
        .as_object()
        .cloned()
        .ok_or_else(|| format!("{}: expected JSON object", path.display()))
}

fn parse_string_map(value: &Value) -> BTreeMap<String, String> {
    value
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
        .collect()
}

fn parse_transport(raw: &Map<String, Value>) -> Option<McpTransport> {
    if let Some(command) = raw
        .get("command")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        let args = raw
            .get("args")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        let cwd = raw
            .get("cwd")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let env = raw.get("env").map(parse_string_map).unwrap_or_default();
        return Some(McpTransport::Stdio {
            command: command.to_string(),
            args,
            cwd,
            env,
        });
    }
    if let Some(url) = raw
        .get("url")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        let headers = raw.get("headers").map(parse_string_map).unwrap_or_default();
        let bearer_token_env_var = raw
            .get("bearerTokenEnvVar")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        return Some(McpTransport::Http {
            url: url.to_string(),
            headers,
            bearer_token_env_var,
        });
    }
    None
}

fn is_override_entry(raw: &Map<String, Value>) -> bool {
    !raw.contains_key("command") && !raw.contains_key("url") && !raw.contains_key("type")
}

pub fn load_configs(agent_dir: &Path, project_dir: Option<&Path>) -> McpOverview {
    let global_path = global_config_path(agent_dir);
    let project_path = project_dir.map(project_config_path);
    let mut errors = Vec::new();
    let mut map: BTreeMap<String, McpServerConfig> = BTreeMap::new();

    match read_mcp_file(&global_path) {
        Ok(root) => {
            if let Some(servers) = root.get("mcpServers").and_then(Value::as_object) {
                for (name, val) in servers {
                    let Some(obj) = val.as_object() else {
                        errors.push(format!(
                            "{}: server \"{name}\" must be an object",
                            global_path.display()
                        ));
                        continue;
                    };
                    let Some(transport) = parse_transport(obj) else {
                        errors.push(format!(
                            "{}: server \"{name}\" requires command or url",
                            global_path.display()
                        ));
                        continue;
                    };
                    let enabled = obj.get("enabled").and_then(Value::as_bool).unwrap_or(true);
                    let exposure = obj
                        .get("exposure")
                        .and_then(Value::as_str)
                        .and_then(McpExposure::from_str)
                        .unwrap_or(McpExposure::Codemode);
                    let description = obj
                        .get("description")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    map.insert(
                        name.clone(),
                        McpServerConfig {
                            name: name.clone(),
                            scope: McpScope::Global,
                            enabled,
                            exposure,
                            description,
                            transport,
                            is_project_override: false,
                        },
                    );
                }
            }
        }
        Err(err) => errors.push(err),
    }

    if let Some(proj) = &project_path {
        match read_mcp_file(proj) {
            Ok(root) => {
                if let Some(servers) = root.get("mcpServers").and_then(Value::as_object) {
                    for (name, val) in servers {
                        let Some(obj) = val.as_object() else {
                            errors.push(format!(
                                "{}: server \"{name}\" must be an object",
                                proj.display()
                            ));
                            continue;
                        };
                        if is_override_entry(obj) {
                            if let Some(base) = map.get_mut(name) {
                                if let Some(enabled) = obj.get("enabled").and_then(Value::as_bool) {
                                    base.enabled = enabled;
                                }
                                if let Some(exp) = obj
                                    .get("exposure")
                                    .and_then(Value::as_str)
                                    .and_then(McpExposure::from_str)
                                {
                                    base.exposure = exp;
                                }
                                base.is_project_override = true;
                            } else {
                                errors.push(format!(
                                    "{}: override \"{name}\" has no global server",
                                    proj.display()
                                ));
                            }
                            continue;
                        }
                        let Some(transport) = parse_transport(obj) else {
                            errors.push(format!(
                                "{}: server \"{name}\" requires command or url",
                                proj.display()
                            ));
                            continue;
                        };
                        let enabled = obj.get("enabled").and_then(Value::as_bool).unwrap_or(true);
                        let exposure = obj
                            .get("exposure")
                            .and_then(Value::as_str)
                            .and_then(McpExposure::from_str)
                            .unwrap_or(McpExposure::Codemode);
                        let description = obj
                            .get("description")
                            .and_then(Value::as_str)
                            .map(str::to_string);
                        map.insert(
                            name.clone(),
                            McpServerConfig {
                                name: name.clone(),
                                scope: McpScope::Project,
                                enabled,
                                exposure,
                                description,
                                transport,
                                is_project_override: false,
                            },
                        );
                    }
                }
            }
            Err(err) => errors.push(err),
        }
    }

    McpOverview {
        servers: map.into_values().map(|cfg| (cfg, None)).collect(),
        errors,
        global_path,
        project_path,
    }
}

pub fn parse_mcp_list_json(
    raw: &str,
) -> Result<(BTreeMap<String, McpRuntimeStatus>, Vec<String>), String> {
    let value: Value = serde_json::from_str(raw.trim()).map_err(|e| e.to_string())?;
    let mut statuses = BTreeMap::new();
    for entry in value["servers"].as_array().into_iter().flatten() {
        let Some(name) = entry["name"].as_str() else {
            continue;
        };
        let state = entry["state"].as_str().unwrap_or("unknown").to_string();
        let tools: Vec<String> = entry["tools"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        let error = entry["error"].as_str().map(str::to_string);
        let needs_auth = state == "needs-auth";
        statuses.insert(
            name.to_string(),
            McpRuntimeStatus {
                state,
                tool_count: tools.len(),
                tools,
                error,
                needs_auth,
            },
        );
    }
    let errors = value["errors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    Ok((statuses, errors))
}

pub fn probe_live_status(
    installation: &Installation,
    workspace: Option<&Path>,
    agent_dir: &Path,
) -> Result<McpOverview, String> {
    let mut overview = load_configs(agent_dir, workspace);
    let mut command = super::command(&installation.executable);
    command
        .envs(installation.environment())
        .env("PI_CODING_AGENT_DIR", agent_dir)
        .args(["mcp", "list", "--json"]);
    if let Some(dir) = workspace {
        command.current_dir(dir);
    }
    let output = process::capture(&mut command, Duration::from_secs(25), None)?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    match parse_mcp_list_json(&stdout) {
        Ok((mut statuses, probe_errors)) => {
            for (cfg, slot) in &mut overview.servers {
                if let Some(status) = statuses.remove(&cfg.name) {
                    *slot = Some(status);
                }
            }
            for err in probe_errors {
                if !overview.errors.contains(&err) {
                    overview.errors.push(err);
                }
            }
        }
        Err(_) if !output.status.success() => {
            let err_msg = String::from_utf8_lossy(&output.stderr).trim().to_string();
            if !err_msg.is_empty() {
                overview.errors.push(err_msg);
            }
        }
        Err(err) => overview.errors.push(err),
    }
    Ok(overview)
}

fn serialize_server(config: &McpServerConfig) -> Value {
    let mut obj = Map::new();
    match &config.transport {
        McpTransport::Stdio {
            command,
            args,
            cwd,
            env,
        } => {
            obj.insert("command".into(), json!(command));
            if !args.is_empty() {
                obj.insert("args".into(), json!(args));
            }
            if let Some(cwd) = cwd.as_deref().filter(|s| !s.trim().is_empty()) {
                obj.insert("cwd".into(), json!(cwd));
            }
            if !env.is_empty() {
                obj.insert("env".into(), json!(env));
            }
        }
        McpTransport::Http {
            url,
            headers,
            bearer_token_env_var,
        } => {
            obj.insert("url".into(), json!(url));
            if !headers.is_empty() {
                obj.insert("headers".into(), json!(headers));
            }
            if let Some(var) = bearer_token_env_var
                .as_deref()
                .filter(|s| !s.trim().is_empty())
            {
                obj.insert("bearerTokenEnvVar".into(), json!(var));
            }
        }
    }
    if !config.enabled {
        obj.insert("enabled".into(), json!(false));
    }
    if config.exposure != McpExposure::Codemode {
        obj.insert("exposure".into(), json!(config.exposure.as_str()));
    }
    if let Some(desc) = config
        .description
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        obj.insert("description".into(), json!(desc));
    }
    Value::Object(obj)
}

fn write_mcp_file(path: &Path, root: &Map<String, Value>) -> Result<(), String> {
    let mut rendered =
        serde_json::to_string_pretty(&Value::Object(root.clone())).map_err(|e| e.to_string())?;
    rendered.push('\n');
    crate::storage::write(path, rendered.as_bytes()).map_err(|e| e.to_string())
}

pub fn upsert_server(path: &Path, name: &str, config: &McpServerConfig) -> Result<(), String> {
    if !valid_server_name(name) {
        return Err(t!("mcp-invalid-name"));
    }
    match &config.transport {
        McpTransport::Stdio { command, .. } if command.trim().is_empty() => {
            return Err(t!("mcp-invalid-transport"));
        }
        McpTransport::Http { url, .. }
            if !(url.trim().starts_with("http://") || url.trim().starts_with("https://")) =>
        {
            return Err(t!("mcp-invalid-transport"));
        }
        _ => {}
    }
    let mut root = read_mcp_file(path)?;
    let servers = root
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    if !servers.is_object() {
        *servers = Value::Object(Map::new());
    }
    servers
        .as_object_mut()
        .expect("object")
        .insert(name.to_string(), serialize_server(config));
    write_mcp_file(path, &root)
}

pub fn update_server_flags(
    agent_dir: &Path,
    project_dir: Option<&Path>,
    scope: McpScope,
    name: &str,
    enabled: Option<bool>,
    exposure: Option<McpExposure>,
) -> Result<(), String> {
    let target_path = match scope {
        McpScope::Global => global_config_path(agent_dir),
        McpScope::Project => project_config_path(project_dir.ok_or_else(|| t!("pi-cfg-no-path"))?),
    };
    let mut root = read_mcp_file(&target_path)?;
    let servers = root
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    if !servers.is_object() {
        *servers = Value::Object(Map::new());
    }
    let map = servers.as_object_mut().expect("object");
    let entry = map
        .entry(name.to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    let obj = entry.as_object_mut().expect("object");
    if let Some(enabled) = enabled {
        obj.insert("enabled".into(), json!(enabled));
    }
    if let Some(exposure) = exposure {
        obj.insert("exposure".into(), json!(exposure.as_str()));
    }
    write_mcp_file(&target_path, &root)
}

pub fn remove_server(path: &Path, name: &str) -> Result<(), String> {
    let mut root = read_mcp_file(path)?;
    if let Some(servers) = root.get_mut("mcpServers").and_then(Value::as_object_mut)
        && servers.remove(name).is_some()
    {
        write_mcp_file(path, &root)?;
    }
    Ok(())
}

pub fn run_auth_command(
    installation: &Installation,
    workspace: Option<&Path>,
    agent_dir: &Path,
    scope: McpScope,
    name: &str,
    login: bool,
) -> Result<String, String> {
    if !valid_server_name(name) {
        return Err(t!("mcp-invalid-name"));
    }
    let mut command = super::command(&installation.executable);
    command
        .envs(installation.environment())
        .env("PI_CODING_AGENT_DIR", agent_dir)
        .args(["mcp", if login { "login" } else { "logout" }, name]);
    if scope == McpScope::Project {
        command.arg("-l");
    }
    if let Some(dir) = workspace {
        command.current_dir(dir);
    }
    let timeout = Duration::from_secs(if login { 180 } else { 20 });
    let output = process::capture(&mut command, timeout, None)?;
    if output.status.success() {
        let msg = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(msg)
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Err(if !err.is_empty() {
            err
        } else if !out.is_empty() {
            out
        } else {
            t!("mcp-auth-failed")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("iqpi-mcp-{tag}-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn upsert_and_remove_preserves_other_servers_and_top_level_fields() {
        let root = temp_dir("upsert");
        let file = root.join("mcp.json");
        std::fs::write(
            &file,
            r#"{"autoEnableCodemode":false,"mcpServers":{"keep":{"url":"https://keep.test/mcp"}}}"#,
        )
        .unwrap();

        let cfg = McpServerConfig {
            name: "fs".into(),
            scope: McpScope::Global,
            enabled: true,
            exposure: McpExposure::Direct,
            description: Some("Local files".into()),
            transport: McpTransport::Stdio {
                command: "npx".into(),
                args: vec!["-y".into(), "fs-mcp".into()],
                cwd: None,
                env: BTreeMap::new(),
            },
            is_project_override: false,
        };
        upsert_server(&file, "fs", &cfg).unwrap();
        let parsed: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(parsed["autoEnableCodemode"], false);
        assert_eq!(parsed["mcpServers"]["keep"]["url"], "https://keep.test/mcp");
        assert_eq!(parsed["mcpServers"]["fs"]["command"], "npx");
        assert_eq!(parsed["mcpServers"]["fs"]["exposure"], "direct");

        remove_server(&file, "fs").unwrap();
        let after: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert!(after["mcpServers"].get("fs").is_none());
        assert_eq!(after["mcpServers"]["keep"]["url"], "https://keep.test/mcp");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn project_override_merges_enabled_and_exposure_over_global_entry() {
        let root = temp_dir("override");
        let agent = root.join("agent");
        let proj = root.join("proj");
        std::fs::create_dir_all(&agent).unwrap();
        std::fs::create_dir_all(&proj).unwrap();

        upsert_server(
            &global_config_path(&agent),
            "docs",
            &McpServerConfig {
                name: "docs".into(),
                scope: McpScope::Global,
                enabled: true,
                exposure: McpExposure::Codemode,
                description: None,
                transport: McpTransport::Http {
                    url: "https://docs.example/mcp".into(),
                    headers: BTreeMap::new(),
                    bearer_token_env_var: None,
                },
                is_project_override: false,
            },
        )
        .unwrap();

        update_server_flags(
            &agent,
            Some(&proj),
            McpScope::Project,
            "docs",
            Some(false),
            Some(McpExposure::Deferred),
        )
        .unwrap();

        let overview = load_configs(&agent, Some(&proj));
        assert!(overview.errors.is_empty());
        assert_eq!(overview.servers.len(), 1);
        let (cfg, _) = &overview.servers[0];
        assert!(!cfg.enabled);
        assert_eq!(cfg.exposure, McpExposure::Deferred);
        assert!(cfg.is_project_override);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn parse_mcp_list_json_extracts_status_tools_and_errors() {
        let raw = r#"{
            "servers": [
                {"name": "sentry", "state": "needs-auth", "tools": [], "error": "OAuth required"},
                {"name": "fs", "state": "connected", "tools": ["read_file", "list_dir"]}
            ],
            "errors": ["bad mcp.json"]
        }"#;
        let (statuses, errors) = parse_mcp_list_json(raw).unwrap();
        assert_eq!(errors, ["bad mcp.json"]);
        assert!(statuses["sentry"].needs_auth);
        assert_eq!(statuses["sentry"].error.as_deref(), Some("OAuth required"));
        assert_eq!(statuses["fs"].state, "connected");
        assert_eq!(statuses["fs"].tool_count, 2);
    }

    #[test]
    fn invalid_server_name_or_empty_transport_is_rejected() {
        let root = temp_dir("invalid");
        let file = root.join("mcp.json");
        let bad_name = McpServerConfig {
            name: "bad name!".into(),
            scope: McpScope::Global,
            enabled: true,
            exposure: McpExposure::Codemode,
            description: None,
            transport: McpTransport::Stdio {
                command: "npx".into(),
                args: vec![],
                cwd: None,
                env: BTreeMap::new(),
            },
            is_project_override: false,
        };
        assert!(upsert_server(&file, "bad name!", &bad_name).is_err());

        let bad_url = McpServerConfig {
            name: "remote".into(),
            scope: McpScope::Global,
            enabled: true,
            exposure: McpExposure::Codemode,
            description: None,
            transport: McpTransport::Http {
                url: "ftp://bad".into(),
                headers: BTreeMap::new(),
                bearer_token_env_var: None,
            },
            is_project_override: false,
        };
        assert!(upsert_server(&file, "remote", &bad_url).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
