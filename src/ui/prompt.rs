//! [INPUT]: GPUI 提示级别、标题、说明、带角色的选项和窗口焦点。
//! [OUTPUT]: 在窗口顶层显示主题确认框。标明按键优先级，按原始下标应答。
//! [POS]: 主入口统一注册。GPUI 归还焦点，业务模块自行复核执行条件。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{
    App, Bounds, Context, EventEmitter, FocusHandle, Focusable, FontWeight, KeyDownEvent,
    PromptButton, PromptHandle, PromptLevel, PromptResponse, RenderablePromptHandle, ScrollHandle,
    SharedString, Window, canvas, div, fill, point, px, size,
};

use super::foil::Foil;
use super::prelude::*;

const KEY_CONTEXT: &str = "Confirmation";

pub(crate) fn is_active(stack: &[gpui::KeyContext]) -> bool {
    stack.iter().any(|context| context.contains(KEY_CONTEXT))
}

/// 菜单延迟绘制时，弹层的按键路径仍可能包含 Hub。只放行弹层按键和退出动作。
pub(crate) fn accepts_key(key: &gpui::Keystroke) -> bool {
    let mods = key.modifiers;
    match key.key.as_str() {
        "q" if mods.secondary() => true,
        "f4" if cfg!(target_os = "windows") && mods.alt => true,
        "escape" => true,
        "tab" | "left" | "right" | "up" | "down" | "pageup" | "pagedown" | "home" | "end"
        | "enter" | "space" => !mods.control && !mods.alt && !mods.platform,
        _ => false,
    }
}

pub(crate) fn confirm_actions(accept: String) -> [PromptButton; 2] {
    [
        PromptButton::ok(accept),
        PromptButton::cancel(t!("hub-cancel")),
    ]
}

pub(crate) fn render_prompt(
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    actions: &[PromptButton],
    handle: PromptHandle,
    window: &mut Window,
    cx: &mut App,
) -> RenderablePromptHandle {
    let view = cx.new(|cx| Confirmation {
        level,
        title: message.to_owned().into(),
        detail: detail
            .filter(|s| !s.is_empty())
            .map(|s| s.to_owned().into()),
        actions: ordered_actions(actions),
        selected: 0,
        scroll: ScrollHandle::new(),
        focus: cx.focus_handle(),
    });
    handle.with_view(view, window, cx)
}

// 取消始终排在最前。调用方对“确认”的约定有 0 和 1 两种，回传时保留原下标。
fn ordered_actions(actions: &[PromptButton]) -> Vec<(usize, PromptButton)> {
    let mut ordered: Vec<_> = actions.iter().cloned().enumerate().collect();
    if !actions
        .iter()
        .any(|action| matches!(action, PromptButton::Cancel(_)))
    {
        ordered.push((actions.len(), PromptButton::cancel(t!("hub-cancel"))));
    }
    ordered.sort_by_key(|(_, action)| match action {
        PromptButton::Cancel(_) => 0,
        PromptButton::Other(_) => 1,
        PromptButton::Ok(_) => 2,
    });
    ordered
}

