//! [INPUT]: Pi 会话的 usage、摘要、助手诊断及桥接的分支计数。开关来自 Pi 的 notices。
//! [OUTPUT]: 将缓存、摘要费用与推理缺失提示写入可展开的过程。没有单价时省略费用。
//! [POS]: 按分支保留上一次请求的计数。实时与回放使用同一算法，不读取隐藏的思考。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::{ModelInfo, Row, Tone, format_tokens, runtime};
use serde_json::Value;

pub(super) const HISTORY_KEY: &str = "pi-gpui:usage-history";

/// 等待 get_state 和 get_messages，届时才解析当前会话所需的用量。
#[derive(Default)]
pub(super) struct UsageHistory(Option<Box<str>>);

impl UsageHistory {
    pub(super) fn receive(&mut self, status: &Value) {
        self.0 = status
            .as_str()
            .filter(|s| s.len() <= 4 << 20)
            .map(Into::into);
    }

    pub(super) fn items(&self, session: Option<&str>, notices: &Notices) -> Vec<Value> {
        let options = notices.options;
        if !options.cache_misses && !options.cache_warming && !options.compaction_costs {
            return Vec::new();
        }
        let Some(session) = session.filter(|s| !s.is_empty()) else {
            return Vec::new();
        };
        let Some(Value::Object(mut data)) =
            self.0.as_deref().and_then(|s| serde_json::from_str(s).ok())
        else {
            return Vec::new();
        };
        if data.get("sessionId").and_then(Value::as_str) == Some(session)
            && let Some(Value::Array(items)) = data.remove("items")
        {
            return items;
        }
        Vec::new()
    }
}

#[derive(Default, Clone, Copy)]
struct Options {
    cache_warming: bool,
    cache_misses: bool,
    compaction_costs: bool,
    reasoning_drops: bool,
}

#[derive(Default)]
pub(super) struct Notices {
    options: Options,
    previous: Option<Request>,
    dropped: Option<(&'static str, usize)>,
}

#[derive(Default)]
struct Request {
    tokens: u64,
    had_cache: bool,
    at: Option<u64>,
    provider: String,
    model: String,
}

fn process(rows: &mut Vec<Row>, text: String) {
    rows.push(Row::Notice {
        tone: Tone::Process,
        text,
    });
}

fn tokens(usage: &Value, field: &str) -> u64 {
    usage[field].as_u64().unwrap_or_default()
}

fn prompt(usage: &Value) -> u64 {
    tokens(usage, "input")
        .saturating_add(tokens(usage, "cacheRead"))
        .saturating_add(tokens(usage, "cacheWrite"))
}

fn cost_label(cost: Option<f64>, precise: bool) -> String {
    match cost.filter(|amount| amount.is_finite() && *amount >= 0.) {
        Some(amount) if precise => format!(" · ${amount:.6}"),
        Some(amount) if amount >= 0.01 => format!(" · ~${amount:.2}"),
        _ => String::new(),
    }
}

fn served_model(message: &Value) -> &str {
    message["responseModel"]
        .as_str()
        .or_else(|| message["model"].as_str())
        .unwrap_or_default()
}

impl Notices {
    pub(super) fn configure(&mut self, settings: &Value) {
        let enabled = |key: &str| settings == true || settings[key] == true;
        self.options = Options {
            cache_warming: enabled("cacheWarming"),
            cache_misses: enabled("cacheMisses"),
            compaction_costs: enabled("compactionCosts"),
            reasoning_drops: enabled("reasoningDrops"),
        };
    }

    pub(super) fn for_replay(&self) -> Self {
        Self {
            options: self.options,
            ..Self::default()
        }
    }

