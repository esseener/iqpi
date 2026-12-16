//! [INPUT]: Agent 配置目录、Pi models.json 架构及配置锁工具。
//! [OUTPUT]: 读写、校验、增删自定义模型供应商（保留 headers/compat 等未触及字段）。
//! [POS]: 服务设置页自定义模型供应商管理，取代终端手动编辑 models.json。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::settings_file;

pub const API_PROTOCOLS: [&str; 4] = [
    "openai-completions",
    "openai-responses",
    "anthropic-messages",
    "google-generative-ai",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomModel {
    pub id: String,
    pub name: Option<String>,
    pub reasoning: bool,
    pub supports_image: bool,
    pub context_window: Option<u64>,
    pub max_tokens: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomProvider {
    pub id: String,
    pub name: Option<String>,
    pub base_url: String,
    pub api_key: Option<String>,
    pub api: String,
    pub auth_header: bool,
    pub models: Vec<CustomModel>,
}

pub fn models_path(agent_dir: &Path) -> PathBuf {
    agent_dir.join("models.json")
}

pub fn load_providers(agent_dir: &Path) -> Result<Vec<CustomProvider>, String> {
    let path = models_path(agent_dir);
    let root = settings_file::read(&path)?;
    let Some(map) = root.get("providers").and_then(Value::as_object) else {
        return Ok(Vec::new());
    };
    let mut out: Vec<CustomProvider> = map
        .iter()
        .filter_map(|(id, val)| parse_provider(id, val))
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

fn parse_provider(id: &str, value: &Value) -> Option<CustomProvider> {
    let obj = value.as_object()?;
    let models = obj
        .get("models")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(parse_model)
                .collect::<Vec<CustomModel>>()
        })
        .unwrap_or_default();
    Some(CustomProvider {
        id: id.to_owned(),
        name: non_empty(obj.get("name").and_then(Value::as_str)),
        base_url: obj
            .get("baseUrl")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        api_key: non_empty(obj.get("apiKey").and_then(Value::as_str)),
        api: non_empty(obj.get("api").and_then(Value::as_str))
            .unwrap_or_else(|| API_PROTOCOLS[0].to_owned()),
        auth_header: obj
            .get("authHeader")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        models,
    })
}

fn parse_model(value: &Value) -> Option<CustomModel> {
    let obj = value.as_object()?;
    let id = non_empty(obj.get("id").and_then(Value::as_str))?;
    let supports_image = obj
        .get("input")
        .and_then(Value::as_array)
        .is_some_and(|list| list.iter().any(|item| item.as_str() == Some("image")));
    Some(CustomModel {
        id,
        name: non_empty(obj.get("name").and_then(Value::as_str)),
        reasoning: obj
            .get("reasoning")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        supports_image,
        context_window: obj.get("contextWindow").and_then(Value::as_u64),
        max_tokens: obj.get("maxTokens").and_then(Value::as_u64),
    })
}

fn non_empty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

pub fn validate_provider(provider: &CustomProvider) -> Result<(), String> {
    let id = provider.id.trim();
    if id.is_empty()
        || id.len() > 128
        || id.starts_with('-')
        || id.chars().any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err(t!("models-invalid-id"));
    }
    let base_url = provider.base_url.trim();
    if !(base_url.starts_with("http://") || base_url.starts_with("https://"))
        || base_url
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err(t!("models-invalid-url"));
    }
    if provider.api.trim().is_empty() {
        return Err(t!("models-invalid-api"));
    }
    Ok(())
}

pub fn upsert_provider(
    agent_dir: &Path,
    previous_id: Option<&str>,
    provider: &CustomProvider,
) -> Result<(), String> {
    validate_provider(provider)?;
    let path = models_path(agent_dir);
    settings_file::edit(&path, |root| {
        let Some(root_obj) = root.as_object_mut() else {
            return Err(t!("settings-not-an-object"));
        };
        let entry = root_obj
            .entry("providers")
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        let providers = entry
            .as_object_mut()
            .ok_or_else(|| t!("settings-not-an-object"))?;

        let new_id = provider.id.trim();
        let mut obj = if let Some(prev) = previous_id
            && prev != new_id
        {
            match providers.remove(prev) {
                Some(Value::Object(old)) => old,
                _ => match providers.get(new_id).and_then(Value::as_object) {
                    Some(existing) => existing.clone(),
                    None => Map::new(),
                },
            }
        } else {
            providers
                .get(new_id)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };

        let existing_models: Map<String, Value> = obj
            .get("models")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        let id = item.get("id").and_then(Value::as_str)?;
                        Some((id.to_owned(), item.clone()))
                    })
                    .collect()
            })
            .unwrap_or_default();

        if let Some(name) = non_empty(provider.name.as_deref()) {
            obj.insert("name".into(), Value::String(name));
        } else {
            obj.remove("name");
        }
        obj.insert(
            "baseUrl".into(),
            Value::String(provider.base_url.trim().to_owned()),
        );
        obj.insert("api".into(), Value::String(provider.api.trim().to_owned()));
        if let Some(key) = non_empty(provider.api_key.as_deref()) {
            obj.insert("apiKey".into(), Value::String(key));
        } else {
            obj.remove("apiKey");
        }
        if provider.auth_header {
            obj.insert("authHeader".into(), Value::Bool(true));
        } else {
            obj.remove("authHeader");
        }

        if provider.models.is_empty() {
            obj.remove("models");
        } else {
            let models: Vec<Value> = provider
                .models
                .iter()
                .map(|model| {
                    let mut m = existing_models
                        .get(&model.id)
                        .and_then(Value::as_object)
                        .cloned()
                        .unwrap_or_default();
                    m.insert("id".into(), Value::String(model.id.clone()));
                    if let Some(name) = non_empty(model.name.as_deref()) {
                        m.insert("name".into(), Value::String(name));
                    }
                    m.insert("reasoning".into(), Value::Bool(model.reasoning));
                    let input = if model.supports_image {
                        json!(["text", "image"])
                    } else {
                        json!(["text"])
                    };
                    m.insert("input".into(), input);
                    if let Some(ctx) = model.context_window {
                        m.insert("contextWindow".into(), Value::from(ctx));
                    } else {
                        m.remove("contextWindow");
                    }
                    if let Some(max) = model.max_tokens {
                        m.insert("maxTokens".into(), Value::from(max));
                    } else {
                        m.remove("maxTokens");
                    }
                    Value::Object(m)
                })
                .collect();
            obj.insert("models".into(), Value::Array(models));
        }

        providers.insert(new_id.to_owned(), Value::Object(obj));
        Ok(true)
    })?;
    Ok(())
}

