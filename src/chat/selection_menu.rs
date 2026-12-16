//! [INPUT]: TextSelection 的选区、右键菜单锚点、命中的链接与目标输出文本块。
//! [OUTPUT]: 在输出区绘制同款磨砂风格的只读右键菜单（打开/复制/定位链接、复制、复制整段、全选）。
//! [POS]: 由 ChatView 渲染在消息列表顶层，复用 TextSelection 实现非破坏式复制、全选与链接动作。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::Path;

use gpui::{AnyElement, Context, MouseButton, SharedString, Window, anchored, deferred, div, px};

use super::{ChatView, SelectAllBlock};
use crate::selectable;
use crate::ui::prelude::*;
use crate::ui::toast;

#[derive(Clone, Copy)]
enum SelectionCommand {
    OpenLink,
    CopyLink,
    RevealLink,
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
        let link_base = selection.link_base().map(Path::to_path_buf);
        let link = menu.link.clone();
        let reveal_path = link
            .as_deref()
            .and_then(|url| selectable::resolve_file_link(url, link_base.as_deref()));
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
            let link = link.clone();
            let link_base = link_base.clone();
            let reveal_path = reveal_path.clone();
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
                                SelectionCommand::OpenLink => {
                                    if let Some(url) = &link {
                                        selectable::open_link(url, link_base.as_deref(), cx);
                                    }
                                    this.selection.update(cx, |sel, cx| {
                                        sel.close_menu(cx);
                                    });
                                }
                                SelectionCommand::CopyLink => {
                                    if let Some(url) = &link {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            url.to_string(),
                                        ));
                                        toast::success(t!("toast-link-copied"), cx);
                                    }
                                    this.selection.update(cx, |sel, cx| {
                                        sel.close_menu(cx);
                                    });
                                }
                                SelectionCommand::RevealLink => {
                                    if let Some(path) = &reveal_path {
                                        crate::platform::reveal_in_file_manager(path);
                                    }
                                    this.selection.update(cx, |sel, cx| {
                                        sel.close_menu(cx);
                                    });
                                }
                                SelectionCommand::CopySelection => {
                                    if let Some(text) = &selected {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            text.clone(),
                                        ));
                                        toast::success(t!("toast-copied"), cx);
                                    }
                                    this.selection.update(cx, |sel, cx| {
                                        sel.close_menu(cx);
                                    });
                                }
                                SelectionCommand::CopyBlock => {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        block_text.to_string(),
                                    ));
                                    toast::success(t!("toast-copied"), cx);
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

        let separator = || {
            div()
                .mx(px(8.))
                .my(px(4.))
                .h(px(1.))
                .bg(colors.border_variant)
        };

        let mut popup = colors
            .popup_block(v_flex())
            .id("output-selection-menu")
            .w(px(216.))
            .p(px(4.))
            .occlude()
            .cursor_default()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.selection.update(cx, |sel, cx| {
                    sel.close_menu(cx);
                });
            }));

        if let Some(url) = &menu.link {
            let _: &SharedString = url;
            popup = popup
                .child(row(
                    SelectionCommand::OpenLink,
                    t!("menu-open-link"),
                    None,
                    true,
                    cx,
                ))
                .child(row(
                    SelectionCommand::CopyLink,
                    t!("menu-copy-link"),
                    None,
                    true,
                    cx,
                ))
                .when(reveal_path.is_some(), |menu| {
                    menu.child(row(
                        SelectionCommand::RevealLink,
                        t!("menu-reveal-in-folder"),
                        None,
                        true,
                        cx,
                    ))
                })
                .child(separator());
        }

        let popup = popup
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
            .child(separator())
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
