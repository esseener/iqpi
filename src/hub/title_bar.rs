//! [INPUT]: 活动会话、左右面板、系统窗口命中区、金箔贴图和主题。
//! [OUTPUT]: 单击标志切换左栏。右键和更多菜单共用助理菜单。自绘关闭按钮交给主窗口确认。
//! [POS]: 标题栏空白可拖动。Windows 按钮保留系统命中区，高亮内收至圆角底板。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{
    AnyElement, App, ClickEvent, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent,
    Window, WindowControlArea, div, point, px,
};

use super::{HubView, OpenSettings, TITLE_BAR_HEIGHT, TRAFFIC_LIGHT_PADDING, ToggleDetails};
use crate::chat::{AssistantAction, ChatStatus, DetailsExpanded};
use crate::dock::DockSide;
use crate::ui::foil::Foil;
use crate::ui::prelude::*;
use crate::updater::{AutoUpdater, UpdateStatus};
use crate::{platform, sessions};

#[derive(Clone, Copy)]
pub(super) enum TitleMenu {
    App(gpui::Point<gpui::Pixels>),
    Assistant(gpui::Point<gpui::Pixels>, gpui::EntityId, gpui::Corner),
}

impl HubView {
    pub(super) fn render_title_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        let is_active = window.is_window_active();
        let wallpaper = colors.is_wallpaper_mode();
        let text_color = if is_active {
            Color::Default
        } else {
            Color::Muted
        };