pub fn remove_provider(agent_dir: &Path, id: &str) -> Result<(), String> {
    let path = models_path(agent_dir);
    settings_file::edit(&path, |root| {
        let Some(providers) = root.get_mut("providers").and_then(Value::as_object_mut) else {
            return Ok(false);
        };
        Ok(providers.remove(id).is_some())
    })?;
    Ok(())
}

pub fn parse_models_csv(
    raw: &str,
    reasoning: bool,
    supports_image: bool,
    context_window: Option<u64>,
    max_tokens: Option<u64>,
) -> Vec<CustomModel> {
    let mut seen = HashSet::new();
    raw.split([',', '\n', '\r'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .filter(|item| seen.insert((*item).to_owned()))
        .map(|id| CustomModel {
            id: id.to_owned(),
            name: None,
            reasoning,
            supports_image,
            context_window,
            max_tokens,
        })
        .collect()
}

pub fn format_models_csv(models: &[CustomModel]) -> String {
    models
        .iter()
        .map(|m| m.id.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "iqpi-models-test-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_returns_empty_list() {
        let dir = TestDir::new();
        assert_eq!(load_providers(dir.path()).unwrap(), Vec::new());
    }

    #[test]
    fn roundtrip_upsert_and_remove_preserves_extra_fields() {
        let dir = TestDir::new();
        let path = models_path(dir.path());
        fs::write(
            &path,
            serde_json::to_string_pretty(&json!({
                "providers": {
                    "custom-vllm": {
                        "baseUrl": "http://127.0.0.1:8000/v1",
                        "api": "openai-completions",
                        "headers": { "X-Tenant": "team-a" },
                        "compat": { "supportsStore": false },
                        "models": [
                            {
                                "id": "qwen3-coder",
                                "cost": { "input": 0, "output": 0 }
                            }
                        ]
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let provider = CustomProvider {
            id: "custom-vllm".into(),
            name: Some("Local vLLM".into()),
            base_url: "http://127.0.0.1:8000/v1".into(),
            api_key: Some("$VLLM_API_KEY".into()),
            api: "openai-completions".into(),
            auth_header: true,
            models: vec![CustomModel {
                id: "qwen3-coder".into(),
                name: Some("Qwen3 Coder".into()),
                reasoning: true,
                supports_image: false,
                context_window: Some(131072),
                max_tokens: Some(16384),
            }],
        };
        upsert_provider(dir.path(), Some("custom-vllm"), &provider).unwrap();

        let raw: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            raw["providers"]["custom-vllm"]["headers"]["X-Tenant"],
            "team-a"
        );
        assert_eq!(
            raw["providers"]["custom-vllm"]["compat"]["supportsStore"],
            false
        );
        assert_eq!(
            raw["providers"]["custom-vllm"]["models"][0]["cost"]["input"],
            0
        );

        let loaded = load_providers(dir.path()).unwrap();
        assert_eq!(loaded, vec![provider]);

        remove_provider(dir.path(), "custom-vllm").unwrap();
        assert_eq!(load_providers(dir.path()).unwrap(), Vec::new());
    }

    #[test]
    fn rejects_invalid_provider_id_or_url() {
        let dir = TestDir::new();
        let bad_id = CustomProvider {
            id: "bad id".into(),
            name: None,
            base_url: "https://example.com/v1".into(),
            api_key: None,
            api: "openai-completions".into(),
            auth_header: false,
            models: Vec::new(),
        };
        assert!(upsert_provider(dir.path(), None, &bad_id).is_err());

        let bad_url = CustomProvider {
            id: "good-id".into(),
            base_url: "ftp://example.com/v1".into(),
            ..bad_id
        };
        assert!(upsert_provider(dir.path(), None, &bad_url).is_err());
    }

    #[test]
    fn parse_and_format_models_csv_roundtrip() {
        let parsed = parse_models_csv(
            "gpt-4.1, gpt-4.1-mini\ngpt-4.1, deepseek-r1",
            true,
            false,
            Some(128000),
            None,
        );
        assert_eq!(parsed.len(), 3);
        assert_eq!(
            format_models_csv(&parsed),
            "gpt-4.1, gpt-4.1-mini, deepseek-r1"
        );
    }
}
