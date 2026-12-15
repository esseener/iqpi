//! [INPUT]: Pi 会话用量、压缩阈值、缓存和计费统计。
//! [OUTPUT]: 绘制上下文环，点击后按区块显示用量与手动压缩。
//! [POS]: 短窗口限制弹层高度。滚动只发生在弹层内部。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::{ChatView, Compact, format_tokens, usage};
use crate::ui::prelude::*;
use gpui::{
    AnyElement, Context, Corner, FontWeight, MouseButton, Pixels, Point, Window, anchored,
    deferred, div, px,
};

impl ChatView {
    /// A small ring filled to the share of the context window in use; a click
    /// opens the usage popover.
    pub(super) fn render_usage_ring(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let stats = self.usage_stats.as_ref()?;
        let colors = cx.theme().colors.clone();
        let fraction = stats.context_fraction().unwrap_or(0.);
        let compact_at = self.compact_at_fraction();
        let fill = if compact_at.is_some_and(|at| fraction >= at - 0.05) || fraction >= 0.9 {
            colors.warning
        } else {
            colors.text_muted
        };
        let track = colors.border;
        let ring = gpui::canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let center = bounds.center();
                let radius = bounds.size.width.min(bounds.size.height) / 2. - px(1.5);
                let point_at = |turn: f32| {
                    let angle = turn * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    gpui::point(
                        center.x + radius * angle.cos(),
                        center.y + radius * angle.sin(),
                    )
                };
                let arc = |from: f32, to: f32| -> Vec<Point<Pixels>> {
                    let steps = ((to - from) * 48.).ceil().max(1.) as usize;
                    (0..=steps)
                        .map(|step| point_at(from + (to - from) * step as f32 / steps as f32))
                        .collect()
                };
                let mut background = gpui::PathBuilder::stroke(px(2.));
                background.add_polygon(&arc(0., 1.), true);
                if let Ok(path) = background.build() {
                    window.paint_path(path, track);
                }
                if fraction > 0.005 {
                    let mut progress = gpui::PathBuilder::stroke(px(2.));
                    progress.add_polygon(&arc(0., fraction), false);
                    if let Ok(path) = progress.build() {
                        window.paint_path(path, fill);
                    }
                }
            },
        )
        .size(px(14.));

        let button = h_flex()
            .id("usage-ring")
            .size(px(22.))
            .justify_center()
            .rounded(px(11.))
            .cursor_pointer()
            .when(self.usage_open, |this| {
                this.bg(colors.ghost_element_selected)
            })
            .hover(|style| style.bg(colors.ghost_element_hover))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_usage(cx)))
            .when(!self.usage_open, |this| {
                this.tooltip(Tooltip::text(match stats.context_fraction() {
                    Some(fraction) => t!(
                        "chat-context-used",
                        percent = format!("{:.0}", fraction * 100.)
                    ),
                    None => t!("chat-context-usage"),
                }))
            })
            .child(ring);

        let popover = self
            .usage_open
            .then(|| self.render_usage_popover(window, cx));
        Some(
            div()
                .relative()
                .flex_none()
                .child(button)
                .when_some(popover, |this, popover| {
                    this.child(
                        div().absolute().top(px(-22.)).left_0().child(
                            deferred(
                                anchored()
                                    .anchor(Corner::BottomLeft)
                                    .snap_to_window_with_margin(px(8.))
                                    .child(popover),
                            )
                            .with_priority(1),
                        ),
                    )
                })
                .into_any_element(),
        )
    }

    /// Where pi compacts, as a share of the window.
    fn compact_at_fraction(&self) -> Option<f32> {
        let window = self.usage_stats.as_ref()?.context_window?;
        let reserve = self.compaction_reserve?;
        (window > reserve).then(|| (window - reserve) as f32 / window as f32)
    }

    fn render_usage_popover(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let stats = self.usage_stats.clone().unwrap_or_default();
        let extra = self.usage_extra.clone().unwrap_or_default();
        let now = usage::now_ms();

        let title = |text: String| {
            Label::new(text)
                .size(LabelSize::Small)
                .color(Color::Placeholder)
                .into_any_element()
        };
        let row = |label: String, value: String| {
            h_flex()
                .justify_between()
                .gap(px(16.))
                .child(Label::new(label).size(LabelSize::Small).color(Color::Muted))
                .child(Label::new(value).size(LabelSize::Small).color(Color::Muted))
                .into_any_element()
        };
        let section = |children: Vec<AnyElement>| v_flex().gap(px(4.)).children(children);

        let mut sections: Vec<AnyElement> = Vec::new();

        // Context window.
        let headline = match (stats.context_tokens, stats.context_window) {
            (Some(tokens), Some(window)) => t!(
                "chat-context-used-of",
                percent = format!("{:.0}", stats.context_fraction().unwrap_or(0.) * 100.),
                tokens = format_tokens(tokens),
                window = format_tokens(window)
            ),
            (None, Some(window)) => t!("chat-context-known-later", window = format_tokens(window)),
            _ => t!("chat-unknown-for-this-model"),
        };
        let compaction = match self.compact_at_fraction() {
            Some(at) => t!(
                "chat-compacts-automatically-at",
                percent = format!("{:.0}", at * 100.)
            ),
            None if self.compaction_reserve.is_none() && stats.context_window.is_some() => {
                t!("chat-automatic-compaction-is-off")
            }
            None => String::new(),
        };
        sections.push(
            section(vec![
                h_flex()
                    .justify_between()
                    .gap(px(6.))
                    .child(title(t!("chat-context-window")))
                    .when(self.can_compact(), |row| {
                        row.child(
                            Button::new("usage-compact", t!("chat-compact-context"))
                                .icon(IconName::Compact)
                                .size(ButtonSize::Compact)
                                .tooltip(Tooltip::with_keys(t!("chat-compact-context"), "⌘⇧C"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.close_usage(cx);
                                    this.compact(&Compact, window, cx)
                                })),
                        )
                    })
                    .into_any_element(),
                Label::new(headline)
                    .weight(FontWeight::MEDIUM)
                    .into_any_element(),
            ])
            .when(!compaction.is_empty(), |this| {
                this.child(
                    Label::new(compaction)
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
            })
            .into_any_element(),
        );

        // Prompt cache.
        let mut cache_rows = Vec::new();
        if let Some(fraction) = extra
            .last_turn
            .as_ref()
            .and_then(usage::Turn::cached_fraction)
        {
            cache_rows.push(row(
                t!("chat-last-turn"),
                t!(
                    "chat-cache-share",
                    percent = format!("{:.0}", fraction * 100.)
                ),
            ));
        }
        if let Some(left) = extra.cache_left(now) {
            cache_rows.push(row(
                t!("chat-expires-in"),
                if left.is_zero() {
                    t!("chat-cache-expired")
                } else {
                    usage::format_countdown(left)
                },
            ));
        }
        if !cache_rows.is_empty() {
            let mut children = vec![title(t!("chat-prompt-cache"))];
            children.extend(cache_rows);
            sections.push(section(children).into_any_element());
        }

        // Plan limits.
        if !extra.limits.is_empty() {
            let mut children = vec![title(t!("chat-plan-limits"))];
            for limit in &extra.limits {
                let resets = limit
                    .resets_at
                    .map(|at| {
                        t!(
                            "chat-resets-in",
                            time = usage::format_until(std::time::Duration::from_millis(
                                at.saturating_sub(now)
                            ))
                        )
                    })
                    .unwrap_or_default();
                children.push(row(
                    t!(
                        "chat-limit-used",
                        percent = format!("{:.0}", limit.used_percent),
                        limit = usage::limit_name(limit.window_minutes)
                    ),
                    resets,
                ));
            }
            sections.push(section(children).into_any_element());
        }

        // The last answer written while the session is open.
        if let Some(speed) = self.last_speed {
            sections.push(
                section(vec![
                    title(t!("chat-last-answer")),
                    row(t!("chat-speed"), speed.label()),
                    row(t!("chat-written"), speed.detail()),
                ])
                .into_any_element(),
            );
        }

        // This session.
        sections.push(
            section(vec![
                title(t!("chat-this-session")),
                row(
                    t!("chat-input-output"),
                    format!(
                        "{} / {}",
                        format_tokens(stats.input),
                        format_tokens(stats.output)
                    ),
                ),
                row(
                    t!("chat-cache-read-write"),
                    format!(
                        "{} / {}",
                        format_tokens(stats.cache_read),
                        format_tokens(stats.cache_write)
                    ),
                ),
                row(
                    t!("chat-cost"),
                    if extra.subscription {
                        t!("chat-subscription")
                    } else {
                        format!("${:.2}", stats.cost)
                    },
                ),
            ])
            .into_any_element(),
        );

        v_flex()
            .id("usage-popover")
            .w(px(308.))
            .max_h((window.viewport_size().height - px(124.)).max(px(136.)))
            .overflow_y_scroll()
            .gap(px(7.))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_usage(cx)))
            .children(sections.into_iter().map(|section| {
                colors
                    .popup_block(v_flex().flex_none().p(px(12.)))
                    .child(section)
            }))
            .into_any_element()
    }
}
