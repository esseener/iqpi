//! [INPUT]: `WeixinMirrorState`、实时状态（阶段/思考/流式正文/阶段小结/耗时）、探测状态与当前窗口主题色板。
//! [OUTPUT]: 绘制微信专用标签的原生实时对话（即时用户气泡、阶段小结时间轴轻卡片、猫头鹰流式回复气泡与黑金流光动态状态条）、斜杠命令回执条、只读底栏与空会话引导卡片。
//! [POS]: `weixin_mirror.rs` 的视图子模块，复用 `milestone` 与 `ActivityCard`，保持双端体验一致且单文件简洁。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::milestone::{is_long_milestone, milestone_toggle_button, render_milestone_card};
use super::weixin_mirror::format_synced_time;
use super::*;
use crate::weixin_bridge::local_api::LiveMilestone;
use crate::weixin_bridge::{BridgeAction, BridgeState};

pub(super) fn dedup_live_milestones<'a>(
    rows: &[Row],
    waiting_first_persist: bool,
    milestones: &'a [LiveMilestone],
) -> Vec<(usize, &'a LiveMilestone)> {
    let mut persisted_counts: HashMap<&str, usize> = HashMap::new();
    if !waiting_first_persist
        && let Some(last_user) = rows.iter().rposition(|row| {
            matches!(
                row,
                Row::User {
                    steering: false,
                    ..
                }
            )
        })
    {
        for row in &rows[last_user + 1..] {
            if let Row::Assistant { text, .. } = row {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    *persisted_counts.entry(trimmed).or_default() += 1;
                }
            }
        }
    }
    let mut visible = Vec::with_capacity(milestones.len());
    for (idx, milestone) in milestones.iter().enumerate() {
        let key = milestone.text.trim();
        if let Some(count) = persisted_counts.get_mut(key)
            && *count > 0
        {
            *count -= 1;
            continue;
        }
        visible.push((idx, milestone));
    }
    visible
}

fn live_stage_display(
    sending: bool,
    live_status: Option<&crate::weixin_bridge::local_api::LocalApiStatus>,
) -> (ActivityPhase, String) {
    if sending {
        return (ActivityPhase::Preparing, t!("weixin-live-sending"));
    }
    match live_status.and_then(|status| status.stage.as_deref()) {
        Some("tool") => {
            let label = live_status
                .and_then(|status| status.tool_name.as_deref())
                .map_or_else(
                    || t!("weixin-live-processing"),
                    |tool| humanize_tool_stage(tool, false),
                );
            (ActivityPhase::Tool, label)
        }
        Some("queued") => (ActivityPhase::Preparing, t!("weixin-live-sending")),
        Some("preparing") => (ActivityPhase::Preparing, t!("weixin-live-preparing")),
        Some("thinking") => (ActivityPhase::Thinking, t!("weixin-live-thinking")),
        Some("streaming") => (ActivityPhase::Writing, t!("weixin-live-streaming")),
        Some("retrying") => (ActivityPhase::Retrying, t!("weixin-live-retrying")),
        _ => (ActivityPhase::Preparing, t!("weixin-live-processing")),
    }
}

fn thinking_tail(raw: &str) -> Option<String> {
    let lines: Vec<&str> = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let start = lines.len().saturating_sub(4);
    let joined = lines[start..].join("\n");
    let count = joined.chars().count();
    if count <= 360 {
        Some(joined)
    } else {
        let skipped = joined.chars().skip(count - 360).collect::<String>();
        Some(format!("…{skipped}"))
    }
}

