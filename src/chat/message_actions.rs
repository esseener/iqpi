//! [INPUT]: 轮次索引、原始消息、Pi 活动状态、外部镜像标记、GPUI 剪贴板与分支入口。
//! [OUTPUT]: 复制、编辑、按轮展开过程。在最终回复正上方渲染「执行完成」可展开过程历史胶囊；运行中以 `ActivityCard` 呈现原生高定鎏金动态与中文阶段提示。微信专用标签仅保留复制、导出、时间与过程视图。
//! [POS]: 结果区只复制当前消息正文。活动提示复用会话时钟，不启动轮询。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use timeline::Turn;

pub(super) struct Copied {
    pub(super) row: usize,
    _clear: Task<()>,
}

fn answer_body<'a>(text: &'a str, error: Option<&'a str>) -> Option<&'a str> {
    if text.trim().is_empty() {
        error.filter(|reason| !reason.trim().is_empty())
    } else {
        Some(text)
    }
}

fn missing_result_containers(transcript_width: f32) -> (gpui::Div, gpui::Div) {
    let outer = h_flex()
        .w_full()
        .min_w(px(0.))
        .px(px(ROW_GUTTER))
        .py(px(4.))
        .justify_center();
    let inner = h_flex().w(px(transcript_width)).min_w(px(0.)).max_w_full();
    (outer, inner)
}

fn copy_text(row: &Row) -> Option<String> {
    let text = match row {
        Row::User { text, display, .. } => {
            let (skills, _) = sessions::split_skill_blocks(text);
            if skills.is_empty()
                && let Some(visible) = display.get()
            {
                visible.to_string()
            } else {
                attachments::display_text(&sessions::typed_text(text))
            }
        }
        Row::Assistant { text, error, .. } => answer_body(text, error.as_deref())?.to_owned(),
        _ => return None,
    };
    (!text.trim().is_empty()).then_some(text)
}

/// 一行过程摘要：思考、普通工具、子智能体与总耗时，只列出非零项。
fn turn_summary(turn: Turn) -> String {
    let regular = turn.tools.saturating_sub(turn.subagents);
    let mut parts = Vec::new();
    if turn.thoughts > 0 {
        parts.push(t!("chat-process-thoughts"));
    }
    if regular > 0 {
        parts.push(t!("chat-process-tools", count = regular));
    }
    if turn.subagents > 0 {
        parts.push(t!("chat-process-subagents", count = turn.subagents));
    }
    if turn.duration_ms >= 100 {
        parts.push(format_duration(turn.duration_ms));
    }
    parts.join(" · ")
}

impl ChatView {
    pub(super) fn export_answer_markdown(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(text) = self.rows.get(index).and_then(copy_text) else {
            return;
        };
        let picker = cx.prompt_for_new_path(&self.workspace, Some("answer.md"));
        cx.spawn(async move |_, cx| {
            let Ok(Ok(Some(dest))) = picker.await else {
                return;
            };
            let result = cx
                .background_spawn(async move {
                    std::fs::write(&dest, text).map_err(|error| error.to_string())
                })
                .await;
            let _ = cx.update(|cx| match result {
                Ok(()) => crate::ui::toast::success(t!("toast-file-saved"), cx),
                Err(error) => {
                    crate::ui::toast::error(t!("toast-file-save-failed", error = error), cx)
                }
            });
        })
        .detach();
    }

