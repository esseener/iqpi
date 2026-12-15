//! [INPUT]: Pi 的消息块、完整助手消息和工具结果消息。
//! [OUTPUT]: 校正增量预览。根据调用编号补齐缺失的开头。用最终工具消息核对执行结果。
//! [POS]: message_end 决定最终正文。工具执行事件与历史消息共用调用编号去重。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

#[derive(Default)]
pub(super) struct Blocks {
    text_start: Option<usize>,
    thinking: bool,
    pub preparing: Option<String>,
    calls: Vec<Value>,
}

impl Blocks {
    pub fn reset_blocks(&mut self) {
        self.text_start = None;
        self.thinking = false;
        self.preparing = None;
    }

    pub fn apply(&mut self, event: &Value, text: &mut String, thinking: &mut Vec<String>) -> bool {
        let delta = event["delta"].as_str().unwrap_or_default();
        match event["type"].as_str() {
            Some("text_start") => {
                if !text.is_empty() {
                    text.push_str("\n\n");
                }
                self.text_start = Some(text.len());
            }
            Some("text_delta") => {
                self.text_start.get_or_insert(text.len());
                text.push_str(delta);
            }
            Some("text_end") => {
                let start = self.text_start.take().unwrap_or(text.len());
                if let Some(final_block) = event["content"].as_str() {
                    text.truncate(start);
                    text.push_str(final_block);
                }
            }
            Some("thinking_start") => {
                thinking.push(String::new());
                self.thinking = true;
            }
            Some("thinking_delta" | "thinking_end") => {
                if !self.thinking {
                    thinking.push(String::new());
                }
                let Some(block) = thinking.last_mut() else {
                    return false;
                };
                self.thinking = event["type"] != "thinking_end";
                if self.thinking {
                    block.push_str(delta);
                } else if let Some(final_block) = event["content"].as_str() {
                    block.clear();
                    block.push_str(final_block);
                }
            }
            Some("toolcall_start") => {
                self.preparing = event["toolName"].as_str().map(str::to_owned);
            }
            Some("toolcall_end") => {
                self.preparing = event["toolCall"]["name"].as_str().map(str::to_owned);
            }
            _ => return false,
        }
        true
    }

    pub fn complete(&mut self, message: &Value) {
        self.reset_blocks();
        self.calls.extend(
            message["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|b| b["type"] == "toolCall" && b["id"].is_string())
                .cloned(),
        );
    }

    pub fn take_call(&mut self, id: &Value) -> Option<Value> {
        let index = self.calls.iter().position(|call| call["id"] == *id)?;
        Some(self.calls.remove(index))
    }

    fn execution_row(&mut self, event: &Value, rules: &[session_links::SessionLinkRule]) -> Row {
        let call = self.take_call(&event["toolCallId"]).unwrap_or_default();
        let name = event["toolName"]
            .as_str()
            .or_else(|| call["name"].as_str())
            .unwrap_or("tool");
        let args = event
            .get("args")
            .filter(|v| !v.is_null())
            .unwrap_or(&call["arguments"]);
        Row::Tool {
            manual: false,
            name: name.to_owned(),
            detail: tool_detail(args),
            status: ToolStatus::Running,
            output: String::new(),
            images: Vec::new(),
            expanded: None,
            view: None,
            log: Box::new(if event["type"] == "tool_execution_start" {
                ToolLog::start(args)
            } else {
                ToolLog::replay(args)
            }),
            links: session_links::collect(rules, name, args, &Value::Null),
        }
    }
}

fn missing_call(call: &Value) -> Row {
    let mut row = tool_trace::result_row(&Value::Null);
    if let Row::Tool {
        name,
        detail,
        log,
        status,
        ..
    } = &mut row
    {
        *name = call["name"].as_str().unwrap_or("tool").to_owned();
        *detail = tool_detail(&call["arguments"]);
        **log = ToolLog::replay(&call["arguments"]);
        *status = ToolStatus::Failed;
    }
    row
}

impl ChatView {
    pub(super) fn tool_for_event(&mut self, event: &Value, cx: &App) -> usize {
        let id = event["toolCallId"].as_str();
        if let Some(&index) = id.and_then(|id| self.tool_rows.get(id)) {
            return index;
        }
        let index = self.rows.len();
        self.rows.push(
            self.runtime
                .stream
                .execution_row(event, self.plugins.read(cx).session_link_rules()),
        );
        if let Some(id) = id {
            self.tool_rows.insert(id.to_owned(), index);
        }
        index
    }

