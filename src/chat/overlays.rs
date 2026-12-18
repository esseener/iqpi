//! [INPUT]: 会话树、斜杠命令、聊天动作和主题弹层。
//! [OUTPUT]: 提供命令候选和可跳转的会话树浮层。
//! [POS]: 只在打开时创建浮层，文本编辑仍由输入框负责。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{ClickEvent, Hsla, relative};

use super::tree::{Gutter, NodeKind, TreeLine};
use super::*;

const TREE_LINE_HEIGHT: f32 = 26.;
const TREE_GUTTER_WIDTH: f32 = 16.;
const SLASH_ROW_HEIGHT: f32 = 30.;

impl ChatView {
    pub(super) fn render_slash_menu(
        &self,
        matches: &[usize],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let highlighted = self.slash_highlight.min(matches.len().saturating_sub(1));
        // Enter runs a command at the start of the message; a skill named
        // later is only put into the text.
        let in_text = self
            .slash_typed(cx)
            .is_some_and(|(range, _)| range.start > 0);
        let matches_vec = matches.to_vec();
        let count = matches_vec.len();
        let visible = count.min(8);
        let list = gpui::uniform_list(
            "slash-commands",
            count,
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                let colors = cx.theme().colors.clone();
                range
                    .filter_map(|position| {
                        let &index = matches_vec.get(position)?;
                        let command = this.slash_commands.get(index)?;
                        let active = position == highlighted;
                        Some(
                            h_flex()
                                .id(("slash-command", index))
                                .h(px(SLASH_ROW_HEIGHT))
                                .px(px(10.))
                                .gap(px(8.))
                                .rounded(px(5.))
                                .cursor_pointer()
                                .when(active, |this| this.bg(colors.element_active))
                                .hover(|style| style.bg(colors.element_hover))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.accept_slash(index, true, window, cx)
                                }))
                                .child(
                                    h_flex()
                                        .flex_none()
                                        .gap(px(4.))
                                        .child(
                                            Label::new(format!("/{}", command.name))
                                                .size(LabelSize::Small)
                                                .weight(FontWeight::MEDIUM),
                                        )
                                        .when_some(command.arguments.clone(), |this, arguments| {
                                            this.child(
                                                Label::new(arguments.hint)
                                                    .size(LabelSize::Small)
                                                    .color(Color::Placeholder),
                                            )
                                        }),
                                )
                                .child(
                                    div().flex_1().min_w(px(0.)).child(
                                        Label::new(command.description.clone())
                                            .size(LabelSize::Small)
                                            .color(Color::Muted)
                                            .truncate(),
                                    ),
                                )
                                .when_some(command.keys, |this, keys| {
                                    this.child(KeyHint::new(keys))
                                })
                                .child(
                                    Label::new(command.source.label())
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder),
                                )
                                .into_any_element(),
                        )
                    })
                    .collect()
            }),
        )
        .track_scroll(self.slash_scroll.clone())
        .h(px((visible as f32) * SLASH_ROW_HEIGHT))
        .w_full();

        colors
            .popup_block(v_flex())
            .absolute()
            .left_0()
            .right_0()
            .bottom_full()
            .mb(px(6.))
            .occlude()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.slash_dismissed = Some(this.composer.read(cx).text());
                this.composer
                    .update(cx, |c, _| c.set_vertical_passthrough(false));
                cx.notify();
            }))
            .child(div().p(px(4.)).child(list))
            .child(
                h_flex()
                    .gap(px(12.))
                    .px(px(12.))
                    .py(px(6.))
                    .border_t_1()
                    .border_color(colors.border_variant)
                    .child(hint("↑↓", t!("chat-select")))
                    .when(!in_text, |this| {
                        this.child(hint("Tab", t!("chat-complete")))
                            .child(hint("Enter", t!("chat-run")))
                    })
                    .when(in_text, |this| {
                        this.child(hint("Enter", t!("chat-add-the-skill")))
                    })
                    .child(hint("Esc", t!("chat-close"))),
            )
            .into_any_element()
    }

    pub(super) fn render_tree(&self, view: &TreeView, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let body = match &view.lines {
            None => h_flex()
                .flex_1()
                .justify_center()
                .py(px(40.))
                .gap(px(8.))
                .child(Spinner::new().size(IconSize::Small).color(Color::Muted))
                .child(
                    LoadingLabel::new(t!("chat-loading-the-session-tree")).size(LabelSize::Small),
                )
                .into_any_element(),
            Some(lines) if lines.is_empty() => h_flex()
                .flex_1()
                .justify_center()
                .py(px(40.))
                .child(
                    Label::new(t!("chat-tree-empty"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
                .into_any_element(),
            Some(lines) => div()
                .id("tree-lines")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .track_scroll(&view.scroll)
                .p(px(6.))
                .children(lines.iter().enumerate().map(|(index, line)| {
                    self.render_tree_line(index, line, index == view.selected, cx)
                }))
                .into_any_element(),
        };

        let lines = view.lines.as_deref().unwrap_or_default();
        let branch_points = lines
            .iter()
            .filter(|line| line.gutter.last() == Some(&Gutter::Corner))
            .count();
        let subtitle = t!(
            "chat-tree-summary",
            entries = lines.len(),
            branches = branch_points
        );
        let selected = lines.get(view.selected);
        let preview = selected.map(|line| {
            let (title, text) = match line.kind {
                NodeKind::User => (t!("chat-your-message"), sessions::typed_text(&line.text)),
                NodeKind::Assistant => (t!("chat-answer"), line.text.clone()),
                NodeKind::Compaction => (t!("chat-compaction-summary"), line.text.clone()),
                NodeKind::BranchSummary => (t!("chat-branch-summary"), line.text.clone()),
            };
            let text = v_flex()
                .id("tree-preview")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&view.preview_scroll)
                .gap(px(4.))
                .px(px(16.))
                .py(px(10.))
                .child(
                    Label::new(title)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(colors.text)
                        .child(truncate_chars(&text, 3_000)),
                );
            // The top edge is a handle: drag it to give the preview more or
            // less of the tree. It lights up under the pointer and while held.
            let dragging = view.preview_drag.is_some();
            let handle = div()
                .id("tree-preview-resize")
                .absolute()
                .top(px(-3.))
                .left_0()
                .right_0()
                .h(px(7.))
                .cursor_row_resize()
                .child(
                    div()
                        .mt(px(3.))
                        .h(px(1.))
                        .when(dragging, |this| this.bg(colors.text_accent)),
                )
                .hover(|style| style.bg(colors.text_accent.opacity(0.25)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                        this.start_tree_preview_drag(event.position.y, cx);
                        cx.stop_propagation();
                    }),
                );
            div()
                .relative()
                .flex_none()
                .min_h(px(0.))
                .border_t_1()
                .border_color(colors.border_variant)
                // Until it is dragged: as tall as its text, up to a third.
                .map(|this| match view.preview_height {
                    Some(height) => this.h(px(height)).max_h(relative(0.8)),
                    None => this.max_h(relative(0.34)).flex().flex_col(),
                })
                .child(text)
                .child(handle)
        });
        let can_fork = self.can_fork() && selected.is_some_and(|line| line.kind == NodeKind::User);

        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::black().opacity(0.45))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_tree(window, cx)),
            )
            // The preview's resize handle starts a drag; it is followed here,
            // over the whole chat, so the pointer may leave the tree.
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                this.drag_tree_preview(
                    event.position.y,
                    event.pressed_button == Some(MouseButton::Left),
                    cx,
                );
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                    this.drag_tree_preview(event.position.y, false, cx);
                }),
            )
            .child(
                colors
                    .popup_with_radius(v_flex(), 16.)
                    .key_context(TREE_CONTEXT)
                    .track_focus(&view.focus)
                    .w(px(760.))
                    .max_w(relative(0.92))
                    .h(relative(0.82))
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .flex_none()
                            .gap(px(8.))
                            .px(px(16.))
                            .py(px(10.))
                            .border_b_1()
                            .border_color(colors.border_variant)
                            .child(
                                Icon::new(IconName::ListTree)
                                    .size(IconSize::Small)
                                    .color(Color::Muted),
                            )
                            .child(Label::new(t!("chat-session-tree")).weight(FontWeight::MEDIUM))
                            .child(
                                Label::new(subtitle)
                                    .size(LabelSize::Small)
                                    .color(Color::Placeholder),
                            )
                            .child(div().flex_1())
                            .child(KeyHint::new("⌘⇧T")),
                    )
                    .child(body)
                    .children(preview)
                    .child(
                        h_flex()
                            .flex_none()
                            .flex_wrap()
                            .gap_x(px(14.))
                            .gap_y(px(4.))
                            .px(px(16.))
                            .py(px(8.))
                            .border_t_1()
                            .border_color(colors.border_variant)
                            .child(hint("↑↓", t!("chat-move")))
                            .child(hint("←→", t!("chat-branches")))
                            .child(hint("Enter", t!("chat-go-here")))
                            .child(hint("⌥Enter", t!("chat-go-here-summarize")))
                            .when(can_fork, |this| {
                                this.child(hint("⌘Enter", t!("chat-fork-into-a-new-session")))
                            })
                            .child(hint("Esc", t!("chat-close"))),
                    ),
            )
            .into_any_element()
    }

    fn render_tree_line(
        &self,
        index: usize,
        line: &TreeLine,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let connector = colors.border;
        let kind_color = match line.kind {
            NodeKind::User => colors.text_accent,
            NodeKind::Assistant => colors.text_muted,
            NodeKind::Compaction | NodeKind::BranchSummary => colors.warning,
        };
        let dot = if line.current {
            div()
                .size(px(10.))
                .rounded_full()
                .border_2()
                .border_color(colors.text_accent)
                .bg(colors.elevated_surface_background)
        } else if line.active {
            div().size(px(8.)).rounded_full().bg(kind_color)
        } else {
            div()
                .size(px(8.))
                .rounded_full()
                .border_1()
                .border_color(kind_color)
        };
        let text = match line.kind {
            NodeKind::User => sessions::one_line(&sessions::typed_text(&line.text), 200),
            NodeKind::Assistant => sessions::one_line(&line.text, 200),
            NodeKind::Compaction => t!("chat-context-compacted"),
            NodeKind::BranchSummary => {
                t!(
                    "chat-branch-summary-of",
                    text = sessions::one_line(&line.text, 160)
                )
            }
        };
        let text_color = match (line.active, line.kind) {
            (false, _) => Color::Placeholder,
            (true, NodeKind::User) => Color::Default,
            (true, _) => Color::Muted,
        };

        h_flex()
            .id(("tree-line", index))
            .h(px(TREE_LINE_HEIGHT))
            .px(px(6.))
            .rounded(px(5.))
            .cursor_pointer()
            .when(selected, |this| this.bg(colors.element_active))
            .hover(|style| style.bg(colors.element_hover))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.select_tree_line(index, cx);
                if event.click_count() >= 2 {
                    this.navigate_to_selected(false, window, cx);
                }
            }))
            .children(line.gutter.iter().map(|cell| gutter_cell(*cell, connector)))
            .child(
                div()
                    .w(px(14.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child(dot),
            )
            .child(div().w(px(6.)).flex_none())
            .when(line.kind == NodeKind::User, |this| {
                this.child(
                    div().flex_none().mr(px(6.)).child(
                        Label::new(t!("chat-tree-you"))
                            .size(LabelSize::XSmall)
                            .color(if line.active {
                                Color::Accent
                            } else {
                                Color::Placeholder
                            }),
                    ),
                )
            })
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(text)
                        .size(LabelSize::Small)
                        .color(text_color)
                        .truncate(),
                ),
            )
            .when_some(line.label.clone(), |this, label| {
                this.child(
                    div()
                        .flex_none()
                        .ml(px(6.))
                        .px(px(6.))
                        .rounded(px(4.))
                        .bg(colors.element_background)
                        .child(
                            Label::new(label)
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        ),
                )
            })
            .when(line.current, |this| {
                this.child(
                    div()
                        .flex_none()
                        .ml(px(6.))
                        .px(px(6.))
                        .rounded(px(4.))
                        .bg(colors.info_background)
                        .child(
                            Label::new(t!("chat-tree-current"))
                                .size(LabelSize::XSmall)
                                .color(Color::Accent),
                        ),
                )
            })
            .into_any_element()
    }
}