    pub(super) fn copy_message(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(text) = self.rows.get(index).and_then(copy_text) else {
            return;
        };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        // 替换任务即可取消上次的恢复计时。连续点两条不会串行变回旧状态。
        self.copied = Some(Copied {
            row: index,
            _clear: cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1500))
                    .await;
                this.update(cx, |chat, cx| {
                    chat.copied = None;
                    cx.notify();
                })
                .ok();
            }),
        });
        cx.notify();
    }

    pub(super) fn process_heading(
        &self,
        item: usize,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let turn = self.timeline.turn(row)?;
        if turn.first_detail != Some(item) || turn.answer.is_none() {
            return None;
        }
        let long = turn.answer.and_then(|i| self.rows.get(i)).is_some_and(
            |row| matches!(row, Row::Assistant{text,..} if text.len() > 600 || text.lines().take(12).count() >= 12)
        );
        (long || turn.tools >= 4).then(|| {
            h_flex()
                .id(("process-heading", turn.start))
                .gap(px(6.))
                .child(self.process_toggle(turn, cx))
                .when(turn.tools > 0, |header| {
                    header.child(
                        Label::new(t!("chat-process-tools", count = turn.tools))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                })
                .into_any_element()
        })
    }

    fn process_toggle(&self, turn: Turn, cx: &mut Context<Self>) -> AnyElement {
        let colors = &cx.theme().colors;
        let label = if turn.open {
            t!("chat-process-close")
        } else {
            t!("chat-process-open")
        };
        let summary = turn_summary(turn);
        h_flex()
            .id(("process-toggle", turn.start))
            .flex_none()
            .gap(px(4.))
            .h(px(22.))
            .px(px(6.))
            .rounded(px(8.))
            .cursor_pointer()
            .hover(|s| s.bg(colors.ghost_element_hover))
            .tooltip(Tooltip::text(if turn.tools > 0 {
                t!("chat-process-tools", count = turn.tools)
            } else {
                label.clone()
            }))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_turn(turn.start, cx)))
            .when(!summary.is_empty(), |toggle| {
                toggle.child(
                    Label::new(summary)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
            })
            .child(
                Label::new(label)
                    .size(LabelSize::XSmall)
                    .color(Color::Muted),
            )
            .child(
                Icon::new(if turn.open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .size(IconSize::XSmall)
                .color(Color::Muted),
            )
            .into_any_element()
    }

    /// 最终回复正上方定格的「已完成过程历史胶囊」，点击原地展开/收起思考与工具历史。
    pub(super) fn render_settled_process_bar(
        &self,
        turn: Turn,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = &cx.theme().colors;
        let summary = turn_summary(turn);
        let action_label = if turn.open {
            t!("chat-process-close-history")
        } else {
            t!("chat-process-open-history")
        };
        let chevron = if turn.open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        h_flex()
            .id(("settled-process-bar", turn.start))
            .w_full()
            .min_w(px(0.))
            .h(px(32.))
            .px(px(12.))
            .gap(px(8.))
            .cursor_pointer()
            .map(|bar| {
                if colors.is_wallpaper_mode() {
                    colors.reply_with_radius(bar, 12.)
                } else {
                    bar.rounded(px(12.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.element_background.opacity(0.72))
                }
            })
            .hover(|s| s.border_color(colors.gold().opacity(0.55)))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_turn(turn.start, cx)))
            .child(
                Icon::new(IconName::Sparkle)
                    .size(IconSize::XSmall)
                    .color(Color::Brand),
            )
            .child(
                Label::new(t!("chat-process-done"))
                    .size(LabelSize::XSmall)
                    .weight(FontWeight::MEDIUM),
            )
            .when(!summary.is_empty(), |bar| {
                bar.child(
                    div().min_w(px(0.)).child(
                        Label::new(summary)
                            .size(LabelSize::XSmall)
                            .color(Color::Muted)
                            .truncate(),
                    ),
                )
            })
            .child(div().flex_1())
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(3.))
                    .child(
                        Label::new(action_label)
                            .size(LabelSize::XSmall)
                            .color(Color::Brand),
                    )
                    .child(
                        Icon::new(chevron)
                            .size(IconSize::XSmall)
                            .color(Color::Brand),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_missing_result(&self, turn: Turn, cx: &mut Context<Self>) -> AnyElement {
        let colors = &cx.theme().colors;
        let row = h_flex()
            .min_w(px(0.))
            .gap(px(4.))
            .px(px(8.))
            .py(px(4.))
            .map(|view| colors.wallpaper_block(view))
            .child(
                Icon::new(if turn.failed {
                    IconName::Warning
                } else {
                    IconName::Info
                })
                .size(IconSize::Small)
                .color(if turn.failed {
                    Color::Warning
                } else {
                    Color::Muted
                }),
            )
            .child(
                Label::new(if turn.stopped {
                    t!("chat-run-stopped")
                } else {
                    t!("chat-no-final")
                })
                .size(LabelSize::Small)
                .color(Color::Muted),
            )
            .child(self.process_toggle(turn, cx));
        let (outer, inner) = missing_result_containers(self.transcript_width);
        outer.child(inner.child(row)).into_any_element()
    }

    pub(super) fn render_message_actions(
        &self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (user, at, speed, can_copy) = match self.rows.get(index)? {
            Row::User { text, at, .. } => (true, *at, None, !text.trim().is_empty()),
            Row::Assistant {
                text,
                error,
                at,
                speed,
                ..
            } => (
                false,
                *at,
                *speed,
                answer_body(text, error.as_deref()).is_some(),
            ),
            _ => return None,
        };
        let copied = self.copied.as_ref().is_some_and(|c| c.row == index);
        let bridge_tab = self.is_weixin_bridge_tab();
        // 回退和另开会话会改写输入栏。有草稿时仍可用铅笔安全地编辑。
        let can_fork = self.can_fork() && self.composer.read(cx).text().is_empty();
        let can_regen_row = (!user && can_copy && !bridge_tab)
            .then(|| self.turn_user_row(index))
            .flatten();
        let jump = can_fork.then(|| self.jump_kind(index)).flatten();
        let secondary = h_flex()
            .min_w(px(0.))
            .gap(px(2.))
            .opacity(0.)
            .group_hover(ROW_GROUP, |s| s.opacity(1.))
            .when_some(at, |bar, at| {
                let info = if let Some(speed) = speed {
                    format!("{} · {}", format_time(at, true), speed.detail())
                } else {
                    format_time(at, true)
                };
                let label = if !self.narrow_composer
                    && let Some(speed) = speed
                {
                    format!("{} · {}", format_time(at, false), speed.label())
                } else {
                    format_time(at, false)
                };
                bar.child(
                    div()
                        .id(("time", index))
                        .min_w(px(0.))
                        .px(px(4.))
                        .tooltip(Tooltip::text(info))
                        .child(
                            Label::new(label)
                                .size(LabelSize::XSmall)
                                .color(Color::Muted)
                                .truncate(),
                        ),
                )
            })
            .when(can_fork, |bar| {
                bar.child(
                    IconButton::new(("fork", index), IconName::Fork)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::text(if user {
                            t!("chat-fork-from-this-message")
                        } else {
                            t!("chat-fork-after-this-turn")
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| this.fork_from_row(index, cx))),
                )
            })
            .when(!user && can_copy, |bar| {
                bar.child(
                    IconButton::new(("export-md", index), IconName::FolderOpen)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::text(t!("chat-export-markdown")))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.export_answer_markdown(index, cx)
                        })),
                )
            })
            .when_some(jump, |bar, _| {
                bar.child(
                    IconButton::new(("jump", index), IconName::Rewind)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::text(if user {
                            t!("chat-go-back-to-message")
                        } else {
                            t!("chat-go-back-to-this-answer")
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| this.jump_to_row(index, cx))),
                )
            })
            .into_any_element();
        let primary = h_flex()
            .flex_none()
            .gap(px(2.))
            .when(can_copy, |bar| {
                bar.child(
                    IconButton::new(
                        ("copy-message", index),
                        if copied {
                            IconName::Check
                        } else {
                            IconName::Copy
                        },
                    )
                    .icon_size(IconSize::Small)
                    .icon_color(if copied { Color::Brand } else { Color::Muted })
                    .tooltip(Tooltip::text(if copied {
                        t!("chat-message-copied")
                    } else {
                        t!("menu-copy")
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| this.copy_message(index, cx))),
                )
            })
            .when(copied, |bar| {
                bar.child(
                    Label::new(t!("chat-message-copied"))
                        .size(LabelSize::XSmall)
                        .color(Color::Brand),
                )
            })
            .when(user && !bridge_tab, |bar| {
                let editing = self.editing.as_ref().is_some_and(|edit| edit.row == index);
                bar.child(
                    IconButton::new(("edit-message", index), IconName::Pencil)
                        .icon_size(IconSize::Small)
                        .icon_color(if editing { Color::Brand } else { Color::Muted })
                        .disabled(!self.can_edit_message(index, cx))
                        .tooltip(Tooltip::text(if self.is_running() {
                            t!("chat-edit-wait")
                        } else {
                            t!("chat-edit-message")
                        }))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.start_edit(index, window, cx)
                        })),
                )
            })
            .when_some(can_regen_row, |bar, user_row| {
                let allowed = self.can_regenerate_message(user_row);
                bar.child(
                    IconButton::new(("regen-message", index), IconName::Refresh)
                        .icon_size(IconSize::Small)
                        .icon_color(Color::Muted)
                        .disabled(!allowed)
                        .tooltip(Tooltip::text(if self.is_running() {
                            t!("chat-edit-wait")
                        } else {
                            t!("chat-regenerate")
                        }))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.regenerate_answer(index, window, cx)
                        })),
                )
            });
        let actions = h_flex()
            .h(px(24.))
            .w_full()
            .min_w(px(0.))
            .gap(px(2.))
            .when(user, |bar| bar.justify_end().pr(px(8.)))
            .when(!user, |bar| bar.pl(px(8.)));
        Some(
            if user {
                actions.child(secondary).child(primary)
            } else {
                actions.child(primary).child(secondary)
            }
            .into_any_element(),
        )
    }

    pub(super) fn show_progress(&self) -> bool {
        (self.running || self.pending_prompt || self.runtime.retrying)
            && self.editing.is_none()
            && self.dialog.is_none()
            && self.prompt_fields.is_empty()
            && self.runtime.bash.is_none()
    }

    pub(super) fn render_progress(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.show_progress() {
            return None;
        }
        let (phase, label) = self.activity_state()?;
        let turn = self
            .timeline
            .current()
            .filter(|t| t.details && self.running);
        let count = turn.map_or(0, |t| t.tools);
        let elapsed = self
            .turn_started
            .map(|started| started.elapsed().as_millis() as u64)
            .filter(|ms| *ms >= 1000)
            .map(format_duration);
        let strip = ActivityCard::new(phase, label)
            .elapsed(elapsed)
            .tool_count(count)
            .trailing(turn.map(|t| self.process_toggle(t, cx)))
            .render(cx);
        Some(
            h_flex()
                .w_full()
                .flex_none()
                .justify_center()
                .py(px(4.))
                .px(px(ROW_GUTTER))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.))
                        .max_w(px(self.transcript_width))
                        .child(strip),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_failed_answer_can_copy_its_visible_reason_when_there_is_no_body() {
        assert_eq!(answer_body(" ", Some("timeout")), Some("timeout"));
        assert_eq!(answer_body("partial", Some("timeout")), Some("partial"));
        assert_eq!(answer_body(" ", None), None);
    }

    #[test]
    fn copies_only_the_selected_answer_and_typed_skill() {
        let rows = history_rows(
            &[
                json!({"role":"user","content":"<skill name=\"draft\" location=\"/local\">\nprivate\n</skill>\nline 1\nline 2"}),
                json!({"role":"assistant","content":[{"type":"thinking","thinking":"notes"},{"type":"text","text":"**result**\nnext"}]}),
            ],
            &[],
        );
        assert_eq!(
            copy_text(&rows[0]).as_deref(),
            Some("/skill:draft line 1\nline 2")
        );
        assert_eq!(copy_text(&rows[1]).as_deref(), Some("**result**\nnext"));
    }

    #[test]
    fn missing_result_row_spans_full_width_and_centers_transcript_column() {
        for width in [496., 820., 1220.] {
            let (mut outer, mut inner) = missing_result_containers(width);
            assert_eq!(outer.style().size.width, Some(gpui::relative(1.).into()));
            assert_eq!(inner.style().size.width, Some(px(width).into()));
            assert_eq!(
                inner.style().max_size.width,
                Some(gpui::relative(1.).into())
            );
        }
    }
}
