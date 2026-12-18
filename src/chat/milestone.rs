//! [INPUT]: 时间戳、阶段小结原文或已解析 Markdown 节点、长文折叠开关、选区与当前主题色板。
//! [OUTPUT]: 提供长文判定 `is_long_milestone`、展开/收起按钮与紧凑时间轴轻卡片 `render_milestone_card`。
//! [POS]: `transcript.rs` 与 `weixin_mirror_render.rs` 共用的阶段小结时间轴卡片模块，保持主列表简洁且单文件 <= 800 行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use crate::ui::ThemeColors;

const MILESTONE_COLLAPSE_CHARS: usize = 260;
const MILESTONE_COLLAPSE_LINES: usize = 4;

pub(super) fn is_long_milestone(text: &str) -> bool {
    text.chars().count() > MILESTONE_COLLAPSE_CHARS
        || text.lines().take(MILESTONE_COLLAPSE_LINES + 1).count() > MILESTONE_COLLAPSE_LINES
}

pub(super) fn milestone_toggle_button(
    id: impl Into<ElementId>,
    expanded: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    colors: &ThemeColors,
) -> AnyElement {
    h_flex()
        .id(id)
        .flex_none()
        .px(px(6.))
        .h(px(16.))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(|s| s.bg(colors.ghost_element_hover))
        .on_click(on_click)
        .child(
            Label::new(if expanded {
                t!("chat-milestone-collapse")
            } else {
                t!("chat-milestone-expand")
            })
            .size(LabelSize::XSmall)
            .color(Color::Muted),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_milestone_card(
    key: &str,
    time_label: Option<String>,
    raw_text: &str,
    blocks: Option<&[markdown::Node]>,
    expanded: bool,
    toggle_button: Option<AnyElement>,
    copy_button: Option<AnyElement>,
    selection: &Entity<TextSelection>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let rail = v_flex()
        .w(px(16.))
        .flex_none()
        .items_center()
        .pt(px(10.))
        .gap(px(4.))
        .child(
            div()
                .size(px(6.))
                .rounded_full()
                .bg(colors.gold().opacity(0.88)),
        )
        .child(
            div()
                .w(px(1.))
                .flex_1()
                .min_h(px(10.))
                .bg(colors.border_variant.opacity(0.55)),
        );
    let header = h_flex()
        .w_full()
        .min_w(px(0.))
        .min_h(px(16.))
        .gap(px(6.))
        .when_some(time_label, |row, time| {
            row.child(
                Label::new(time)
                    .size(LabelSize::XSmall)
                    .color(Color::Placeholder),
            )
        })
        .child(
            Label::new(t!("chat-milestone-label"))
                .size(LabelSize::XSmall)
                .color(Color::Muted),
        )
        .child(div().flex_1())
        .children(toggle_button)
        .children(copy_button);
    let show_full = !is_long_milestone(raw_text) || expanded;
    let body = if show_full && let Some(nodes) = blocks {
        markdown::render(&format!("{key}:md"), nodes, selection, window, cx)
    } else {
        div()
            .w_full()
            .min_w(px(0.))
            .overflow_hidden()
            .text_size(LabelSize::Small.pixels())
            .line_height(LabelSize::Small.line_height())
            .text_color(colors.text)
            .child(clamped_text(
                raw_text.trim().to_string(),
                MILESTONE_COLLAPSE_LINES,
            ))
            .into_any_element()
    };
    let card = v_flex()
        .flex_1()
        .min_w(px(0.))
        .px(px(12.))
        .py(px(7.))
        .gap(px(4.))
        .map(|view| {
            if colors.is_wallpaper_mode() {
                colors.wallpaper_block(view)
            } else {
                view.rounded(px(10.))
                    .border_1()
                    .border_color(colors.border_variant.opacity(0.7))
                    .bg(colors.element_background.opacity(0.55))
            }
        })
        .child(header)
        .child(body);
    div()
        .flex()
        .flex_row()
        .w_full()
        .min_w(px(0.))
        .gap(px(6.))
        .child(rail)
        .child(card)
        .into_any_element()
}