    pub(super) fn begin_assistant(&mut self, message: &Value, changed: &mut Vec<usize>) {
        self.finish_streaming(changed);
        self.rows.push(Row::Assistant {
            at: message["timestamp"].as_i64().or(Some(now_ms())),
            text: String::new(),
            thinking: Vec::new(),
            streaming: true,
            calls_tools: false,
            error: None,
            thought_overrides: BTreeMap::new(),
            speed: None,
        });
        self.active_assistant = Some(self.rows.len() - 1);
        self.answer_clock = Some((Instant::now(), None));
    }

    pub(super) fn append_interrupted_calls(&mut self) {
        for call in self.runtime.stream.calls.drain(..) {
            if call["id"]
                .as_str()
                .is_some_and(|id| self.tool_rows.contains_key(id))
            {
                continue;
            }
            self.rows.push(missing_call(&call));
        }
    }

    pub(super) fn receive_tool_message(
        &mut self,
        message: &Value,
        changed: &mut Vec<usize>,
        cx: &App,
    ) {
        let index = self.tool_for_event(message, cx);
        let Some(Row::Tool {
            name,
            status,
            output,
            images,
            log,
            links,
            ..
        }) = self.rows.get_mut(index)
        else {
            return;
        };
        // 扩展能在执行完成和落盘之间修订结果。重复回执只核对状态，不重复解码图片。
        let revised = log.accept_result(message);
        if revised {
            *output = log.record(message, is_shell(name));
            *images = Picture::from_content(&message["content"]);
            for link in session_links::collect(
                self.plugins.read(cx).session_link_rules(),
                name,
                &Value::Null,
                &message["details"],
            ) {
                if !links.contains(&link) {
                    links.push(link);
                }
            }
            if self
                .log_viewer
                .as_ref()
                .is_some_and(|v| v.row == Some(index))
            {
                self.log_finished = Some(index);
            }
        }
        let duration = message["durationMs"].as_u64().or(log.duration_ms);
        let result_status = match message["isError"].as_bool() {
            Some(true) => ToolStatus::Failed,
            None if *status == ToolStatus::Failed => ToolStatus::Failed,
            _ => ToolStatus::Done,
        };
        if revised || duration != log.duration_ms || *status != result_status {
            *status = result_status;
            log.duration_ms = duration;
            changed.push(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authoritative_block_ends_correct_deltas_without_erasing_previous_blocks() {
        let mut stream = Blocks::default();
        let mut text = String::new();
        let mut thoughts = Vec::new();
        for event in [
            json!({"type":"text_start","contentIndex":0}),
            json!({"type":"text_delta","delta":"typing"}),
            json!({"type":"text_end","content":"第一段"}),
            json!({"type":"thinking_start"}),
            json!({"type":"thinking_delta","delta":"draft"}),
            json!({"type":"thinking_end","content":"checked"}),
            json!({"type":"text_start","contentIndex":2}),
            json!({"type":"text_end","content":"第二段"}),
        ] {
            assert!(stream.apply(&event, &mut text, &mut thoughts));
        }
        assert_eq!(text, "第一段\n\n第二段");
        assert_eq!(thoughts, ["checked"]);
    }

    #[test]
    fn tool_outcome_can_arrive_before_a_start_without_losing_its_arguments() {
        let mut stream = Blocks::default();
        stream.complete(&json!({"content":[{"type":"toolCall","id":"t","name":"calendar","arguments":{"query":"日程"}}]}));
        let row = stream.execution_row(&json!({"type":"tool_execution_end","toolCallId":"t"}), &[]);
        assert!(
            matches!(row, Row::Tool{name,detail,log,..} if name=="calendar" && detail=="日程" && log.arguments.contains("日程") && log.started.is_none())
        );
        assert!(stream.calls.is_empty());
        let row = stream.execution_row(
            &json!({"toolName":"orphan","role":"toolResult","toolCallId":"z"}),
            &[],
        );
        assert!(
            matches!(row, Row::Tool{name,log,..} if name=="orphan" && log.arguments.is_empty())
        );
    }

    #[test]
    fn parallel_and_interrupted_calls_keep_their_own_arguments() {
        let mut stream = Blocks::default();
        stream.complete(&json!({"content":[
            {"type":"toolCall","id":"a","name":"a","arguments":{"path":"1"}},
            {"type":"toolCall","id":"b","name":"b","arguments":{"path":"2"}}
        ]}));
        assert_eq!(stream.take_call(&json!("b")).unwrap()["name"], "b");
        assert!(stream.take_call(&json!("b")).is_none());
        stream.reset_blocks();
        let row = missing_call(&stream.calls[0]);
        assert!(
            matches!(row, Row::Tool{ name,log,status:ToolStatus::Failed,.. }
            if name=="a" && log.arguments.contains("path"))
        );
    }
}
