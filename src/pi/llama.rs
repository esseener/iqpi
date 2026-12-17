//! [INPUT]: LLAMA_BASE_URL/LLAMA_API_KEY、HF_TOKEN 与本机 curl。
//! [OUTPUT]: 调用 llama.cpp router HTTP 接口列举、加载、卸载与拉取模型，并检索 Hugging Face GGUF。
//! [POS]: 零终端替代 /llama 扩展命令，所有网络调用在后台线程执行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::fmt::Write as _;
use std::process::Command;
use std::time::Duration;

use serde_json::{Value, json};

use crate::pi;

pub const DEFAULT_BASE_URL: &str = "http://127.0.0.1:9931";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LlamaModel {
    pub id: String,
    pub status: String,
}

impl LlamaModel {
    pub fn is_loaded(&self) -> bool {
        self.status == "loaded"
    }

    pub fn is_loading(&self) -> bool {
        self.status == "loading"
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HfModel {
    pub id: String,
    pub downloads: u64,
    pub gated: bool,
}

pub fn normalize_server_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://"))
        || trimmed
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err(t!("llama-invalid-url"));
    }
    let mut url = trimmed.trim_end_matches('/').to_owned();
    let bytes = url.as_bytes();
    if bytes.len() > 3 && bytes[bytes.len() - 3..].eq_ignore_ascii_case(b"/v1") {
        url.truncate(bytes.len() - 3);
        while url.ends_with('/') {
            url.pop();
        }
    }
    Ok(url)
}

pub fn default_base_url() -> String {
    std::env::var("LLAMA_BASE_URL")
        .ok()
        .and_then(|val| normalize_server_url(&val).ok())
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned())
}

pub fn default_api_key() -> Option<String> {
    std::env::var("LLAMA_API_KEY")
        .ok()
        .map(|val| val.trim().to_owned())
        .filter(|val| !val.is_empty())
}

pub fn url_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        let keep = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if keep {
            out.push(*byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

fn curl_request(
    url: &str,
    method: &str,
    body: Option<&Value>,
    bearer: Option<&str>,
    https_only: bool,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let curl = pi::find_on_path(if cfg!(windows) { "curl.exe" } else { "curl" })
        .ok_or_else(|| t!("piup-no-curl"))?;
    let max_time = timeout.as_secs().max(2).to_string();
    let mut command = Command::new(curl);
    command.args([
        "-q",
        "-sS",
        "--globoff",
        "--proto",
        if https_only { "=https" } else { "=http,https" },
        "--connect-timeout",
        "3",
        "--max-time",
        &max_time,
        "-X",
        method,
        "-w",
        "\n%{http_code}",
    ]);
    if let Some(token) = bearer.map(str::trim).filter(|s| !s.is_empty()) {
        command.args(["-H", &format!("Authorization: Bearer {token}")]);
    }
    if let Some(payload) = body {
        command.args([
            "-H",
            "Content-Type: application/json",
            "-d",
            &payload.to_string(),
        ]);
    }
    command.args(["--", url]);
    crate::platform::hide_console(&mut command);

    let output = pi::run_captured(&mut command, timeout + Duration::from_secs(2))
        .map_err(|_| t!("llama-connect-error", url = url))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            t!("llama-connect-error", url = url)
        } else {
            err
        });
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let (body_part, code_part) = text
        .trim_end_matches(['\r', '\n'])
        .rsplit_once('\n')
        .unwrap_or(("", text.trim()));
    let status: u16 = code_part.trim().parse().unwrap_or(0);
    if !(200..300).contains(&status) {
        let detail = body_part.trim();
        return Err(if detail.is_empty() {
            format!("HTTP {status}")
        } else {
            format!("HTTP {status}: {detail}")
        });
    }
    Ok(body_part.as_bytes().to_vec())
}

pub fn list_models(base_url: &str, api_key: Option<&str>) -> Result<Vec<LlamaModel>, String> {
    let base = normalize_server_url(base_url)?;
    let url = format!("{base}/models?reload=1");
    let raw = curl_request(&url, "GET", None, api_key, false, Duration::from_secs(8))?;
    let val: Value =
        serde_json::from_slice(&raw).map_err(|e| format!("Invalid JSON response: {e}"))?;
    Ok(parse_models_catalog(&val))
}

pub fn load_model(base_url: &str, api_key: Option<&str>, model_id: &str) -> Result<(), String> {
    let base = normalize_server_url(base_url)?;
    let url = format!("{base}/models/load");
    let payload = json!({ "model": model_id });
    curl_request(
        &url,
        "POST",
        Some(&payload),
        api_key,
        false,
        Duration::from_secs(60),
    )?;
    Ok(())
}

pub fn unload_model(base_url: &str, api_key: Option<&str>, model_id: &str) -> Result<(), String> {
    let base = normalize_server_url(base_url)?;
    let url = format!("{base}/models/unload");
    let payload = json!({ "model": model_id });
    curl_request(
        &url,
        "POST",
        Some(&payload),
        api_key,
        false,
        Duration::from_secs(15),
    )?;
    Ok(())
}

