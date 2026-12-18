//! [INPUT]: 会话编辑器、模型选择、附件、Pi 运行状态、用量统计、命令、微信镜像状态与主题样式。
//! [OUTPUT]: 接收输入栏与侧栏附件；并在输入框内底部绘制上下文/速率/用量/思考等级/工具与扩展渠道遥测条。微信专用标签在直连可用时使用原生输入与附件，否则以只读状态栏取代输入框。同栏编辑、换模型、补充、排队和停止。
//! [POS]: 文件选择、拖放和粘贴共用后台队列。输入栏空白区也能唤起编辑菜单；底部遥测条复用 ChatView 与 usage 真实指标。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::dialog::DialogKind;
use super::{
    ChatView, Compact, Connection, ROW_GUTTER, SLASH_CONTEXT, Submit, Tone, composer_placeholder,
};
use crate::attachments::AttachmentBatch;
use crate::plugins;
use crate::ui::prelude::*;
use gpui::{
    AnyElement, App, Context, ElementId, Entity, Focusable, MouseButton, Window, div, px, relative,
};
use std::path::PathBuf;

fn expanded_draft(text: &str, narrow: bool) -> bool {
    let limit = if narrow { 14 } else { 68 };
    // 不按每帧的换行结果来回切换。长文本也只检查前几十个字符。
    let mut cells = 0;
    for ch in text.chars() {
        cells += if ch.is_ascii() { 1 } else { 2 };
        if ch == '\n' || cells > limit {
            return true;
        }
    }
    false
}

impl ChatView {
    /// 先算可用列宽，保证长短气泡在测高前就按最终宽度换行。
    pub fn fit_composer(chat: &Entity<Self>, column: f32, cx: &mut App) {
        let limit = crate::settings::Settings::get(cx)
            .content_max_width
            .unwrap_or(column);
        let narrow = column.min(limit) < 540.;
        let width = (column - ROW_GUTTER * 2.).min(limit).max(1.).floor();
        if chat.read(cx).narrow_composer != narrow || chat.read(cx).transcript_width != width {
            chat.update(cx, |chat, cx| {
                chat.transcript_width = width;
                if chat.narrow_composer != narrow {
                    chat.narrow_composer = narrow;
                    chat.refresh_placeholder(cx);
                }
                cx.notify();
            });
        }
    }

    pub fn narrow_composer(&self) -> bool {
        self.narrow_composer
    }

    pub(super) fn refresh_placeholder(&self, cx: &mut Context<Self>) {
        let text = match self.question() {
            Some(DialogKind::Select(_)) => t!("dialog-select-placeholder"),
            Some(_) => t!("dialog-answer-placeholder"),
            None if self.is_external_mirror() && self.weixin_can_send() => {
                t!("weixin-direct-placeholder")
            }
            None if self.running && self.runtime.follow_up => t!("chat-follow-placeholder"),
            None if self.running => t!("chat-steer-placeholder"),
            None if self.narrow_composer => t!("chat-short-placeholder"),
            None => composer_placeholder(),
        };
        self.composer
            .update(cx, |input, cx| input.set_placeholder(text, cx));
    }

    /// Enter 与发送按钮共用入口，输入法正在选字时不提交文本。
    pub(super) fn can_submit(&self, cx: &App) -> bool {
        let input = self.composer.read(cx);
        if self.is_external_mirror() {
            let draft = input.text();
            return self.action_panel.is_none()
                && self.dialog.is_none()
                && self.weixin_can_send()
                && !input.composing()
                && !self.weixin_mirror.as_ref().is_some_and(|m| m.sending)
                && !self.attaching
                && (!draft.trim().is_empty() || input.images().next().is_some());
        }
        if (self.action_panel.is_some() && self.dialog.is_none())
            || input.composing()
            || !matches!(self.connection, Connection::Ready(_))
        {
            return false;
        }
        let draft = input.text();
        if self.dialog.is_some() {
            return self
                .question()
                .is_some_and(|question| question.accepts(&draft));
        }
        !draft.trim().is_empty()
            && !self.revision_pending()
            && !self.attaching
            && self.runtime.bash.is_none()
            && !self.pending_prompt
            && !self.compacting
            && !self.loading_history
            && !self.switching_model
            && self.navigating.is_none()
            && self.forking.is_none()
            && self.jumping.is_none()
    }

