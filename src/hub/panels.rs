//! [INPUT]: 项目、会话、侧栏配置和 Pi 状态。
//! [OUTPUT]: 绘制面板、渐隐拉手、会话标签和版本。多选时用操作条替换撤销条。
//! [POS]: 单会话复用标题栏。金箔描边指向活动标签，玻璃描边提示悬停和拖放。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{
    AnyElement, AnyView, Context, ElementId, Entity, FontWeight, Hsla, MouseButton, MouseDownEvent,
    Pixels, SharedString, StyleRefinement, div, linear_color_stop, linear_gradient, px,
};

use super::{
    AddWorkspace, DraggedTab, HubView, InstallationState, SwitchSessions, TAB_BAR_HEIGHT,
    setups_page,
};
use crate::chat::{ChatStatus, ChatView};
use crate::dock::{DockDrag, DockSide, PanelKind};
use crate::pi;
use crate::ui::foil::Foil;
use crate::ui::prelude::*;

/// 两段共享中点亮度。鼠标悬停和拖动只提亮中部，两端始终透明。
fn resize_grip(color: Hsla, dragging: bool) -> impl IntoElement {
    v_flex()
        .flex_none()
        .w(px(3.))
        .h(px(120.))
        .children([180., 0.].map(|angle| {
            let fade = |alpha| {
                linear_gradient(
                    angle,
                    linear_color_stop(color.opacity(0.), 0.),
                    linear_color_stop(color.opacity(alpha), 1.),
                )
            };
            div()
                .w_full()
                .flex_1()
                .bg(fade(if dragging { 0.96 } else { 0.46 }))
                .when(!dragging, |half| {
                    half.group_hover("resize-dock", |s| s.bg(fade(0.78)))
                })
        }))
}

