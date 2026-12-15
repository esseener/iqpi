//! [INPUT]: Pi 工具参数、partialResult、toolResult 与手动 bash 的流式输出。
//! [OUTPUT]: 保留输出、参数、用量与执行阶段专有数据。手动命令按增量计行，预览不改正文。
//! [POS]: 实时事件与 get_messages 共用同一转换。只在用户查看日志时读取文件。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

pub(super) const MAX_LOG_BYTES: usize = 16 << 20;

pub(super) fn result_row(message: &Value) -> Row {
    Row::Tool {
        manual: false,
        name: message["toolName"].as_str().unwrap_or("tool").to_owned(),
        detail: String::new(),
        status: ToolStatus::Running,
        output: String::new(),
        images: Vec::new(),
        expanded: None,
        view: None,
        log: Box::default(),
        links: Vec::new(),
    }
}

#[derive(Clone, Default)]
pub(super) struct ToolLog {
    pub text: Arc<str>,
    pub arguments: Arc<str>,
    pub details: Arc<str>,
    pub file: Option<PathBuf>,
    pub started: Option<Instant>,
    pub duration_ms: Option<u64>,
    pub exit_code: Option<i64>,
    pub cancelled: bool,
    // bash_execution_update 是增量，工具的 partialResult 则是快照。
    stream: String,
    breaks: usize,
    receipt: Option<(u64, u64)>,
    pub omitted: usize,
}

fn describe(value: &Value) -> Arc<str> {
    match value {
        Value::Null => Arc::default(),
        Value::Object(m) if m.is_empty() => Arc::default(),
        Value::String(s) => Arc::from(s.as_str()),
        _ => Arc::from(serde_json::to_string_pretty(value).unwrap_or_default()),
    }
}

fn result_details(result: &Value) -> Arc<str> {
    let extra = ["structuredContent", "usage", "terminate"];
    if extra.iter().all(|key| result[*key].is_null()) {
        return describe(&result["details"]);
    }
    // 只展示 Pi 的公开结果字段。参数、图片和会话标识不在这里重复序列化。
    let fields = ["details"]
        .into_iter()
        .chain(extra)
        .filter(|key| !result[*key].is_null())
        .map(|key| (key, &result[key]))
        .collect::<BTreeMap<_, _>>();
    Arc::from(serde_json::to_string_pretty(&fields).unwrap_or_default())
}

impl ToolLog {
    /// 终态只记内容摘要。大图片不会为了和相邻回执比较而另存一份。
    pub fn accept_result(&mut self, result: &Value) -> bool {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        result.as_str().hash(&mut hasher);
        // 无正文的工具在 Pi 的最终消息里会补上空数组。
        result
            .get("content")
            .filter(|value| !value.is_null() && !value.as_array().is_some_and(Vec::is_empty))
            .hash(&mut hasher);
        result["details"].hash(&mut hasher);
        result["usage"].hash(&mut hasher);
        let common = hasher.finish();
        // 1.10 的 toolResult 省略结构化结果和提前结束标记。同一回执保留执行时的完整记录。
        if result["role"] == "toolResult"
            && result.get("structuredContent").is_none()
            && result.get("terminate").is_none()
            && self.receipt.is_some_and(|(previous, _)| previous == common)
        {
            return false;
        }
        result["structuredContent"].hash(&mut hasher);
        result["terminate"].hash(&mut hasher);
        let key = (common, hasher.finish());
        self.receipt.replace(key) != Some(key)
    }

    pub fn replay(args: &Value) -> Self {
        Self {
            arguments: describe(args),
            ..Self::default()
        }
    }

    pub fn start(args: &Value) -> Self {
        Self {
            started: Some(Instant::now()),
            ..Self::replay(args)
        }
    }

    pub fn has_fields(&self) -> bool {
        !self.arguments.is_empty()
            || !self.details.is_empty()
            || self.exit_code.is_some()
            || self.cancelled
    }