pub fn download_model(
    base_url: &str,
    api_key: Option<&str>,
    repo_spec: &str,
) -> Result<(), String> {
    let spec = repo_spec.trim();
    if spec.is_empty() || spec.chars().any(|ch| ch.is_control() || ch.is_whitespace()) {
        return Err(t!("llama-invalid-repo"));
    }
    let base = normalize_server_url(base_url)?;
    let url = format!("{base}/models");
    let payload = json!({ "model": spec });
    curl_request(
        &url,
        "POST",
        Some(&payload),
        api_key,
        false,
        Duration::from_secs(30),
    )?;
    Ok(())
}

pub fn search_huggingface(query: &str) -> Result<Vec<HfModel>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let encoded = url_encode_query(q);
    let url = format!(
        "https://huggingface.co/api/models?search={encoded}&filter=gguf&sort=downloads&direction=-1&limit=15"
    );
    let token = std::env::var("HF_TOKEN")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let raw = curl_request(
        &url,
        "GET",
        None,
        token.as_deref(),
        true,
        Duration::from_secs(12),
    )?;
    let val: Value =
        serde_json::from_slice(&raw).map_err(|e| format!("Invalid JSON response: {e}"))?;
    Ok(parse_hf_search(&val))
}

pub fn parse_models_catalog(value: &Value) -> Vec<LlamaModel> {
    let mut models: Vec<LlamaModel> = value
        .get("data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let id = entry
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())?
                .to_owned();
            let status = entry
                .get("status")
                .and_then(|s| s.get("value"))
                .and_then(Value::as_str)
                .unwrap_or("unloaded")
                .to_owned();
            Some(LlamaModel { id, status })
        })
        .collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    models
}

pub fn parse_hf_search(value: &Value) -> Vec<HfModel> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let id = entry
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())?
                .to_owned();
            let downloads = entry.get("downloads").and_then(Value::as_u64).unwrap_or(0);
            let gated = match entry.get("gated") {
                Some(Value::Bool(b)) => *b,
                Some(Value::String(s)) => !s.eq_ignore_ascii_case("false"),
                _ => false,
            };
            Some(HfModel {
                id,
                downloads,
                gated,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_server_url_strips_v1_and_slashes() {
        assert_eq!(
            normalize_server_url(" http://127.0.0.1:9931/v1/ ").unwrap(),
            "http://127.0.0.1:9931"
        );
        assert_eq!(
            normalize_server_url("https://llama.local/api/V1").unwrap(),
            "https://llama.local/api"
        );
    }

    #[test]
    fn normalize_server_url_rejects_bad_scheme() {
        assert!(normalize_server_url("ftp://127.0.0.1:9931").is_err());
        assert!(normalize_server_url("http://bad host/v1").is_err());
    }

    #[test]
    fn parse_models_catalog_extracts_status() {
        let data = json!({
            "data": [
                { "id": "qwen3-8b:Q4_K_M", "status": { "value": "loaded" } },
                { "id": "llama-3-8b:Q8_0", "status": { "value": "sleeping" } },
                { "id": "gemma-3-4b" }
            ]
        });
        let list = parse_models_catalog(&data);
        assert_eq!(
            list,
            vec![
                LlamaModel {
                    id: "gemma-3-4b".into(),
                    status: "unloaded".into()
                },
                LlamaModel {
                    id: "llama-3-8b:Q8_0".into(),
                    status: "sleeping".into()
                },
                LlamaModel {
                    id: "qwen3-8b:Q4_K_M".into(),
                    status: "loaded".into()
                },
            ]
        );
        assert!(list[2].is_loaded());
    }

    #[test]
    fn parse_hf_search_extracts_downloads_and_gated() {
        let data = json!([
            { "id": "unsloth/Qwen3-8B-GGUF", "downloads": 12000, "gated": false },
            { "id": "meta-llama/Llama-3-8B-GGUF", "downloads": 540, "gated": "auto" }
        ]);
        let list = parse_hf_search(&data);
        assert_eq!(
            list,
            vec![
                HfModel {
                    id: "unsloth/Qwen3-8B-GGUF".into(),
                    downloads: 12000,
                    gated: false
                },
                HfModel {
                    id: "meta-llama/Llama-3-8B-GGUF".into(),
                    downloads: 540,
                    gated: true
                },
            ]
        );
    }

    #[test]
    fn url_encode_query_handles_spaces_and_slashes() {
        assert_eq!(url_encode_query("qwen3/coder gguf"), "qwen3%2Fcoder%20gguf");
    }

    #[test]
    fn normalize_server_url_handles_cjk_suffix_without_utf8_panic() {
        assert_eq!(
            normalize_server_url("http://127.0.0.1:9931/模型1").unwrap(),
            "http://127.0.0.1:9931/模型1"
        );
        assert_eq!(
            normalize_server_url("http://127.0.0.1:9931/v1/").unwrap(),
            "http://127.0.0.1:9931"
        );
    }
}