struct Confirmation {
    level: PromptLevel,
    title: SharedString,
    detail: Option<SharedString>,
    actions: Vec<(usize, PromptButton)>,
    selected: usize,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl Focusable for Confirmation {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<PromptResponse> for Confirmation {}

impl Confirmation {
    fn choose(&self, position: usize, cx: &mut Context<Self>) {
        cx.emit(PromptResponse(self.actions[position].0));
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.prevent_default();
        cx.stop_propagation();
        let mods = event.keystroke.modifiers;
        let count = self.actions.len();
        let key = event.keystroke.key.as_str();
        match key {
            "escape" => self.choose(0, cx),
            _ if mods.platform || mods.alt || mods.control => return,
            "enter" | "space" if !event.is_held && !mods.shift => self.choose(self.selected, cx),
            "left" | "right" | "tab" if !event.is_held => {
                let backward = key == "left" || (key == "tab" && mods.shift);
                self.selected = (self.selected + if backward { count - 1 } else { 1 }) % count;
            }
            "pageup" | "pagedown" | "up" | "down" | "home" | "end" => {
                let mut offset = self.scroll.offset();
                let page = (self.scroll.bounds().size.height - px(20.)).max(px(20.));
                let bottom = -self.scroll.max_offset().height;
                offset.y = match key {
                    "home" => px(0.),
                    "end" => bottom,
                    "pageup" => offset.y + page,
                    "pagedown" => offset.y - page,
                    "up" => offset.y + px(20.),
                    _ => offset.y - px(20.),
                }
                .clamp(bottom, px(0.));
                self.scroll.set_offset(offset);
            }
            _ => return,
        }
        cx.notify();
    }

    // 长路径和命令只滚动说明，保留问题与操作。滚动标记不参与命中测试。
    fn detail(&self, text: SharedString, height: gpui::Pixels) -> impl IntoElement + use<> {
        let lines = ((height - px(212.)) / LabelSize::Default.line_height())
            .floor()
            .clamp(3., 20.);
        let scroll = self.scroll.clone();
        div()
            .relative()
            .min_h(px(0.))
            .child(
                div()
                    .id("prompt-detail")
                    .max_h(LabelSize::Default.line_height() * lines)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .pr(px(8.))
                    .child(Label::new(text).color(Color::Muted)),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let hidden = scroll.max_offset().height;
                        if hidden < px(1.) {
                            return;
                        }
                        let height = bounds.size.height;
                        let thumb = (height * (height / (height + hidden)))
                            .max(px(20.))
                            .min(height);
                        let fraction = (-scroll.offset().y / hidden).clamp(0., 1.);
                        let top = bounds.top() + (height - thumb) * fraction;
                        let rect = Bounds::new(point(bounds.left(), top), size(px(3.), thumb));
                        window.paint_quad(
                            fill(rect, cx.theme().colors.text.opacity(0.38)).corner_radii(px(1.5)),
                        );
                    },
                )
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(px(3.)),
            )
    }

    fn button(
        &self,
        pos: usize,
        action: &PromptButton,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = &cx.theme().colors;
        let foil = Foil::on(colors);
        let primary = matches!(action, PromptButton::Ok(_));
        let destructive = primary && self.level == PromptLevel::Critical;
        let ink = if primary && !destructive {
            Color::Brand
        } else {
            Color::Default
        };
        let radius = 10.;
        let selected = pos == self.selected;
        let (base, hover, active) = if destructive {
            (
                colors.error.opacity(0.12),
                colors.error.opacity(0.20),
                colors.error.opacity(0.28),
            )
        } else {
            (
                colors.element_background,
                colors.element_hover,
                colors.element_active,
            )
        };
        h_flex()
            .id(("prompt-action", pos))
            .relative()
            .flex_none()
            .justify_center()
            .min_w(px(80.))
            .h(px(36.))
            .px(px(14.))
            .gap(px(6.))
            .rounded(px(radius))
            .border_1()
            .border_color(if destructive {
                colors.error.opacity(if selected { 0.95 } else { 0.30 })
            } else {
                gpui::transparent_black()
            })
            .bg(base)
            .hover(move |style| style.bg(hover))
            .active(move |style| style.bg(active))
            .when(primary && !destructive, |button| {
                button.child(foil.fill(radius - 1.).opacity(0.12))
            })
            .when(!destructive && (selected || primary), |button| {
                button.child(foil.rim(radius).opacity(if selected { 0.88 } else { 0.30 }))
            })
            .when(destructive, |button| {
                button.child(
                    Icon::new(IconName::Trash)
                        .size(IconSize::Small)
                        .color(Color::Error),
                )
            })
            .child(
                Label::new(action.label().clone())
                    .weight(FontWeight::MEDIUM)
                    .color(ink),
            )
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.choose(pos, cx);
            }))
    }
}