/// One column of the branch drawing: `│`, `├─`, `└─` or empty.
fn gutter_cell(cell: Gutter, color: Hsla) -> AnyElement {
    let middle = TREE_LINE_HEIGHT / 2.;
    let vertical = |height: f32| {
        div()
            .absolute()
            .left(px(7.))
            .top_0()
            .w(px(1.))
            .h(px(height))
            .bg(color)
    };
    let horizontal = || {
        div()
            .absolute()
            .left(px(7.))
            .top(px(middle))
            .w(px(TREE_GUTTER_WIDTH - 7.))
            .h(px(1.))
            .bg(color)
    };
    let container = div()
        .relative()
        .flex_none()
        .w(px(TREE_GUTTER_WIDTH))
        .h(px(TREE_LINE_HEIGHT));
    match cell {
        Gutter::Blank => container,
        Gutter::Pipe => container.child(vertical(TREE_LINE_HEIGHT)),
        Gutter::Tee => container
            .child(vertical(TREE_LINE_HEIGHT))
            .child(horizontal()),
        Gutter::Corner => container.child(vertical(middle)).child(horizontal()),
    }
    .into_any_element()
}

pub(super) fn hint(keys: &'static str, label: String) -> AnyElement {
    h_flex()
        .gap(px(4.))
        .child(KeyHint::new(keys))
        .child(
            Label::new(label)
                .size(LabelSize::XSmall)
                .color(Color::Placeholder),
        )
        .into_any_element()
}
