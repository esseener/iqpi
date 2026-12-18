//! [INPUT]: 状态目录 `daemon/local-api.json`、本机 `127.0.0.1` 回环 TCP 与 JSON 负载。
//! [OUTPUT]: 读取并校验回环直连端点（拒绝符号链接与失效 PID），预检并限制直连图片数（<=8）与 16 MiB 请求体，提供 `fetch_status`（含 `started_at`/`tool_count`/`thinking_text`/`streaming_text`/`milestones`/`thinking_level`/`thinking_levels`）、`fetch_models`（支持 `refresh=1` 强制重读配置）、`set_model`、`set_thinking_level`、`reset_new_session`、`send_chat`、`abort_chat` 请求及脱敏 Debug。
//! [POS]: `weixin_bridge` 的本地 IPC 客户端子模块。仅连接 `127.0.0.1`，只使用标准库与 serde_json，不触碰守护进程生命周期。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const RESPONSE_LIMIT: usize = 16 * 1024 * 1024;
const LOOPBACK_HOST: &str = "127.0.0.1";
pub const MAX_CHAT_IMAGES: usize = 8;
pub const MAX_CHAT_BODY_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatPayloadError {
    TooManyImages { max: usize },
    BodyTooLarge { max_mib: usize },
}

pub fn validate_chat_payload(
    text: &str,
    images: &[(String, String)],
    sync_to_weixin: bool,
) -> Result<Value, ChatPayloadError> {
    if images.len() > MAX_CHAT_IMAGES {
        return Err(ChatPayloadError::TooManyImages {
            max: MAX_CHAT_IMAGES,
        });
    }
    let body = json!({
        "text": text,
        "images": images
            .iter()
            .map(|(mime_type, data)| json!({ "mimeType": mime_type, "data": data }))
            .collect::<Vec<_>>(),
        "syncToWeixin": sync_to_weixin,
    });
    if body.to_string().len() > MAX_CHAT_BODY_BYTES {
        return Err(ChatPayloadError::BodyTooLarge {
            max_mib: MAX_CHAT_BODY_BYTES / (1024 * 1024),
        });
    }
    Ok(body)
}

#[derive(Clone, PartialEq, Eq)]
pub struct LocalApiEndpoint {
    pub host: String,
    pub port: u16,
    pub token: String,
    pub pid: u64,
}

impl fmt::Debug for LocalApiEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalApiEndpoint")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("token", &"[REDACTED]")
            .field("pid", &self.pid)
            .finish()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LiveMilestone {
    pub at: Option<i64>,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalApiStatus {
    pub busy: bool,
    pub started_at: Option<i64>,
    pub stage: Option<String>,
    pub tool_name: Option<String>,
    pub tool_count: usize,
    pub thinking_text: String,
    pub streaming_text: String,
    pub milestones: Vec<LiveMilestone>,
    pub thinking_level: Option<String>,
    pub thinking_levels: Vec<String>,
    pub model: Option<String>,
    pub has_weixin_target: bool,
}

/// Reads `<state_dir>/daemon/local-api.json`, rejecting symlinks, non-loopback
/// hosts, zero ports/PIDs, empty tokens and PIDs that are no longer alive.
pub fn read_endpoint_in(state_dir: &Path) -> Option<LocalApiEndpoint> {
    let path = state_dir.join("daemon").join("local-api.json");
    let metadata = std::fs::symlink_metadata(&path).ok()?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return None;
    }
    let value: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let host = value["host"].as_str()?;
    if host != LOOPBACK_HOST {
        return None;
    }
    let port = u16::try_from(value["port"].as_u64()?)
        .ok()
        .filter(|port| *port > 0)?;
    let token = value["token"].as_str()?;
    if token.trim().is_empty() {
        return None;
    }
    let pid = value["pid"].as_u64()?;
    if pid == 0 || !crate::sessions::process_is_alive(pid) {
        return None;
    }
    Some(LocalApiEndpoint {
        host: host.to_string(),
        port,
        token: token.to_string(),
        pid,
    })
}

fn connect(endpoint: &LocalApiEndpoint) -> Result<TcpStream, String> {
    if endpoint.host != LOOPBACK_HOST {
        return Err(format!("local API host must be {LOOPBACK_HOST}"));
    }
    let address = SocketAddr::from(([127, 0, 0, 1], endpoint.port));
    TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)
        .map_err(|error| format!("local API connect failed: {error}"))
}

