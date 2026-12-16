//! [INPUT]: TextSelection 的选区、右键菜单锚点与目标输出文本块。
//! [OUTPUT]: 在输出区绘制与输入框同款磨砂风格的只读右键菜单（复制、复制整段、全选）。
//! [POS]: 由 ChatView 渲染在消息列表顶层，复用 TextSelection 实现非破坏式复制与全选。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, MouseButton, Window, anchored, deferred, div, px};

use super::{ChatView, SelectAllBlock};
use crate::ui::prelude::*;

#[derive(Clone, Copy)]
enum SelectionCommand {
    CopySelection,
    CopyBlock,
    SelectAll,
}

impl ChatView {
    pub(super) fn select_all_block(
        &mut self,
        _: &SelectAllBlock,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selection.update(cx, |selection, cx| {
            selection.select_all_active(cx);
        });
    }

    pub(super) fn render_selection_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let selection = self.selection.read(cx);
        let menu = selection.menu()?.clone();
        let selected = selection.selected_text();
        let can_copy_selection = selected.is_some();
        let can_copy_block = !menu.text.is_empty();
        let colors = cx.theme().colors.clone();
        let block_key = menu.key.clone();
        let block_text = menu.text.clone();

        let row = |cmd: SelectionCommand,
                   title: String,
                   keys: Option<&str>,
                   enabled: bool,
                   cx: &mut Context<Self>| {
            let selected = selected.clone();
            let block_key = block_key.clone();
            let block_text = block_text.clone();
            let hover_bg = colors.element_hover;
            h_flex()
                .id(("output-menu-cmd", cmd as usize))
                .h(px(30.))
                .px(px(10.))
                .gap(px(12.))
                .rounded(px(6.))
                .when(!enabled, |item| item.opacity(0.4))
                .when(enabled, |item| {
                    item.cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            match cmd {
                                SelectionCommand::CopySelection => {
                                    if let Some(text) = &selected {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            text.clone(),
                                        ));
                                    }
                                    this.selection.update(cx, |sel, cx| {
                                        sel.close_menu(cx);
                                    });
                                }
                                SelectionCommand::CopyBlock => {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        block_text.to_string(),
                                    ));
                                    this.selection.update(cx, |sel, cx| {
                                        sel.close_menu(cx);
                                    });
                                }
                                SelectionCommand::SelectAll => {
                                    let focus = this.selection.update(cx, |sel, cx| {
                                        sel.select_block(block_key.clone(), block_text.clone(), cx)
                                    });
                                    window.focus(&focus);
                                }
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }))
                })
                .child(Label::new(title).size(LabelSize::Small))
                .child(div().flex_1())
                .when_some(keys, |row, keys| {
                    row.child(
                        Label::new(crate::keys::label(keys))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                })
        };

        let separator = div()
            .mx(px(8.))
            .my(px(4.))
            .h(px(1.))
            .bg(colors.border_variant);

        let popup = colors
            .popup_block(v_flex())
            .id("output-selection-menu")
            .w(px(204.))
            .p(px(4.))
            .occlude()
            .cursor_default()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.selection.update(cx, |sel, cx| {
                    sel.close_menu(cx);
                });
            }))
            .child(row(
                SelectionCommand::CopySelection,
                t!("menu-copy"),
                Some("⌘C"),
                can_copy_selection,
                cx,
            ))
            .child(row(
                SelectionCommand::CopyBlock,
                t!("menu-copy-block"),
                None,
                can_copy_block,
                cx,
            ))
            .child(separator)
            .child(row(
                SelectionCommand::SelectAll,
                t!("menu-select-all"),
                Some("⌘A"),
                can_copy_block,
                cx,
            ));

        Some(
            deferred(
                anchored()
                    .anchor(gpui::Corner::TopLeft)
                    .position(menu.position)
                    .snap_to_window_with_margin(px(8.))
                    .child(popup),
            )
            .with_priority(3)
            .into_any_element(),
        )
    }
}