        let (breadcrumb, status) = match &self.active_chat {
            Some(chat) => {
                let chat = chat.read(cx);
                let workspace = chat.workspace();
                let workspace_name = workspace
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| workspace.display().to_string());
                let breadcrumb = h_flex()
                    .id("title-breadcrumb")
                    .gap(px(6.))
                    .min_w(px(0.))
                    .tooltip(Tooltip::text(sessions::display_path(workspace)))
                    .child(
                        div().max_w(px(168.)).min_w(px(0.)).child(
                            Label::new(workspace_name)
                                .truncate()
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                    )
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .size(IconSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .child(
                        div().min_w(px(0.)).child(
                            Label::new(chat.title())
                                .size(LabelSize::Small)
                                .weight(FontWeight::MEDIUM)
                                .color(text_color)
                                .truncate(),
                        ),
                    )
                    .into_any_element();
                let status = match chat.status() {
                    ChatStatus::Ready => None,
                    // 常规宽度在输入栏直接显示工作状态。窄栏只够显示指示图标。
                    ChatStatus::Busy if !chat.narrow_composer() => None,
                    ChatStatus::Busy => Some(
                        h_flex()
                            .gap(px(6.))
                            .child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
                            .child(
                                LoadingLabel::new(t!("titlebar-working")).size(LabelSize::Small),
                            ),
                    ),
                    ChatStatus::Stopped => Some(
                        h_flex()
                            .gap(px(6.))
                            .child(Indicator::dot(Color::Error))
                            .child(
                                Label::new(t!("titlebar-stopped"))
                                    .size(LabelSize::Small)
                                    .color(Color::Muted),
                            ),
                    ),
                };
                (Some(breadcrumb), status)
            }
            None => (None, None),
        };
        let (breadcrumb, status) = if self.showing_settings() {
            (None, None)
        } else if self.search_open {
            (
                Some(
                    Label::new(t!("titlebar-search"))
                        .size(LabelSize::Small)
                        .weight(FontWeight::MEDIUM)
                        .color(text_color)
                        .into_any_element(),
                ),
                None,
            )
        } else {
            (breadcrumb, status)
        };

        let plugin_statuses: Vec<AnyElement> = self
            .plugins
            .read(cx)
            .statuses()
            .iter()
            .map(|status| {
                let indicator = if status.busy {
                    Spinner::new()
                        .size(IconSize::XSmall)
                        .color(status.color)
                        .into_any_element()
                } else {
                    Indicator::dot(status.color).into_any_element()
                };
                let label = if status.busy {
                    LoadingLabel::new(status.text.clone())
                        .size(LabelSize::Small)
                        .color(status.color)
                        .into_any_element()
                } else {
                    Label::new(status.text.clone())
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .into_any_element()
                };
                h_flex()
                    .flex_none()
                    .gap(px(6.))
                    .child(indicator)
                    .child(label)
                    .into_any_element()
            })
            .collect();

        let corners = crate::window_frame::content_corners(window);
        h_flex()
            .id("title-bar")
            .relative()
            .flex_none()
            .w_full()
            .h(px(TITLE_BAR_HEIGHT))
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .bg(if is_active {
                colors.title_bar_background
            } else {
                colors.title_bar_inactive_background
            })
            .border_b_1()
            .border_color(colors.border_variant)
            // Windows moves the window from this hit-test area, as for a
            // native title bar; the buttons inside keep their clicks because
            // they take the mouse press before the system sees it.
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    this.title_bar_drag_pending = event.click_count == 1;
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.title_bar_drag_pending = false),
            )
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, window, _| {
                if std::mem::take(&mut this.title_bar_drag_pending) {
                    platform::start_window_drag(window);
                }
            }))
            // Double-click follows the user's macOS setting (zoom or minimize);
            // on Linux it maximizes, and a right click opens the window menu.
            // Windows does both itself on its drag area.
            .on_click(|event, window, _| {
                if event.click_count() >= 2 {
                    if cfg!(target_os = "macos") {
                        window.titlebar_double_click();
                    } else if !cfg!(target_os = "windows") {
                        window.zoom_window();
                    }
                }
            })
            .when(
                !cfg!(any(target_os = "macos", target_os = "windows")),
                |this| {
                    this.on_mouse_down(MouseButton::Right, |event, window, _| {
                        window.show_window_menu(event.position)
                    })
                },
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    // The breadcrumb starts right after the traffic lights,
                    // which are hidden in full screen (and absent on Linux).
                    .pl(px(
                        if window.is_fullscreen() || !cfg!(target_os = "macos") {
                            if wallpaper { 10. } else { 12. }
                        } else {
                            TRAFFIC_LIGHT_PADDING
                        },
                    ))
                    // The Windows caption buttons reach the window's corner.
                    .pr(px(if cfg!(target_os = "windows") { 0. } else { 10. }))
                    .gap(px(8.))
                    .child(
                        h_flex().flex_1().min_w(px(0.)).child(
                            h_flex()
                                .min_w(px(0.))
                                .gap(px(8.))
                                .when(wallpaper, |el| {
                                    colors
                                        .wallpaper_block(el)
                                        .h(px(32.))
                                        .pl(px(4.))
                                        .pr(px(if breadcrumb.is_some() { 10. } else { 4. }))
                                })
                                .child(self.render_logo(cx))
                                .when_some(breadcrumb, |el, crumb| {
                                    el.child(div().min_w(px(0.)).flex().child(crumb))
                                }),
                        ),
                    )
                    .children(self.render_session_badges(cx))
                    .child(
                        h_flex()
                            .flex_none()
                            .gap(px(6.))
                            .when(wallpaper, |el| {
                                colors.wallpaper_block(el).h(px(30.)).px(px(5.))
                            })
                            .children(plugin_statuses)
                            .children(status)
                            .children(self.render_update_chip(cx))
                            .when(
                                cfg!(target_os = "macos") && self.active_chat.is_some(),
                                |row| {
                                    row.child(titlebar_control({
                                        let expanded = cx.global::<DetailsExpanded>().expanded;
                                        IconButton::new(
                                            "toggle-details",
                                            if expanded {
                                                IconName::Eye
                                            } else {
                                                IconName::EyeOff
                                            },
                                        )
                                        .tooltip(Tooltip::with_keys(
                                            if expanded {
                                                t!("titlebar-collapse-step-details")
                                            } else {
                                                t!("titlebar-expand-step-details")
                                            },
                                            "⌘⇧E",
                                        ))
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.toggle_details(&ToggleDetails, window, cx)
                                            }),
                                        )
                                    }))
                                },
                            )
                            .children(self.render_right_toggle(cx))
                            .child(titlebar_control(
                                IconButton::new("titlebar-settings", IconName::Settings)
                                    .toggle_state(self.showing_settings())
                                    .tooltip(Tooltip::with_keys(t!("hub-settings"), "⌘,"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.app_menu = None;
                                        if this.showing_settings() {
                                            this.close_settings(cx);
                                        } else {
                                            this.open_settings(&OpenSettings, window, cx);
                                        }
                                    })),
                            ))
                            .when(!cfg!(target_os = "macos"), |this| {
                                this.child(titlebar_control(
                                    IconButton::new("app-menu", IconName::Ellipsis)
                                        .toggle_state(matches!(
                                            self.app_menu,
                                            Some(TitleMenu::App(_))
                                        ))
                                        .tooltip(Tooltip::text(t!("titlebar-settings-and-more")))
                                        .on_click(cx.listener(
                                            |this, event: &ClickEvent, _, cx| {
                                                this.toggle_title_menu(
                                                    TitleMenu::App(point(
                                                        event.position().x + px(14.),
                                                        px(TITLE_BAR_HEIGHT + 4.),
                                                    )),
                                                    cx,
                                                );
                                            },
                                        )),
                                ))
                            }),
                    )
                    .children(render_window_controls(window, cx)),
            )
            // Keep the top few pixels clear of WindowControlArea::Drag so GPUI's
            // Windows hit-test falls through to HTTOP for top-edge resizing,
            // while leaving the right-hand caption buttons unobstructed.
            .when(
                cfg!(target_os = "windows") && !window.is_maximized() && !window.is_fullscreen(),
                |this| {
                    this.child(
                        div()
                            .id("window-top-resize")
                            .occlude()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right(px(CAPTION_HIT_WIDTH * 3. + 4.))
                            .h(px(4.)),
                    )
                },
            )
    }

    fn toggle_title_menu(&mut self, next: TitleMenu, cx: &mut Context<Self>) {
        let assistant = matches!(next, TitleMenu::Assistant(..));
        // 同一次点击先触发菜单外的按下，再触发按钮松开。只抑制同一入口的重开。
        if self.app_menu_closed_at.is_some_and(|(at, was_assistant)| {
            assistant == was_assistant && at.elapsed() < std::time::Duration::from_millis(250)
        }) {
            return;
        }
        self.app_menu = Some(next);
        cx.notify();
    }

    pub(super) fn assistant_menu_id(&self, cx: &App) -> Option<gpui::EntityId> {
        self.active_chat
            .as_ref()
            .filter(|chat| {
                !self.showing_settings()
                    && !self.search_open
                    && chat.read(cx).can_open_action(AssistantAction::Keys)
            })
            .map(|chat| chat.entity_id())
    }

    fn render_logo(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let left = !self.docks.dock(DockSide::Left).panels.is_empty();
        let visible = self.docks.visible_width(DockSide::Left).is_some();
        let chat = self.assistant_menu_id(cx);
        let foil = Foil::on(&cx.theme().colors);
        let mut logo = h_flex()
            .id("title-logo")
            .group("title-logo")
            .relative()
            .w(px(32.))
            .h(px(28.))
            .justify_center()
            .rounded(px(8.))
            .when(left || chat.is_some(), |button| {
                button.cursor_pointer().child(
                    foil.fill(8.)
                        .id("title-logo-highlight")
                        .opacity(0.)
                        .group_hover("title-logo", |style| style.opacity(0.14))
                        .group_active("title-logo", |style| style.opacity(0.24)),
                )
            })
            .child(assistant_avatar(24., cx));
        if left {
            let action = if visible {
                t!("titlebar-hide-left")
            } else {
                t!("titlebar-show-left")
            };
            let hint = if chat.is_some() {
                t!("titlebar-logo-hint", action = action)
            } else {
                action
            };
            logo = logo
                .tooltip(Tooltip::with_keys(hint, "⌘B"))
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.app_menu = None;
                    this.toggle_left_dock(&super::ToggleLeftDock, window, cx);
                }));
        }
        if let Some(id) = chat {
            let menu_at = move |x: gpui::Pixels| {
                TitleMenu::Assistant(
                    point((x - px(16.)).max(px(8.)), px(TITLE_BAR_HEIGHT + 4.)),
                    id,
                    gpui::Corner::TopLeft,
                )
            };
            logo = logo.on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.toggle_title_menu(menu_at(event.position.x), cx);
                }),
            );
            // 自定义布局允许把所有面板移到右侧，此时单击仍能打开助理菜单。
            if !left {
                logo = logo
                    .tooltip(Tooltip::text(t!("cmd-assistant-menu")))
                    .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.toggle_title_menu(menu_at(event.position().x), cx);
                    }));
            }
        }
        titlebar_control(logo)
    }

    pub(super) fn render_title_menu(
        &self,
        menu: TitleMenu,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (position, id, anchor) = match menu {
            TitleMenu::App(position) => return Some(self.render_app_menu(position, cx)),
            TitleMenu::Assistant(position, id, anchor) => (position, id, anchor),
        };
        if self.assistant_menu_id(cx) != Some(id) {
            return None;
        }
        let chat = self.active_chat.as_ref()?.read(cx);
        let colors = &cx.theme().colors;
        let mut items = colors
            .popup_with_radius(v_flex(), 14.)
            .id("assistant-menu")
            .w(px(264.))
            .p(px(6.))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation();
            })
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.app_menu = None;
                this.app_menu_closed_at = Some((std::time::Instant::now(), true));
                cx.notify();
            }));
        for action in AssistantAction::ALL {
            let enabled = chat.can_open_action(action);
            let name = action.name();
            if matches!(action, AssistantAction::Scope | AssistantAction::Keys) {
                items = items.child(
                    div()
                        .mx(px(8.))
                        .my(px(4.))
                        .h(px(1.))
                        .bg(colors.border_variant),
                );
            }
            items = items.child(
                h_flex()
                    .id(name)
                    .min_h(px(34.))
                    .gap(px(8.))
                    .px(px(10.))
                    .rounded(px(8.))
                    .when(enabled, |row| {
                        row.group("assistant-command").child(
                            Foil::on(colors)
                                .fill(8.)
                                .opacity(0.)
                                .group_hover("assistant-command", |s| s.opacity(0.13)),
                        )
                    })
                    .child(
                        div()
                            .min_w(px(0.))
                            .flex_1()
                            .child(Label::new(action.title())),
                    )
                    .child(
                        Label::new(format!("/{name}"))
                            .size(LabelSize::Small)
                            .color(Color::Brand),
                    )
                    .when(!enabled, |row| {
                        row.opacity(0.45).tooltip(Tooltip::text(t!("cmd-wait")))
                    })
                    .when(enabled, |row| {
                        row.cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.app_menu = None;
                                if let Some(chat) =
                                    this.active_chat.as_ref().filter(|v| v.entity_id() == id)
                                {
                                    chat.update(cx, |chat, cx| {
                                        chat.open_action_panel(name, "", window, cx);
                                    });
                                }
                                cx.notify();
                            }))
                    }),
            );
        }
        Some(
            gpui::deferred(
                gpui::anchored()
                    .position(position)
                    .anchor(anchor)
                    .snap_to_window_with_margin(px(8.))
                    .child(items),
            )
            .with_priority(2)
            .into_any_element(),
        )
    }

    /// 当前活动会话绑定的外部渠道徽章（如已启动的微信），紧挨顶栏右侧工具区显示。
    fn render_session_badges(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.showing_settings() || self.search_open {
            return Vec::new();
        }
        let Some(chat) = self.active_chat.clone() else {
            return Vec::new();
        };
        let badges = chat.read(cx).runtime_badges();
        if badges.is_empty() {
            return Vec::new();
        }
        let colors = cx.theme().colors.clone();
        let wallpaper = colors.is_wallpaper_mode();
        badges
            .into_iter()
            .enumerate()
            .map(|(index, badge)| {
                let chat = chat.clone();
                let colors = colors.clone();
                let tip = format!("{} · {}", badge.raw, t!("log-extension"));
                titlebar_control(
                    h_flex()
                        .id(("titlebar-session-badge", index))
                        .h(px(if wallpaper { 30. } else { 24. }))
                        .px(px(10.))
                        .gap(px(6.))
                        .cursor_pointer()
                        .when(!wallpaper, |pill| {
                            pill.rounded(px(999.))
                                .bg(colors.element_background)
                                .border_1()
                                .border_color(colors.border_variant)
                        })
                        .when(wallpaper, |pill| colors.wallpaper_block(pill))
                        .hover(move |s| s.bg(colors.ghost_element_hover))
                        .child(Indicator::dot(badge.tone.dot_color()))
                        .child(Label::new(badge.label).size(LabelSize::Small))
                        .tooltip(Tooltip::text(tip))
                        .on_click(cx.listener(move |_, _, window, cx| {
                            chat.update(cx, |view, cx| view.show_extension_text(window, cx));
                        })),
                )
                .into_any_element()
            })
            .collect()
    }

    fn render_right_toggle(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.docks.dock(DockSide::Right).panels.is_empty() {
            return None;
        }
        Some(
            titlebar_control(
                IconButton::new("toggle-right-dock", IconName::PanelRight)
                    .toggle_state(self.docks.visible_width(DockSide::Right).is_some())
                    .tooltip(Tooltip::with_keys(t!("titlebar-right-panel"), "⌘R"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_right_dock(&super::ToggleRightDock, window, cx);
                    })),
            )
            .into_any_element(),
        )
    }

    /// Zed-style: quiet while downloading, a button once an update is available or ready.
    fn render_update_chip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match AutoUpdater::global(cx).read(cx).status().clone() {
            UpdateStatus::Available(version) => Some(
                titlebar_control(
                    Button::new("title-app-update", format!("iqpi → {version}"))
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Tinted(TintColor::Accent))
                        .tooltip(Tooltip::text(t!("update-available", version = version)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_settings_at(super::Section::Engine, window, cx)
                        })),
                )
                .into_any_element(),
            ),
            UpdateStatus::Downloading(version) => Some(
                h_flex()
                    .flex_none()
                    .gap(px(6.))
                    .child(Spinner::new().size(IconSize::XSmall).color(Color::Muted))
                    .child(
                        Label::new(t!("titlebar-downloading", version = version))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                    .into_any_element(),
            ),
            UpdateStatus::Ready(version) => Some(
                titlebar_control(
                    Button::new("restart-to-update", t!("titlebar-restart-to-update"))
                        .icon(IconName::Refresh)
                        .style(ButtonStyle::Tinted(TintColor::Accent))
                        .tooltip(Tooltip::text(t!("titlebar-downloaded", version = version)))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.restart_to_update(window, cx)),
                        ),
                )
                .into_any_element(),
            ),
            _ if self.docks.visible_width(DockSide::Left).is_none() => {
                self.pi_updates(cx).pi.available().map(|version| {
                    titlebar_control(
                        Button::new("title-pi-update", format!("Pi → {version}"))
                            .size(ButtonSize::Compact)
                            .tooltip(Tooltip::text(t!("piup-title")))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_settings_at(super::Section::Engine, window, cx)
                            })),
                    )
                    .into_any_element()
                })
            }
            _ => None,
        }
    }
}