fn read_line(reader: &mut impl BufRead) -> Result<String, String> {
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|error| format!("local API read failed: {error}"))?;
    Ok(line)
}

fn read_chunked(reader: &mut impl BufRead) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    loop {
        let line = read_line(reader)?;
        if line.is_empty() {
            return Err("unexpected EOF in chunked response".into());
        }
        let size_text = line.trim().split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_text, 16)
            .map_err(|_| "invalid chunk size in local API response".to_string())?;
        if size == 0 {
            while !read_line(reader)?.trim().is_empty() {}
            break;
        }
        if body.len().saturating_add(size) > RESPONSE_LIMIT {
            return Err("local API response too large".into());
        }
        let start = body.len();
        body.resize(start + size, 0);
        reader
            .read_exact(&mut body[start..])
            .map_err(|error| format!("local API read failed: {error}"))?;
        let mut crlf = [0u8; 2];
        reader
            .read_exact(&mut crlf)
            .map_err(|error| format!("local API read failed: {error}"))?;
        if &crlf != b"\r\n" {
            return Err("invalid chunk terminator in local API response".into());
        }
    }
    Ok(body)
}

fn read_response(stream: &mut TcpStream) -> Result<(u16, Vec<u8>), String> {
    let mut reader = BufReader::new(stream);
    let status_line = read_line(&mut reader)?;
    let mut parts = status_line.split_whitespace();
    let _version = parts
        .next()
        .ok_or_else(|| "invalid HTTP status line".to_string())?;
    let status = parts
        .next()
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| "invalid HTTP status code".to_string())?;
    let mut content_length: Option<usize> = None;
    let mut chunked = false;
    loop {
        let line = read_line(&mut reader)?;
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, value)) = trimmed.split_once(':') {
            let name = name.trim().to_ascii_lowercase();
            let value = value.trim();
            if name == "content-length" {
                content_length = value.parse::<usize>().ok();
            } else if name == "transfer-encoding" && value.to_ascii_lowercase().contains("chunked")
            {
                chunked = true;
            }
        }
    }
    let body = if chunked {
        read_chunked(&mut reader)?
    } else if let Some(length) = content_length {
        if length > RESPONSE_LIMIT {
            return Err("local API response too large".into());
        }
        let mut body = vec![0u8; length];
        reader
            .read_exact(&mut body)
            .map_err(|error| format!("local API read failed: {error}"))?;
        body
    } else {
        let mut body = Vec::new();
        reader
            .take(RESPONSE_LIMIT as u64 + 1)
            .read_to_end(&mut body)
            .map_err(|error| format!("local API read failed: {error}"))?;
        if body.len() > RESPONSE_LIMIT {
            return Err("local API response too large".into());
        }
        body
    };
    Ok((status, body))
}

fn request_json(
    endpoint: &LocalApiEndpoint,
    method: &str,
    path: &str,
    body: Option<&Value>,
    io_timeout: Duration,
) -> Result<Value, String> {
    let mut stream = connect(endpoint)?;
    let timeout = Some(io_timeout);
    stream
        .set_read_timeout(timeout)
        .and_then(|_| stream.set_write_timeout(timeout))
        .map_err(|error| format!("local API timeout setup failed: {error}"))?;
    let payload = body.map(Value::to_string);
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {}:{}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n",
        endpoint.host, endpoint.port, endpoint.token
    );
    if let Some(payload) = &payload {
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            payload.len()
        ));
    }
    request.push_str("\r\n");
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("local API write failed: {error}"))?;
    if let Some(payload) = payload {
        stream
            .write_all(payload.as_bytes())
            .map_err(|error| format!("local API write failed: {error}"))?;
    }
    stream
        .flush()
        .map_err(|error| format!("local API write failed: {error}"))?;
    let (status, body) = read_response(&mut stream)?;
    if !(200..300).contains(&status) {
        if let Ok(value) = serde_json::from_slice::<Value>(&body)
            && let Some(error) = value["error"]
                .as_str()
                .filter(|text| !text.trim().is_empty())
        {
            return Err(error.to_string());
        }
        return Err(format!("local API HTTP {status}"));
    }
    if body.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(&body).map_err(|error| format!("invalid local API JSON: {error}"))
}

