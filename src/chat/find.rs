//! [INPUT]: 会话行、时间线可见位置和一个单行输入框。
//! [OUTPUT]: 当前会话内查找（Ctrl+F / F3）：随历史与流式刷新命中计数、上下跳转和浮动查找条。
//! [POS]: 只搜索当前可见的行，折叠的过程不参与。与跨会话的全文搜索互补。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

pub(super) const FIND_CONTEXT: &str = "ChatFind";

pub(super) struct FindBar {
    input: Entity<TextInput>,
    /// 已转小写并去掉首尾空白；空串表示没有查询。
    query: String,
    matches: Vec<usize>,
    current: usize,
    _subscription: Subscription,
}

/// `query` 必须已转小写。只比较人读得到的正文，不碰思考与内部状态。
pub(super) fn row_matches_query(row: &Row, query: &str) -> bool {
    if query.is_empty() {
        return false;
    }
    let hit = |text: &str| text.to_lowercase().contains(query);
    match row {
        Row::User { text, .. } => hit(text.as_ref()),
        Row::Assistant { text, error, .. } => hit(text) || error.as_deref().is_some_and(hit),
        Row::Tool {
            name,
            detail,
            output,
            ..
        } => hit(name) || hit(detail) || hit(output),
        Row::Dialog(dialog) => {
            hit(&dialog.title)
                || dialog
                    .history
                    .iter()
                    .any(|(question, answer)| hit(question) || hit(answer))
                || matches!(&dialog.state, dialog::DialogState::Answered(answer) if hit(answer))
        }
        Row::Extension { name, text, .. } => hit(name.as_ref()) || hit(text.as_ref()),
        Row::Notice { text, .. } => hit(text),
        Row::Summary { summary, .. } => hit(summary),
        _ => false,
    }
}

impl ChatView {
    pub(super) fn open_find(&mut self, _: &OpenFind, window: &mut Window, cx: &mut Context<Self>) {
        if self.tree.is_some() {
            return;
        }
        if let Some(bar) = &self.find_bar {
            window.focus(&bar.input.read(cx).focus_handle(cx));
            return;
        }
        self.close_popovers(cx);
        let input = cx.new(|cx| TextInput::single_line(t!("find-placeholder"), cx));
        let subscription = cx.observe(&input, |this, input, cx| {
            let query = input.read(cx).text().trim().to_lowercase();
            this.set_find_query(query, cx);
        });
        let focus = input.read(cx).focus_handle(cx);
        self.find_bar = Some(FindBar {
            input,
            query: String::new(),
            matches: Vec::new(),
            current: 0,
            _subscription: subscription,
        });
        window.focus(&focus);
        self.sync_composer_menu_passthrough(cx);
        cx.notify();
    }

    pub(super) fn close_find(
        &mut self,
        _: &CloseFind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(bar) = self.find_bar.take() else {
            cx.propagate();
            return;
        };
        if let Some(&row) = bar.matches.get(bar.current) {
            self.invalidate_row(row);
        }
        self.sync_composer_menu_passthrough(cx);
        window.focus(&self.composer_focus_handle(cx));
        cx.notify();
    }

    pub(super) fn find_next(&mut self, _: &FindNext, _: &mut Window, cx: &mut Context<Self>) {
        if self.find_bar.is_none() {
            cx.propagate();
            return;
        }
        self.find_step(1, cx);
    }

    pub(super) fn find_prev(&mut self, _: &FindPrev, _: &mut Window, cx: &mut Context<Self>) {
        if self.find_bar.is_none() {
            cx.propagate();
            return;
        }
        self.find_step(-1, cx);
    }

    /// 重新计算当前查找命中列表（历史加载、流式更新或展开折叠后调用）。
    pub(super) fn refresh_find_matches(&mut self, cx: &mut Context<Self>) {
        let Some(query) = self.find_bar.as_ref().map(|bar| bar.query.clone()) else {
            return;
        };
        let old = self.find_current_row();
        let matches = self.collect_find_matches(&query);
        if let Some(bar) = &mut self.find_bar {
            bar.matches = matches;
            bar.current = old
                .and_then(|row| bar.matches.iter().position(|&m| m == row))
                .unwrap_or_else(|| bar.current.min(bar.matches.len().saturating_sub(1)));
        }
        let current = self.find_current_row();
        if old != current {
            for row in [old, current].into_iter().flatten() {
                self.invalidate_row(row);
            }
        }
        cx.notify();
    }