/// Wraps an interactive button inside the custom title bar so Windows hit-tests
/// it as `HTCLIENT` (via `occlude`) instead of `HTCAPTION` and mouse-down never
/// bubbles into the title bar's manual drag fallback.
fn titlebar_control(child: impl IntoElement) -> impl IntoElement {
    div()
        .flex_none()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(child)
}

/// Minimize, maximize and close, when the app draws its own frame (Linux
/// without server-side decorations, and Windows, where gpui always hides the
/// native title bar). The window manager draws them otherwise.
fn render_window_controls(window: &Window, cx: &App) -> Option<AnyElement> {
    if cfg!(target_os = "windows") {
        return Some(render_caption_buttons(window, cx));
    }
    if !matches!(
        window.window_decorations(),
        gpui::Decorations::Client { .. }
    ) {
        return None;
    }
    let controls = window.window_controls();
    let maximized = window.is_maximized();
    Some(
        h_flex()
            .flex_none()
            .gap(px(4.))
            .ml(px(4.))
            .when(controls.minimize, |this| {
                this.child(
                    IconButton::new("window-minimize", IconName::Dash)
                        .tooltip(Tooltip::text(t!("titlebar-minimize")))
                        .on_click(|_, window, _| window.minimize_window()),
                )
            })
            .when(controls.maximize, |this| {
                this.child(
                    IconButton::new(
                        "window-maximize",
                        if maximized {
                            IconName::Restore
                        } else {
                            IconName::Maximize
                        },
                    )
                    .tooltip(Tooltip::text(if maximized {
                        t!("titlebar-restore")
                    } else {
                        t!("titlebar-maximize")
                    }))
                    .on_click(|_, window, _| window.zoom_window()),
                )
            })
            .child(
                IconButton::new("window-close", IconName::Close)
                    .tooltip(Tooltip::text(t!("titlebar-close")))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(crate::Quit), cx)),
            )
            .into_any_element(),
    )
}

