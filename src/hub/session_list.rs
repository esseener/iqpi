//! [INPUT]: 项目会话索引、活动 Pi 视图、分区偏好和外部拖入的文件。
//! [OUTPUT]: 生成分组行、组内新建、状态标记、多选与重排目标和加载更多入口。微信专用标签不可重排或拖放。
//! [POS]: 只构造当前展开的行。点击与拖入都通过 HubView 的会话占用检查。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use sidebar::Lane;

impl SessionRow {
    pub(super) fn section(&self) -> Lane {
        self.mark.section(self.activity)
    }

    fn badge(&self) -> Option<String> {
        match self.activity {
            SessionActivity::Waiting => Some(t!("sidebar-waiting")),
            SessionActivity::Working => Some(t!("titlebar-working")),
            SessionActivity::Terminal => Some(t!("sidebar-terminal")),
            SessionActivity::Failed => Some(t!("log-failed")),
            _ if self.mark.unread => Some(t!("sidebar-unread")),
            _ if self.mark.lane == Lane::Snoozed => {
                let minutes = self.mark.wake.saturating_sub(sidebar::now()).div_ceil(60);
                Some(t!("sidebar-minutes", count = minutes.to_string()))
            }
            _ => None,
        }
    }
}

#[derive(Clone)]
struct DraggedSession {
    file: PathBuf,
    project: PathBuf,
    title: SharedString,
}

impl Render for DraggedSession {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        cx.theme()
            .colors
            .popup_block(h_flex())
            .px(px(10.))
            .h(px(29.))
            .max_w(px(230.))
            .child(
                Label::new(self.title.clone())
                    .size(LabelSize::Small)
                    .truncate(),
            )
    }
}

impl HubView {
    /// 每个项目、分区和组各保留自己的空白编辑器。再次点击加号时回到该草稿。
    fn new_in_group(&mut self, project: &Path, lane: Lane, name: &str, cx: &mut Context<Self>) {
        let Some(draft) = sidebar::Mark::group_draft(lane, name) else {
            return;
        };
        let Some(entry) = self.entry_mut(project) else {
            return;
        };
        let existing = entry
            .chats
            .iter()
            .find(|open| open.group_draft.as_ref() == Some(&draft))
            .map(|open| open.view.clone());
        if let Some(view) = existing {
            self.activate(view, cx);
        } else {
            let Some(view) = self.start_chat_with(project, None, true, cx) else {
                return;
            };
            if let Some(open) = self
                .entry_mut(project)
                .and_then(|entry| entry.chats.iter_mut().find(|open| open.view == view))
            {
                open.group_draft = Some(draft);
            }
        }
        if self.sidebar.collapsed(project, lane, name) {
            self.sidebar.toggle(project, lane, name);
            self.save(cx);
        }
        cx.notify();
    }

    /// Session rows of a workspace in sidebar order: open chats that are not
    /// in the listing yet (new sessions), then the listing.
    pub(super) fn session_rows(&self, entry: &WorkspaceEntry, cx: &App) -> Vec<SessionRow> {
        let mut rows = Vec::with_capacity(entry.sessions.len() + entry.chats.len());
        let mut opened = HashMap::new();
        let listed: HashSet<_> = entry.sessions.iter().map(|s| s.path.as_path()).collect();
        for chat in &entry.chats {
            let view = chat.view.read(cx);
            if let Some(file) = view.session_file()
                && listed.contains(file)
            {
                opened.insert(file.to_owned(), chat.view.clone());
            } else {
                rows.push(SessionRow {
                    id: ElementId::from(("open-chat", chat.view.entity_id())),
                    title: view.title(),
                    open_chat: Some(chat.view.clone()),
                    workspace: entry.path.clone(),
                    file: view
                        .session_file()
                        .filter(|_| chat.group_draft.is_none())
                        .map(Path::to_path_buf),
                    age: None,
                    mark: chat
                        .group_draft
                        .clone()
                        .unwrap_or_else(|| self.sidebar.mark(view.session_file())),
                    activity: view.session_activity(),
                    badges: view.runtime_badges(),
                });
            }
        }
        for summary in &entry.sessions {
            let open = opened.remove(&summary.path);
            let title = open
                .as_ref()
                .map_or_else(|| summary.title.clone(), |view| view.read(cx).title());
            let activity = open
                .as_ref()
                .map(|view| view.read(cx).session_activity())
                .unwrap_or_default();
            let badges = open
                .as_ref()
                .map(|view| view.read(cx).runtime_badges())
                .unwrap_or_default();
            rows.push(SessionRow {
                id: ElementId::Path(summary.path.as_path().into()),
                title,
                open_chat: open,
                workspace: entry.path.clone(),
                file: Some(summary.path.clone()),
                age: Some(sessions::relative_age(summary.modified)),
                mark: self.sidebar.mark(Some(&summary.path)),
                activity,
                badges,
            });
        }
        rows.sort_by(|a, b| {
            let order = |r: &SessionRow| (r.section(), r.mark.group.is_empty());
            order(a)
                .cmp(&order(b))
                .then_with(|| a.mark.group.cmp(&b.mark.group))
                .then_with(|| {
                    a.mark
                        .order
                        .unwrap_or(usize::MAX)
                        .cmp(&b.mark.order.unwrap_or(usize::MAX))
                })
                .then_with(|| a.mark.wake.cmp(&b.mark.wake))
        });
        rows
    }