    /// 同一会话可以有多个分支。除消息位置外，还要匹配相邻消息的角色与时间。
    /// 消息快照已有用量时，以快照为准。按序消费，每条用量至多插入一次。
    pub(super) fn restore_after(
        &mut self,
        extra: &mut &[Value],
        count: usize,
        prior: &Value,
        rows: &mut Vec<Row>,
    ) {
        while let Some((item, rest)) = extra.split_first() {
            let position = item["after"].as_u64();
            if position.is_some_and(|p| p > count as u64) {
                break;
            }
            *extra = rest;
            if position != Some(count as u64)
                || (count > 0
                    && (!prior["timestamp"].is_number()
                        || item["role"] != prior["role"]
                        || item["at"] != prior["timestamp"]))
            {
                continue;
            }
            match item["kind"].as_str() {
                Some("cache_warm") => self.usage(item, rows),
                Some("compaction")
                    if prior["role"] == "compactionSummary" && !prior["usage"].is_object() =>
                {
                    self.summary(item, rows)
                }
                Some("branch_summary")
                    if prior["role"] == "branchSummary" && !prior["usage"].is_object() =>
                {
                    self.summary(item, rows)
                }
                _ => {}
            }
        }
    }

    pub(super) fn summary(&mut self, summary: &Value, rows: &mut Vec<Row>) {
        // 压缩或分支摘要换了上下文。下一次请求的输入不属于缓存未命中。
        self.previous = None;
        self.dropped = None;
        let usage = &summary["usage"];
        if !self.options.compaction_costs || !usage.is_object() {
            return;
        }
        let count = prompt(usage).saturating_add(tokens(usage, "output"));
        let cost = cost_label(usage["cost"]["total"].as_f64(), false);
        if count != 0 || !cost.is_empty() {
            let n = format_tokens(count);
            let text = if summary["role"] == "branchSummary" || summary["kind"] == "branch_summary"
            {
                t!("chat-notice-branch-cost", tokens = n, cost = cost)
            } else {
                t!("chat-notice-compaction-cost", tokens = n, cost = cost)
            };
            process(rows, text);
        }
    }

    pub(super) fn usage(&mut self, entry: &Value, rows: &mut Vec<Row>) {
        if entry["kind"] != "cache_warm" || !entry["usage"].is_object() {
            return;
        }
        self.remember(entry, true);
        if self.options.cache_warming {
            let note = entry["note"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|s| format!(" · {}", runtime::clean(s, 256)))
                .unwrap_or_default();
            let cost = cost_label(entry["usage"]["cost"]["total"].as_f64(), true);
            process(rows, t!("chat-notice-cache-warm", note = note, cost = cost));
        }
    }

    fn remember(&mut self, message: &Value, warm: bool) {
        let usage = &message["usage"];
        let count = prompt(usage);
        if count == 0 {
            return;
        }
        // 仅存计数和模型标识。扩展内容、工具参数与诊断原文不进入缓存。
        let prev = self.previous.get_or_insert_default();
        prev.tokens = count;
        prev.had_cache |= warm || tokens(usage, "cacheRead") > 0 || tokens(usage, "cacheWrite") > 0;
        prev.at = message["timestamp"].as_u64();
        message["provider"]
            .as_str()
            .unwrap_or_default()
            .clone_into(&mut prev.provider);
        served_model(message).clone_into(&mut prev.model);
    }

