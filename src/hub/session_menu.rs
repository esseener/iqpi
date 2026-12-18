//! [INPUT]: 鼠标位置、会话行、活动任务、原生微信镜像标记和侧栏分区状态。
//! [OUTPUT]: 会话和分组复用整理菜单。仅单条会话允许改名、归档、关闭和删除；微信专用标签只保留定位文件与关闭标签。
//! [POS]: 整理只写 iqpi。关闭和删除复用原来的确认，外部文件由系统定位。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use sidebar::{Change, Lane};

pub(super) enum MenuPage {
    Main,
    Snooze,
    Group(Entity<TextInput>),
}

#[derive(Clone)]
enum Item {
    Change(Change),
    Rename,
    Snooze,
    Group,
    Back,
    Reveal,
    Close,
    Delete,
}

impl HubView {
    pub(super) fn open_session_menu(
        &mut self,
        row: SessionRow,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_menus(cx);
        let batch = if self.selection.contains(&row) {
            let selected = self.selected_sessions(cx);
            if selected.len() > 1 {
                selected
            } else {
                Vec::new()
            }
        } else {
            self.selection.clear();
            Vec::new()
        };
        self.session_menu = Some(SessionMenu {
            row,
            batch,
            position,
            page: MenuPage::Main,
        });
        cx.notify();
    }

    pub(super) fn session_menu_step_back(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if matches!(
            self.session_menu.as_ref().map(|m| &m.page),
            Some(MenuPage::Group(_) | MenuPage::Snooze)
        ) {
            self.session_menu_action(Item::Back, window, cx);
            true
        } else {
            false
        }
    }

