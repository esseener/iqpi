//! [INPUT]: 输入焦点、光标位置、选区、撤销栈和主题弹层。
//! [OUTPUT]: 显示编辑菜单。右键不覆盖选区，密码框禁用复制和剪切。
//! [POS]: 直接调用输入框的编辑动作，不读取剪贴板来判断菜单状态。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use crate::ui::{Color, Label, LabelSize, h_flex, v_flex};
use gpui::{AnyElement, anchored, deferred};

#[derive(Clone, Copy)]
enum Command {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl TextInput {
    pub(crate) fn open_edit_menu(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        window.focus(&self.focus_handle);
        self.is_selecting = false;
        if self.selected_range.is_empty() && !self.composing() {
            let offset = self.index_for_mouse_position(event.position);
            self.select_range(offset..offset, false);
        }
        self.hovered_chip = None;
        self.menu_position = Some(event.position);
        cx.notify();
    }

    pub(super) fn close_edit_menu(
        &mut self,
        _: &CloseEditMenu,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu_position.take().is_some() {
            cx.stop_propagation();
            cx.notify();
        } else {
            cx.propagate();
        }
    }

    pub(super) fn render_edit_menu(
        &self,
        position: Point<Pixels>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let colors = &cx.theme().colors;
        let can_copy = !self.masked && !self.selected_range.is_empty();
        let row = |cmd: Command, title: String, keys: &str, enabled: bool| {
            h_flex()
                .id(("edit-command", cmd as usize))
                .h(px(30.))
                .px(px(10.))
                .gap(px(12.))
                .rounded(px(6.))
                .when(!enabled, |item| item.opacity(0.4))
                .when(enabled, |item| {
                    item.cursor_pointer()
                        .hover(|s| s.bg(colors.element_hover))
                        .on_click(cx.listener(move |input, _, window, cx| {
                            window.focus(&input.focus_handle);
                            input.menu_position = None;
                            match cmd {
                                Command::Undo => input.undo(&Undo, window, cx),
                                Command::Redo => input.redo(&Redo, window, cx),
                                Command::Cut => input.cut(&Cut, window, cx),
                                Command::Copy => input.copy(&Copy, window, cx),
                                Command::Paste => input.paste(&Paste, window, cx),
                                Command::SelectAll => input.select_all(&SelectAll, window, cx),
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }))
                })
                .child(Label::new(title).size(LabelSize::Small))
                .child(div().flex_1())
                .child(
                    Label::new(crate::keys::label(keys))
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                )
        };
        let line = || {
            div()
                .mx(px(8.))
                .my(px(4.))
                .h(px(1.))
                .bg(colors.border_variant)
        };
        let menu = colors
            .popup_block(v_flex())
            .id("edit-menu")
            .w(px(204.))
            .p(px(4.))
            .occlude()
            .cursor_default()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|input, _, _, cx| {
                input.menu_position = None;
                cx.notify();
            }))
            .child(row(
                Command::Undo,
                t!("menu-undo"),
                "⌘Z",
                !self.undo_stack.is_empty(),
            ))
            .child(row(
                Command::Redo,
                t!("menu-redo"),
                "⌘⇧Z",
                !self.redo_stack.is_empty(),
            ))
            .child(line())
            .child(row(Command::Cut, t!("menu-cut"), "⌘X", can_copy))
            .child(row(Command::Copy, t!("menu-copy"), "⌘C", can_copy))
            .child(row(Command::Paste, t!("menu-paste"), "⌘V", true))
            .child(line())
            .child(row(
                Command::SelectAll,
                t!("menu-select-all"),
                "⌘A",
                !self.content.is_empty(),
            ));
        deferred(
            anchored()
                .anchor(gpui::Corner::BottomLeft)
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(menu),
        )
        .with_priority(3)
        .into_any_element()
    }
}