impl ChatView {
    pub(super) fn render_weixin_live_turn(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.is_external_mirror() {
            return None;
        }
        let mirror = self.weixin_mirror.as_ref()?;
        let live_status = mirror.live_status.as_ref();
        let live_busy = live_status.is_some_and(|status| status.busy);
        let show_user =
            mirror.pending_user_text.is_some() && self.rows.len() <= mirror.pending_row_baseline;
        if !mirror.sending && !live_busy && !show_user {
            return None;
        }

        let colors = cx.theme().colors.clone();
        let settings = crate::settings::Settings::get(cx);
        let font_size = px(settings.agent_font_size);
        let line_height = px(settings.agent_line_height());

        let mut column = v_flex()
            .w(px(self.transcript_width))
            .min_w(px(0.))
            .max_w_full()
            .gap(px(8.));

        if show_user && let Some(text) = &mirror.pending_user_text {
            let preview_images = &mirror.pending_user_images;
            let image_count = preview_images.len().min(4);
            let show_text = !(text.trim().is_empty() && image_count > 0);
            let user_bubble = div()
                .min_w(px(0.))
                .max_w(gpui::relative(0.82))
                .overflow_hidden()
                .px(px(16.))
                .py(px(10.))
                .map(|bubble| colors.user_block(bubble))
                .when(show_text, |bubble| {
                    bubble.child(
                        SelectableText::new("weixin-live:user", text.clone(), &self.selection)
                            .text_size(font_size, line_height)
                            .wrap_when_wider(),
                    )
                })
                .when(image_count > 0, |bubble| {
                    bubble.child(div().when(show_text, |box_div| box_div.mt(px(7.))).child(
                        thumbnails(usize::MAX, &preview_images[..image_count], &colors),
                    ))
                });
            column = column.child(
                v_flex()
                    .w_full()
                    .min_w(px(0.))
                    .items_end()
                    .child(user_bubble),
            );
        }

        if mirror.sending || live_busy {
            if let Some(status) = live_status {
                let waiting_first = mirror.pending_user_text.is_some()
                    && self.rows.len() <= mirror.pending_row_baseline;
                for (idx, milestone) in
                    dedup_live_milestones(&self.rows, waiting_first, &status.milestones)
                {
                    let expanded = mirror.live_milestone_expanded.contains(&idx);
                    let long = is_long_milestone(&milestone.text);
                    let blocks = mirror
                        .cached_live_milestones
                        .get(idx)
                        .filter(|(cached, _)| cached == &milestone.text)
                        .map(|(_, nodes)| nodes.as_ref());
                    let toggle_btn = long.then(|| {
                        milestone_toggle_button(
                            ("weixin-live-ms-toggle", idx),
                            expanded,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(m) = &mut this.weixin_mirror {
                                    if !m.live_milestone_expanded.remove(&idx) {
                                        m.live_milestone_expanded.insert(idx);
                                    }
                                    cx.notify();
                                }
                            }),
                            &colors,
                        )
                    });
                    column = column.child(render_milestone_card(
                        &format!("weixin-live:ms:{idx}"),
                        milestone.at.map(format_synced_time),
                        &milestone.text,
                        blocks,
                        expanded,
                        toggle_btn,
                        None,
                        &self.selection,
                        window,
                        cx,
                    ));
                }
            }

            if !mirror.cached_streaming_nodes.is_empty() {
                let body = div()
                    .id("weixin-live-scroll")
                    .flex_1()
                    .min_w(px(0.))
                    .max_h(px(300.))
                    .overflow_y_scroll()
                    .py(px(4.))
                    .child(markdown::render(
                        "weixin-live:md",
                        &mirror.cached_streaming_nodes,
                        &self.selection,
                        window,
                        cx,
                    ));
                let assistant_bubble = colors
                    .reply_block(h_flex())
                    .items_start()
                    .w_full()
                    .max_w_full()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .gap(px(8.))
                    .pl(px(12.))
                    .pr(px(16.))
                    .py(px(8.))
                    .child(assistant_avatar(32., cx))
                    .child(body);
                column = column.child(assistant_bubble);
            }

            let (phase, stage_label) = live_stage_display(mirror.sending, live_status);
            let elapsed = live_status
                .and_then(|status| status.started_at)
                .or(mirror.send_started_at)
                .and_then(|started| u64::try_from(now_ms().saturating_sub(started)).ok())
                .filter(|ms| *ms >= 1000)
                .map(format_duration);
            let tool_count = live_status.map_or(0, |status| status.tool_count);
            let raw_tool = live_status
                .and_then(|status| status.tool_name.as_deref())
                .filter(|tool| !tool.trim().is_empty());
            let thoughts = live_status.and_then(|status| thinking_tail(&status.thinking_text));
            let has_details = raw_tool.is_some() || thoughts.is_some();

            let trailing = has_details.then(|| {
                let open = mirror.live_details_open;
                h_flex()
                    .id("weixin-live-details-toggle")
                    .flex_none()
                    .gap(px(3.))
                    .h(px(22.))
                    .px(px(6.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(|s| s.bg(colors.ghost_element_hover))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(m) = &mut this.weixin_mirror {
                            m.live_details_open = !m.live_details_open;
                            cx.notify();
                        }
                    }))
                    .child(
                        Label::new(if open {
                            t!("weixin-live-details-close")
                        } else {
                            t!("weixin-live-details-open")
                        })
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                    )
                    .child(
                        Icon::new(if open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                    )
                    .into_any_element()
            });

