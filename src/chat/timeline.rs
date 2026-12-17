//! [INPUT]: 原始会话行、Pi 运行状态、用户展开选择和工具交互。
//! [OUTPUT]: 维护可见行和阅读起点。按轮展开思考、工具与本轮追加记录。保留独立操作。
//! [POS]: RPC、会话搜索与分支一直使用原始行号。折叠不删消息，也不测量隐藏行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

/// 结果和同一条消息的思考可分别显示。工具保持原始行号，便于打开日志。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Message,
    Step,
    Thoughts,
    Trail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub row: usize,
    pub kind: Kind,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Turn {
    pub start: usize,
    offset: usize,
    pub answer: Option<usize>,
    pub first_detail: Option<usize>,
    pub update: Option<usize>,
    pub tools: usize,
    pub subagents: usize,
    pub thoughts: usize,
    pub duration_ms: u64,
    pub running_tool: Option<usize>,
    pub stopped: bool,
    pub details: bool,
    pub open: bool,
    pub failed: bool,
}

#[derive(Default)]
pub(super) struct Timeline {
    items: Vec<Item>,
    turns: Vec<Turn>,
    choices: BTreeMap<usize, bool>,
    expanded: bool,
    live: bool,
    length: usize,
}

fn boundary(row: &Row) -> bool {
    matches!(
        row,
        Row::User {
            steering: false,
            ..
        } | Row::Tool { manual: true, .. }
    )
}

fn has_thoughts(thinking: &[String], hidden: bool) -> bool {
    !hidden && thinking.iter().any(|part| !part.is_empty())
}