    pub(super) fn pick_files(&mut self, cx: &mut Context<Self>) {
        if self.attaching || self.dialog.is_some() {
            return;
        }
        let picker = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t!("chat-add-files").into()),
        });
        self.prepare_files(
            async move {
                match picker.await {
                    Ok(Ok(paths)) => Ok(paths.unwrap_or_default()),
                    Ok(Err(_)) => Err(()),
                    Err(_) => Ok(Vec::new()),
                }
            },
            cx,
        );
    }

    fn prepare_files(
        &mut self,
        selection: impl Future<Output = Result<Vec<PathBuf>, ()>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.attaching || self.dialog.is_some() {
            return;
        }
        self.prepare_batch(
            async move { selection.await.map(AttachmentBatch::Files) },
            cx,
        );
    }

    pub(super) fn enqueue_attachments(&mut self, batch: AttachmentBatch, cx: &mut Context<Self>) {
        if self.attaching {
            self.queued_attachments.push_back(batch);
        } else {
            self.prepare_batch(std::future::ready(Ok(batch)), cx);
        }
    }

    pub fn attach_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) -> bool {
        if self.is_external_mirror()
            && (!self.weixin_can_send()
                || self
                    .weixin_mirror
                    .as_ref()
                    .is_some_and(|mirror| mirror.sending))
        {
            return false;
        }
        if self.dialog.is_some()
            || self.action_panel.is_some()
            || self.revision_pending()
            || self.in_terminal()
            || paths.is_empty()
        {
            return false;
        }
        self.enqueue_attachments(AttachmentBatch::Files(paths), cx);
        true
    }

    fn prepare_batch(
        &mut self,
        selection: impl Future<Output = Result<AttachmentBatch, ()>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.attaching = true;
        cx.notify();
        let task = cx.background_spawn(async move { selection.await?.prepare() });
        cx.spawn(async move |this, cx| {
            let files = task.await;
            this.update(cx, |this, cx| {
                this.attaching = false;
                match files {
                    Ok(files) if files.is_empty() => {}
                    Ok(files) => {
                        // 文件选择开始后若收到提问，附件仍属于原草稿。
                        let saved = this
                            .dialog
                            .as_mut()
                            .map(|dialog| dialog.saved_draft.as_mut());
                        let attached = this.composer.update(cx, |input, cx| {
                            saved.unwrap_or(input).attach_batch(files, cx)
                        });
                        if !attached {
                            let before = this.rows.len();
                            this.push_notice(Tone::Warning, t!("chat-images-too-large"));
                            this.sync_list(before, Vec::new());
                        }
                    }
                    Err(()) => {
                        let before = this.rows.len();
                        this.push_notice(Tone::Warning, t!("chat-attach-failed"));
                        this.sync_list(before, Vec::new());
                    }
                }
                if let Some(next) = this.queued_attachments.pop_front() {
                    this.enqueue_attachments(next, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 问候只存在于空会话界面，不写进消息历史，也不发送到模型。
    pub(super) fn render_greeting(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let focus = self.composer_focus_handle(cx);
        let welcome = colors
            .reply_with_radius(h_flex(), 25.)
            .id("assistant-greeting")
            .max_w_full()
            .gap(px(12.))
            .pl(px(9.))
            .pr(px(18.))
            .py(px(9.))
            .cursor_pointer()
            .on_click(move |_, window, _| window.focus(&focus))
            .child(assistant_avatar(44., cx))
            .child(
                v_flex()
                    .min_w(px(0.))
                    .gap(px(3.))
                    .child(Label::new(t!("assistant-greeting")).weight(gpui::FontWeight::MEDIUM))
                    .child(
                        Label::new(t!("chat-empty-hint"))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    ),
            );
        h_flex()
            .flex_1()
            .min_h(px(0.))
            .items_end()
            .justify_center()
            .px(px(ROW_GUTTER))
            .pb(px(8.))
            .child(
                v_flex()
                    .w_full()
                    .min_w(px(0.))
                    .items_start()
                    .when_some(
                        crate::settings::Settings::get(cx).content_max_width,
                        |bar, w| bar.max_w(px(w)),
                    )
                    .child(welcome),
            )
            .into_any_element()
    }

    fn answer_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let confirm = matches!(self.question(), Some(DialogKind::Confirm(_)));
        let content = if confirm {
            Label::new(t!("dialog-choose-above"))
                .size(LabelSize::Small)
                .color(Color::Muted)
                .into_any_element()
        } else {
            self.composer.clone().into_any_element()
        };
        h_flex()
            .w_full()
            .flex_none()
            .justify_center()
            .px(px(if self.narrow_composer { 10. } else { 18. }))
            .pt(px(6.))
            .pb(px(12.))
            .child(
                h_flex()
                    .w_full()
                    .min_h(px(50.))
                    .min_w(px(0.))
                    .when_some(
                        crate::settings::Settings::get(cx).content_max_width,
                        |bar, limit| bar.max_w(px(limit)),
                    )
                    .map(|bar| colors.composer_block(bar, 22., true))
                    .pl(px(16.))
                    .pr(px(9.))
                    .py(px(8.))
                    .gap(px(8.))
                    .child(div().flex_1().min_w(px(0.)).child(content))
                    .child(
                        Button::new("cancel-answer", t!("dialog-key-cancel"))
                            .tooltip(Tooltip::with_keys(t!("dialog-key-cancel"), "Esc"))
                            .on_click(cx.listener(|this, _, _, cx| this.cancel_dialog(cx))),
                    )
                    .when(!confirm, |bar| {
                        bar.child(
                            IconButton::new("send-answer", IconName::ArrowUp)
                                .circular()
                                .style(ButtonStyle::Send)
                                .size(ButtonSize::Large)
                                .disabled(!self.can_submit(cx))
                                .tooltip(Tooltip::with_keys(t!("dialog-key-answer"), "Enter"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit(&Submit, window, cx)
                                })),
                        )
                    }),
            )
            .into_any_element()
    }

    pub(super) fn render_composer(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        if self.is_external_mirror() {
            return self.render_weixin_mirror_bar(window, cx);
        }
        if self.dialog.is_some() {
            return self.answer_bar(cx);
        }
        let colors = cx.theme().colors.clone();
        let ready = matches!(self.connection, Connection::Ready(_));
        let composer_focus = self.composer.read(cx).focus_handle(cx);
        let focused = composer_focus.is_focused(window);
        let slash_matches = self.slash_matches(cx);
        let slash_menu =
            (!slash_matches.is_empty()).then(|| self.render_slash_menu(&slash_matches, cx));
        let mention_menu = self.render_mention_menu(cx);
        let snippets_popover = self.render_snippets_popover(cx);
        let draft = self.composer.read(cx).text();
        let narrow = self.narrow_composer;
        let expanded = self.editing.is_some()
            || expanded_draft(&draft, narrow)
            || (narrow && self.running && !draft.trim().is_empty());
        let can_send = self.can_submit(cx);
        let show_compact = (self.usage_stats.is_none() && self.can_compact()) || self.compacting;
        let activity = (!self.show_progress())
            .then(|| self.activity())
            .flatten()
            .map(|label| {
                h_flex()
                    .id("composer-status")
                    .gap(px(5.))
                    .min_w(px(14.))
                    .max_w(relative(if narrow { 0.25 } else { 0.20 }))
                    .tooltip(Tooltip::text(label.clone()))
                    .child(Spinner::new().size(IconSize::XSmall).color(Color::Brand))
                    .when(!narrow || expanded, |status| {
                        status.child(
                            div().min_w(px(0.)).child(
                                Label::new(label)
                                    .size(LabelSize::Small)
                                    .color(Color::Muted)
                                    .truncate(),
                            ),
                        )
                    })
            });
        let send_tooltip = if self.editing.is_some() {
            t!("chat-edit-send")
        } else if self.running && self.runtime.follow_up {
            t!("chat-follow-up")
        } else if self.running {
            t!("chat-steer-the-run")
        } else {
            t!("chat-send")
        };
        let plugin_buttons: Vec<AnyElement> = {
            let registry = self.plugins.read(cx);
            registry
                .composer_commands()
                .map(|command| {
                    let active = registry.is_command_active(&command.id);
                    let tooltip = Tooltip::with_optional_keys(
                        command.title.clone(),
                        command
                            .keybinding
                            .as_deref()
                            .map(|keys| plugins::display_keys(keys).into()),
                    );
                    let command_id = command.id.clone();
                    IconButton::new(
                        ElementId::Name(format!("plugin-command:{}", command.id).into()),
                        command.icon,
                    )
                    .size(ButtonSize::Compact)
                    .when(active, |this| {
                        this.style(ButtonStyle::Tinted(TintColor::Error))
                    })
                    .tooltip(tooltip)
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.run_plugin_command(&command_id, cx)),
                    )
                    .into_any_element()
                })
                .collect()
        };

        let actions = h_flex()
            .flex_none()
            .gap(px(4.))
            .children(self.render_usage_ring(window, cx))
            .when(show_compact, |this| {
                this.child(
                    IconButton::new("compact", IconName::Compact)
                        .icon_size(IconSize::XSmall)
                        .disabled(!self.can_compact())
                        .loading(self.compacting)
                        .tooltip(Tooltip::with_keys(t!("chat-compact-context"), "⌘⇧C"))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.compact(&Compact, window, cx)),
                        ),
                )
            })
            .when(self.running && !draft.trim().is_empty(), |this| {
                let next = self.runtime.follow_up;
                this.child(
                    Button::new(
                        "delivery-mode",
                        if next {
                            t!("chat-queue-next")
                        } else {
                            t!("chat-queue-now")
                        },
                    )
                    .size(ButtonSize::Compact)
                    .toggle_state(next)
                    .tooltip(Tooltip::with_keys(t!("chat-queue-tip"), "⌘↵"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.runtime.follow_up = !this.runtime.follow_up;
                        this.refresh_placeholder(cx);
                        window.focus(&this.composer_focus_handle(cx));
                        cx.notify();
                    })),
                )
            })
            .when(
                self.running || self.runtime.busy() || self.compacting,
                |this| {
                    this.child(
                        IconButton::new("stop-run", IconName::Stop)
                            .circular()
                            .style(ButtonStyle::Tinted(TintColor::Error))
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::with_keys(t!("chat-stop"), "Esc"))
                            .on_click(cx.listener(|this, _, _, cx| this.request_abort(cx))),
                    )
                },
            )
            .child(if self.editing.is_some() {
                Button::new("send", send_tooltip.clone())
                    .icon(IconName::ArrowUp)
                    .style(ButtonStyle::Send)
                    .size(if narrow {
                        ButtonSize::Default
                    } else {
                        ButtonSize::Medium
                    })
                    .disabled(!can_send)
                    .loading(self.revision_pending())
                    .tooltip(Tooltip::with_keys(send_tooltip, "Enter"))
                    .on_click(cx.listener(|this, _, window, cx| this.submit(&Submit, window, cx)))
                    .into_any_element()
            } else {
                IconButton::new("send", IconName::ArrowUp)
                    .circular()
                    .icon_size(IconSize::Medium)
                    .style(ButtonStyle::Send)
                    .size(if narrow {
                        ButtonSize::Medium
                    } else {
                        ButtonSize::Large
                    })
                    .disabled(!can_send)
                    .loading(self.pending_prompt && !self.running)
                    .tooltip(Tooltip::with_keys(send_tooltip, "Enter"))
                    .on_click(cx.listener(|this, _, window, cx| this.submit(&Submit, window, cx)))
                    .into_any_element()
            });

        // 长草稿单独占用输入栏上部，避免文字在模型和动作按钮之间挤成一列。
        let controls = h_flex()
            .w_full()
            .gap(px(if narrow { 3. } else { 6. }))
            .child(
                IconButton::new("attach-files", IconName::Plus)
                    .circular()
                    .icon_size(IconSize::Medium)
                    .size(if narrow {
                        ButtonSize::Default
                    } else {
                        ButtonSize::Medium
                    })
                    .disabled(self.revision_pending())
                    .loading(self.attaching)
                    .tooltip(Tooltip::text(t!("chat-add-files")))
                    .on_click(cx.listener(|this, _, window, cx| {
                        window.focus(&this.composer.read(cx).focus_handle(cx));
                        this.pick_files(cx);
                    })),
            )
            .child(
                IconButton::new("prompt-snippets", IconName::Sparkle)
                    .circular()
                    .icon_size(IconSize::Small)
                    .size(if narrow {
                        ButtonSize::Default
                    } else {
                        ButtonSize::Medium
                    })
                    .toggle_state(self.snippets_popover.is_some())
                    .tooltip(Tooltip::text(t!("snippets-title")))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_snippets_popover(window, cx);
                        cx.stop_propagation();
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(if expanded {
                        0.
                    } else if narrow {
                        82.
                    } else {
                        96.
                    }))
                    .min_h(px(28.))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.focus(&composer_focus);
                        cx.stop_propagation();
                    })
                    .when(!expanded, |slot| slot.child(self.composer.clone())),
            )
            .children(activity)
            .when(ready, |row| {
                row.when(!narrow, |row| {
                    row.child(div().flex_none().w(px(1.)).h(px(16.)).bg(colors.border))
                })
                .child(self.render_model_chip(cx))
            })
            .when(!plugin_buttons.is_empty(), |bar| {
                bar.child(
                    h_flex()
                        .flex_wrap()
                        .min_w(px(18.))
                        .max_w(relative(0.20))
                        .gap(px(3.))
                        .children(plugin_buttons),
                )
            })
            .child(actions);

        let footer = self.render_composer_footer(cx);
        let radius = if expanded || footer.is_some() {
            if narrow { 18. } else { 20. }
        } else if narrow {
            24.
        } else {
            26.
        };
        let editor = v_flex()
            .justify_center()
            .relative()
            .w_full()
            .min_w(px(0.))
            .min_h(px(if narrow { 48. } else { 52. }))
            .when_some(
                crate::settings::Settings::get(cx).content_max_width,
                |this, width| this.max_w(px(width)),
            )
            .gap(px(4.))
            .pl(px(if narrow { 10. } else { 12. }))
            .pr(px(if narrow { 7. } else { 9. }))
            .pt(px(8.))
            .pb(px(if footer.is_some() { 5. } else { 8. }))
            .map(|bar| colors.composer_block(bar, radius, focused || self.model_picker.is_some()))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event, window, cx| {
                    this.composer
                        .update(cx, |editor, cx| editor.open_edit_menu(event, window, cx));
                }),
            )
            .when(!ready, |this| this.opacity(0.6))
            .when(slash_menu.is_some() || mention_menu.is_some(), |this| {
                this.key_context(SLASH_CONTEXT)
            })
            .on_drop(
                cx.listener(|this, paths: &gpui::ExternalPaths, window, cx| {
                    let paths = paths.paths().to_vec();
                    if this.attach_paths(paths, cx) {
                        window.focus(&this.composer.read(cx).focus_handle(cx));
                    }
                }),
            )
            .drag_over::<gpui::ExternalPaths>({
                let border = if colors.is_wallpaper_mode() {
                    colors.icon
                } else {
                    colors.text_accent
                };
                move |style, _, _, _| style.border_color(border)
            })
            .children(slash_menu)
            .children(mention_menu)
            .children(snippets_popover)
            .children(self.render_model_popover(window, cx))
            .children(self.render_edit_header(cx))
            .when(expanded, |bar| bar.child(self.composer.clone()))
            .child(controls)
            .children(footer);

        div()
            .flex_none()
            .w_full()
            .flex()
            .justify_center()
            .px(px(if window.viewport_size().width < px(820.) {
                10.
            } else {
                18.
            }))
            .pt(px(6.))
            .pb(px(12.))
            .child(editor)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::expanded_draft;

    #[test]
    fn short_input_stays_inline_but_multiline_and_long_input_keep_their_own_space() {
        assert!(!expanded_draft("下一步做什么？", true));
        assert!(expanded_draft("帮我整理今天的工作", true));
        assert!(!expanded_draft("帮我整理今天的工作", false));
        assert!(expanded_draft("两行\n文字", false));
        assert!(expanded_draft(&"x".repeat(1000), false));
    }
}
