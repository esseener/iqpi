//! [INPUT]: 会话命令面板状态、实时模型列表、主题与按键映射。
//! [OUTPUT]: 命令内容、复核页和可复制的操作回执。面板关闭后焦点回到原草稿。
//! [POS]: 替换当前会话栏的可见部分。项目栏和背景不变，输入不会提交给模型。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

#[path = "action_lists.rs"]
mod lists;

use super::*;

fn primary(id: &'static str, label: String) -> Button {
    Button::new(id, label)
        .size(ButtonSize::Medium)
        .style(ButtonStyle::Tinted(TintColor::Accent))
}

fn option(id: &'static str, label: impl Into<SharedString>, selected: bool) -> Button {
    Button::new(id, label)
        .size(ButtonSize::Medium)
        .style(if selected {
            ButtonStyle::Tinted(TintColor::Accent)
        } else {
            ButtonStyle::Subtle
        })
}

fn muted(text: impl Into<SharedString>) -> Label {
    Label::new(text).size(LabelSize::Small).color(Color::Muted)
}

fn footer() -> gpui::Div {
    h_flex()
        .gap(px(8.))
        .flex_wrap()
        .justify_end()
        .w_full()
        .flex_none()
}

fn field(title: String, text: String) -> gpui::Div {
    v_flex()
        .w_full()
        .gap(px(4.))
        .flex_none()
        .child(muted(title))
        .child(Label::new(text))
}

