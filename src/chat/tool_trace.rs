//! [INPUT]: Pi 工具参数、partialResult、toolResult 与手动 bash 的流式输出。
//! [OUTPUT]: 保留原始输出、参数、结构化详情和退出状态。另给会话行生成短预览。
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
        log: ToolLog::default(),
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

impl ToolLog {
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
        self.details = describe(details);
        self.exit_code = details["exitCode"].as_i64();
        self.cancelled = details["cancelled"] == true;
        self.file = details["fullOutputPath"].as_str().map(PathBuf::from);
        preview
    }

    pub fn append(&mut self, delta: &str) {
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