    pub(super) fn assistant(
        &mut self,
        message: &Value,
        model: Option<&ModelInfo>,
        rows: &mut Vec<Row>,
    ) {
        if self.options.reasoning_drops {
            let current = dropped(message);
            if let Some((provider, count, reason)) = &current
                && !self
                    .dropped
                    .is_some_and(|(p, n)| p == *provider && n >= *count)
            {
                process(
                    rows,
                    t!(
                        "chat-notice-dropped",
                        provider = *provider,
                        count = count.to_string(),
                        reason = reason
                    ),
                );
            }
            self.dropped = current.map(|(p, n, _)| (p, n));
        }
        if self.options.cache_misses
            && let Some(prev) = &self.previous
            && let Some(text) = prev.miss(message, model)
        {
            process(rows, text);
        }
        self.remember(message, false);
    }
}

impl Request {
    fn miss(&self, message: &Value, model: Option<&ModelInfo>) -> Option<String> {
        let usage = &message["usage"];
        let read = tokens(usage, "cacheRead");
        let written = tokens(usage, "cacheWrite");
        if read == 0 && written == 0 && !self.had_cache {
            return None;
        }
        let missed = self.tokens.min(prompt(usage)).saturating_sub(read);
        // Pi 1.10 忽略缓存切块产生的小于等于 1024 token 的差异。
        if missed <= 1024 {
            return None;
        }
        let costs = &usage["cost"];
        let paid = tokens(usage, "input").saturating_add(written);
        let read_rate = if read > 0 {
            costs["cacheRead"].as_f64().map(|cost| cost / read as f64)
        } else {
            model
                .filter(|m| {
                    message["provider"] == m.provider.as_ref() && message["model"] == m.id.as_ref()
                })
                .and_then(|m| m.cache_read_per_million)
                .map(|cost| cost / 1_000_000.)
        };
        let difference = read_rate.and_then(|rate| {
            if paid == 0 {
                return None;
            }
            let paid_cost = costs["input"].as_f64()? + costs["cacheWrite"].as_f64()?;
            let amount = missed as f64 * (paid_cost / paid as f64 - rate).max(0.);
            amount.is_finite().then_some(amount)
        });
        if missed < 20_000 && difference.is_none_or(|d| d < 0.1) {
            return None;
        }
        let cost = cost_label(difference, false);
        let n = format_tokens(missed);
        let idle = self
            .at
            .zip(message["timestamp"].as_u64())
            .map(|(prev, now)| now.saturating_sub(prev))
            .unwrap_or_default();
        Some(
            if message["provider"].as_str().unwrap_or_default() != self.provider
                || served_model(message) != self.model
            {
                t!("chat-notice-cache-switch", tokens = n, cost = cost)
            } else if idle >= 300_000 {
                t!(
                    "chat-notice-cache-idle",
                    tokens = n,
                    cost = cost,
                    minutes = (idle.saturating_add(30_000) / 60_000).to_string()
                )
            } else {
                t!("chat-notice-cache-miss", tokens = n, cost = cost)
            },
        )
    }
}

/// 只取 Pi 公开的缺失类型、数量与原因。忽略其它诊断内容。
fn dropped(message: &Value) -> Option<(&'static str, usize, String)> {
    for diagnostic in message["diagnostics"].as_array()? {
        let (provider, kind) = match diagnostic["type"].as_str() {
            Some("openai_input_transformations") => ("OpenAI", "reasoning"),
            Some("anthropic_input_transformations") => ("Anthropic", "thinking_dropped"),
            _ => continue,
        };
        let mut reasons = Vec::new();
        let mut count = 0;
        for change in diagnostic["details"]["transformations"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if change["type"] != kind {
                continue;
            }
            count += 1;
            if let Some(reason) = change["reason"].as_str().filter(|s| !s.is_empty())
                && reasons.len() < 8
                && !reasons.contains(&reason)
            {
                reasons.push(reason);
            }
        }
        if count != 0 {
            let suffix = if reasons.is_empty() {
                String::new()
            } else {
                let reason = reasons
                    .iter()
                    .map(|s| runtime::clean(s, 256))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(" · {}", super::truncate_chars(&reason, 512))
            };
            return Some((provider, count, suffix));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn text(row: &Row) -> &str {
        match row {
            Row::Notice {
                tone: Tone::Process,
                text,
            } => text,
            _ => panic!("提醒必须随过程折叠"),
        }
    }

    fn request(read: u64, input: u64) -> Value {
        json!({"provider":"local","model":"first","timestamp":200,
            "usage":{"input":input,"cacheRead":read,"cacheWrite":0,
                "cost":{"input":0.25,"cacheRead":0.02,"cacheWrite":0.0}}})
    }

    fn warming() -> Value {
        json!({"type":"usage","kind":"cache_warm","note":"日程","model":"first","provider":"local",
            "usage":{"cacheRead":30000,"cacheWrite":10,"cost":{"total":0.0018}}})
    }

    #[test]
    fn usage_is_opt_in_and_never_prints_internal_entries() {
        let mut rows = vec![];
        let mut notices = Notices::default();
        notices.usage(&warming(), &mut rows);
        notices.assistant(&request(0, 31000), None, &mut rows);
        notices.summary(&warming(), &mut rows);
        assert!(rows.is_empty());
        notices.configure(&json!({"cacheWarming":true,"compactionCosts":true}));
        notices.usage(
            &json!({"kind":"internal","note":"private","usage":{}}),
            &mut rows,
        );
        notices.usage(&warming(), &mut rows);
        assert!(text(&rows[0]).contains("日程"));
        assert!(text(&rows[0]).contains("$0.001800"));
        notices.summary(&json!({"role":"compactionSummary","usage":{"input":25,"output":10,"cacheRead":3,"cacheWrite":2,"cost":{"total":0.02}}}), &mut rows);
        assert_eq!(rows.len(), 2);
        assert!(text(&rows[1]).contains("40") && text(&rows[1]).contains("$0.02"));
        notices.configure(&json!({"cacheWarming":false}));
        notices.usage(&warming(), &mut rows);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn cache_misses_need_prior_cache_activity_and_reset_with_context() {
        let mut rows = vec![];
        let mut notices = Notices::default();
        notices.configure(&json!({"cacheMisses":true}));
        notices.assistant(&request(0, 33000), None, &mut rows);
        notices.assistant(&request(0, 33000), None, &mut rows);
        notices.usage(&warming(), &mut rows);
        notices.assistant(&request(30000, 100), None, &mut rows);
        assert!(rows.is_empty());
        notices.assistant(&request(0, 33000), None, &mut rows);
        assert_eq!(rows.len(), 1);
        assert!(text(&rows[0]).contains("30") && !text(&rows[0]).contains('$'));
        notices.summary(&json!({}), &mut rows);
        notices.assistant(&request(0, 33000), None, &mut rows);
        notices.usage(&warming(), &mut rows);
        notices
            .for_replay()
            .assistant(&request(0, 33000), None, &mut rows);
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn small_miss_uses_only_the_matching_models_cache_rate() {
        let model = ModelInfo::from_value(
            &json!({"provider":"local","id":"first","cost":{"cacheRead":1.0}}),
        )
        .unwrap();
        let mut tracker = Notices::default();
        tracker.remember(&request(5000, 5000), false);
        let prev = tracker.previous.unwrap();
        let mut next = request(0, 10000);
        assert!(prev.miss(&next, None).is_none());
        assert!(prev.miss(&next, Some(&model)).unwrap().contains("$0.24"));
        next["model"] = json!("other");
        assert!(prev.miss(&next, Some(&model)).is_none());
        assert!(prev.miss(&request(9100, 900), Some(&model)).is_none());
    }

    #[test]
    fn provider_diagnostics_only_publish_new_counts_and_public_reasons() {
        let mut notices = Notices::default();
        let mut rows = vec![];
        let mut msg = json!({"diagnostics":[
            {"type":"unknown","details":{"text":"hidden"}},
            {"type":"openai_input_transformations","details":{"transformations":[
                {"type":"reasoning","reason":"format","body":"withheld"},
                {"type":"other","reason":"unrelated"}]}}
        ]});
        notices.assistant(&msg, None, &mut rows);
        assert!(rows.is_empty());
        notices.configure(&json!({"reasoningDrops":true}));
        notices.assistant(&msg, None, &mut rows);
        notices.assistant(&msg, None, &mut rows);
        let body = text(&rows[0]);
        assert!(body.contains("OpenAI") && body.contains("format"));
        assert!(
            !body.contains("hidden") && !body.contains("withheld") && !body.contains("unrelated")
        );
        msg["diagnostics"][1]["details"]["transformations"][1] =
            json!({"type":"reasoning","reason":"format"});
        notices.assistant(&msg, None, &mut rows);
        assert_eq!(rows.len(), 2);
        assert_eq!(text(&rows[1]).matches("format").count(), 1);
        msg["diagnostics"][1]["type"] = json!("anthropic_input_transformations");
        msg["diagnostics"][1]["details"]["transformations"][0] = json!({"type":"thinking_dropped"});
        notices.assistant(&msg, None, &mut rows);
        assert!(text(&rows[2]).contains("Anthropic"));
    }
}
