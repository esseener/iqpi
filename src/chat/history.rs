//! [INPUT]: Pi 历史消息、增量行号和会话链接规则。
//! [OUTPUT]: 插入历史与完整工具记录。校正队列和工具行号。跳过独立的扩展状态。
//! [POS]: 全量载入时扫描一次，流式更新只访问变化的行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use gpui::{AppContext, Context, SharedString};
use serde_json::{Value, json};

use super::{
    ChatView, Row, SummaryKind, SummaryState, ToolLog, ToolStatus, assistant_blocks, is_shell,
    stop_error, tool_detail,
};
use crate::attachments::{self, Picture};
use crate::session_links::{self, LinkState, SessionLinkRule};
use crate::sessions;

pub(super) fn user_title(text: &str) -> String {
    sessions::one_line(&attachments::display_text(&sessions::typed_text(text)), 80)
}

pub(super) fn first_title(rows: &[Row]) -> Option<String> {
    rows.iter().find_map(|row| match row {
        Row::User { text, .. } => Some(user_title(text)),
        _ => None,
    })
}

fn new_links(
    rows: &[Row],
    previous_len: usize,
    changed: &[usize],
    known: &HashMap<PathBuf, LinkState>,
) -> HashSet<PathBuf> {
    let start = previous_len.min(rows.len());
    rows[start..]
        .iter()
        .chain(
            changed
                .iter()
                .filter(|&&i| i < start)
                .filter_map(|&i| rows.get(i)),
        )
        .filter_map(|row| match row {
            Row::Tool { links, .. } => Some(links),
            _ => None,
        })
        .flatten()
        .filter(|link| !known.contains_key(&link.file))
        .map(|link| link.file.clone())
        .collect()
}

/// 迟到的历史要插在实时事件之前。按渲染行数平移，单条消息可展开为多行。
fn prepend_rows<'a>(
    rows: &mut Vec<Row>,
    mut history: Vec<Row>,
    positions: impl IntoIterator<Item = &'a mut usize>,
) {
    if history.is_empty() {
        return;
    }
    for row in positions {
        *row += history.len();
    }
    history.append(rows);
    *rows = history;
}

/// 移动一条已排队的提问到实际接收位置。相同内容也按行号区分。
fn place_user<'a>(
    rows: &mut [Row],
    from: usize,
    positions: impl IntoIterator<Item = &'a mut usize>,
) -> bool {
    let Some(Row::User {
        steering: pending @ true,
        ..
    }) = rows.get_mut(from)
    else {
        return false;
    };
    *pending = false;
    if from + 1 < rows.len() {
        rows[from..].rotate_left(1);
        for pos in positions {
            if *pos == from {
                *pos = rows.len() - 1;
            } else if *pos > from {
                *pos -= 1;
            }
        }
    }
    true
}

impl ChatView {
    // 历史插入和队列重排共用此处的行号清单，工具日志始终对应原调用。
    fn indexed_rows(&mut self) -> (&mut Vec<Row>, impl Iterator<Item = &mut usize>) {
        let positions = self
            .active_assistant
            .iter_mut()
            .chain(self.tool_rows.values_mut())
            .chain(self.runtime.row_indices())
            .chain(self.dialog.as_mut().map(|dialog| &mut dialog.row))
            .chain(self.pending_draft.as_mut().map(|draft| &mut draft.row))
            .chain(
                self.log_viewer
                    .as_mut()
                    .and_then(|viewer| viewer.row.as_mut()),
            )
            .chain(self.log_finished.iter_mut())
            .chain(self.reveal_within.as_mut().map(|(row, _)| row));
        (&mut self.rows, positions)
    }

    pub(super) fn place_delivered(
        &mut self,
        message: &Value,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if self.runtime.direct.take().is_some() {
            return;
        }
        let Some(from) = self.runtime.next_delivered() else {
            // 例如 Pi 扩展通过 sendUserMessage 追加的提问，壳内没有预先插入的气泡。
            self.rows.push(user_row(message));
            return;
        };
        let (rows, positions) = self.indexed_rows();
        if !place_user(rows, from, positions.chain(changed.iter_mut())) {
            return;
        }
        if from + 1 < rows.len() {
            self.markdown_cache.clear();
            self.selection
                .update(cx, |selection, cx| selection.clear(cx));
            self.copied = None;
            self.timeline.moved_user(from);
        }
        changed.push(from);
    }

    pub(super) fn prepend_history(&mut self, history: Vec<Row>, cx: &mut Context<Self>) {
        if !history.is_empty() && !self.rows.is_empty() {
            self.markdown_cache.clear();
            self.selection
                .update(cx, |selection, cx| selection.clear(cx));
        }
        let (rows, positions) = self.indexed_rows();
        prepend_rows(rows, history, positions);
        self.first_user_title = first_title(&self.rows);
        self.needs_list_reset = true;
        self.history_loaded = true;
    }

