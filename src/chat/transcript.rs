//! [INPUT]: 会话行、思考显示偏好、角色气泡样式、Markdown 缓存和选区。
//! [OUTPUT]: 每轮显示结果气泡。展开时显示中途说明、思考、工具、用量和扩展消息。
//! [POS]: 虚拟列表测高前给正文确定列宽。短段落和清单复用测量结果。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

use super::markdown_cache::SHORT_MESSAGE_BYTES;
const USER_INSET: f32 = 16.;
const USER_SHARE: f32 = 0.82;
const REPLY_LEFT: f32 = 12.;
const REPLY_RIGHT: f32 = 16.;
const AVATAR_SIZE: f32 = 32.;
const AVATAR_GAP: f32 = 8.;

// 列表用最小内容尺寸测高。百分比列宽会让长段落按单字换行测量，
// 到绘制时才取得真实宽度，导致行尾空出数千像素。
fn transcript_column(width: f32) -> gpui::Div {
    v_flex().w(px(width)).min_w(px(0.)).max_w_full()
}

impl ChatView {
    pub(super) fn render_row(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(item) = self.timeline.item(index) else {
            return div().into_any_element();
        };
        let heading = matches!(item.kind, timeline::Kind::Step | timeline::Kind::Thoughts)
            .then(|| self.process_heading(index, item.row, cx))
            .flatten();
        let index = item.row;
        if item.kind == timeline::Kind::Trail
            && let Some(turn) = self.timeline.turn(index)
        {
            return self.render_missing_result(turn, cx);
        }
        let Some(row) = self.rows.get(index) else {
            return div().into_any_element();
        };
        let colors = cx.theme().colors.clone();
        let answer = match row {
            Row::Assistant { text, .. }
                if !text.is_empty() && item.kind != timeline::Kind::Thoughts =>
            {
                Some(self.markdown_cache.parse(index, text))
            }
            _ => None,
        };

        let settings = crate::settings::Settings::get(cx);
        let font_size = px(settings.agent_font_size);
        let line_height = px(settings.agent_line_height());
        let default_open = self.details_open(index, cx);
        let key = |part: &str| SharedString::from(format!("{index}:{part}"));

        let content = match row {
            Row::User {
                text,
                display,
                steering,
                follow_up,
                images,
                ..
            } => v_flex()
                .gap(px(4.))
                .w_full()
                .min_w(px(0.))
                .items_end()
                .child(
                    div()
                        .min_w(px(0.))
                        .max_w(gpui::relative(USER_SHARE))
                        .overflow_hidden()
                        .px(px(USER_INSET))
                        .py(px(10.))
                        .map(|bubble| colors.user_block(bubble))
                        .when(*steering, |bubble| {
                            bubble.child(
                                h_flex()
                                    .gap(px(4.))
                                    .mb(px(3.))
                                    .child(Icon::new(IconName::ArrowUp).size(IconSize::XSmall))
                                    .child(
                                        Label::new(if *follow_up {
                                            t!("chat-follow-up")
                                        } else {
                                            t!("chat-steering-message")
                                        })
                                        .size(LabelSize::XSmall),
                                    ),
                            )
                        })
                        .map(|this| {
                            // The skills the message loads are shown by name;
                            // their instructions are for pi, not for reading.
                            let (skills, body) = sessions::split_skill_blocks(text);
                            this.when(!skills.is_empty(), |this| {
                                this.child(
                                    h_flex()
                                        .flex_wrap()
                                        .gap(px(4.))
                                        .when(!body.is_empty(), |this| this.mb(px(6.)))
                                        .children(skills.iter().map(|skill| {
                                            h_flex()
                                                .h(px(20.))
                                                .px(px(6.))
                                                .gap(px(4.))
                                                .rounded(px(4.))
                                                .border_1()
                                                .border_color(colors.border_variant)
                                                .bg(colors.element_background)
                                                .child(
                                                    Icon::new(IconName::Sparkle)
                                                        .size(IconSize::XSmall)
                                                        .color(Color::Muted),
                                                )
                                                .child(
                                                    Label::new(skill.to_string())
                                                        .size(LabelSize::XSmall)
                                                        .color(Color::Muted),
                                                )
                                        })),
                                )
                            })
                            .when(!body.is_empty(), |this| {
                                let message = SelectableText::new(
                                    key("user"),
                                    display
                                        .get_or_init(|| {
                                            if body.len() == text.len()
                                                && !body.contains("pi-clipboard-")
                                                && !body.contains("pi-gpui-attachments")
                                            {
                                                text.clone()
                                            } else {
                                                attachments::display_text(body).into()
                                            }
                                        })
                                        .clone(),
                                    &self.selection,
                                )
                                .text_size(font_size, line_height);
                                if body.len() <= SHORT_MESSAGE_BYTES && skills.is_empty() {
                                    let width = message.natural_width(window, cx).ceil()
                                        + px(USER_INSET * 2. + 5.);
                                    let width = if *steering {
                                        let label = SelectableText::new(
                                            key("kind"),
                                            if *follow_up {
                                                t!("chat-follow-up")
                                            } else {
                                                t!("chat-steering-message")
                                            },
                                            &self.selection,
                                        )
                                        .size(LabelSize::XSmall);
                                        width.max(
                                            label.natural_width(window, cx).ceil()
                                                + px(USER_INSET * 2. + 22.),
                                        )
                                    } else {
                                        width
                                    };
                                    let min =
                                        thumbnail_strip_width(images) + px(USER_INSET * 2. + 2.);
                                    let available =
                                        px((self.transcript_width * USER_SHARE).floor());
                                    this.w(width.max(min).min(available))
                                        .child(message.wrap_when_wider())
                                } else {
                                    this.w_full().child(message)
                                }
                            })
                        })
                        .when(!images.is_empty(), |bubble| {
                            bubble.child(div().mt(px(7.)).child(thumbnails(index, images, &colors)))
                        }),
                )
                .into_any_element(),
            Row::Assistant {
                text,
                thinking,
                streaming,
                error,
                thought_overrides,
                ..
            } => {
                if item.kind != timeline::Kind::Message {
                    let thoughts = self.runtime.visible_thoughts(thinking);
                    let details = v_flex()
                        .min_w(px(0.))
                        .w_full()
                        .gap(px(8.))
                        .px(px(12.))
                        .py(px(8.))
                        .when(colors.is_wallpaper_mode(), |row| {
                            colors.wallpaper_block(row)
                        })
                        .when(!thoughts.is_empty(), |row| {
                            row.child(self.render_thoughts(
                                index,
                                &thoughts,
                                thought_overrides,
                                default_open,
                                *streaming && text.is_empty(),
                                cx,
                            ))
                        })
                        .when_some(answer, |row, blocks| {
                            row.child(markdown::render(
                                &format!("{index}:step"),
                                &blocks,
                                &self.selection,
                                window,
                                cx,
                            ))
                        })
                        .when_some(
                            error.as_ref().filter(|_| item.kind == timeline::Kind::Step),
                            |row, err| {
                                row.child(
                                    Label::new(err.clone())
                                        .size(LabelSize::Small)
                                        .color(Color::Error),
                                )
                            },
                        );
                    return h_flex()
                        .id(("process-step", index))
                        .w_full()
                        .min_w(px(0.))
                        .justify_center()
                        .px(px(ROW_GUTTER))
                        .py(px(2.))
                        .child(
                            transcript_column(self.transcript_width)
                                .overflow_hidden()
                                .children(heading)
                                .child(details),
                        )
                        .into_any_element();
                }
                let bare_media = answer
                    .as_ref()
                    .map(|blocks| {
                        let base = self.selection.read(cx).link_base().map(Path::to_path_buf);
                        self.markdown_cache
                            .bare_media(index, text, base.as_deref(), blocks)
                    })
                    .unwrap_or_default();
                let bare_gallery = if bare_media.is_empty() {
                    None
                } else {
                    Some(std::sync::Arc::new(
                        bare_media
                            .iter()
                            .map(|(source, label)| crate::ui::lightbox::LightboxItem {
                                source: source.clone(),
                                label: SharedString::from(label.clone()),
                            })
                            .collect::<Vec<_>>(),
                    ))
                };
                // 思考单独展开，不参与最终答复的宽度测量。
                let natural = if *streaming || error.is_some() || !bare_media.is_empty() {
                    None
                } else {
                    self.markdown_cache
                        .natural_width(index, settings, window.scale_factor(), |inline| {
                            SelectableText::new(
                                key("measure"),
                                inline.text.clone(),
                                &self.selection,
                            )
                            .text_size(font_size, line_height)
                            .spans(inline.spans.clone())
                            .natural_width(window, cx)
                        })
                        .map(|w| {
                            w.ceil() + px(REPLY_LEFT + REPLY_RIGHT + AVATAR_SIZE + AVATAR_GAP + 6.)
                        })
                };
                let content = v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .min_h(px(AVATAR_SIZE))
                    .justify_center()
                    .py(px(4.))
                    .gap(px(8.))
                    .when_some(answer, |this, blocks| {
                        this.child(markdown::render(
                            &format!("{index}:md"),
                            &blocks,
                            &self.selection,
                            window,
                            cx,
                        ))
                    })
                    .when_some(bare_gallery, |this, gallery| {
                        this.child(
                            h_flex()
                                .w_full()
                                .min_w(px(0.))
                                .flex_wrap()
                                .gap(px(8.))
                                .children(bare_media.into_iter().enumerate().map(
                                    |(pos, (source, label))| {
                                        crate::ui::media::InlineMediaCard::new(
                                            format!("{index}:bare:{pos}"),
                                            source,
                                            label,
                                            gallery.clone(),
                                            pos,
                                        )
                                    },
                                )),
                        )
                    })
                    .when_some(error.clone(), |this, error| {
                        this.child(
                            h_flex()
                                .items_start()
                                .gap(px(6.))
                                .px(px(10.))
                                .py(px(6.))
                                .rounded(px(6.))
                                .bg(colors.error_background)
                                .child(
                                    div().pt(px(2.)).child(
                                        Icon::new(IconName::Warning)
                                            .size(IconSize::XSmall)
                                            .color(Color::Error),
                                    ),
                                )
                                .child(
                                    div().flex_1().min_w(px(0.)).child(
                                        SelectableText::new(key("error"), error, &self.selection)
                                            .size(LabelSize::Small),
                                    ),
                                ),
                        )
                    });
                // 框随同一条消息的内容增高。宽代码在内部滚动，不改变外层列表宽度。
                colors
                    .reply_block(h_flex())
                    .items_start()
                    .w_full()
                    .when_some(natural, |reply, width| {
                        reply.w(width.min(px(self.transcript_width)))
                    })
                    .max_w_full()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .gap(px(AVATAR_GAP))
                    .pl(px(REPLY_LEFT))
                    .pr(px(REPLY_RIGHT))
                    .py(px(8.))
                    .child(assistant_avatar(AVATAR_SIZE, cx))
                    .child(content)
                    .into_any_element()
            }
            Row::Tool {
                manual: _,
                name,
                detail,
                status,
                output,
                images,
                expanded,
                view,
                log,
                links,
            } => {
                let session_links = self.render_session_links(index, links, cx);
                let plugin_view = view
                    .as_ref()
                    .map(|call_id| self.render_plugin_view(call_id, name, cx));
                let plugin_prompt = self.render_plugin_prompt(index, window, cx);
                let has_details = !output.is_empty() || !images.is_empty() || log.has_fields();
                let running = *status == ToolStatus::Running;
                let open = expanded.unwrap_or(default_open) && has_details;
                let timing = match (running, log.started, log.duration_ms) {
                    (true, Some(started), _) => Some(format!("{} s", started.elapsed().as_secs())),
                    (false, _, Some(ms)) => Some(format_duration(ms)),
                    _ => None,
                };
                let log_button =
                    (log.has_output() || log.has_fields()).then(|| {
                        IconButton::new(("tool-log", index), IconName::Terminal)
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text(if running {
                                t!("chat-live-log")
                            } else {
                                t!("chat-full-log")
                            }))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_log(index, window, cx)
                            }))
                    });
                let status_icon = match status {
                    ToolStatus::Running => Spinner::new()
                        .size(IconSize::XSmall)
                        .color(Color::Accent)
                        .into_any_element(),
                    ToolStatus::Done => Icon::new(IconName::Check)
                        .size(IconSize::XSmall)
                        .color(Color::Success)
                        .into_any_element(),
                    ToolStatus::Failed => Icon::new(IconName::Close)
                        .size(IconSize::XSmall)
                        .color(Color::Error)
                        .into_any_element(),
                };
                v_flex()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .map(|tool| colors.wallpaper_block(tool))
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .h(px(28.))
                            .pl(px(8.))
                            .pr(px(4.))
                            .when(!colors.is_wallpaper_mode(), |header| {
                                header.bg(colors.panel_background)
                            })
                            .child(status_icon)
                            .child(
                                Icon::new(tool_icon(name))
                                    .size(IconSize::XSmall)
                                    .color(Color::Muted),
                            )
                            .child(
                                div().min_w(px(0.)).max_w(gpui::relative(0.4)).child(
                                    Label::new(name.clone())
                                        .size(LabelSize::Small)
                                        .weight(FontWeight::MEDIUM)
                                        .truncate(),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(0.)).child(
                                    Label::new(attachments::display_text(detail))
                                        .size(LabelSize::Small)
                                        .color(Color::Muted)
                                        .monospace()
                                        .truncate(),
                                ),
                            )
                            .when_some(timing, |this, timing| {
                                this.child(
                                    Label::new(timing)
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder),
                                )
                            })
                            .children(log_button)
                            .when(has_details, |this| {
                                this.child(disclosure_button(
                                    ("tool-disclosure", index),
                                    open,
                                    Disclosed::Output,
                                    cx.listener(move |this, _, _, cx| this.toggle_tool(index, cx)),
                                ))
                            }),
                    )
                    .when(open, |this| {
                        this.child(
                            v_flex()
                                .px(px(8.))
                                .py(px(6.))
                                .border_t_1()
                                .border_color(colors.border_variant)
                                .gap(px(6.))
                                .when(!output.is_empty(), |container| {
                                    container.child(
                                        SelectableText::new(
                                            key("output"),
                                            SharedString::from(output.clone()),
                                            &self.selection,
                                        )
                                        .size(LabelSize::XSmall)
                                        .color(Color::Muted)
                                        .monospace(),
                                    )
                                })
                                .when(log.has_fields(), |body| {
                                    body.child(self.tool_fields(index, log, cx))
                                })
                                .when(!images.is_empty(), |this| {
                                    this.child(
                                        div().pt(px(6.)).child(thumbnails(index, images, &colors)),
                                    )
                                }),
                        )
                    })
                    .children(session_links)
                    .children(plugin_prompt)
                    .children(plugin_view)
                    .into_any_element()
            }
            Row::Summary {
                kind,
                state,
                summary,
                tokens_before,
                tokens_after,
                expanded,
                ..
            } => {
                let headline = match (kind, state) {
                    (SummaryKind::Branch, _) => t!("chat-summary-branch"),
                    (_, SummaryState::Running) => t!("chat-status-compacting"),
                    (_, SummaryState::Done) => t!("chat-summary-compacted"),
                    (_, SummaryState::Aborted) => t!("chat-summary-stopped"),
                    (_, SummaryState::Failed(error)) => {
                        let reason = error.strip_prefix("Compaction failed: ").unwrap_or(error);
                        t!("chat-summary-failed", reason = reason)
                    }
                };
                let detail = match (tokens_before, tokens_after) {
                    (Some(before), Some(after)) => {
                        t!(
                            "chat-summary-tokens",
                            before = format_tokens(*before),
                            after = format_tokens(*after)
                        )
                    }
                    (Some(before), None) => {
                        t!("chat-summary-from-tokens", before = format_tokens(*before))
                    }
                    _ => String::new(),
                };
                let icon = match state {
                    SummaryState::Running => Spinner::new()
                        .size(IconSize::XSmall)
                        .color(Color::Accent)
                        .into_any_element(),
                    SummaryState::Failed(_) => Icon::new(IconName::Warning)
                        .size(IconSize::XSmall)
                        .color(Color::Error)
                        .into_any_element(),
                    _ => Icon::new(IconName::Archive)
                        .size(IconSize::XSmall)
                        .color(Color::Muted)
                        .into_any_element(),
                };
                let has_summary = !summary.is_empty();
                let open = *expanded && has_summary;
                let body = open.then(|| {
                    let nodes = markdown::parse(summary);
                    div()
                        .px(px(14.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .bg(colors.elevated_surface_background)
                        .child(markdown::render(
                            &format!("{index}:summary"),
                            &nodes,
                            &self.selection,
                            window,
                            cx,
                        ))
                });
                let rule = || div().flex_1().h(px(1.)).bg(colors.border_variant);
                v_flex()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .gap(px(10.))
                            .child(rule())
                            .child(
                                h_flex()
                                    .when(colors.is_wallpaper_mode(), |row| {
                                        colors.wallpaper_block(row).px(px(10.)).py(px(5.))
                                    })
                                    .max_w_full()
                                    .flex_wrap()
                                    .gap(px(6.))
                                    .child(icon)
                                    .child(Label::new(headline).size(LabelSize::Small).color(
                                        match state {
                                            SummaryState::Failed(_) => Color::Error,
                                            _ => Color::Muted,
                                        },
                                    ))
                                    .when(!detail.is_empty(), |this| {
                                        this.child(
                                            Label::new(detail)
                                                .size(LabelSize::XSmall)
                                                .color(Color::Placeholder),
                                        )
                                    })
                                    .when(has_summary, |this| {
                                        this.child(disclosure_button(
                                            ("summary-disclosure", index),
                                            open,
                                            Disclosed::Summary,
                                            cx.listener(move |this, _, _, cx| {
                                                this.toggle_summary(index, cx)
                                            }),
                                        ))
                                    }),
                            )
                            .child(rule()),
                    )
                    .children(body)
                    .into_any_element()
            }
            Row::Dialog(dialog) => self.render_dialog(index, dialog, cx),
            Row::Extension {
                name, text, images, ..
            } => v_flex()
                .min_w(px(0.))
                .overflow_hidden()
                .gap(px(5.))
                .when(colors.is_wallpaper_mode(), |row| {
                    colors.wallpaper_block(row).px(px(12.)).py(px(8.))
                })
                .when(!name.is_empty(), |row| {
                    row.child(
                        Label::new(name.clone())
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                })
                .when(!text.is_empty(), |row| {
                    row.child(terminal_art::render_rich_text(
                        key("extension").to_string(),
                        text,
                        &self.selection,
                        None,
                    ))
                })
                .when(!images.is_empty(), |row| {
                    row.child(thumbnails(index, images, &colors))
                })
                .into_any_element(),
            Row::Unsent { draft, reason } => self.render_unsent(index, draft, reason, cx),
            Row::Notice { tone, text } => {
                let (icon, color) = match tone {
                    Tone::Info | Tone::Process => (IconName::Info, Color::Muted),
                    Tone::Warning | Tone::Stopped => (IconName::Warning, Color::Warning),
                    Tone::Error => (IconName::Warning, Color::Error),
                };
                h_flex()
                    .items_start()
                    .gap(px(6.))
                    .when(colors.is_wallpaper_mode(), |row| {
                        colors.wallpaper_block(row).px(px(10.)).py(px(7.))
                    })
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(
                        div()
                            .pt(px(2.))
                            .child(Icon::new(icon).size(IconSize::XSmall).color(color)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(terminal_art::render_rich_text(
                                key("notice").to_string(),
                                text,
                                &self.selection,
                                Some(color),
                            )),
                    )
                    .into_any_element()
            }
        };

        let actions = self.render_message_actions(index, cx);
        h_flex()
            .id(("row", index))
            .group(ROW_GROUP)
            .w_full()
            .justify_center()
            .px(px(ROW_GUTTER))
            .py(px(if item.kind == timeline::Kind::Step {
                2.
            } else {
                4.
            }))
            .child(
                transcript_column(self.transcript_width)
                    .gap(px(2.))
                    .children(heading)
                    .child(content)
                    .children(actions),
            )
            .into_any_element()
    }

    /// One line per thought with a disclosure button on the right; an open
    /// thought shows its full text once (the preview is not repeated).
    fn render_thoughts(
        &self,
        row: usize,
        thoughts: &[Thought],
        overrides: &BTreeMap<usize, bool>,
        default_open: bool,
        thinking_live: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let last = thoughts.len() - 1;
        let items = thoughts.iter().enumerate().map(|(position, thought)| {
            let expandable = thought.is_expandable();
            let open = expandable && overrides.get(&position).copied().unwrap_or(default_open);
            let live = thinking_live && position == last;

            let content = if open {
                v_flex()
                    .gap(px(2.))
                    .when_some(thought.title.clone(), |this, title| {
                        this.child(
                            Label::new(title)
                                .size(LabelSize::Small)
                                .color(Color::Muted)
                                .weight(FontWeight::MEDIUM),
                        )
                    })
                    .child(
                        SelectableText::new(
                            format!("{row}:thought:{position}"),
                            SharedString::from(thought.body.clone()),
                            &self.selection,
                        )
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .italic(),
                    )
                    .into_any_element()
            } else if live {
                LoadingLabel::new(thought.preview())
                    .size(LabelSize::Small)
                    .into_any_element()
            } else {
                Label::new(thought.preview())
                    .size(LabelSize::Small)
                    .color(Color::Muted)
                    .truncate()
                    .into_any_element()
            };

            h_flex()
                .items_start()
                .gap(px(4.))
                .child(div().flex_1().min_w(px(0.)).py(px(2.)).child(content))
                .when(expandable, |this| {
                    this.child(disclosure_button(
                        ("thought-disclosure", position),
                        open,
                        Disclosed::Thought,
                        cx.listener(move |this, _, _, cx| this.toggle_thought(row, position, cx)),
                    ))
                })
        });

        v_flex()
            .gap(px(2.))
            .pl(px(10.))
            .border_l_1()
            .border_color(colors.border_variant)
            .children(items)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcript_height_is_measured_with_the_same_width_as_paint() {
        for width in [496., 820., 1220.] {
            let mut column = transcript_column(width);
            let style = column.style();
            assert_eq!(style.size.width, Some(px(width).into()));
            assert_eq!(style.max_size.width, Some(gpui::relative(1.).into()));
        }
    }
}