    fn session_menu_action(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut menu) = self.session_menu.take() else {
            return;
        };
        if matches!(menu.page, MenuPage::Group(_)) {
            self.focus_active_chat = true;
        }
        cx.notify();
        match item {
            Item::Change(change) if !menu.batch.is_empty() => {
                self.organize_selection(&menu.batch, change, cx)
            }
            Item::Change(change) => self.organize(&menu.row, change, cx),
            Item::Rename => self.start_rename(menu.row, window, cx),
            Item::Snooze | Item::Group | Item::Back => {
                menu.page = match item {
                    Item::Snooze => MenuPage::Snooze,
                    Item::Group => {
                        let text =
                            cx.new(|cx| TextInput::single_line(t!("sidebar-group-name"), cx));
                        window.focus(&text.read(cx).focus_handle(cx));
                        self.focus_active_chat = false;
                        MenuPage::Group(text)
                    }
                    _ => MenuPage::Main,
                };
                self.session_menu = Some(menu);
            }
            Item::Reveal => {
                if let Some(file) = &menu.row.file {
                    platform::reveal_in_file_manager(file);
                }
            }
            Item::Close => {
                if let Some(view) = menu.row.open_chat {
                    self.confirm_close(view, window, cx);
                }
            }
            Item::Delete => {
                let running = menu
                    .row
                    .open_chat
                    .as_ref()
                    .is_some_and(|chat| chat.read(cx).is_running());
                self.confirm_delete(menu.row, running, window, cx);
            }
        }
    }

    fn set_group(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(SessionMenu {
            page: MenuPage::Group(text),
            ..
        }) = &self.session_menu
        {
            let name = sidebar::group_name(&text.read(cx).text());
            if !name.is_empty() {
                self.session_menu_action(Item::Change(Change::Group(name)), window, cx);
            }
        }
    }

    pub(super) fn render_session_menu(
        &self,
        menu: &SessionMenu,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let row = &menu.row;
        let lane = row.mark.lane;
        let batch = !menu.batch.is_empty();
        let targets = if batch {
            menu.batch.as_slice()
        } else {
            std::slice::from_ref(row)
        };
        let allowed = |change: Change| {
            targets.iter().all(|r| {
                r.open_chat
                    .as_ref()
                    .is_none_or(|view| change.allowed(view.read(cx).session_activity()))
            })
        };
        let running = !allowed(Change::Move(Lane::Settled));
        let unread = targets.iter().any(|r| r.mark.unread);
        let has_file = row.file.is_some();
        let mut choices = Vec::<AnyElement>::new();
        let rule = || {
            div()
                .h(px(1.))
                .my(px(4.))
                .bg(colors.border_variant)
                .into_any_element()
        };
        let item = |id: &str, icon: IconName, label: String, action: Item, enabled: bool| {
            let color = if matches!(action, Item::Delete) {
                Color::Error
            } else {
                Color::Default
            };
            h_flex()
                .id(ElementId::Name(format!("session-menu-{id}").into()))
                .h(px(28.))
                .flex_none()
                .min_w(px(0.))
                .px(px(8.))
                .gap(px(9.))
                .rounded(px(7.))
                .when(enabled, |item| {
                    item.cursor_pointer()
                        .hover(|s| s.bg(colors.ghost_element_hover))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.session_menu_action(action.clone(), window, cx)
                        }))
                })
                .when(!enabled, |item| item.opacity(0.45))
                .child(Icon::new(icon).size(IconSize::XSmall).color(color))
                .child(
                    div().min_w(px(0.)).flex_1().child(
                        Label::new(label)
                            .size(LabelSize::Small)
                            .color(color)
                            .truncate(),
                    ),
                )
                .into_any_element()
        };
        let change = |id: &str, icon, label, action, enabled| {
            item(id, icon, label, Item::Change(action), enabled)
        };
        if !matches!(menu.page, MenuPage::Main) {
            choices.push(item(
                "back",
                IconName::Rewind,
                t!("sidebar-back"),
                Item::Back,
                true,
            ));
            choices.push(rule());
        }
        let mirror = !batch
            && (row
                .open_chat
                .as_ref()
                .is_some_and(|view| view.read(cx).is_weixin_bridge_tab())
                || row
                    .file
                    .as_deref()
                    .is_some_and(crate::weixin_bridge::is_bridge_session_path));
        match &menu.page {
            MenuPage::Main => {
                if mirror {
                    if has_file {
                        choices.push(item(
                            "reveal",
                            IconName::FolderOpen,
                            t!("sidebar-reveal"),
                            Item::Reveal,
                            true,
                        ));
                    }
                    if row.open_chat.is_some() {
                        choices.push(item(
                            "close",
                            IconName::Close,
                            t!("hub-close-session"),
                            Item::Close,
                            true,
                        ));
                    }
                } else {
                    if lane != Lane::Archived {
                        if batch {
                            choices.push(
                                div()
                                    .px(px(8.))
                                    .py(px(4.))
                                    .child(
                                        Label::new(t!(
                                            "sidebar-selected",
                                            count = menu.batch.len().to_string()
                                        ))
                                        .size(LabelSize::XSmall)
                                        .color(Color::Muted),
                                    )
                                    .into_any_element(),
                            );
                        } else {
                            choices.push(item(
                                "rename",
                                IconName::Pencil,
                                t!("hub-rename"),
                                Item::Rename,
                                true,
                            ));
                        }
                        if has_file {
                            let pinned = targets.iter().all(|r| r.mark.lane == Lane::Pinned);
                            choices.push(change(
                                "pin",
                                IconName::Pin,
                                if pinned {
                                    t!("sidebar-unpin")
                                } else {
                                    t!("sidebar-pin")
                                },
                                Change::Move(if pinned { Lane::Active } else { Lane::Pinned }),
                                true,
                            ));
                            choices.push(change(
                                "read",
                                if unread {
                                    IconName::Eye
                                } else {
                                    IconName::EyeOff
                                },
                                if unread {
                                    t!("sidebar-mark-read")
                                } else {
                                    t!("sidebar-mark-unread")
                                },
                                Change::Read(unread),
                                true,
                            ));
                            choices.push(item(
                                "group",
                                IconName::Folder,
                                t!("sidebar-group"),
                                Item::Group,
                                true,
                            ));
                            choices.push(rule());
                            if targets
                                .iter()
                                .any(|r| matches!(r.mark.lane, Lane::Snoozed | Lane::Settled))
                            {
                                choices.push(change(
                                    "resume",
                                    IconName::Restore,
                                    if lane == Lane::Snoozed {
                                        t!("sidebar-wake")
                                    } else {
                                        t!("sidebar-reopen")
                                    },
                                    Change::Move(Lane::Active),
                                    true,
                                ));
                            }
                            if !targets
                                .iter()
                                .all(|r| matches!(r.mark.lane, Lane::Snoozed | Lane::Settled))
                            {
                                choices.push(change(
                                    "settle",
                                    IconName::Check,
                                    t!("sidebar-settle"),
                                    Change::Move(Lane::Settled),
                                    !running,
                                ));
                                choices.push(item(
                                    "later",
                                    IconName::Clock,
                                    t!("sidebar-later"),
                                    Item::Snooze,
                                    allowed(Change::Snooze(1)),
                                ));
                            }
                            if !batch {
                                choices.push(change(
                                    "archive",
                                    IconName::Archive,
                                    t!("sidebar-archive"),
                                    Change::Move(Lane::Archived),
                                    !running,
                                ));
                            }
                        }
                    } else {
                        choices.push(change(
                            "restore",
                            IconName::Restore,
                            t!("sidebar-restore"),
                            Change::Move(Lane::Active),
                            true,
                        ));
                    }
                    if has_file && !batch {
                        choices.push(item(
                            "reveal",
                            IconName::FolderOpen,
                            t!("sidebar-reveal"),
                            Item::Reveal,
                            true,
                        ));
                    }
                    if row.open_chat.is_some() && !batch {
                        choices.push(item(
                            "close",
                            IconName::Close,
                            t!("hub-close-session"),
                            Item::Close,
                            true,
                        ));
                    }
                    if has_file && !batch {
                        choices.push(rule());
                        choices.push(item(
                            "delete",
                            IconName::Trash,
                            t!("hub-delete-menu"),
                            Item::Delete,
                            !running,
                        ));
                    }
                }
            }
            MenuPage::Snooze => {
                for (hours, text) in [
                    (1, t!("sidebar-hour")),
                    (4, t!("sidebar-four-hours")),
                    (24, t!("sidebar-day")),
                    (168, t!("sidebar-week")),
                ] {
                    choices.push(change(
                        &format!("snooze-{hours}"),
                        IconName::Clock,
                        text,
                        Change::Snooze(hours * 3600),
                        true,
                    ));
                }
            }
            MenuPage::Group(input) => {
                choices.push(
                    h_flex()
                        .key_context(RENAME_CONTEXT)
                        .min_w(px(0.))
                        .flex_none()
                        .px(px(7.))
                        .py(px(4.))
                        .gap(px(5.))
                        .on_action(
                            cx.listener(|this, _: &crate::chat::Submit, w, cx| {
                                this.set_group(w, cx)
                            }),
                        )
                        .on_action(cx.listener(|this, _: &CancelRename, w, cx| {
                            this.session_menu_action(Item::Back, w, cx)
                        }))
                        .child(div().flex_1().min_w(px(0.)).child(input.clone()))
                        .child(
                            IconButton::new("create-group", IconName::Plus)
                                .size(ButtonSize::Compact)
                                .tooltip(Tooltip::text(t!("sidebar-create-group")))
                                .on_click(cx.listener(|this, _, w, cx| this.set_group(w, cx))),
                        )
                        .into_any_element(),
                );
                if targets.iter().any(|r| !r.mark.group.is_empty()) {
                    choices.push(change(
                        "ungroup",
                        IconName::Close,
                        t!("sidebar-ungroup"),
                        Change::Group(String::new()),
                        true,
                    ));
                }
                if let Some(project) = self.workspaces.iter().find(|e| e.path == row.workspace) {
                    for (index, group) in self.sidebar.groups(project).into_iter().enumerate() {
                        let active = targets.iter().all(|r| r.mark.group == group);
                        choices.push(change(
                            &format!("group-{index}"),
                            if active {
                                IconName::Check
                            } else {
                                IconName::Folder
                            },
                            group.clone(),
                            Change::Group(group),
                            !active,
                        ));
                    }
                }
            }
        }
        deferred(
            anchored()
                .position(menu.position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    colors
                        .popup_with_radius(v_flex(), 14.)
                        .id("session-menu")
                        .w(px(208.))
                        .max_h(gpui::relative(0.86))
                        .p(px(5.))
                        .overflow_y_scroll()
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                            if let Some(menu) = this.session_menu.take()
                                && let MenuPage::Group(ref text) = menu.page
                                && text.read(cx).focus_handle(cx).is_focused(window)
                            {
                                this.focus_active_chat = true;
                            }
                            cx.notify();
                        }))
                        .children(choices),
                ),
        )
        .with_priority(2)
        .into_any_element()
    }
}