    pub(super) fn sidebar_rows(
        &self,
        index: usize,
        entry: &WorkspaceEntry,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let all = self.session_rows(entry, cx);
        let mut items = Vec::new();
        let sections = all.chunk_by(|a, b| a.section() == b.section());
        let compact = all.iter().all(|r| r.section() == Lane::Active);
        for rows in sections {
            let lane = rows[0].section();
            let collapsed = !compact && self.sidebar.collapsed(&entry.path, lane, "");
            if !compact {
                items.push(self.section_heading(index, rows, "", collapsed, cx));
            }
            for group in rows.chunk_by(|a, b| a.mark.group == b.mark.group) {
                let name = &group[0].mark.group;
                let group_closed =
                    !name.is_empty() && self.sidebar.collapsed(&entry.path, lane, name);
                if !collapsed && !name.is_empty() {
                    items.push(self.section_heading(index, group, name, group_closed, cx));
                }
                for row in group {
                    if self.visible_row(row, compact) {
                        items.push(self.render_session_row(row.clone(), narrow, cx));
                    }
                }
            }
        }
        if entry.more {
            items.push(
                Button::new(("older-sessions", index), t!("sidebar-more"))
                    .size(ButtonSize::Compact)
                    .loading(entry.refreshing)
                    .on_click(cx.listener({
                        let path = entry.path.clone();
                        move |this, _, _, cx| {
                            if let Some(project) = this.entry_mut(&path)
                                && !project.refreshing
                            {
                                project.limit =
                                    project.limit.saturating_add(SESSIONS_PER_WORKSPACE);
                                this.load_sessions(&path, cx);
                                cx.notify();
                            }
                        }
                    }))
                    .into_any_element(),
            );
        }
        items
    }

