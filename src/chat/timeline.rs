//! [INPUT]: 原始会话行、Pi 运行状态、用户展开选择和工具交互。
//! [OUTPUT]: 维护可见行和阅读起点。已完成的中间公开说明归类为 `Kind::Milestone` 默认外露，思考、工具与本轮追加记录折叠按轮展开。
//! [POS]: RPC、会话搜索与分支一直使用原始行号。折叠不删消息，也不测量隐藏行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

/// 结果、阶段小结和同一条消息的思考可分别显示。工具保持原始行号，便于打开日志。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Message,
    Milestone,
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
                            // 已完成的非最终公开说明默认作为紧凑时间轴里程碑外露；
                            // 纯思考与纯调工具仍默认收进「查看过程」。
                            let is_milestone = !*streaming
                                && error.is_none()
                                && !text.trim().is_empty()
                                && (*calls_tools || !active);
                            if is_milestone {
                                turn.details |= thoughts;
                                if thoughts && turn.open {
                                    self.items.push(Item {
                                        row: index,
                                        kind: Kind::Thoughts,
                                    });
                                }
                                Kind::Milestone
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
            if turn.duration_ms == 0
                && let Some(answer_ix) = turn.answer
                && let Some(Row::User {
                    at: Some(start_ms), ..
                }) = rows.get(turn.start)
                && let Some(Row::Assistant {
                    at: Some(end_ms), ..
                }) = rows.get(answer_ix)
            {
                let delta = end_ms.saturating_sub(*start_ms);
                if (100..=3_600_000).contains(&delta) {
                    turn.duration_ms = delta as u64;
                }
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
            self.milestone_expanded.clear();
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
#[path = "timeline_tests.rs"]
mod tests;