    pub fn has_output(&self) -> bool {
        !self.text.is_empty() || !self.stream.is_empty() || self.file.is_some()
    }

    pub fn record(&mut self, result: &Value, tail: bool) -> String {
        let text = content_text(result);
        let preview = if tail {
            tail_lines(&text)
        } else {
            preview_lines(&text)
        };
        self.text = Arc::from(text);
        let details = &result["details"];
        self.details = result_details(result);
        self.exit_code = details["exitCode"].as_i64();
        self.cancelled = details["cancelled"] == true;
        self.file = details["fullOutputPath"].as_str().map(PathBuf::from);
        preview
    }

    pub fn append(&mut self, delta: &str) {
        self.breaks += delta.bytes().filter(|&c| c == b'\n').count();
        self.stream.push_str(delta);
        if self.stream.len() > MAX_LOG_BYTES {
            // 一次留出足够的余量，避免长命令的每次输出都平移整个缓冲区。
            let mut skip = self.stream.len() - MAX_LOG_BYTES * 3 / 4;
            while !self.stream.is_char_boundary(skip) {
                skip += 1;
            }
            self.stream.drain(..skip);
            self.omitted += skip;
        }
    }

    pub fn live(&self) -> &str {
        &self.stream
    }

    pub fn live_preview(&self) -> String {
        let lines =
            self.breaks + usize::from(!self.stream.is_empty() && !self.stream.ends_with('\n'));
        tail_with_line_count(&self.stream, lines)
    }

    pub fn finish_bash(&mut self, result: &Value, error: Option<&str>) -> (ToolStatus, String) {
        self.cancelled = result["cancelled"] == true;
        self.exit_code = result["exitCode"].as_i64();
        self.file = result["fullOutputPath"].as_str().map(PathBuf::from);
        self.duration_ms = result["durationMs"]
            .as_u64()
            .or_else(|| self.started.map(|start| start.elapsed().as_millis() as u64));
        let status = if error.is_none() && !self.cancelled && self.exit_code == Some(0) {
            ToolStatus::Done
        } else {
            ToolStatus::Failed
        };
        let output = result["output"].as_str().unwrap_or_default();
        let mut live = std::mem::take(&mut self.stream);
        self.breaks = 0;
        self.text = if !live.is_empty() && (result["truncated"] == true || output.is_empty()) {
            if let Some(error) = error {
                live.push('\n');
                live.push_str(error);
            }
            Arc::from(live)
        } else {
            self.omitted = 0;
            Arc::from(if output.is_empty() {
                error.unwrap_or_default()
            } else {
                output
            })
        };
        (status, tail_lines(&self.text))
    }

