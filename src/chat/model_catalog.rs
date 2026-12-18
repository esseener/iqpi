//! [INPUT]: Pi RPC 或本地微信桥接返回的可选模型 JSON 清单。
//! [OUTPUT]: 解析 `ModelInfo` 与去重排序的 `Catalog` 状态机（空闲/重连/加载/就绪/失败），供 `model_picker` 与 `weixin_mirror` 共用。
//! [POS]: 承载会话可选模型目录的数据结构与查询过滤，与 UI 浮层渲染解耦以保持单文件简洁。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::HashSet;

use gpui::{SharedString, Task};
use serde_json::Value;

#[derive(Clone, PartialEq)]
pub(super) struct ModelInfo {
    pub(super) provider: SharedString,
    pub(super) id: SharedString,
    pub(super) name: SharedString,
    pub(super) context_window: Option<u64>,
    pub(super) accepts_images: Option<bool>,
    pub(super) cache_read_per_million: Option<f64>,
    search_key: String,
}

impl ModelInfo {
    pub(super) fn from_value(value: &Value) -> Option<Self> {
        let provider = value["provider"].as_str()?;
        let id = value["id"].as_str()?;
        let name = value["name"].as_str().unwrap_or(id);
        let search_key = format!("{name} {id} {provider}").to_lowercase();
        Some(Self {
            provider: SharedString::from(provider.to_string()),
            id: SharedString::from(id.to_string()),
            name: SharedString::from(name.to_string()),
            context_window: value["contextWindow"].as_u64(),
            cache_read_per_million: value["cost"]["cacheRead"].as_f64(),
            accepts_images: value["input"]
                .as_array()
                .filter(|inputs| !inputs.is_empty() && inputs.iter().all(Value::is_string))
                .map(|inputs| inputs.iter().any(|kind| kind == "image")),
            search_key,
        })
    }

    pub(super) fn matches(&self, words: &[&str]) -> bool {
        if words.is_empty() {
            return true;
        }
        words.iter().all(|word| self.search_key.contains(word))
    }
}

#[derive(Default)]
pub(super) enum Catalog {
    #[default]
    Idle,
    Reconnecting,
    Loading {
        id: String,
        _timeout: Task<()>,
    },
    Ready(Vec<ModelInfo>),
    Failed,
}

impl Catalog {
    pub(super) fn loading(&self) -> bool {
        matches!(self, Self::Reconnecting | Self::Loading { .. })
    }

    pub(super) fn entries(&self) -> &[ModelInfo] {
        match self {
            Self::Ready(models) => models,
            _ => &[],
        }
    }

    // 只有本次请求返回有效列表，才能移动用户正在操作的高亮项。
    pub(super) fn complete(&mut self, record: &Value) -> bool {
        let Self::Loading { id, .. } = self else {
            return false;
        };
        if record["id"].as_str().is_some_and(|reply| reply != id) {
            return false;
        }
        let Some(entries) = record["data"]["models"]
            .as_array()
            .filter(|_| record["success"] != false)
        else {
            *self = Self::Failed;
            return false;
        };
        self.set_entries(entries)
    }

    pub(super) fn set_entries(&mut self, entries: &[Value]) -> bool {
        let mut seen = HashSet::new();
        let mut models: Vec<_> = entries
            .iter()
            .filter_map(ModelInfo::from_value)
            .filter(|m| seen.insert((m.provider.clone(), m.id.clone())))
            .collect();
        if !entries.is_empty() && models.is_empty() {
            *self = Self::Failed;
            return false;
        }
        models.sort_by(|left, right| left.provider.cmp(&right.provider));
        *self = Self::Ready(models);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn loading() -> Catalog {
        Catalog::Loading {
            id: "picker".into(),
            _timeout: Task::ready(()),
        }
    }

    #[test]
    fn model_list_rejects_late_replies_and_malformed_results() {
        let mut list = loading();
        assert!(!list.complete(&json!({"id":"previous","success":true,"data":{"models":[]}})));
        assert!(list.loading());
        for bad in [
            json!({"success":false}),
            json!({"data":{}}),
            json!({"data":{"models":[{}]}}),
        ] {
            let mut list = loading();
            assert!(!list.complete(&bad));
            assert!(matches!(list, Catalog::Failed));
        }
        let reply = json!({"id":"picker","success":true,"data":{"models":[]}});
        assert!(list.complete(&reply));
        assert!(!list.complete(&reply));
        assert!(matches!(list,Catalog::Ready(models) if models.is_empty()));
    }

    #[test]
    fn model_list_groups_providers_and_searches_both_model_names_and_ids() {
        let mut list = loading();
        list.complete(&json!({"id":"picker","success":true,"data":{"models":[
            {"provider":"Z","id":"v1","name":"Example Model"},
            {"provider":"Z","id":"v1","name":"Duplicate"},
            {"provider":"A","id":"v3"},
            {"provider":"A","id":"v2"}
        ]}}));
        assert_eq!(
            list.entries()
                .iter()
                .map(|m| m.id.as_ref())
                .collect::<Vec<_>>(),
            ["v3", "v2", "v1"]
        );
        assert!(list.entries()[2].matches(&["example", "z", "v1"]));
        assert!(!list.entries()[2].matches(&["example", "v2"]));
    }
}