impl ChatView {
    pub(in crate::chat) fn render_action_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.action_panel.as_mut().unwrap();
        if p.needs_focus {
            p.needs_focus = false;
            window.focus(&self.composer_focus_handle(cx));
        }
        let p = self.action_panel.as_ref().unwrap();
        let colors = cx.theme().colors.clone();
        let busy = p.busy || (matches!(p.page, Page::Waiting) && p.error.is_none());
        self.animation.set_active(busy, cx);
        let header = h_flex()
            .gap(px(12.))
            .flex_none()
            .child(assistant_avatar(36., cx))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(if p.confirm.is_some() {
                        t!("cmd-review")
                    } else {
                        p.kind.title()
                    })
                    .weight(FontWeight::SEMIBOLD)
                    .size(LabelSize::Large),
                ),
            )
            .child(
                IconButton::new("action-close", IconName::Close)
                    .circular()
                    .size(ButtonSize::Medium)
                    .disabled(p.busy && !matches!(p.page, Page::Waiting | Page::Keys { .. }))
                    .tooltip(Tooltip::with_keys(t!("chat-close"), "Esc"))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.close_action_panel(window, cx)),
                    ),
            );
        let (content, actions) = if busy {
            (
                h_flex()
                    .gap(px(10.))
                    .py(px(16.))
                    .child(Spinner::new().color(Color::Brand))
                    .child(muted(if p.kind == Kind::Scope {
                        t!("chat-loading-models")
                    } else {
                        t!("cmd-processing")
                    }))
                    .into_any_element(),
                None,
            )
        } else if let Some(confirm) = &p.confirm {
            self.render_confirmation(confirm, cx)
        } else {
            let content = match &p.page {
                Page::Keys { terminal, rows } => self.render_keys(*terminal, rows, p, window, cx),
                Page::Scope(scope) => self.render_scope(scope, p, window, cx),
                Page::Project(state, saved) => self.render_project_trust(state, *saved, cx),
                Page::Import(preview) => self.render_import(preview.as_deref()),
                Page::Share(target) => self.render_share(*target, cx),
                Page::Report(attachment) => self.render_report(*attachment, p, cx),
                Page::Done(result) => self.render_receipt(result, cx),
                Page::Changelog { text, .. } => self.render_changelog(text),
                Page::Waiting | Page::Saved(..) | Page::Imported(..) | Page::Prepared(..) => {
                    div().into_any_element()
                }
            };
            (content, self.render_controls(&p.page, cx))
        };
        // 测高、换行和滚动都使用同一列宽，底部操作始终留在滚动区之外。
        let width = self.action_width();
        let surface = v_flex()
            .w(px(width))
            .max_w_full()
            .max_h(gpui::relative(0.94))
            .min_h(px(0.))
            .gap(px(16.))
            .p(px(20.))
            .map(|el| {
                if colors.is_wallpaper_mode() {
                    colors.reply_with_radius(el, 20.)
                } else {
                    el.rounded(px(20.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.panel_background)
                }
            })
            .child(header)
            .when_some(p.error.clone(), |el, msg| {
                el.child(Label::new(msg).color(Color::Error).size(LabelSize::Small))
            })
            .child(
                v_flex()
                    .id("action-body")
                    .w(px((width - 42.).max(1.)))
                    .max_w_full()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .track_scroll(&p.scroll)
                    .child(content),
            )
            .children(actions);
        v_flex()
            .size_full()
            .p(px(16.))
            .items_center()
            .justify_center()
            .track_focus(&self.focus_handle)
            .key_context(KEY_CONTEXT)
            .on_action(
                cx.listener(|this, _: &CancelRun, window, cx| this.close_action_panel(window, cx)),
            )
            .on_action(cx.listener(|_, _: &Submit, _, cx| cx.stop_propagation()))
            .on_action(cx.listener(|_, _: &FollowUp, _, cx| cx.stop_propagation()))
            .child(surface)
            .into_any_element()
    }

    fn action_width(&self) -> f32 {
        (self.transcript_width + 2. * ROW_GUTTER - 32.).clamp(1., 620.)
    }

    fn render_controls(&self, page: &Page, cx: &Context<Self>) -> Option<gpui::Div> {
        let offline = crate::pi_updates::offline(&self.installation);
        Some(match page {
            Page::Scope(scope) => {
                let disabled = !scope.valid();
                footer()
                    .child(
                        Button::new("scope-temporary", t!("scope-once"))
                            .size(ButtonSize::Medium)
                            .disabled(disabled)
                            .on_click(cx.listener(|this, _, _, cx| this.commit_scope(false, cx))),
                    )
                    .child(
                        primary("scope-save", t!("scope-save"))
                            .disabled(disabled)
                            .on_click(cx.listener(|this, _, _, cx| this.commit_scope(true, cx))),
                    )
            }
            Page::Import(item) => footer()
                .child(
                    Button::new("choose-jsonl", t!("import-choose"))
                        .icon(IconName::FolderOpen)
                        .size(ButtonSize::Medium)
                        .on_click(cx.listener(|this, _, _, cx| this.pick_import(cx))),
                )
                .when(item.is_some(), |bar| {
                    bar.child(
                        primary("import-now", t!("import-open"))
                            .on_click(cx.listener(|this, _, _, cx| this.confirm_import(cx))),
                    )
                }),
            Page::Share(_) => footer().child(
                primary("share-review", t!("share-review"))
                    .disabled(offline)
                    .on_click(cx.listener(|this, _, _, cx| this.review_delivery(true, cx))),
            ),
            Page::Report(_) => footer()
                .child(
                    Button::new("bug-send", t!("bug-upload"))
                        .size(ButtonSize::Medium)
                        .disabled(offline)
                        .on_click(cx.listener(|this, _, _, cx| this.review_delivery(true, cx))),
                )
                .child(
                    primary("bug-zip", t!("bug-zip"))
                        .on_click(cx.listener(|this, _, _, cx| this.review_delivery(false, cx))),
                ),
            Page::Changelog { text, path } => {
                let copied = text.clone();
                let open_path = path.clone();
                footer()
                    .when_some(open_path, |bar, file| {
                        bar.child(
                            Button::new("changelog-editor", t!("changelog-open-file"))
                                .icon(IconName::File)
                                .size(ButtonSize::Medium)
                                .on_click(move |_, _, _| crate::platform::open_in_editor(&file)),
                        )
                    })
                    .child(
                        Button::new("changelog-copy", t!("menu-copy"))
                            .icon(IconName::Copy)
                            .size(ButtonSize::Medium)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    copied.clone(),
                                ));
                            }),
                    )
                    .child(
                        primary("changelog-close", t!("chat-close"))
                            .on_click(cx.listener(|this, _, w, cx| this.close_action_panel(w, cx))),
                    )
            }
            _ => return None,
        })
    }

    fn render_project_trust(&self, state: &Trust, saved: bool, cx: &Context<Self>) -> AnyElement {
        let status = match &state.saved {
            Some((path, true)) => t!("trust-allowed", path = sessions::display_path(path)),
            Some((path, false)) => t!("trust-denied", path = sessions::display_path(path)),
            None => t!("trust-default"),
        };
        let mut body = v_flex()
            .gap(px(12.))
            .w_full()
            .flex_none()
            .child(field(
                t!("trust-project"),
                sessions::display_path(&state.project),
            ))
            .child(Label::new(status).color(Color::Brand))
            .when_some(
                Trust::override_flag(&self.installation.launch.args),
                |body, flag| {
                    body.child(
                        Label::new(t!("trust-force", flag = flag))
                            .color(Color::Warning)
                            .size(LabelSize::Small),
                    )
                },
            )
            .child(muted(t!("trust-about")));
        if saved {
            body = body
                .child(Label::new(t!("trust-saved")).color(Color::Success))
                .child(
                    footer().child(
                        primary("trust-reload", t!("pi-cfg-reload-sessions"))
                            .disabled(!self.can_restart_session())
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.panel_current() && this.can_restart_session() {
                                    this.action_panel = None;
                                    this.restart(this.installation.clone(), cx);
                                    cx.emit(ChatEvent::AssistantApplied);
                                }
                            })),
                    ),
                );
        }
        for (id, choice, label) in [
            ("trust-allow", Choice::Allow, t!("trust-allow")),
            ("trust-parent", Choice::Parent, t!("trust-parent")),
            ("trust-deny", Choice::Deny, t!("trust-deny")),
            ("trust-reset", Choice::Inherit, t!("trust-inherit")),
        ] {
            if choice == Choice::Parent && state.project.parent().is_none() {
                continue;
            }
            if choice == Choice::Inherit
                && state
                    .saved
                    .as_ref()
                    .is_none_or(|(p, _)| p != &state.project)
            {
                continue;
            }
            let state = state.clone();
            body = body.child(
                h_flex()
                    .id(id)
                    .w_full()
                    .flex_none()
                    .min_h(px(38.))
                    .px(px(12.))
                    .rounded(px(10.))
                    .bg(cx.theme().colors.element_background)
                    .cursor_pointer()
                    .hover(|s| s.bg(cx.theme().colors.element_hover))
                    .child(div().flex_1().child(Label::new(label)))
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.review(Confirm::Trust(state.clone(), choice), cx)
                    })),
            );
        }
        body.into_any_element()
    }

    fn render_import(&self, item: Option<&Preview>) -> AnyElement {
        v_flex()
            .w_full()
            .gap(px(12.))
            .flex_none()
            .child(muted(t!("import-help")))
            .when_some(item, |body, preview| {
                body.child(field(
                    t!("import-file"),
                    sessions::display_path(&preview.source),
                ))
                .child(field(
                    t!("trust-project"),
                    sessions::display_path(&preview.workspace),
                ))
                .when(preview.workspace != self.workspace, |el| {
                    el.child(
                        Label::new(t!("import-external"))
                            .size(LabelSize::Small)
                            .color(Color::Warning),
                    )
                })
                .when(preview.relocated, |el| {
                    el.child(
                        Label::new(t!("import-missing", path = preview.original.clone()))
                            .color(Color::Warning),
                    )
                })
                .child(muted(t!(
                    "import-info",
                    count = preview.messages,
                    id = preview.id.clone()
                )))
                .child(field(
                    t!("import-destination"),
                    sessions::display_path(&preview.directory),
                ))
            })
            .into_any_element()
    }

    fn render_share(&self, target: Target, cx: &Context<Self>) -> AnyElement {
        let offline = crate::pi_updates::offline(&self.installation);
        let mut options = h_flex().flex_wrap().gap(px(6.));
        for (id, label, choice) in [
            ("share-radius", "Radius", Target::Radius),
            ("share-gist", "GitHub Gist", Target::Gist),
        ] {
            options = options.child(option(id, label, target == choice).on_click(cx.listener(
                move |this, _, _, cx| {
                    if let Some(p) = &mut this.action_panel {
                        p.page = Page::Share(choice);
                        p.error = None;
                        cx.notify();
                    }
                },
            )));
        }
        v_flex()
            .w_full()
            .gap(px(12.))
            .flex_none()
            .child(field(t!("share-session"), self.title()))
            .child(muted(t!("share-select")))
            .child(options)
            .child(Label::new(target_text(target)))
            .child(muted(t!("share-private")))
            .when(offline, |el| {
                el.child(Label::new(t!("cmd-offline")).color(Color::Warning))
            })
            .into_any_element()
    }

    fn render_report(&self, attachment: Attachment, p: &Panel, cx: &Context<Self>) -> AnyElement {
        let offline = crate::pi_updates::offline(&self.installation);
        let mut options = h_flex().gap(px(6.)).flex_wrap();
        for (id, choice) in [
            ("bug-none", Attachment::None),
            ("bug-summary", Attachment::Summary),
            ("bug-session", Attachment::Session),
        ] {
            options = options.child(
                option(id, attachment_text(choice), attachment == choice)
                    .disabled(choice == Attachment::Summary && (offline || self.model.is_none()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = &mut this.action_panel {
                            p.page = Page::Report(choice);
                            p.error = None;
                            cx.notify();
                        }
                    })),
            );
        }
        v_flex()
            .w_full()
            .gap(px(12.))
            .flex_none()
            .child(muted(t!("bug-privacy")))
            .child(
                div()
                    .w_full()
                    .min_h(px(84.))
                    .p(px(12.))
                    .rounded(px(12.))
                    .bg(cx.theme().colors.element_background)
                    .on_mouse_down(MouseButton::Left, {
                        let focus = p.input.read(cx).focus_handle(cx);
                        move |_, window, cx| {
                            window.focus(&focus);
                            cx.stop_propagation();
                        }
                    })
                    .child(p.input.clone()),
            )
            .child(options)
            .child(muted(attachment_info(attachment)))
            .when(offline, |el| el.child(muted(t!("cmd-offline"))))
            .into_any_element()
    }

    fn render_confirmation(
        &self,
        confirmation: &Confirm,
        cx: &Context<Self>,
    ) -> (AnyElement, Option<gpui::Div>) {
        let mut body = v_flex().w_full().gap(px(12.)).flex_none();
        let action = match confirmation {
            Confirm::Trust(state, choice) => {
                let target = if *choice == Choice::Parent {
                    state.project.parent().unwrap_or(&state.project)
                } else {
                    &state.project
                };
                let explanation = match choice {
                    Choice::Parent => t!("trust-parent-note"),
                    Choice::Allow => t!("trust-about"),
                    Choice::Deny => t!("trust-deny-note"),
                    Choice::Inherit => t!("trust-reset-note"),
                };
                body = body
                    .child(field(t!("trust-applies"), sessions::display_path(target)))
                    .child(Label::new(explanation).color(Color::Warning));
                match choice {
                    Choice::Parent => t!("trust-parent"),
                    Choice::Allow => t!("trust-allow"),
                    Choice::Deny => t!("trust-deny"),
                    Choice::Inherit => t!("trust-inherit"),
                }
            }
            Confirm::Send(snapshot, delivery) => {
                body = body.child(field(t!("share-session"), self.title()));
                match delivery {
                    Delivery::Share(target) => {
                        body = body
                            .child(Label::new(target_text(*target)))
                            .child(Label::new(t!("share-private")).color(Color::Warning));
                        t!("share-now")
                    }
                    Delivery::Report {
                        attachment,
                        hint,
                        upload,
                    } => {
                        let destination = if *upload {
                            t!("bug-receiver")
                        } else {
                            sessions::display_path(&snapshot.workspace)
                        };
                        body = body
                            .child(field(t!("bug-target"), destination))
                            .when(!hint.is_empty(), |v| {
                                v.child(field(t!("bug-description"), hint.clone()))
                            })
                            .child(muted(t!("bug-privacy")))
                            .child(Label::new(attachment_text(*attachment)).color(Color::Brand))
                            .child(Label::new(attachment_info(*attachment)))
                            .when(*attachment == Attachment::Summary, |v| {
                                v.when_some(snapshot.model.as_ref(), |v, (p, m)| {
                                    v.child(muted(format!("{p}/{m}")))
                                })
                            });
                        if *upload {
                            t!("bug-send-now")
                        } else {
                            t!("bug-save-now")
                        }
                    }
                }
            }
        };
        let buttons = footer()
            .child(
                Button::new("action-back", t!("plugin-back"))
                    .size(ButtonSize::Medium)
                    .on_click(cx.listener(|this, _, w, cx| this.close_action_panel(w, cx))),
            )
            .child(
                primary("action-confirm", action)
                    .on_click(cx.listener(|this, _, _, cx| this.approve(cx))),
            );
        (body.into_any_element(), Some(buttons))
    }

    fn render_receipt(&self, receipt: &Receipt, cx: &Context<Self>) -> AnyElement {
        let mut body = v_flex().gap(px(12.)).w_full().flex_none();
        let mut values = Vec::new();
        match receipt {
            Receipt::Shared(urls) => {
                body = body.child(Label::new(t!("share-result")).color(Color::Success));
                values.clone_from(urls);
            }
            Receipt::Reported(id) => {
                body = body.child(Label::new(t!("bug-result")).color(Color::Success));
                values.push(id.clone());
            }
            Receipt::Exported(file) => {
                body = body.child(Label::new(t!("bug-saved")).color(Color::Success));
                values.push(file.to_string_lossy().into_owned());
                let file = file.clone();
                body = body.child(
                    footer().child(
                        Button::new("bug-folder", t!("cmd-folder"))
                            .icon(IconName::FolderOpen)
                            .on_click(move |_, _, _| {
                                crate::platform::reveal_in_file_manager(&file)
                            }),
                    ),
                );
            }
        }
        for (i, value) in values.into_iter().enumerate() {
            body = body.child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .flex_1()
                            .child(Label::new(value.clone())),
                    )
                    .child(
                        Button::new(("cmd-copy", i), t!("menu-copy"))
                            .icon(IconName::Copy)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    value.clone(),
                                ));
                            }),
                    ),
            );
        }
        body.child(
            footer().child(
                primary("action-done", t!("chat-close"))
                    .on_click(cx.listener(|this, _, w, cx| this.close_action_panel(w, cx))),
            ),
        )
        .into_any_element()
    }

    fn render_changelog(&self, text: &str) -> AnyElement {
        let blocks = text.split("\n\n").take(300).map(|block| {
            Label::new(block.trim_end().to_string())
                .size(LabelSize::Small)
                .into_any_element()
        });
        v_flex()
            .gap(px(10.))
            .w_full()
            .flex_none()
            .children(blocks)
            .into_any_element()
    }
}

fn target_text(target: Target) -> String {
    match target {
        Target::Radius => t!("share-radius"),
        Target::Gist => t!("share-gist"),
    }
}

fn attachment_text(choice: Attachment) -> String {
    match choice {
        Attachment::None => t!("bug-none"),
        Attachment::Session => t!("bug-session"),
        Attachment::Summary => t!("bug-summary"),
    }
}

fn attachment_info(choice: Attachment) -> String {
    match choice {
        Attachment::None => t!("bug-none-note"),
        Attachment::Session => t!("share-private"),
        Attachment::Summary => t!("bug-summary-note"),
    }
}