            let extra_body = (has_details && mirror.live_details_open).then(|| {
                v_flex()
                    .w_full()
                    .min_w(px(0.))
                    .gap(px(4.))
                    .pl(px(8.))
                    .border_l_2()
                    .border_color(colors.border_variant)
                    .when_some(raw_tool, |col, tool| {
                        col.child(
                            Label::new(t!("weixin-live-raw-tool", tool = tool))
                                .size(LabelSize::XSmall)
                                .color(Color::Muted)
                                .truncate(),
                        )
                    })
                    .when_some(thoughts, |col, sample| {
                        col.child(
                            Label::new(t!("chat-process-thoughts"))
                                .size(LabelSize::XSmall)
                                .weight(FontWeight::MEDIUM)
                                .color(Color::Muted),
                        )
                        .child(
                            div()
                                .w_full()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_size(LabelSize::Small.pixels())
                                .line_height(LabelSize::Small.line_height())
                                .text_color(colors.text_muted)
                                .child(clamped_text(sample, 4)),
                        )
                    })
                    .into_any_element()
            });

            column = column.child(
                ActivityCard::new(phase, stage_label)
                    .elapsed(elapsed)
                    .tool_count(tool_count)
                    .trailing(trailing)
                    .extra_body(extra_body)
                    .render(cx),
            );
        }

        Some(
            h_flex()
                .flex_none()
                .w_full()
                .min_w(px(0.))
                .justify_center()
                .px(px(ROW_GUTTER))
                .pb(px(6.))
                .child(column)
                .into_any_element(),
        )
    }

    pub(super) fn render_weixin_command_notice(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let notice = self
            .weixin_mirror
            .as_ref()
            .and_then(|mirror| mirror.command_notice.clone())?;
        let colors = cx.theme().colors.clone();
        Some(
            h_flex()
                .w_full()
                .min_w(px(0.))
                .items_start()
                .gap(px(6.))
                .px(px(4.))
                .pb(px(6.))
                .border_b_1()
                .border_color(colors.border_variant)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_size(LabelSize::XSmall.pixels())
                        .line_height(LabelSize::XSmall.line_height())
                        .child(clamped_text(notice, 8)),
                )
                .child(
                    IconButton::new("weixin-command-notice-close", IconName::Close)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("find-close")))
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(mirror) = &mut this.weixin_mirror {
                                mirror.command_notice = None;
                                cx.notify();
                            }
                        })),
                )
                .into_any_element(),
        )
    }

    pub(super) fn render_weixin_readonly_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let Some(mirror) = &self.weixin_mirror else {
            return div().into_any_element();
        };
        let probe = &mirror.probe;
        let state = probe.state;
        let status = crate::weixin_bridge::status_label(probe);
        let status_color = match state {
            BridgeState::Running => Color::Success,
            BridgeState::WaitingLogin => Color::Warning,
            BridgeState::Starting => Color::Brand,
            BridgeState::Stopped | BridgeState::NotInstalled => Color::Muted,
        };
        let subtitle = self
            .session_name
            .clone()
            .or_else(|| mirror.session_name.clone())
            .unwrap_or_else(|| t!("weixin-mirror-subtitle"));
        let model = mirror.model_label.clone().or_else(|| probe.model.clone());
        let synced = mirror
            .synced_at
            .map(|at| t!("weixin-mirror-synced-at", time = format_synced_time(at)));
        let busy = mirror.action_busy;
        let stopped = matches!(state, BridgeState::Stopped | BridgeState::NotInstalled);

        let mut actions = h_flex().flex_none().gap(px(6.));
        if stopped {
            actions = actions.child(
                Button::new("weixin-mirror-start", t!("weixin-action-start"))
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(busy)
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.emit(ChatEvent::WeixinAction(BridgeAction::Start));
                    })),
            );
        } else {
            actions = actions
                .child(
                    Button::new("weixin-mirror-restart", t!("weixin-action-restart"))
                        .size(ButtonSize::Compact)
                        .disabled(busy)
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.emit(ChatEvent::WeixinAction(BridgeAction::Restart));
                        })),
                )
                .child(
                    Button::new("weixin-mirror-stop", t!("weixin-action-stop"))
                        .size(ButtonSize::Compact)
                        .disabled(busy)
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.emit(ChatEvent::WeixinAction(BridgeAction::Stop));
                        })),
                );
        }
        if let Some(log) = probe.log_path.clone() {
            actions = actions.child(
                Button::new("weixin-mirror-log", t!("weixin-action-log"))
                    .size(ButtonSize::Compact)
                    .disabled(busy)
                    .on_click(move |_, _, _| {
                        crate::platform::reveal_in_file_manager(&log);
                    }),
            );
        }

        let metadata = h_flex()
            .min_w(px(0.))
            .gap(px(8.))
            .child(
                Label::new(status)
                    .size(LabelSize::Small)
                    .weight(FontWeight::MEDIUM)
                    .truncate(),
            )
            .when_some(model, |row, model| {
                row.child(
                    Label::new(model)
                        .size(LabelSize::XSmall)
                        .color(Color::Muted)
                        .truncate(),
                )
            })
            .when_some(synced, |row, synced| {
                row.child(
                    Label::new(synced)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder)
                        .truncate(),
                )
            });
        let mut details = v_flex()
            .flex_1()
            .min_w(px(0.))
            .gap(px(2.))
            .child(metadata)
            .child(
                Label::new(subtitle)
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
                    .truncate(),
            )
            .child(
                Label::new(t!("weixin-mirror-readonly-hint"))
                    .size(LabelSize::XSmall)
                    .color(Color::Placeholder)
                    .truncate(),
            );
        if let Some(error) = &mirror.error {
            details = details.child(
                Label::new(error.clone())
                    .size(LabelSize::XSmall)
                    .color(Color::Error)
                    .truncate(),
            );
        }
        if mirror.truncated {
            details = details.child(
                Label::new(t!("weixin-mirror-truncated"))
                    .size(LabelSize::XSmall)
                    .color(Color::Warning)
                    .truncate(),
            );
        }

        let bar = h_flex()
            .w_full()
            .min_w(px(0.))
            .min_h(px(if self.narrow_composer { 46. } else { 50. }))
            .when_some(
                crate::settings::Settings::get(cx).content_max_width,
                |bar, width| bar.max_w(px(width)),
            )
            .map(|bar| colors.composer_block(bar, 22., false))
            .px(px(16.))
            .py(px(10.))
            .gap(px(10.))
            .child(Indicator::dot(status_color))
            .child(details)
            .child(actions);

        div()
            .flex_none()
            .w_full()
            .flex()
            .justify_center()
            .px(px(if self.narrow_composer { 10. } else { 18. }))
            .pt(px(6.))
            .pb(px(12.))
            .child(bar)
            .into_any_element()
    }

    pub(super) fn render_weixin_empty_state(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let state = self
            .weixin_mirror
            .as_ref()
            .map(|mirror| mirror.probe.state)
            .unwrap_or(BridgeState::NotInstalled);
        let message = match state {
            BridgeState::Running => t!("weixin-empty-running"),
            BridgeState::WaitingLogin => t!("weixin-empty-login"),
            BridgeState::Starting | BridgeState::Stopped | BridgeState::NotInstalled => {
                t!("weixin-empty-stopped")
            }
        };
        let color = match state {
            BridgeState::Running => Color::Success,
            BridgeState::WaitingLogin => Color::Warning,
            BridgeState::Starting => Color::Brand,
            BridgeState::Stopped | BridgeState::NotInstalled => Color::Muted,
        };
        let card = v_flex()
            .items_center()
            .gap(px(8.))
            .px(px(28.))
            .py(px(24.))
            .max_w(px(520.))
            .map(|card| colors.composer_block(card, 22., false))
            .child(Indicator::dot(color))
            .child(Label::new(t!("weixin-mirror-title")).weight(FontWeight::MEDIUM))
            .child(
                Label::new(message)
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            )
            .child(
                Label::new(t!("weixin-mirror-subtitle"))
                    .size(LabelSize::XSmall)
                    .color(Color::Placeholder),
            );
        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .p(px(16.))
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedup_live_milestones_skips_persisted_current_turn_entries() {
        let rows = history_rows(
            &[
                json!({"role":"user","content":"prev"}),
                json!({"role":"assistant","content":[{"type":"text","text":"old milestone"}]}),
                json!({"role":"user","content":"now"}),
                json!({"role":"assistant","content":[{"type":"text","text":"step 1"}]}),
            ],
            &[],
        );
        let milestones = vec![
            LiveMilestone {
                at: Some(1000),
                text: "step 1".into(),
            },
            LiveMilestone {
                at: Some(2000),
                text: "step 2".into(),
            },
            LiveMilestone {
                at: Some(3000),
                text: "old milestone".into(),
            },
        ];
        let visible = dedup_live_milestones(&rows, false, &milestones);
        assert_eq!(visible.len(), 2);
        assert_eq!(visible[0].0, 1);
        assert_eq!(visible[0].1.text, "step 2");
        assert_eq!(visible[1].0, 2);

        let waiting = dedup_live_milestones(&rows, true, &milestones);
        assert_eq!(waiting.len(), 3);
    }
}