    pub fn outcome(&self) -> Option<String> {
        if self.cancelled {
            Some(t!("log-cancelled"))
        } else {
            self.exit_code
                .map(|code| t!("log-exit", code = code.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_preview_does_not_replace_the_call_or_full_result() {
        let args = json!({"command":"echo one\necho two", "timeout":30});
        let text = (0..28).map(|n| format!("line {n}\n")).collect::<String>();
        let result = json!({"content":[{"type":"text","text":text}],"details":{"changed":true}});
        let mut log = ToolLog::start(&args);
        let short = log.record(&result, false);
        assert!(!short.contains("line 27"));
        assert_eq!(log.text.as_ref(), text);
        assert_eq!(serde_json::from_str::<Value>(&log.arguments).unwrap(), args);
        assert_eq!(
            serde_json::from_str::<Value>(&log.details).unwrap(),
            result["details"]
        );
        assert!(log.file.is_none());
    }

    #[test]
    fn revised_result_changes_the_log_while_identical_echoes_skip_decoding() {
        let mut log = ToolLog::default();
        let mut receipt = json!({"content":[{"type":"text","text":"first"}],"details":{"n":1}});
        assert!(log.accept_result(&receipt));
        receipt["role"] = json!("toolResult");
        receipt["durationMs"] = json!(10);
        assert!(!log.accept_result(&receipt));
        receipt["content"][0]["text"] = json!("last");
        assert!(log.accept_result(&receipt));
        receipt["details"]["n"] = json!(2);
        assert!(log.accept_result(&receipt));
    }

    #[test]
    fn execution_only_fields_survive_the_shorter_pi_message() {
        let mut log = ToolLog::default();
        let mut result = json!({
            "details":{"exitCode":0}, "content":[{"type":"text","text":"完成"}],
            "structuredContent":{"rows":[1,2]}, "terminate":true, "usage":{"totalTokens":18}
        });
        assert!(log.accept_result(&result));
        assert_eq!(log.record(&result, false), "完成");
        assert_eq!(log.exit_code, Some(0));
        let extra = serde_json::from_str::<Value>(&log.details).unwrap();
        for key in ["details", "structuredContent", "terminate", "usage"] {
            assert_eq!(extra[key], result[key], "{key}");
        }
        assert!(!log.accept_result(&result));
        result["structuredContent"]["rows"] = json!([3]);
        assert!(log.accept_result(&result));
        log.record(&result, false);
        let mut message = result.as_object().unwrap().clone();
        message.remove("structuredContent");
        message.remove("terminate");
        message.insert("role".into(), json!("toolResult"));
        let mut message = Value::Object(message);
        assert!(!log.accept_result(&message));
        message["usage"]["totalTokens"] = json!(21);
        assert!(log.accept_result(&message));
        log.record(&message, false);
        let revised = serde_json::from_str::<Value>(&log.details).unwrap();
        assert_eq!(revised["usage"]["totalTokens"], 21);
    }

    #[test]
    fn normalized_empty_content_keeps_a_data_only_tool_visible() {
        let mut log = ToolLog::default();
        let result = json!({"structuredContent":{"value":"0"}, "terminate":false});
        assert!(log.accept_result(&result));
        assert!(log.record(&result, false).is_empty());
        assert!(log.has_fields());
        assert!(!log.accept_result(&json!({"role":"toolResult", "content":[]})));
        let extra = serde_json::from_str::<Value>(&log.details).unwrap();
        assert_eq!(extra["structuredContent"], result["structuredContent"]);
        assert_eq!(extra["terminate"], false);
    }

    #[test]
    fn live_preview_uses_real_lines_instead_of_adding_old_preview_markers() {
        let mut log = ToolLog::default();
        let mut full = String::new();
        for n in 0..63 {
            for part in [format!("第{n}行"), "\r".into(), "\n".into()] {
                log.append(&part);
                full.push_str(&part);
                assert_eq!(log.live_preview(), tail_lines(&full));
            }
        }
        log.append(&"界".repeat(20000));
        assert_eq!(log.live_preview(), tail_lines(log.live()));
        assert!(log.live_preview().starts_with("… 52 earlier lines"));
    }

    #[test]
    fn a_truncated_bash_receipt_does_not_erase_the_complete_stream() {
        let mut log = ToolLog::start(&json!("echo hello"));
        log.append("甲\n");
        log.append("乙\n");
        let (status, _) = log.finish_bash(
            &json!({"truncated":true,"exitCode":7,"output":"乙\n"}),
            None,
        );
        assert!(status == ToolStatus::Failed);
        assert_eq!(log.exit_code, Some(7));
        assert_eq!(log.text.as_ref(), "甲\n乙\n");
        assert!(log.live().is_empty());
    }

    #[test]
    fn cancelled_bash_keeps_the_last_text_and_error() {
        let mut log = ToolLog::start(&json!("echo hello"));
        log.append("甲");
        let (status, _) = log.finish_bash(&json!({"cancelled":true,"exitCode":0}), Some("stop"));
        assert!(status == ToolStatus::Failed && log.cancelled);
        assert_eq!(log.text.as_ref(), "甲\nstop");
    }
}