// 每个系统按钮保持 40 像素宽，窗口右上角仍能关闭，最大化按钮仍支持贴靠布局。
const CAPTION_HIT_WIDTH: f32 = 40.;
const CAPTION_EDGE: f32 = 6.;
const CAPTION_INSET: f32 = 3.;
const CAPTION_VERTICAL_GAP: f32 = 4.;

fn render_caption_buttons(window: &Window, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let wallpaper = colors.is_wallpaper_mode();
    let edge = if wallpaper { CAPTION_EDGE } else { 0. };
    let (hover, pressed) = if wallpaper {
        (colors.ghost_element_hover, colors.ghost_element_active)
    } else {
        (colors.icon.opacity(0.09), colors.icon.opacity(0.16))
    };
    let button = |id: &'static str, icon: IconName, area: WindowControlArea| {
        let highlight = if area == WindowControlArea::Close {
            colors.error
        } else {
            colors.icon
        };
        // 三个图标一起向左移半个边距，让两端高亮距底板等宽。外层只接收系统命中。
        h_flex()
            .id(id)
            .group(id)
            .occlude()
            .window_control_area(area)
            .flex_none()
            .w(px(CAPTION_HIT_WIDTH))
            .h_full()
            .pl(px(CAPTION_INSET))
            .pr(px(CAPTION_INSET + edge))
            .py(px(CAPTION_VERTICAL_GAP + CAPTION_INSET))
            .child(
                h_flex()
                    .id("caption-face")
                    .size_full()
                    .justify_center()
                    .rounded(px(7.))
                    .group_hover(id, |style| style.bg(hover))
                    .group_active(id, |style| style.bg(pressed))
                    .child(
                        gpui::svg()
                            .path(icon.path())
                            .flex_none()
                            .size(IconSize::Small.pixels())
                            .text_color(colors.icon_muted)
                            .group_hover(id, |style| style.text_color(highlight)),
                    ),
            )
    };
    h_flex()
        .flex_none()
        .h_full()
        .relative()
        .when(wallpaper, |buttons| {
            buttons.child(
                colors.wallpaper_block(
                    div()
                        .absolute()
                        .left_0()
                        .right(px(edge))
                        .top(px(CAPTION_VERTICAL_GAP))
                        .bottom(px(CAPTION_VERTICAL_GAP)),
                ),
            )
        })
        .child(button(
            "window-minimize",
            IconName::Dash,
            WindowControlArea::Min,
        ))
        .child(button(
            "window-maximize",
            if window.is_maximized() {
                IconName::Restore
            } else {
                IconName::Maximize
            },
            WindowControlArea::Max,
        ))
        .child(button(
            "window-close",
            IconName::Close,
            WindowControlArea::Close,
        ))
        .into_any_element()
}