impl Render for Confirmation {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 后台会话也能请求输入焦点。确认结束前，按键只交给弹层。
        window.focus(&self.focus);
        let colors = &cx.theme().colors;
        let viewport = window.viewport_size();
        let wide = self.actions.len() > 2
            || self
                .detail
                .as_ref()
                .is_some_and(|s| s.contains('\n') || s.len() > 160);
        let width = px(if wide { 536. } else { 400. }).min(viewport.width - px(32.));
        let content = h_flex()
            .items_start()
            .w_full()
            .min_h(px(0.))
            .gap(px(12.))
            .child(assistant_avatar(32., cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .min_h(px(0.))
                    .pt(px(4.))
                    .gap(px(8.))
                    .child(
                        Label::new(self.title.clone())
                            .size(LabelSize::Large)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .when_some(self.detail.clone(), |body, detail| {
                        body.child(self.detail(detail, viewport.height))
                    }),
            );
        let actions = h_flex()
            .w_full()
            .flex_none()
            .flex_wrap()
            .justify_end()
            .gap(px(8.))
            .children(
                self.actions
                    .iter()
                    .enumerate()
                    .map(|(pos, (_, action))| self.button(pos, action, cx)),
            );
        let card = colors
            .popup_with_radius(v_flex(), 20.)
            .id("prompt-card")
            .occlude()
            .w(width)
            .max_h(viewport.height - px(32.))
            .p(px(20.))
            .gap(px(24.))
            .child(content)
            .child(actions);
        div()
            .id("window-prompt")
            .relative()
            .size_full()
            .occlude()
            .cursor_default()
            .font_family(crate::settings::Settings::get(cx).ui_font_family.clone())
            .text_color(colors.text)
            .track_focus(&self.focus)
            .key_context(KEY_CONTEXT)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(|this, _: &crate::Quit, _, cx| {
                cx.stop_propagation();
                this.choose(0, cx);
            }))
            .on_any_mouse_down(|_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("prompt-backdrop")
                    .absolute()
                    .inset_0()
                    .bg(gpui::black().opacity(if colors.is_wallpaper_mode() {
                        0.34
                    } else {
                        0.42
                    }))
                    .on_click(cx.listener(|this, _, _, cx| this.choose(0, cx))),
            )
            .child(card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_takes_escape_even_when_rendered_above_a_menu() {
        let mut stack = vec![gpui::KeyContext::parse("Hub").unwrap()];
        assert!(!is_active(&stack));
        stack.push(gpui::KeyContext::parse(KEY_CONTEXT).unwrap());
        assert!(is_active(&stack));
    }

    #[test]
    fn modal_blocks_underlying_window_shortcuts_but_keeps_navigation() {
        let accepts = |key: &str| accepts_key(&gpui::Keystroke::parse(key).unwrap());
        for key in ["ctrl-b", "ctrl-w", "ctrl-n", "ctrl-enter", "f11", "a"] {
            assert!(!accepts(key), "{key}");
        }
        for key in [
            "escape",
            "enter",
            "space",
            "tab",
            "shift-tab",
            "left",
            "end",
        ] {
            assert!(accepts(key), "{key}");
        }
        assert!(accepts(&crate::keys::binding("cmd-q")));
    }

    #[test]
    fn untyped_prompts_never_default_to_a_callers_action() {
        let input = [PromptButton::new("Delete")];
        let ordered = ordered_actions(&input);
        assert!(matches!(ordered[0].1, PromptButton::Cancel(_)));
        assert_eq!(ordered[0].0, input.len());
        assert_eq!(ordered[1], (0, input[0].clone()));
    }

    #[test]
    fn cancel_is_first_without_changing_the_replied_index() {
        for (input, expected) in [
            (
                vec![PromptButton::ok("删除"), PromptButton::cancel("取消")],
                vec![1, 0],
            ),
            (
                vec![PromptButton::cancel("返回"), PromptButton::ok("确认执行")],
                vec![0, 1],
            ),
            (
                vec![
                    PromptButton::new("状态"),
                    PromptButton::ok("打开终端"),
                    PromptButton::cancel("关闭"),
                ],
                vec![2, 0, 1],
            ),
        ] {
            let ordered = ordered_actions(&input);
            assert!(matches!(ordered[0].1, PromptButton::Cancel(_)));
            assert_eq!(
                ordered.iter().map(|item| item.0).collect::<Vec<_>>(),
                expected
            );
            for (index, action) in ordered {
                assert_eq!(input[index], action);
            }
        }
    }
}