/// 保留未受影响的首尾，GPUI 据此保持可见消息的位置和已测量的高度。
fn difference(old: &[Item], new: &[Item]) -> (std::ops::Range<usize>, usize) {
    let common = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let tail = old[common..]
        .iter()
        .rev()
        .zip(new[common..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (common..old.len() - tail, new.len() - common - tail)
}

impl Timeline {
    pub fn new(expanded: bool) -> Self {
        Self {
            expanded,
            ..Default::default()
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn item(&self, ix: usize) -> Option<Item> {
        self.items.get(ix).copied()
    }

    pub fn turn(&self, row: usize) -> Option<Turn> {
        let next = self.turns.partition_point(|t| t.start <= row);
        next.checked_sub(1).and_then(|i| self.turns.get(i)).copied()
    }

    pub fn current(&self) -> Option<Turn> {
        self.turns.last().copied()
    }

    pub fn position(&self, row: usize) -> Option<usize> {
        let range = self.positions(row);
        range
            .clone()
            .rev()
            .find(|&i| self.items[i].kind != Kind::Trail)
            .or_else(|| range.clone().next())
    }

    pub(super) fn positions(&self, row: usize) -> std::ops::Range<usize> {
        let first = self.items.partition_point(|item| item.row < row);
        let end = first + self.items[first..].partition_point(|item| item.row == row);
        first..end
    }

    pub fn moved_user(&mut self, from: usize) {
        let moved = self.choices.split_off(&from);
        self.choices.extend(
            moved
                .into_iter()
                .filter(|(i, _)| *i > from)
                .map(|(i, value)| (i - 1, value)),
        );
    }

    fn restart(&self, dirty: usize) -> Turn {
        self.turn(dirty.min(self.length.saturating_sub(1)))
            .unwrap_or_default()
    }

    /// 只有新行、状态改变或用户展开时重算受影响的轮次。
    /// 普通流式增量在折叠状态只更新独立的进度提示。
    fn rebuild(
        &mut self,
        rows: &[Row],
        dirty: usize,
        live: bool,
        hidden: bool,
        interactive: impl Fn(usize) -> bool,
    ) -> usize {
        let prev = self.restart(dirty);
        let start = prev.start.min(rows.len());
        let retained = self.turns.partition_point(|t| t.start < start);
        self.turns.truncate(retained);
        self.items.truncate(prev.offset);
        self.live = live;
        self.length = rows.len();
        let mut first = start;
        while first < rows.len() {
            let end = rows[first + 1..]
                .iter()
                .position(boundary)
                .map_or(rows.len(), |n| first + 1 + n);
            let active = live && end == rows.len();
            let mut turn = Turn {
                start: first,
                offset: self.items.len(),
                open: self.choices.get(&first).copied().unwrap_or(self.expanded),
                ..Default::default()
            };
            // 一条消息可以先写几段话再调用工具。收到本轮结束信号前不把这些文字当作结果。
            let cluster = &rows[first..end];
            if !active {
                turn.answer = cluster
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(i, row)| match row {
                        Row::Assistant {
                            text,
                            error,
                            streaming: false,
                            calls_tools,
                            ..
                        } if error.is_some() || (!calls_tools && !text.trim().is_empty()) => {
                            Some(first + i)
                        }
                        _ => None,
                    });
            }
            for (relative, row) in cluster.iter().enumerate() {
                let index = first + relative;
                let kind = match row {
                    Row::Assistant {
                        text,
                        thinking,
                        error,
                        calls_tools,
                        streaming,
                        ..
                    } => {
                        let thoughts = has_thoughts(thinking, hidden);
                        if !hidden {
                            turn.thoughts += thinking
                                .iter()
                                .filter(|part| !part.trim().is_empty())
                                .count();
                        }
                        // 等消息结束、确认带工具调用后，才把公开说明放进进度条。
                        // 不预播最终答案，不提取思考或工具输出。
                        if active
                            && !turn.open
                            && !streaming
                            && *calls_tools
                            && error.is_none()
                            && !text.trim().is_empty()
                        {
                            turn.update = Some(index);
                        }
                        if turn.answer == Some(index) {
                            turn.details |= thoughts;
                            if thoughts && turn.open {
                                self.items.push(Item {
                                    row: index,
                                    kind: Kind::Thoughts,
                                });
                            }
                            Kind::Message
                        } else {
                            if text.is_empty() && !thoughts && error.is_none() {
                                continue;
                            }
                            turn.details = true;
                            if !turn.open {
                                continue;
                            }
                            Kind::Step
                        }
                    }
                    Row::Tool {
                        manual: false,
                        name,
                        status,
                        view,
                        log,
                        links,
                        ..
                    } => {
                        turn.tools += 1;
                        if super::tool_card::is_subagent_tool(name, log, links) {
                            turn.subagents += 1;
                        }
                        turn.duration_ms = turn
                            .duration_ms
                            .saturating_add(log.duration_ms.unwrap_or(0));
                        if *status == ToolStatus::Running {
                            turn.running_tool = Some(index);
                        }
                        turn.failed |= *status == ToolStatus::Failed;
                        turn.details = true;
                        // 等待表单输入或正在使用插件视图时，即使折叠也保留交互入口。
                        let live_view = view.is_some() && *status == ToolStatus::Running;
                        if !(turn.open || interactive(index) || live_view) {
                            continue;
                        }
                        Kind::Step
                    }
                    Row::Notice {
                        tone: Tone::Stopped,
                        ..
                    } if turn.details && turn.answer.is_none() => {
                        turn.stopped = true;
                        continue;
                    }
                    // 压缩摘要可能是回放时的第一行。独立用量不代表一次未回答的请求。
                    Row::Notice {
                        tone: Tone::Process,
                        ..
                    } if active || turn.answer.is_some() || turn.details => {
                        turn.details = true;
                        if !turn.open {
                            continue;
                        }
                        Kind::Step
                    }
                    // 终态答复之后也有 turn_end 和 agent_before_settle 事件。
                    // 单独运行的命令、没有正文的扩展答复以及压缩错误仍然可见。
                    Row::Extension {
                        during_run: true, ..
                    }
                    | Row::Summary {
                        during_run: true,
                        state: SummaryState::Done,
                        ..
                    } if active || turn.answer.is_some() => {
                        turn.details = true;
                        if !turn.open {
                            continue;
                        }
                        Kind::Step
                    }
                    Row::Dialog(dialog)
                        if dialog.state != dialog::DialogState::Pending
                            && turn.answer.is_some_and(|answer| index < answer) =>
                    {
                        turn.details = true;
                        if !turn.open {
                            continue;
                        }
                        Kind::Step
                    }
                    _ => Kind::Message,
                };
                self.items.push(Item { row: index, kind });
            }
            if turn.open {
                turn.first_detail = (turn.offset..self.items.len())
                    .find(|i| matches!(self.items[*i].kind, Kind::Step | Kind::Thoughts));
            }
            if !active && turn.answer.is_none() && turn.details {
                self.items.push(Item {
                    row: end - 1,
                    kind: Kind::Trail,
                });
            }
            self.turns.push(turn);
            first = end;
        }
        prev.offset
    }
}

impl ChatView {
    pub(super) fn reset_timeline(&mut self, forget: bool) {
        if forget {
            self.timeline.choices.clear();
            self.copied = None;
        }
        self.rebuild_timeline(0);
        self.list_state.reset(self.timeline.len());
    }

    fn rebuild_timeline(&mut self, dirty: usize) -> usize {
        let hide = self.runtime.hide_thinking == Some(true);
        self.timeline
            .rebuild(&self.rows, dirty, self.running, hide, |index| {
                self.prompt_fields
                    .iter()
                    .any(|field| self.tool_rows.get(field.call_id.as_ref()) == Some(&index))
            })
    }

    pub(super) fn folded_updates(&self, batch: &[JsonlMessage]) -> bool {
        if !self.running
            || self.needs_list_reset
            || !self
                .timeline
                .current()
                .is_some_and(|turn| !turn.open && turn.details)
        {
            return false;
        }
        let active = self.active_assistant.and_then(|index| self.rows.get(index));
        batch.iter().all(|entry| {
            let JsonlMessage::Record(record) = entry else {
                return false;
            };
            match record["type"].as_str() {
                Some("message_update") => {
                    let Some(Row::Assistant { text, thinking, .. }) = active else {
                        return false;
                    };
                    match record["assistantMessageEvent"]["type"].as_str() {
                        Some("text_delta") => !text.is_empty(),
                        Some("thinking_delta") => {
                            thinking.last().is_some_and(|part| !part.is_empty())
                        }
                        _ => false,
                    }
                }
                Some("tool_execution_update") if self.log_viewer.is_none() => record["toolCallId"]
                    .as_str()
                    .and_then(|id| self.tool_rows.get(id))
                    .is_some_and(|row| self.timeline.position(*row).is_none()),
                _ => false,
            }
        })
    }

    pub(super) fn sync_list(&mut self, previous_len: usize, mut changed: Vec<usize>) {
        let previous_len = previous_len.min(self.timeline.length);
        if previous_len == self.rows.len()
            && self.timeline.live == self.running
            && changed.is_empty()
        {
            return;
        }
        changed.sort_unstable();
        changed.dedup();
        let dirty = changed
            .first()
            .copied()
            .unwrap_or(previous_len)
            .min(previous_len);
        let following = self.timeline.live
            && !self.running
            && self.list_state.logical_scroll_top().item_ix == self.list_state.item_count();
        self.refresh_rows(dirty, &changed);
        // 只对原本跟随底部的会话定位。短答复仍由 GPUI 向上补齐，长答复从首行读起。
        if following
            && let Some(answer) = self.timeline.current().and_then(|turn| turn.answer)
            && let Some(item_ix) = self.timeline.position(answer)
        {
            self.list_state.scroll_to(gpui::ListOffset {
                item_ix,
                offset_in_item: px(0.),
            });
        }
    }

    fn refresh_rows(&mut self, dirty: usize, changed: &[usize]) {
        let offset = self.timeline.restart(dirty).offset;
        let before = self.timeline.items[offset..].to_vec();
        self.rebuild_timeline(dirty);
        let (range, count) = difference(&before, &self.timeline.items[offset..]);
        let start = offset + range.start;
        if !range.is_empty() || count > 0 {
            self.list_state.splice(start..offset + range.end, count);
        }
        for &row in changed {
            let positions = self.timeline.positions(row);
            if !positions.is_empty() && (positions.start < start || positions.end > start + count) {
                self.list_state.splice(positions.clone(), positions.len());
            }
        }
    }

    pub(super) fn invalidate_row(&mut self, row: usize) {
        let positions = self.timeline.positions(row);
        if !positions.is_empty() {
            self.list_state.splice(positions.clone(), positions.len());
        }
    }

    /// 用户主动展开一轮时，思考和工具正文同步展开。单项开关仍优先。
    pub(super) fn details_open(&self, row: usize, cx: &App) -> bool {
        self.timeline.turn(row).is_some_and(|turn| turn.open) || details_expanded(cx)
    }

    pub(super) fn set_turn_open(&mut self, row: usize, open: bool) {
        let Some(turn) = self.timeline.turn(row) else {
            return;
        };
        if turn.open == open {
            return;
        }
        self.timeline.choices.insert(turn.start, open);
        self.refresh_rows(turn.start, &[]);
    }

    pub(super) fn toggle_turn(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(turn) = self.timeline.turn(row) {
            self.set_turn_open(row, !turn.open);
            // 长答复的开关在末尾。只插入上方的行会让用户看不见刚展开的内容。
            let target = self.timeline.turn(row).and_then(|after| {
                if after.open {
                    after.first_detail
                } else {
                    self.timeline.position(after.answer.unwrap_or(after.start))
                }
            });
            if let Some(item_ix) = target {
                self.list_state.scroll_to(gpui::ListOffset {
                    item_ix,
                    offset_in_item: px(0.),
                });
            }
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trip() -> Vec<Row> {
        history_rows(
            &[
                json!({"role":"user","content":"which train?"}),
                json!({"role":"assistant","content":[{"type":"thinking","thinking":"private notes"},{"type":"text","text":"intermediate update"},{"type":"toolCall","id":"train","name":"times"}]}),
                json!({"role":"toolResult","toolCallId":"train","content":[{"type":"text","text":"log"}]}),
                json!({"role":"assistant","content":[{"type":"toolCall","id":"map","name":"route"}],"stopReason":"toolUse"}),
                json!({"role":"toolResult","toolCallId":"map","content":[{"type":"text","text":"log2"}]}),
                json!({"role":"assistant","content":[{"type":"thinking","thinking":"review"},{"type":"text","text":"result"}]}),
            ],
            &[],
        )
    }

    fn visible(t: &Timeline) -> Vec<(usize, Kind)> {
        t.items.iter().map(|i| (i.row, i.kind)).collect()
    }

    #[test]
    fn a_summary_and_its_usage_do_not_invent_an_unanswered_turn() {
        let mut rows = history_rows(&[json!({"role":"compactionSummary","summary":"计划"})], &[]);
        rows.push(Row::Notice {
            tone: Tone::Process,
            text: "33 token".into(),
        });
        rows.extend(trip());
        let mut t = Timeline::default();
        t.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(
            visible(&t),
            [
                (0, Kind::Message),
                (1, Kind::Message),
                (2, Kind::Message),
                (6, Kind::Message)
            ]
        );
        assert!(!t.turn(0).unwrap().details);
    }

    #[test]
    fn late_process_entries_expand_but_an_idle_command_stays_visible() {
        let mut rows = trip();
        let entry = json!({"type":"custom_message","display":true,"content":"同步完成"});
        rows.push(history::appended_row(&entry).unwrap());
        rows.push(
            history::appended_row(&json!({"type":"compaction","summary":"出行计划"})).unwrap(),
        );
        rows.push(history::extension_row(&entry, false).unwrap());
        let mut t = Timeline::default();
        t.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(
            visible(&t),
            [(0, Kind::Message), (4, Kind::Message), (7, Kind::Message)]
        );
        t.choices.insert(0, true);
        t.rebuild(&rows, 0, false, false, |_| false);
        assert!(visible(&t).ends_with(&[(5, Kind::Step), (6, Kind::Step), (7, Kind::Message)]));
        let mut standalone = Timeline::default();
        standalone.rebuild(&rows[5..6], 0, false, false, |_| false);
        assert_eq!(visible(&standalone), [(0, Kind::Message)]);
    }

    #[test]
    fn only_the_final_answer_survives_loading_and_replaying_a_turn() {
        let mut t = Timeline::default();
        let rows = trip();
        for n in 1..=rows.len() {
            t.rebuild(&rows[..n], n - 1, true, false, |_| false);
            assert_eq!(visible(&t), [(0, Kind::Message)]);
        }
        t.rebuild(&rows, rows.len(), false, false, |_| false);
        assert_eq!(visible(&t), [(0, Kind::Message), (4, Kind::Message)]);
        assert_eq!(t.current().unwrap().tools, 2);
        assert_eq!(t.position(1), None);
        assert_eq!(t.current().unwrap().first_detail, None);
        let mut history = Timeline::default();
        history.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(t.items, history.items);
        t.choices.insert(0, true);
        t.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(
            visible(&t),
            [
                (0, Kind::Message),
                (1, Kind::Step),
                (2, Kind::Step),
                (3, Kind::Step),
                (4, Kind::Thoughts),
                (4, Kind::Message)
            ]
        );
        assert_eq!(t.position(4), Some(5));
        assert_eq!(t.current().unwrap().first_detail, Some(1));
        t.rebuild(&rows, 0, false, true, |_| false);
        assert!(!t.items.iter().any(|item| item.kind == Kind::Thoughts));
        assert_eq!(t.position(4), Some(4));
    }

    #[test]
    fn progress_uses_only_the_latest_finished_public_tool_preamble() {
        let mut rows = trip();
        let mut t = Timeline::default();
        t.rebuild(&rows, 0, true, false, |_| false);
        assert_eq!(t.current().unwrap().update, Some(1));
        assert_eq!(visible(&t), [(0, Kind::Message)]);
        if let Row::Assistant { streaming, .. } = &mut rows[1] {
            *streaming = true;
        }
        t.rebuild(&rows, 1, true, false, |_| false);
        assert_eq!(t.current().unwrap().update, None);
        rows.insert(4, trip().remove(1));
        t.rebuild(&rows, 4, true, true, |_| false);
        assert_eq!(t.current().unwrap().update, Some(4));
        t.choices.insert(0, true);
        t.rebuild(&rows, 0, true, false, |_| false);
        assert_eq!(t.current().unwrap().update, None);
        t.choices.clear();
        t.rebuild(&rows, rows.len(), false, false, |_| false);
        assert_eq!(t.current().unwrap().update, None);
        assert_eq!(visible(&t), [(0, Kind::Message), (5, Kind::Message)]);
    }

    #[test]
    fn preceding_choices_survive_later_turns_and_their_live_updates() {
        let mut t = Timeline::default();
        let mut rows = trip();
        t.choices.insert(0, true);
        t.rebuild(&rows, 0, false, false, |_| false);
        let first = t.items.clone();
        rows.extend(trip());
        t.rebuild(&rows, 5, true, false, |_| false);
        assert_eq!(&t.items[..first.len()], first.as_slice());
        assert_eq!(t.position(5), Some(6));
        assert_eq!(t.position(9), None);
        t.rebuild(&rows, 9, false, false, |_| false);
        assert_eq!(t.position(9), Some(7));
        assert!(!t.current().unwrap().open);
        assert!(t.turn(4).unwrap().open);
    }

    #[test]
    fn pending_tool_questions_and_failures_never_disappear() {
        let rows = trip();
        let mut t = Timeline::default();
        t.rebuild(&rows[..4], 0, true, false, |i| i == 2);
        assert_eq!(visible(&t), [(0, Kind::Message), (2, Kind::Step)]);
        t.rebuild(&rows[..4], 2, false, false, |_| false);
        assert_eq!(t.current().unwrap().answer, None);
        assert_eq!(visible(&t), [(0, Kind::Message), (3, Kind::Trail)]);
        let mut failed = history_rows(
            &[
                json!({"role":"user","content":"start"}),
                json!({"role":"assistant","stopReason":"error","errorMessage":"missing","content":[]}),
                json!({"role":"bashExecution","command":"manual","output":"ok","exitCode":0}),
            ],
            &[],
        );
        failed.push(Row::Notice {
            tone: Tone::Warning,
            text: "warning".to_string(),
        });
        t.rebuild(&failed, 0, false, false, |_| false);
        assert_eq!(
            visible(&t),
            [
                (0, Kind::Message),
                (1, Kind::Message),
                (2, Kind::Message),
                (3, Kind::Message)
            ]
        );
    }

    #[test]
    fn expanding_only_inserts_steps_and_invalidating_a_split_reply_covers_both_rows() {
        let rows = trip();
        let mut t = Timeline::default();
        t.rebuild(&rows, 0, false, false, |_| false);
        let before = t.items.clone();
        t.choices.insert(0, true);
        t.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(difference(&before, &t.items), (1..1, 4));
        assert_eq!(difference(&t.items, &before), (1..5, 0));
        assert_eq!(t.positions(4), 4..6);
        assert_eq!(difference(&before, &before), (2..2, 0));
    }

    #[test]
    fn earlier_work_stays_live_while_a_follow_up_waits_and_stops_only_once() {
        let mut rows = trip();
        rows.truncate(3);
        if let Row::Tool { status, .. } = &mut rows[2] {
            *status = ToolStatus::Running;
        }
        let mut prompt = trip().remove(0);
        if let Row::User { steering, .. } = &mut prompt {
            *steering = true;
        }
        rows.push(prompt);
        let mut t = Timeline::default();
        t.rebuild(&rows, 0, true, false, |_| false);
        assert_eq!(t.current().unwrap().running_tool, Some(2));
        assert_eq!(visible(&t), [(0, Kind::Message), (3, Kind::Message)]);
        rows.push(Row::Notice {
            tone: Tone::Stopped,
            text: "stopped".to_owned(),
        });
        t.rebuild(&rows, 4, false, false, |_| false);
        assert!(t.current().unwrap().stopped);
        assert_eq!(
            visible(&t),
            [(0, Kind::Message), (3, Kind::Message), (4, Kind::Trail)]
        );
    }

    #[test]
    fn successful_retry_is_part_of_the_process() {
        let mut rows = trip();
        rows.insert(
            1,
            Row::Notice {
                tone: Tone::Process,
                text: "retry".to_owned(),
            },
        );
        let mut t = Timeline::default();
        t.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(visible(&t), [(0, Kind::Message), (5, Kind::Message)]);
        t.choices.insert(0, true);
        t.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(t.position(1), Some(1));
    }

    #[test]
    fn many_tools_do_not_allocate_visible_rows_when_closed() {
        let mut rows = trip();
        let answer = rows.pop().unwrap();
        for _ in 0..500 {
            let mut more = trip();
            rows.push(more.remove(2));
        }
        rows.push(answer);
        let mut t = Timeline::default();
        t.rebuild(&rows, 0, false, false, |_| false);
        assert_eq!(t.len(), 2);
        assert_eq!(t.current().unwrap().tools, 502);
        assert_eq!(t.position(rows.len() - 1), Some(1));
    }
}
