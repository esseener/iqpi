//! [INPUT]: 全局 Settings::prompt_snippets、输入框实例与轻提示。
//! [OUTPUT]: 在输入栏上方绘制常用提示词片段弹层，支持一键插入、新增与删除并持久化。
//! [POS]: 个人高频提示词复用面板，随应用 JSONC 配置便携保存，与系统提示词互补。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::time::Instant;

use gpui::{
    AnyElement, Context, Entity, Focusable, FontWeight, MouseButton, SharedString, Subscription,
    Window, div, px,
};

use super::{ChatView, FollowUp, Submit};
use crate::plugins::PluginEvent;
use crate::settings::{self, PromptSnippet, Settings};
use crate::text_input::TextInput;
use crate::ui::prelude::*;
use crate::ui::toast;

pub(super) struct SnippetsPopover {
    adding: bool,
    name_input: Option<Entity<TextInput>>,
    body_input: Option<Entity<TextInput>>,
    _input_subscriptions: Vec<Subscription>,
}

impl SnippetsPopover {
    pub(super) fn new() -> Self {
        Self {
            adding: false,
            name_input: None,
            body_input: None,
            _input_subscriptions: Vec::new(),
        }
    }
}

impl ChatView {
    pub(super) fn close_snippets_popover(&mut self, cx: &mut Context<Self>) {
        if self.snippets_popover.take().is_some() {
            self.snippets_closed_at = Some(Instant::now());
            self.sync_composer_menu_passthrough(cx);
            cx.notify();
        }
    }