    fn collect_find_matches(&self, query: &str) -> Vec<usize> {
        if query.is_empty() {
            return Vec::new();
        }
        self.rows
            .iter()
            .enumerate()
            .filter(|(index, row)| {
                row_matches_query(row, query)
                    && self.timeline.positions(*index).any(|i| {
                        self.timeline
                            .item(i)
                            .is_some_and(|it| it.kind != timeline::Kind::Trail)
                    })
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// 当前高亮的行；绘制时据此给该行淡底色。
    pub(super) fn find_current_row(&self) -> Option<usize> {
        let bar = self.find_bar.as_ref()?;
        bar.matches.get(bar.current).copied()
    }

    fn set_find_query(&mut self, query: String, cx: &mut Context<Self>) {
        let Some(bar) = &self.find_bar else {
            return;
        };
        if bar.query == query {
            return;
        }
        let old = self.find_current_row();
        let matches = self.collect_find_matches(&query);
        if let Some(bar) = &mut self.find_bar {
            bar.query = query;
            bar.matches = matches;
            bar.current = 0;
        }
        self.show_find_match(old, cx);
    }

    fn find_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let old = self.find_current_row();
        let Some(bar) = &mut self.find_bar else {
            return;
        };
        if bar.matches.is_empty() {
            return;
        }
        bar.current =
            (bar.current as isize + delta).rem_euclid(bar.matches.len() as isize) as usize;
        self.show_find_match(old, cx);
    }

    fn show_find_match(&mut self, old: Option<usize>, cx: &mut Context<Self>) {
        let current = self.find_current_row();
        for row in [old, current].into_iter().flatten() {
            self.invalidate_row(row);
        }
        if let Some(row) = current
            && let Some(item_ix) = self.timeline.position(row)
        {
            self.list_state.scroll_to(gpui::ListOffset {
                item_ix,
                offset_in_item: px(0.),
            });
        }
        cx.notify();
    }

    pub(super) fn render_find_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let bar = self.find_bar.as_ref()?;
        let colors = cx.theme().colors.clone();
        let total = bar.matches.len();
        let counter = if bar.query.is_empty() {
            String::new()
        } else if total == 0 {
            t!("find-no-matches")
        } else {
            format!("{} / {}", bar.current + 1, total)
        };
        let has_matches = total > 0;
        Some(
            h_flex()
                .key_context(FIND_CONTEXT)
                .absolute()
                .top(px(10.))
                .right(px(18.))
                .h(px(34.))
                .gap(px(6.))
                .pl(px(10.))
                .pr(px(4.))
                .rounded(px(10.))
                .border_1()
                .border_color(colors.border)
                .bg(colors.elevated_surface_background.opacity(0.96))
                .shadow_md()
                .occlude()
                .on_action(cx.listener(|this, _: &Submit, _, cx| this.find_step(1, cx)))
                .on_action(cx.listener(|this, _: &FollowUp, _, cx| this.find_step(1, cx)))
                .on_action(cx.listener(Self::find_next))
                .on_action(cx.listener(Self::find_prev))
                .on_action(cx.listener(Self::close_find))
                .child(
                    Icon::new(IconName::Search)
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                )
                .child(div().w(px(190.)).child(bar.input.clone()))
                .child(div().min_w(px(48.)).child(
                    Label::new(counter).size(LabelSize::XSmall).color(
                        if total == 0 && !bar.query.is_empty() {
                            Color::Warning
                        } else {
                            Color::Muted
                        },
                    ),
                ))
                .child(
                    IconButton::new("find-prev", IconName::ArrowUp)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .disabled(!has_matches)
                        .tooltip(Tooltip::text(t!("find-prev")))
                        .on_click(cx.listener(|this, _, _, cx| this.find_step(-1, cx))),
                )
                .child(
                    IconButton::new("find-next", IconName::ChevronDown)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .disabled(!has_matches)
                        .tooltip(Tooltip::text(t!("find-next")))
                        .on_click(cx.listener(|this, _, _, cx| this.find_step(1, cx))),
                )
                .child(
                    IconButton::new("find-close", IconName::Close)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("find-close")))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.close_find(&CloseFind, window, cx)
                        })),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_match_case_insensitively_on_visible_text_only() {
        let notice = Row::Notice {
            tone: Tone::Info,
            text: "Compaction Finished".into(),
        };
        assert!(row_matches_query(&notice, "finished"));
        assert!(!row_matches_query(&notice, "missing"));
        assert!(!row_matches_query(&notice, ""));
        let tool = Row::Tool {
            manual: false,
            name: "bash".into(),
            detail: "cargo test".into(),
            status: ToolStatus::Done,
            output: "ok 12 passed".into(),
            images: Vec::new(),
            expanded: None,
            view: None,
            log: Box::default(),
            links: Vec::new(),
        };
        assert!(row_matches_query(&tool, "passed"));
        assert!(row_matches_query(&tool, "cargo"));
    }
}