    pub(super) fn inspect_new_links(
        &mut self,
        previous_len: usize,
        changed: &[usize],
        cx: &mut Context<Self>,
    ) {
        let start = if self.needs_list_reset {
            0
        } else {
            previous_len
        };
        let new = new_links(&self.rows, start, changed, &self.link_states);
        for file in new {
            self.link_states.insert(file.clone(), LinkState::Checking);
            let inspect = cx.background_spawn({
                let file = file.clone();
                async move { session_links::inspect(&file) }
            });
            cx.spawn(async move |this, cx| {
                let state = inspect.await;
                this.update(cx, |this, cx| {
                    this.link_states.insert(file, state);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }
}

pub(super) fn extension_row(message: &Value) -> Row {
    Row::Extension {
        name: SharedString::from(
            message["customType"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        ),
        text: SharedString::from(sessions::message_text(message)),
        images: Picture::from_content(&message["content"]),
    }
}

fn user_row(message: &Value) -> Row {
    let text = sessions::message_text(message);
    Row::User {
        display: Default::default(),
        at: message["timestamp"].as_i64(),
        images: Picture::of_message(&message["content"], sessions::split_skill_blocks(&text).1),
        text: SharedString::from(text),
        steering: false,
        follow_up: false,
    }
}

/// Rebuilds rows from `get_messages`. Tool calls come from the assistant's
/// `toolCall` blocks and are completed by the matching `toolResult` message,
/// the same shape the live stream produces from `tool_execution_*` events.
pub(super) fn history_rows(messages: &[Value], link_rules: &[SessionLinkRule]) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut tool_rows = HashMap::new();
    for message in messages {
        match message["role"].as_str().unwrap_or_default() {
            "user" => rows.push(user_row(message)),
            "assistant" => {
                let (text, thinking) = assistant_blocks(message);
                let error = stop_error(message);
                if !text.is_empty() || !thinking.is_empty() || error.is_some() {
                    rows.push(Row::Assistant {
                        at: message["timestamp"].as_i64(),
                        text,
                        thinking,
                        streaming: false,
                        calls_tools: super::has_tool_call(message),
                        error,
                        thought_overrides: BTreeMap::new(),
                        speed: None,
                    });
                }
                for block in message["content"].as_array().into_iter().flatten() {
                    if block["type"] != "toolCall" {
                        continue;
                    }
                    let name = block["name"].as_str().unwrap_or("tool").to_string();
                    rows.push(Row::Tool {
                        manual: false,
                        links: session_links::collect(
                            link_rules,
                            &name,
                            &block["arguments"],
                            &Value::Null,
                        ),
                        name,
                        detail: tool_detail(&block["arguments"]),
                        status: ToolStatus::Running,
                        output: String::new(),
                        images: Vec::new(),
                        expanded: None,
                        view: None,
                        log: Box::new(ToolLog::replay(&block["arguments"])),
                    });
                    if let Some(id) = block["id"].as_str() {
                        tool_rows.insert(id.to_string(), rows.len() - 1);
                    }
                }
            }
            "toolResult" => {
                let index = message["toolCallId"]
                    .as_str()
                    .and_then(|id| tool_rows.remove(id))
                    .unwrap_or_else(|| {
                        // 压缩和导入的历史可能从工具结果开始。缺少调用也保留结果。
                        rows.push(super::tool_trace::result_row(message));
                        rows.len() - 1
                    });
                if let Some(Row::Tool {
                    name,
                    status,
                    output,
                    images,
                    log,
                    links,
                    ..
                }) = rows.get_mut(index)
                {
                    for link in
                        session_links::collect(link_rules, name, &Value::Null, &message["details"])
                    {
                        if !links.contains(&link) {
                            links.push(link);
                        }
                    }
                    *output = log.record(message, is_shell(name));
                    log.duration_ms = message["durationMs"].as_u64();
                    *images = Picture::from_content(&message["content"]);
                    *status = if message["isError"].as_bool() == Some(true) {
                        ToolStatus::Failed
                    } else {
                        ToolStatus::Done
                    };
                }
            }
            "bashExecution" => {
                let mut log = Box::new(ToolLog::replay(&message["command"]));
                let (status, output) = log.finish_bash(message, None);
                rows.push(Row::Tool {
                    manual: true,
                    name: if message["excludeFromContext"] == true {
                        t!("chat-bash-private")
                    } else {
                        "bash".to_string()
                    },
                    detail: tool_detail(&json!({ "command": message["command"] })),
                    status,
                    output,
                    images: Vec::new(),
                    expanded: None,
                    view: None,
                    log,
                    links: Vec::new(),
                })
            }
            "compactionSummary" => rows.push(Row::Summary {
                kind: SummaryKind::Compaction,
                state: SummaryState::Done,
                summary: message["summary"].as_str().unwrap_or_default().to_string(),
                tokens_before: message["tokensBefore"].as_u64(),
                tokens_after: None,
                expanded: false,
            }),
            "branchSummary" => rows.push(Row::Summary {
                kind: SummaryKind::Branch,
                state: SummaryState::Done,
                summary: message["summary"].as_str().unwrap_or_default().to_string(),
                tokens_before: None,
                tokens_after: None,
                expanded: false,
            }),
            "custom" if message["display"] == true => rows.push(extension_row(message)),
            _ => {}
        }
    }
    // A call without a result was interrupted; do not show it as still running.
    for row in &mut rows {
        if let Row::Tool { status, .. } = row
            && *status == ToolStatus::Running
        {
            *status = ToolStatus::Failed;
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imported_partial_history_keeps_orphan_results_and_public_extension_content() {
        let rows = history_rows(
            &[
                json!({"role":"custom","customType":"private","display":false,"content":"internal"}),
                json!({"role":"custom","customType":"card","display":true,"content":[
                    {"type":"text","text":"公开提示"},
                    {"type":"image","mimeType":"image/png","data":"iVBORw=="}
                ]}),
                json!({"role":"toolResult","toolName":"clock","toolCallId":"x","content":"12:00","durationMs":321,"details":{"weekday":3}}),
                json!({"role":"bashExecution","command":"pwd","exitCode":2,"output":"bad directory"}),
            ],
            &[],
        );
        assert_eq!(rows.len(), 3);
        assert!(
            matches!(&rows[0], Row::Extension {name,text,images} if name=="card" && text=="公开提示" && images.len()==1)
        );
        assert!(
            matches!(&rows[1], Row::Tool {name,output,log,..} if name=="clock" && output=="12:00" && log.duration_ms==Some(321) && log.details.contains("weekday"))
        );
        assert!(
            matches!(&rows[2], Row::Tool {status:ToolStatus::Failed,log,..} if log.exit_code==Some(2) && log.arguments.as_ref()=="pwd")
        );
    }

    #[test]
    fn queued_message_follows_the_previous_answer_without_moving_tool_references() {
        let mut rows = history_rows(
            &[
                json!({"role":"user","content":"first"}),
                json!({"role":"user","content":"later"}),
                json!({"role":"user","content":"now"}),
                json!({"role":"assistant","content":[{"type":"text","text":"answer"}]}),
            ],
            &[],
        );
        if let Row::User { steering, .. } = &mut rows[1] {
            *steering = true;
        }
        let mut indices = [0, 1, 2, 3];
        assert!(place_user(&mut rows, 1, &mut indices));
        assert_eq!(indices, [0, 3, 1, 2]);
        assert!(
            matches!(&rows[3], Row::User { text, steering: false, .. } if text.as_ref()=="later")
        );
        assert!(!place_user(&mut rows, 3, &mut indices));
    }
    use crate::session_links::LinkSpec;

    #[test]
    fn inspect_only_appended_and_changed_rows_and_deduplicate_links() {
        let mut rows = history_rows(
            &[json!({"role":"assistant","content":[
                {"type":"toolCall","id":"1","name":"a","arguments":{}},
                {"type":"toolCall","id":"2","name":"b","arguments":{}},
                {"type":"toolCall","id":"3","name":"c","arguments":{}}
            ]})],
            &[],
        );
        for (i, row) in rows.iter_mut().enumerate() {
            let Row::Tool { links, .. } = row else {
                panic!("expected tool")
            };
            links.push(LinkSpec {
                file: format!("session-{i}").into(),
                label: None,
            });
        }
        let known = HashMap::from([(PathBuf::from("session-1"), LinkState::Checking)]);
        assert_eq!(
            new_links(&rows, 2, &[1, 1, 2], &known),
            HashSet::from([PathBuf::from("session-2")])
        );
        assert_eq!(new_links(&rows, 3, &[0, 0], &known).len(), 1);
        assert_eq!(new_links(&rows, 0, &[], &known).len(), 2);
    }

    #[test]
    fn late_history_keeps_live_reply_and_tool_in_their_own_rows() {
        let pair = |label| {
            history_rows(
                &[json!({"role":"assistant","content":[
                    {"type":"text","text":label},
                    {"type":"toolCall","id":"1","name":label,"arguments":{}}
                ]})],
                &[],
            )
        };
        let mut rows = pair("live");
        let (mut assistant, mut tool) = (0, 1);
        prepend_rows(&mut rows, pair("old"), [&mut assistant, &mut tool]);
        prepend_rows(&mut rows, vec![], [&mut assistant, &mut tool]);
        assert_eq!((assistant, tool), (2, 3));
        assert!(matches!(&rows[assistant], Row::Assistant { text, .. } if text == "live"));
        assert!(matches!(&rows[tool], Row::Tool { name, .. } if name == "live"));
        assert!(matches!(&rows[0], Row::Assistant { text, .. } if text == "old"));
    }

    #[test]
    fn title_uses_only_the_first_typed_message() {
        let rows = history_rows(
            &[
                json!({"role":"assistant","content":[{"type":"text","text":"first"}]}),
                json!({"role":"user","content":"  需要处理的任务\n详细信息"}),
                json!({"role":"user","content":"后来的任务"}),
            ],
            &[],
        );
        assert_eq!(first_title(&rows).as_deref(), Some("需要处理的任务"));
        assert!(first_title(&[]).is_none());
    }
}