    pub(super) fn close_snippets_in_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let had_form_focus = self.snippets_popover.as_ref().is_some_and(|pop| {
            pop.name_input
                .as_ref()
                .is_some_and(|i| i.read(cx).focus_handle(cx).is_focused(window))
                || pop
                    .body_input
                    .as_ref()
                    .is_some_and(|i| i.read(cx).focus_handle(cx).is_focused(window))
        });
        self.close_snippets_popover(cx);
        if had_form_focus {
            window.focus(&self.composer_focus_handle(cx));
        }
    }

    pub(super) fn toggle_snippets_popover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.snippets_popover.is_some() {
            self.close_snippets_in_window(window, cx);
            return;
        }
        if self
            .snippets_closed_at
            .is_some_and(|closed| closed.elapsed() < super::PICKER_REOPEN_GUARD)
        {
            return;
        }
        self.close_popovers(cx);
        self.snippets_popover = Some(SnippetsPopover::new());
        self.sync_composer_menu_passthrough(cx);
        cx.notify();
    }

    fn begin_add_snippet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name_input = cx.new(|cx| TextInput::single_line(t!("snippets-name-placeholder"), cx));
        let body_input = cx.new(|cx| TextInput::new(t!("snippets-body-placeholder"), cx));
        let sub_name = cx.observe(&name_input, |_, _, cx| cx.notify());
        let sub_body = cx.observe(&body_input, |_, _, cx| cx.notify());
        let focus = name_input.read(cx).focus_handle(cx);
        if let Some(pop) = &mut self.snippets_popover {
            pop.adding = true;
            pop.name_input = Some(name_input);
            pop.body_input = Some(body_input);
            pop._input_subscriptions = vec![sub_name, sub_body];
        }
        window.focus(&focus);
        cx.notify();
    }

    fn save_new_snippet(&mut self, cx: &mut Context<Self>) {
        let Some(pop) = &mut self.snippets_popover else {
            return;
        };
        let Some((name_ed, body_ed)) = pop.name_input.as_ref().zip(pop.body_input.as_ref()) else {
            return;
        };
        let name = name_ed.read(cx).text().trim().to_string();
        let content = body_ed.read(cx).text().trim().to_string();
        if name.is_empty() || content.is_empty() {
            return;
        }
        let mut list = Settings::get(cx).prompt_snippets.clone();
        list.push(PromptSnippet { name, content });
        settings::set_prompt_snippets(&list, cx);
        pop.adding = false;
        pop.name_input = None;
        pop.body_input = None;
        pop._input_subscriptions.clear();
        toast::success(t!("toast-snippet-saved"), cx);
        cx.notify();
    }

    pub(super) fn render_snippets_popover(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pop = self.snippets_popover.as_ref()?;
        let colors = cx.theme().colors.clone();
        let snippets = Settings::get(cx).prompt_snippets.clone();

        let header = h_flex()
            .px(px(12.))
            .py(px(8.))
            .gap(px(8.))
            .border_b_1()
            .border_color(colors.border_variant)
            .child(
                Icon::new(IconName::Sparkle)
                    .size(IconSize::Small)
                    .color(Color::Brand),
            )
            .child(
                div().flex_1().child(
                    Label::new(t!("snippets-title"))
                        .size(LabelSize::Small)
                        .weight(FontWeight::MEDIUM),
                ),
            )
            .when(!pop.adding, |bar| {
                bar.child(
                    Button::new("snippets-new", t!("snippets-add"))
                        .icon(IconName::Plus)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.begin_add_snippet(window, cx);
                            cx.stop_propagation();
                        })),
                )
            })
            .child(
                IconButton::new("snippets-close", IconName::Close)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.close_snippets_in_window(window, cx);
                        cx.stop_propagation();
                    })),
            );

        let content: AnyElement = if pop.adding
            && let (Some(name_input), Some(body_input)) = (&pop.name_input, &pop.body_input)
        {
            let name_focus = name_input.read(cx).focus_handle(cx);
            let body_focus = body_input.read(cx).focus_handle(cx);
            let can_save = !name_input.read(cx).text().trim().is_empty()
                && !body_input.read(cx).text().trim().is_empty();
            v_flex()
                .p(px(10.))
                .gap(px(8.))
                .child(
                    div()
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.element_background)
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.focus(&name_focus);
                            cx.stop_propagation();
                        })
                        .child(name_input.clone()),
                )
                .child(
                    div()
                        .px(px(8.))
                        .py(px(6.))
                        .min_h(px(64.))
                        .max_h(px(140.))
                        .overflow_hidden()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.element_background)
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.focus(&body_focus);
                            cx.stop_propagation();
                        })
                        .child(body_input.clone()),
                )
                .child(
                    h_flex()
                        .justify_end()
                        .gap(px(6.))
                        .child(
                            Button::new("snippet-cancel", t!("hub-cancel"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if let Some(pop) = &mut this.snippets_popover {
                                        pop.adding = false;
                                        pop.name_input = None;
                                        pop.body_input = None;
                                        pop._input_subscriptions.clear();
                                    }
                                    window.focus(&this.composer_focus_handle(cx));
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("snippet-save", t!("snippets-save"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Filled)
                                .disabled(!can_save)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.save_new_snippet(cx);
                                    window.focus(&this.composer_focus_handle(cx));
                                })),
                        ),
                )
                .into_any_element()
        } else if snippets.is_empty() {
            v_flex()
                .items_center()
                .gap(px(8.))
                .px(px(16.))
                .py(px(20.))
                .child(
                    Label::new(t!("snippets-empty"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .child(
                    Button::new("snippets-first", t!("snippets-add"))
                        .icon(IconName::Plus)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.begin_add_snippet(window, cx);
                        })),
                )
                .into_any_element()
        } else {
            v_flex()
                .id("snippets-list")
                .max_h(px(260.))
                .overflow_y_scroll()
                .p(px(4.))
                .gap(px(2.))
                .children(snippets.into_iter().enumerate().map(|(idx, snippet)| {
                    let group = SharedString::from(format!("snippet-row-{idx}"));
                    let text_to_insert = snippet.content.clone();
                    h_flex()
                        .id(("snippet-row", idx))
                        .group(group.clone())
                        .px(px(10.))
                        .py(px(6.))
                        .gap(px(8.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|s| s.bg(colors.element_hover))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let edit = PluginEvent::ComposerInsert {
                                text: text_to_insert.clone(),
                                replace_last: false,
                                space_before: true,
                            };
                            this.apply_plugin_edit(&edit, cx);
                            this.close_snippets_popover(cx);
                            window.focus(&this.composer.read(cx).focus_handle(cx));
                        }))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    Label::new(SharedString::from(snippet.name))
                                        .size(LabelSize::Small)
                                        .weight(FontWeight::MEDIUM)
                                        .truncate(),
                                )
                                .child(
                                    Label::new(SharedString::from(crate::sessions::one_line(
                                        &snippet.content,
                                        120,
                                    )))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Muted)
                                    .truncate(),
                                ),
                        )
                        .child(
                            div()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .child(
                                    IconButton::new(("snippet-del", idx), IconName::Trash)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::text(t!("snippets-delete")))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let _ = this;
                                            let mut updated =
                                                Settings::get(cx).prompt_snippets.clone();
                                            if idx < updated.len() {
                                                updated.remove(idx);
                                                settings::set_prompt_snippets(&updated, cx);
                                                toast::info(t!("toast-snippet-deleted"), cx);
                                                cx.notify();
                                            }
                                            cx.stop_propagation();
                                        })),
                                ),
                        )
                }))
                .into_any_element()
        };

        Some(
            colors
                .popup_block(v_flex())
                .id("snippets-popover")
                .absolute()
                .left_0()
                .right_0()
                .bottom_full()
                .mb(px(6.))
                .occlude()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                    this.close_snippets_in_window(window, cx);
                }))
                // 隔离片段编辑框中的 Enter，避免触发主对话发送。
                .on_action(|_: &Submit, _, cx| cx.stop_propagation())
                .on_action(|_: &FollowUp, _, cx| cx.stop_propagation())
                .child(header)
                .child(content)
                .into_any_element(),
        )
    }
}