fn parse_string_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn parse_milestones(value: &Value) -> Vec<LiveMilestone> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let text = item["text"].as_str()?.trim();
                    if text.is_empty() {
                        return None;
                    }
                    Some(LiveMilestone {
                        at: item["at"].as_i64().filter(|ts| *ts > 0),
                        text: text.to_string(),
                    })
                })
                .take(20)
                .collect()
        })
        .unwrap_or_default()
}

pub fn fetch_status(endpoint: &LocalApiEndpoint) -> Result<LocalApiStatus, String> {
    let value = request_json(endpoint, "GET", "/api/status", None, Duration::from_secs(4))?;
    Ok(LocalApiStatus {
        busy: value["busy"].as_bool().unwrap_or(false),
        started_at: value["startedAt"].as_i64().filter(|ts| *ts > 0),
        stage: value["stage"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        tool_name: value["toolName"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        tool_count: value["toolCount"].as_u64().unwrap_or(0) as usize,
        thinking_text: value["thinkingText"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        streaming_text: value["streamingText"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        milestones: parse_milestones(&value["milestones"]),
        thinking_level: value["thinkingLevel"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        thinking_levels: parse_string_list(&value["thinkingLevels"]),
        model: value["model"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        has_weixin_target: value["hasWeixinTarget"].as_bool().unwrap_or(false),
    })
}

pub fn fetch_models(endpoint: &LocalApiEndpoint, refresh: bool) -> Result<Vec<Value>, String> {
    let path = if refresh {
        "/api/models?refresh=1"
    } else {
        "/api/models"
    };
    let timeout = if refresh {
        Duration::from_secs(10)
    } else {
        Duration::from_secs(6)
    };
    let value = request_json(endpoint, "GET", path, None, timeout)?;
    value["models"]
        .as_array()
        .cloned()
        .ok_or_else(|| "invalid /api/models response".to_string())
}

pub fn set_model(
    endpoint: &LocalApiEndpoint,
    provider: &str,
    model_id: &str,
) -> Result<(String, Option<String>, Vec<String>), String> {
    let body = json!({ "provider": provider, "modelId": model_id });
    let value = request_json(
        endpoint,
        "POST",
        "/api/model",
        Some(&body),
        Duration::from_secs(8),
    )?;
    let model = value["model"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{provider}/{model_id}"));
    let level = value["thinkingLevel"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let levels = parse_string_list(&value["thinkingLevels"]);
    Ok((model, level, levels))
}

pub fn set_thinking_level(
    endpoint: &LocalApiEndpoint,
    level: &str,
) -> Result<(Option<String>, Vec<String>), String> {
    let body = json!({ "level": level });
    let value = request_json(
        endpoint,
        "POST",
        "/api/thinking",
        Some(&body),
        Duration::from_secs(5),
    )?;
    let next = value["thinkingLevel"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let levels = parse_string_list(&value["thinkingLevels"]);
    Ok((next, levels))
}

pub fn reset_new_session(endpoint: &LocalApiEndpoint) -> Result<(), String> {
    request_json(
        endpoint,
        "POST",
        "/api/new-session",
        None,
        Duration::from_secs(15),
    )
    .map(|_| ())
}

pub fn send_chat(
    endpoint: &LocalApiEndpoint,
    text: &str,
    images: &[(String, String)],
    sync_to_weixin: bool,
) -> Result<Option<String>, String> {
    if endpoint.host != LOOPBACK_HOST {
        return Err(format!("local API host must be {LOOPBACK_HOST}"));
    }
    let body = validate_chat_payload(text, images, sync_to_weixin).map_err(|err| match err {
        ChatPayloadError::TooManyImages { max } => {
            format!("too many images attached (max {max})")
        }
        ChatPayloadError::BodyTooLarge { max_mib } => {
            format!("message payload exceeds {max_mib} MiB limit")
        }
    })?;
    let value = request_json(
        endpoint,
        "POST",
        "/api/chat",
        Some(&body),
        Duration::from_secs(10),
    )?;
    Ok(value["reply"]
        .as_str()
        .map(str::trim)
        .filter(|reply| !reply.is_empty())
        .map(str::to_string))
}

pub fn abort_chat(endpoint: &LocalApiEndpoint) -> Result<bool, String> {
    let value = request_json(endpoint, "POST", "/api/abort", None, Duration::from_secs(5))?;
    Ok(value["stopped"].as_bool().unwrap_or(false))
}

#[cfg(test)]
#[path = "local_api_tests.rs"]
mod tests;