impl HubView {
    /// Projects and their sessions, in whichever dock holds them.
    fn render_sessions_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut workspaces = Vec::with_capacity(self.workspaces.len());
        for (index, entry) in self.workspaces.iter().enumerate() {
            workspaces.push(self.render_workspace(index, entry, cx));
        }
        let wallpaper = cx.theme().colors.is_wallpaper_mode();
        v_flex()
            .size_full()
            .when(wallpaper, |panel| panel.gap(px(8.)))
            .child(
                div()
                    .id("sidebar-scroll")
                    .when(
                        // Dim only when no project can work: the default
                        // pi is missing and no setup has its own.
                        matches!(self.installation_of(&None), InstallationState::Failed(_))
                            && !self.setups.values().any(|setup| {
                                matches!(setup.installation, InstallationState::Ready(_))
                            }),
                        |this| this.opacity(0.55),
                    )
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .when(!wallpaper, |panel| panel.px(px(6.)))
                    .pb(px(4.))
                    .children(workspaces),
            )
            .children(
                self.selection_bar(cx)
                    .or_else(|| self.render_sidebar_undo(cx)),
            )
            .child(self.render_installation_status(cx))
            .into_any_element()
    }

    /// 隐藏时仅在左缘中段悬停显示。避开无框窗口最外侧的缩放热区。
    pub(super) fn render_closed_edge(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let side = DockSide::Left;
        if self.docks.visible_width(side).is_some() || self.docks.left.panels.is_empty() {
            return None;
        }
        Some(
            div()
                .id("show-left-edge")
                .absolute()
                .left(px(4.))
                .top(gpui::relative(0.25))
                .h(gpui::relative(0.50))
                .w(px(10.))
                .flex()
                .items_center()
                .justify_center()
                .group("resize-dock")
                .cursor_col_resize()
                .tooltip(Tooltip::text(t!("titlebar-show-left")))
                .child(
                    div()
                        .opacity(0.)
                        .group_hover("resize-dock", |s| s.opacity(1.))
                        .child(resize_grip(cx.theme().colors.text, false)),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                        this.set_dock_open(side, true, cx);
                        this.resizing_dock = Some(DockDrag {
                            side,
                            offset: 0.,
                            original: this.docks.left.width,
                            from_edge: true,
                        });
                    }),
                )
                .into_any_element(),
        )
    }

    /// 拖拽热区固定在面板原边缘，视觉间距不改变宽度计算。
    pub(super) fn render_dock(
        &self,
        side: DockSide,
        corners: gpui::Corners<Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dock = self.docks.dock(side);
        let width = self.docks.visible_width(side)?;
        let active = dock.active?;
        let colors = cx.theme().colors.clone();
        let content = match active {
            PanelKind::Sessions => self.render_sessions_panel(cx),
            PanelKind::Files => AnyView::from(self.files_panel.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
            PanelKind::Diff => AnyView::from(self.diff_panel.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
        };
        let wallpaper = colors.is_wallpaper_mode();
        let body = v_flex()
            .size_full()
            .when(wallpaper, |body| {
                body.px(px(10.)).pt(px(6.)).pb(px(12.)).gap(px(8.))
            })
            .child(self.render_dock_header(side, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_h(px(0.))
                    .when(wallpaper && active != PanelKind::Sessions, |body| {
                        colors.wallpaper_block(body).overflow_hidden()
                    })
                    .child(content),
            );
        let handle = div()
            .id(match side {
                DockSide::Left => "left-dock-resize",
                DockSide::Right => "right-dock-resize",
            })
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(if wallpaper { 10. } else { 7. }))
            .flex()
            .items_center()
            .justify_center()
            .group("resize-dock")
            .map(|this| match side {
                DockSide::Left => this.right_0(),
                DockSide::Right => this.left_0(),
            })
            .cursor_col_resize()
            .tooltip(Tooltip::text(t!("panel-resize")))
            .child(resize_grip(
                colors.text,
                self.resizing_dock.is_some_and(|drag| drag.side == side),
            ))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    if event.click_count == 2 {
                        this.resizing_dock = None;
                        if this.docks.resize(side, side.default_width()) {
                            this.save(cx);
                        }
                    } else {
                        let distance = match side {
                            DockSide::Left => event.position.x,
                            DockSide::Right => window.viewport_size().width - event.position.x,
                        };
                        this.resizing_dock = Some(DockDrag {
                            side,
                            offset: width - f32::from(distance),
                            original: this.docks.dock(side).width,
                            from_edge: false,
                        });
                    }
                    cx.notify();
                }),
            );
        Some(
            div()
                .relative()
                .flex_none()
                .w(px(width))
                .h_full()
                .when(!wallpaper, |el| el.bg(colors.panel_background))
                .map(|this| match side {
                    DockSide::Left => this.rounded_bl(corners.bottom_left),
                    DockSide::Right => this.rounded_br(corners.bottom_right),
                })
                .border_color(colors.border_variant)
                .map(|this| match side {
                    DockSide::Left => this.border_r_1(),
                    DockSide::Right => this.border_l_1(),
                })
                .child(body)
                .child(handle)
                .into_any_element(),
        )
    }

    /// 单会话的标题已在顶部显示。搜索时保留标签供用户返回。
    pub(super) fn render_tab_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = cx.theme().colors.clone();
        let chats = self.tab_chats();
        let sessions = chats.len();
        if sessions == 0 || (sessions == 1 && self.active_chat.is_some() && !self.search_open) {
            return None;
        }
        let wallpaper = colors.is_wallpaper_mode();
        let tabs: Vec<_> = chats
            .into_iter()
            .enumerate()
            .map(|(index, (name, view))| self.render_tab(index + 1, &name, view, cx))
            .collect();
        let close_all = (sessions > 1).then(|| {
            div()
                .flex_none()
                .h_full()
                .px(px(4.))
                .flex()
                .items_center()
                .map(|item| colors.wallpaper_block(item))
                .when(!wallpaper, |icon| {
                    icon.border_r_1()
                        .border_b_1()
                        .border_color(colors.border_variant)
                })
                .child(
                    IconButton::new("close-all-tabs", IconName::CloseAll)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::text(t!("hub-close-all-sessions")))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.confirm_close_all(window, cx);
                        })),
                )
        });
        Some(
            h_flex()
                .id("session-tabs")
                .flex_none()
                .w_full()
                .h(px(TAB_BAR_HEIGHT))
                .when(wallpaper, |bar| {
                    bar.mt(px(6.)).mx(px(10.)).mb(px(6.)).w_auto().gap(px(6.))
                })
                .when(!wallpaper, |bar| bar.bg(colors.panel_background))
                .overflow_x_scroll()
                .children(close_all)
                .children(tabs)
                // Fills the rest of the strip and carries its bottom border.
                // Dropping a tab here moves it to the end.
                .child(
                    div()
                        .id("session-tabs-end")
                        .on_drop(cx.listener(|this, dragged: &DraggedTab, _, cx| {
                            this.move_tab(dragged.id, usize::MAX, cx);
                        }))
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .border_b_1()
                        .border_color(colors.border_variant),
                )
                .into_any_element(),
        )
    }

    /// Open sessions in tab order, with their project names.
    pub(super) fn tab_chats(&self) -> Vec<(SharedString, Entity<ChatView>)> {
        let mut chats: Vec<_> = self
            .workspaces
            .iter()
            .flat_map(|entry| {
                entry
                    .chats
                    .iter()
                    .map(|chat| (entry.name.clone(), chat.view.clone()))
            })
            .collect();
        // Stable: sessions never dragged keep sidebar order at the end.
        chats.sort_by_key(|(_, view)| {
            self.tab_order
                .iter()
                .position(|id| *id == view.entity_id())
                .unwrap_or(usize::MAX)
        });
        chats
    }

    /// Moves a tab to `target`'s place (`usize::MAX`: the end).
    fn move_tab(&mut self, id: gpui::EntityId, target: usize, cx: &mut Context<Self>) {
        let mut order: Vec<_> = self
            .tab_chats()
            .iter()
            .map(|(_, view)| view.entity_id())
            .collect();
        let Some(from) = order.iter().position(|tab| *tab == id) else {
            return;
        };
        let target = target.min(order.len() - 1);
        if from == target {
            return;
        }
        let tab = order.remove(from);
        order.insert(target, tab);
        self.tab_order = order;
        cx.notify();
    }

    fn render_tab(
        &self,
        number: usize,
        workspace_name: &SharedString,
        view: Entity<ChatView>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let is_active = !self.showing_settings()
            && !self.search_open
            && self.active_chat.as_ref() == Some(&view);
        let chat = view.read(cx);
        let title = chat.title();
        let badges = chat.runtime_badges();
        let tab_badge = badges.first().map(|first| {
            let extra = badges.len().saturating_sub(1);
            let text = if extra > 0 {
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
        let marker = match chat.status() {
            ChatStatus::Busy => Spinner::new()
                .size(IconSize::XSmall)
                .color(Color::Accent)
                .into_any_element(),
            ChatStatus::Stopped => Indicator::dot(Color::Error).into_any_element(),
            ChatStatus::Ready => Icon::new(IconName::Message)
                .size(IconSize::XSmall)
                .color(Color::Muted)
                .into_any_element(),
        };
        let id = view.entity_id();
        let group: SharedString = format!("session-tab:{id}").into();
        let tooltip = if badges.is_empty() {
            format!("{workspace_name} › {title}")
        } else {
            let ext = badges
                .iter()
                .map(|b| b.raw.as_str())
                .collect::<Vec<_>>()
                .join(" · ");
            format!("{workspace_name} › {title} · {ext}")
        };
        let index = number - 1;
        let dragged = DraggedTab {
            id,
            title: title.clone().into(),
            index,
        };
        let drop_target = colors.text_accent.opacity(0.12);
        let drop_border = colors.is_wallpaper_mode().then_some(colors.border_focused);
        // While ⌘ is held, the shortcut takes the close button's place.
        let end = if self.command_held && number <= 9 {
            KeyHint::new(format!("⌘{number}")).into_any_element()
        } else {
            div()
                .flex_none()
                .when(!is_active, |this| {
                    this.opacity(0.)
                        .group_hover(group.clone(), |style| style.opacity(1.))
                })
                .child(
                    IconButton::new(ElementId::from(("session-tab-close", id)), IconName::Close)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::with_optional_keys(
                            t!("hub-close-session"),
                            is_active.then(|| "⌘W".into()),
                        ))
                        .on_click(cx.listener({
                            let view = view.clone();
                            move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.confirm_close(view.clone(), window, cx);
                            }
                        })),
                )
                .into_any_element()
        };
        h_flex()
            .id(ElementId::from(("session-tab", id)))
            .group(group.clone())
            .flex_none()
            .max_w(px(220.))
            .h_full()
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(6.))
            .border_r_1()
            .border_color(colors.border_variant)
            .cursor_pointer()
            .map(|this| {
                if colors.is_wallpaper_mode() {
                    colors
                        .wallpaper_block(this)
                        .when(is_active, |item| {
                            item.child(Foil::on(&colors).rim(10.).opacity(0.74))
                        })
                        .hover(|style| style.border_color(colors.border_focused))
                } else if is_active {
                    this.bg(colors.editor_background)
                } else {
                    this.border_b_1()
                        .hover(|style| style.bg(colors.ghost_element_hover))
                }
            })
            .tooltip(Tooltip::text(tooltip))
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            .drag_over::<DraggedTab>(move |style, dragged, _, _| {
                if dragged.index == index {
                    style
                } else if let Some(border) = drop_border {
                    style.border_color(border)
                } else {
                    style.bg(drop_target)
                }
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedTab, _, cx| {
                this.move_tab(dragged.id, index, cx);
            }))
            .on_click(cx.listener({
                let view = view.clone();
                move |this, _, _, cx| this.activate(view.clone(), cx)
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener({
                    let view = view.clone();
                    move |this, _, window, cx| this.confirm_close(view.clone(), window, cx)
                }),
            )
            .child(div().flex_none().child(marker))
            .child(
                div().min_w(px(0.)).child(
                    Label::new(title)
                        .size(LabelSize::Small)
                        .color(if is_active {
                            Color::Default
                        } else {
                            Color::Muted
                        })
                        .truncate(),
                ),
            )
            .children(tab_badge)
            .child(end)
            .into_any_element()
    }

    /// A dock with one panel shows its title; with several, a tab per panel.
    /// Right-click a tab or the title to move the panel.
    fn render_dock_header(&self, side: DockSide, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let dock = self.docks.dock(side);
        let active = dock.active;
        let tabbed = dock.panels.len() > 1;
        let narrow = self.docks.is_narrow(side);
        let title =
            if tabbed {
                h_flex()
                    .gap(px(2.))
                    .children(dock.panels.iter().map(|&kind| {
                        let selected = active == Some(kind);
                        h_flex()
                            .id(ElementId::Name(format!("dock-tab:{kind:?}").into()))
                            .flex_none()
                            .h(px(24.))
                            .px(px(if narrow { 3. } else { 6. }))
                            .gap(px(5.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .when(selected, |this| this.bg(colors.ghost_element_selected))
                            .hover(|style| style.bg(colors.ghost_element_hover))
                            .when(!selected || narrow, |this| {
                                this.tooltip(Tooltip::text(kind.title()))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| this.show_panel(kind, cx)))
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.open_panel_menu(kind, event.position, cx);
                                }),
                            )
                            .child(Icon::new(kind.icon()).size(IconSize::Small).color(
                                if selected {
                                    Color::Default
                                } else {
                                    Color::Muted
                                },
                            ))
                            .when(selected && !narrow, |this| {
                                this.child(
                                    Label::new(kind.title())
                                        .size(LabelSize::Small)
                                        .weight(FontWeight::MEDIUM),
                                )
                            })
                    }))
                    .into_any_element()
            } else {
                Label::new(active.map(PanelKind::title).unwrap_or_default())
                    .size(LabelSize::Small)
                    .color(Color::Muted)
                    .weight(FontWeight::MEDIUM)
                    .truncate()
                    .into_any_element()
            };
        let actions = (active == Some(PanelKind::Sessions)).then(|| {
            h_flex()
                .gap(px(2.))
                .child(
                    IconButton::new("search-sessions", IconName::Search)
                        .tooltip(Tooltip::with_keys(t!("sidebar-switch"), "⌘K"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_switcher(&SwitchSessions, window, cx)
                        })),
                )
                .child(
                    IconButton::new("add-workspace", IconName::FolderOpen)
                        .tooltip(Tooltip::with_keys(t!("hub-add-project"), "⌘O"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.prompt_add_workspace(&AddWorkspace, window, cx)
                        })),
                )
        });
        h_flex()
            .id(match side {
                DockSide::Left => "left-dock-header",
                DockSide::Right => "right-dock-header",
            })
            .flex_none()
            .h(px(40.))
            .map(|header| colors.wallpaper_block(header))
            .pl(px(if tabbed { 8. } else { 12. }))
            .pr(px(8.))
            .gap(px(4.))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if let Some(kind) = active {
                        this.open_panel_menu(kind, event.position, cx);
                    }
                }),
            )
            .child(div().flex_1().min_w(px(0.)).flex().child(title))
            .children(actions)
            .into_any_element()
    }

    fn render_installation_status(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        let footer = v_flex()
            .flex_none()
            .gap(px(6.))
            .px(px(10.))
            .py(px(8.))
            .when(!colors.is_wallpaper_mode(), |el| {
                el.border_t_1().border_color(colors.border_variant)
            })
            .map(|footer| colors.wallpaper_block(footer));
        // Which setup's pi this is, unless it is the default one. A line of
        // its own: next to the version and the update buttons it gets cut.
        let footer = footer.children(
            self.viewed_setup(cx)
                .map(|name| h_flex().child(setups_page::setup_tag(name, cx))),
        );
        match self.installation(cx) {
            InstallationState::Checking => footer.child(
                h_flex()
                    .gap(px(6.))
                    .child(Spinner::new().size(IconSize::XSmall))
                    .child(LoadingLabel::new(t!("setup-checking-pi")).size(LabelSize::Small)),
            ),
            InstallationState::Ready(installation) => {
                let untested = installation.is_untested();
                let buttons = self.render_update_buttons(cx);
                footer.child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(4.))
                        .child(self.render_pi_version(installation, untested))
                        .child(div().flex_1())
                        .children(buttons),
                )
            }
            InstallationState::Failed(error) => {
                let (color, label) = match error {
                    pi::CheckError::NotFound => (Color::Error, t!("setup-chip-not-installed")),
                    pi::CheckError::VersionUnreadable { .. } => {
                        (Color::Error, t!("setup-chip-did-not-start"))
                    }
                    pi::CheckError::Unsupported { installation }
                        if installation.version < pi::MIN_PI =>
                    {
                        (
                            Color::Warning,
                            t!("setup-chip-update-needed", version = installation.version),
                        )
                    }
                    pi::CheckError::Unsupported { installation } => (
                        Color::Accent,
                        t!("setup-chip-not-supported", version = installation.version),
                    ),
                };
                footer.child(
                    h_flex()
                        .gap(px(6.))
                        .child(Indicator::dot(color))
                        .child(Label::new(label).size(LabelSize::Small).color(Color::Muted)),
                )
            }
        }
    }
}