    fn section_heading(
        &self,
        index: usize,
        rows: &[SessionRow],
        group: &str,
        collapsed: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let lane = rows[0].section();
        let workspace = rows[0].workspace.clone();
        let name = group.to_owned();
        let text = if group.is_empty() {
            lane.title()
        } else {
            name.clone()
        };
        let colors = &cx.theme().colors;
        let alert = rows
            .iter()
            .any(|r| r.mark.unread || r.activity == SessionActivity::Waiting);
        let count = rows.len();
        let drop_workspace = workspace.clone();
        let drop_name = name.clone();
        let group_target = workspace.clone();
        let group_name = name.clone();
        let background = colors.ghost_element_hover;
        let id: SharedString = format!("section:{index}:{lane:?}:{name}").into();
        let count = Label::new(count.to_string())
            .size(LabelSize::XSmall)
            .color(Color::Placeholder);
        let end = if !group.is_empty() && matches!(lane, Lane::Active | Lane::Pinned) {
            let path = workspace.clone();
            let target = name.clone();
            let add = IconButton::new("group-new-chat", IconName::Plus)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::text(format!("{} · {name}", t!("hub-new-session"))))
                .on_click(
                    cx.listener(move |this, _, _, cx| this.new_in_group(&path, lane, &target, cx)),
                );
            h_flex()
                .relative()
                .flex_none()
                .child(
                    div()
                        .opacity(0.)
                        .group_hover(id.clone(), |s| s.opacity(1.))
                        .child(add),
                )
                .child(
                    h_flex()
                        .absolute()
                        .inset_0()
                        .justify_end()
                        .group_hover(id.clone(), |s| s.opacity(0.))
                        .child(count),
                )
                .into_any_element()
        } else {
            count.into_any_element()
        };
        h_flex()
            .id(ElementId::Name(id.clone()))
            .group(id)
            .h(px(25.))
            .px(px(6.))
            .when(!group.is_empty(), |header| header.pl(px(13.)))
            .gap(px(5.))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(move |s| s.bg(background))
            .child(
                Icon::new(if collapsed {
                    IconName::ChevronRight
                } else {
                    IconName::ChevronDown
                })
                .size(IconSize::XSmall)
                .color(Color::Muted),
            )
            .when(!group.is_empty(), |row| {
                row.child(
                    Icon::new(IconName::Folder)
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                )
            })
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(text.clone())
                        .size(LabelSize::XSmall)
                        .color(Color::Muted)
                        .truncate(),
                ),
            )
            .when(collapsed && alert, |row| {
                row.child(Indicator::dot(Color::Brand))
            })
            .child(end)
            .tooltip(Tooltip::text(text))
            .when(!group.is_empty() && lane != Lane::Archived, |heading| {
                heading.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.group_menu(&group_target, lane, &group_name, event.position, cx);
                    }),
                )
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selection.clear();
                this.sidebar.toggle(&workspace, lane, &name);
                this.save(cx);
                cx.notify();
            }))
            .when(
                matches!(lane, Lane::Active | Lane::Pinned | Lane::Settled),
                |heading| {
                    heading
                        .drag_over::<DraggedSession>(move |s, _, _, _| s.bg(background))
                        .on_drop(cx.listener(move |this, drag: &DraggedSession, _, cx| {
                            if drag.project == drop_workspace {
                                this.drop_session(drag, lane, &drop_name, None, cx)
                            }
                        }))
                },
            )
            .into_any_element()
    }

    fn drop_session(
        &mut self,
        drag: &DraggedSession,
        lane: Lane,
        group: &str,
        target: Option<&Path>,
        cx: &mut Context<Self>,
    ) {
        if target == Some(drag.file.as_path())
            || crate::weixin_bridge::is_bridge_session_path(&drag.file)
            || !matches!(lane, Lane::Pinned | Lane::Active | Lane::Settled)
        {
            return;
        }
        let Some(entry) = self.workspaces.iter().find(|e| e.path == drag.project) else {
            return;
        };
        let rows = self.session_rows(entry, cx);
        let Some(source) = rows.iter().find(|r| r.file.as_ref() == Some(&drag.file)) else {
            return;
        };
        if lane == Lane::Settled
            && matches!(
                source.activity,
                SessionActivity::Working | SessionActivity::Terminal | SessionActivity::Waiting
            )
        {
            return;
        }
        let mut changes: Vec<_> = rows
            .iter()
            .filter(|row| row.mark.lane == lane && row.mark.group == group)
            .filter_map(|row| Some((row.file.clone()?, row.mark.clone())))
            .collect();
        let to = target
            .and_then(|target| changes.iter().position(|(file, _)| file == target))
            .unwrap_or(0);
        changes.retain(|(file, _)| file != &drag.file);
        let mut mark = source.mark.clone();
        mark.assign(lane, 0);
        mark.group = group.to_owned();
        changes.insert(to.min(changes.len()), (drag.file.clone(), mark));
        for (i, (_, mark)) in changes.iter_mut().enumerate() {
            mark.order = Some(i);
        }
        self.commit_layout(changes, cx);
    }

    fn render_session_row(
        &self,
        row: SessionRow,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_active = row
            .open_chat
            .as_ref()
            .is_some_and(|view| self.active_chat.as_ref() == Some(view));
        let is_running = row
            .open_chat
            .as_ref()
            .is_some_and(|view| view.read(cx).is_running());
        let is_busy = row.file.as_ref().is_some_and(|file| {
            self.opening_session.as_ref() == Some(file) || self.renaming_sessions.contains(file)
        });

        let badge = row.badge();
        let selected = self.selection.contains(&row);
        let marker = if selected {
            Icon::new(IconName::Check)
                .size(IconSize::XSmall)
                .color(Color::Brand)
                .into_any_element()
        } else if row.activity == SessionActivity::Waiting {
            Icon::new(IconName::Message)
                .size(IconSize::XSmall)
                .color(Color::Brand)
                .into_any_element()
        } else if row.activity == SessionActivity::Failed {
            Icon::new(IconName::Warning)
                .size(IconSize::XSmall)
                .color(Color::Warning)
                .into_any_element()
        } else if row.activity == SessionActivity::Terminal {
            Icon::new(IconName::Terminal)
                .size(IconSize::XSmall)
                .color(Color::Muted)
                .into_any_element()
        } else if row.activity == SessionActivity::Working || is_busy {
            Spinner::new()
                .size(IconSize::XSmall)
                .color(if is_running {
                    Color::Accent
                } else {
                    Color::Muted
                })
                .into_any_element()
        } else if row.mark.unread {
            Indicator::dot(Color::Brand).into_any_element()
        } else if row.mark.lane == Lane::Pinned {
            Icon::new(IconName::Pin)
                .size(IconSize::XSmall)
                .color(Color::Brand)
                .into_any_element()
        } else if row.open_chat.is_some() {
            Indicator::dot(if is_active {
                Color::Brand
            } else {
                Color::Muted
            })
            .into_any_element()
        } else {
            div().into_any_element()
        };

        let renaming = self
            .renaming
            .as_ref()
            .filter(|renaming| renaming.matches(&row))
            .map(|renaming| renaming.input.clone());

        let editable = renaming.is_none();
        let mirror = row
            .open_chat
            .as_ref()
            .is_some_and(|v| v.read(cx).is_weixin_bridge_tab())
            || row
                .file
                .as_deref()
                .is_some_and(crate::weixin_bridge::is_bridge_session_path);
        let on_click = {
            let row = row.clone();
            cx.listener(move |this, event: &ClickEvent, window, cx| {
                if !editable || this.extend_session_selection(&row, event, cx) {
                    return;
                }
                if row.mark.lane == Lane::Archived {
                    this.open_session_menu(row.clone(), window.mouse_position(), cx);
                } else if event.click_count() >= 2 {
                    if mirror {
                        if let Some(view) = &row.open_chat {
                            this.activate(view.clone(), cx);
                        } else if let Some(file) = &row.file {
                            this.open_session(&row.workspace, file.clone(), cx);
                        }
                    } else {
                        this.start_rename(row.clone(), window, cx);
                    }
                } else if let Some(view) = &row.open_chat {
                    this.activate(view.clone(), cx);
                } else if let Some(file) = &row.file {
                    this.open_session(&row.workspace, file.clone(), cx);
                }
            })
        };

        let title: AnyElement =
            match renaming {
                Some(input) => div()
                    .flex_1()
                    .key_context(RENAME_CONTEXT)
                    .on_action(
                        cx.listener(|this, _: &crate::chat::Submit, _, cx| this.commit_rename(cx)),
                    )
                    .on_action(cx.listener(|this, _: &CancelRename, window, cx| {
                        this.cancel_rename(window, cx)
                    }))
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| this.commit_rename(cx)))
                    .child(input)
                    .into_any_element(),
                None => Label::new(row.title.clone())
                    .size(LabelSize::Small)
                    .weight(if row.mark.unread {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .color(if is_active || row.mark.unread {
                        Color::Default
                    } else if row.mark.lane == Lane::Archived {
                        Color::Placeholder
                    } else {
                        Color::Muted
                    })
                    .truncate()
                    .into_any_element(),
            };

        let menu_button = IconButton::new(
            ElementId::Name(format!("session-menu:{}", row.id).into()),
            IconName::Ellipsis,
        )
        .size(ButtonSize::Compact)
        .icon_size(IconSize::XSmall)
        .tooltip(Tooltip::text(t!("hub-more")))
        .on_click(cx.listener({
            let row = row.clone();
            move |this, _, window, cx| {
                this.open_session_menu(row.clone(), window.mouse_position(), cx)
            }
        }));
        let close_button = row.open_chat.clone().filter(|_| !narrow).map(|view| {
            IconButton::new(
                ElementId::Name(format!("session-close:{}", row.id).into()),
                IconName::Close,
            )
            .size(ButtonSize::Compact)
            .icon_size(IconSize::XSmall)
            .tooltip(Tooltip::with_optional_keys(
                t!("hub-close-session"),
                is_active.then(|| "⌘W".into()),
            ))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.confirm_close(view.clone(), window, cx);
            }))
        });
        let hover_buttons = {
            h_flex()
                .gap(px(2.))
                .child(menu_button)
                .children(close_button.filter(|_| self.selection.is_empty()))
        };

        let runtime_chip = row.badges.first().filter(|_| editable).map(|first| {
            let colors = &cx.theme().colors;
            let extra = row.badges.len().saturating_sub(1);
            let text = if narrow {
                first.label.chars().take(2).collect::<String>()
            } else if extra > 0 {
                format!("{} +{extra}", first.label)
            } else {
                first.label.clone()
            };
            h_flex()
                .flex_none()
                .h(px(17.))
                .px(px(5.))
                .gap(px(4.))
                .rounded(px(999.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.ghost_element_selected)
                .child(Indicator::dot(first.tone.dot_color()))
                .child(Label::new(text).size(LabelSize::XSmall).color(
                    if first.tone == crate::chat::BadgeTone::Paused {
                        Color::Muted
                    } else {
                        Color::Default
                    },
                ))
        });
        let tooltip_text = {
            let mut parts = vec![row.title.clone()];
            if let Some(b) = &badge {
                parts.push(b.clone());
            }
            for ext in &row.badges {
                parts.push(ext.raw.clone());
            }
            parts.join(" · ")
        };

        let item = ListItem::new(row.id.clone())
            .indent_level(usize::from(!narrow && !row.mark.group.is_empty()))
            .toggle_state(selected || (is_active && self.selection.is_empty()))
            .start_slot(div().w(px(12.)).flex().justify_center().child(marker))
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(5.))
                    .child(div().flex_1().min_w(px(0.)).child(title))
                    .children(runtime_chip),
            )
            .on_click(on_click);
        let item = item
            .when_some(
                badge
                    .clone()
                    .filter(|_| {
                        !narrow
                            || matches!(
                                row.activity,
                                SessionActivity::Waiting | SessionActivity::Failed
                            )
                    })
                    .or_else(|| {
                        row.age
                            .clone()
                            .filter(|_| (!narrow || !is_active) && badge.is_none())
                    }),
                |item, age| {
                    item.end_slot(
                        Label::new(age)
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                },
            )
            .end_hover_slot(hover_buttons)
            .tooltip(Tooltip::text(tooltip_text));
        let background = cx.theme().colors.ghost_element_selected;
        let drop_row = row.clone();
        let target = row.clone();
        let can_reorder = editable && !mirror && row.mark.lane != Lane::Archived;
        div()
            .id(ElementId::Name(format!("session-target:{}", row.id).into()))
            .rounded(px(7.))
            .when(!row.mark.group.is_empty() && narrow, |item| {
                item.pl(px(10.))
            })
            .when_some(
                row.file
                    .clone()
                    .filter(|_| can_reorder && self.selection.is_empty()),
                |item, file| {
                    let drag = DraggedSession {
                        file,
                        project: row.workspace.clone(),
                        title: row.title.clone().into(),
                    };
                    item.on_drag(drag, |drag, _, _, cx| cx.new(|_| drag.clone()))
                },
            )
            .when(can_reorder, |item| {
                item.drag_over::<DraggedSession>(move |s, _, _, _| s.bg(background))
                    .on_drop(cx.listener(move |this, drag: &DraggedSession, _, cx| {
                        if target.workspace == drag.project {
                            this.drop_session(
                                drag,
                                target.mark.lane,
                                &target.mark.group,
                                target.file.as_deref(),
                                cx,
                            )
                        }
                    }))
                    .drag_over::<gpui::ExternalPaths>(move |s, _, _, _| s.bg(background))
                    .on_drop(
                        cx.listener(move |this, paths: &gpui::ExternalPaths, _, cx| {
                            cx.stop_propagation();
                            let paths = paths.paths().to_vec();
                            if let Some(view) = &drop_row.open_chat {
                                this.activate(view.clone(), cx);
                                this.attach_to_session(view, paths, cx);
                            } else if let Some(file) = &drop_row.file {
                                this.open_and_attach(&drop_row.workspace, file.clone(), paths, cx);
                            }
                        }),
                    )
            })
            .child(item)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_session_menu(row.clone(), event.position, cx);
                }),
            )
            .into_any_element()
    }
}
