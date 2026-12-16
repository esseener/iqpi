//! [INPUT]: 当前设置分类、窗口尺寸、滚动位置、弹窗焦点。
//! [OUTPUT]: 以品牌金标明当前分类。弹窗接收全局和单图滑轨的跨行拖动。
//! [POS]: 壁纸模式直接复用根背景，滚动容器和弹窗之间留出透明间距。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, FontWeight, MouseButton, Window, div, px};

use super::{
    CloseSettings, HubView, SETTINGS_MODAL_CONTEXT, Section, SettingsPage, TITLE_BAR_HEIGHT,
    open_in_editor,
};
use crate::sessions;
use crate::settings;
use crate::ui::prelude::*;

impl Section {
    const PRIMARY: [Self; 5] = [
        Self::Engine,
        Self::Models,
        Self::Mcp,
        Self::Wallpaper,
        Self::Appearance,
    ];
    const OTHER: [Self; 3] = [Self::Setups, Self::Language, Self::Packages];

    pub(super) fn is_secondary(self) -> bool {
        Self::OTHER.contains(&self)
    }

    fn label(self) -> (IconName, String) {
        match self {
            Self::Engine => (IconName::Terminal, t!("settings-sec-pi-engine")),
            Self::Models => (IconName::Message, t!("settings-sec-models")),
            Self::Mcp => (IconName::Sparkle, t!("settings-sec-mcp")),
            Self::Setups => (IconName::ListTree, t!("setups-title")),
            Self::Wallpaper => (IconName::Image, t!("settings-sec-wallpaper")),
            Self::Appearance => (IconName::Type, t!("settings-sec-appearance")),
            Self::Language => (IconName::Languages, t!("settings-sec-language")),
            Self::Packages => (IconName::Tool, t!("settings-sec-pi-plugins")),
        }
    }
}

impl HubView {
    fn render_category(
        &self,
        section: Section,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = section == self.settings_section;
        let (icon, title) = section.label();
        let colors = &cx.theme().colors;
        h_flex()
            .id(("settings-nav", section as usize))
            .w_full()
            .flex_none()
            .h(px(36.))
            .gap(px(9.))
            .px(px(8.))
            .rounded(px(7.))
            .cursor_pointer()
            .when(compact, |row| row.justify_center())
            .when(selected, |row| row.bg(colors.element_selected))
            .when(!selected, |row| {
                row.hover(|style| style.bg(colors.ghost_element_hover))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_settings_section(section, window, cx)
            }))
            .tooltip(Tooltip::text(title.clone()))
            .child(Icon::new(icon).size(IconSize::Small).color(if selected {
                Color::Brand
            } else {
                Color::Muted
            }))
            .when(!compact, |row| {
                row.child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(14.))
                        .font_weight(if selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if selected {
                            colors.text
                        } else {
                            colors.text_muted
                        })
                        .child(title),
                )
            })
            .into_any_element()
    }

    fn settings_navigation(
        &self,
        page: &SettingsPage,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let wallpaper = colors.is_wallpaper_mode();
        let path = cx.global::<settings::SettingsFile>().path.clone();
        let shortcuts = v_flex()
            .gap(px(3.))
            .p(px(6.))
            .flex_none()
            .map(|group| colors.wallpaper_block(group))
            .children(
                Section::PRIMARY
                    .into_iter()
                    .map(|section| self.render_category(section, compact, cx)),
            );
        let more = h_flex()
            .id("settings-more")
            .h(px(36.))
            .px(px(8.))
            .gap(px(9.))
            .flex_none()
            .rounded(px(7.))
            .cursor_pointer()
            .when(compact, |row| row.justify_center())
            .hover(|style| style.bg(colors.ghost_element_hover))
            .tooltip(Tooltip::text(t!("settings-more-options")))
            .child(
                Icon::new(IconName::Ellipsis)
                    .size(IconSize::Small)
                    .color(Color::Muted),
            )
            .when(!compact, |row| {
                row.child(
                    div()
                        .flex_1()
                        .child(Label::new(t!("settings-more-options")).color(Color::Muted)),
                )
                .child(
                    Icon::new(if page.more_categories {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .size(IconSize::XSmall)
                    .color(Color::Muted),
                )
            })
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.more_categories = !page.more_categories;
                    cx.notify();
                }
            }));
        let secondary = v_flex()
            .gap(px(3.))
            .p(px(6.))
            .flex_none()
            .map(|group| colors.wallpaper_block(group))
            .child(more)
            .children(
                Section::OTHER
                    .into_iter()
                    .filter(|section| page.more_categories || self.settings_section == *section)
                    .map(|section| self.render_category(section, compact, cx)),
            )
            .when(page.more_categories, |group| {
                group.child(if compact {
                    IconButton::new("open-settings-file", IconName::File)
                        .tooltip(Tooltip::text(t!("settings-open-settings-json")))
                        .on_click(move |_, _, _| open_in_editor(&path))
                        .into_any_element()
                } else {
                    Button::new("open-settings-file", t!("settings-open-settings-json"))
                        .icon(IconName::File)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .tooltip(Tooltip::text(sessions::display_path(&path)))
                        .on_click(move |_, _, _| open_in_editor(&path))
                        .into_any_element()
                })
            });
        v_flex()
            .id("settings-categories")
            .overflow_y_scroll()
            .flex_none()
            .h_full()
            .w(px(if compact {
                if wallpaper { 50. } else { 60. }
            } else {
                176.
            }))
            .gap(px(8.))
            .when(!wallpaper, |nav| {
                nav.bg(colors.panel_background)
                    .p(px(if compact { 5. } else { 8. }))
            })
            .when(!compact && !wallpaper, |nav| {
                nav.child(
                    div().flex_none().px(px(12.)).pt(px(9.)).child(
                        Label::new(t!("settings-title"))
                            .size(LabelSize::Large)
                            .weight(FontWeight::SEMIBOLD),
                    ),
                )
            })
            .child(shortcuts)
            .child(secondary)
            .into_any_element()
    }

    pub(super) fn render_settings_page(
        &self,
        page: &SettingsPage,
        notice: Option<AnyElement>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let wallpaper = colors.is_wallpaper_mode();
        let error = cx.global::<settings::SettingsFile>().error.clone();
        let active = self.settings_section;
        let compact = window.viewport_size().width < px(810.);
        let small = compact || window.viewport_size().height < px(560.);
        let short = window.viewport_size().height < px(480.);
        let inset = if small { 12. } else { 20. };
        let (_, active_title) = active.label();
        let error_banner = error.map(|error| {
            h_flex()
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(8.))
                .bg(colors.error_background)
                .child(
                    Icon::new(IconName::Warning)
                        .size(IconSize::XSmall)
                        .color(Color::Error),
                )
                .child(
                    Label::new(t!("settings-file-unreadable", error = error))
                        .size(LabelSize::Small),
                )
        });
        let mut quick_controls = None;
        let active_body = match active {
            Section::Engine => self.render_pi_engine_section(page, cx),
            Section::Mcp => self.render_mcp_section(page, cx),
            Section::Packages => self.render_pi_plugins_section(page, cx),
            Section::Wallpaper => {
                let (quick, options) = self.render_wallpaper_section(page, short, cx);
                quick_controls = Some(quick);
                options
            }
            Section::Setups => self.render_setups(cx),
            Section::Models => {
                let mut out = Vec::new();
                out.extend(self.render_providers_setup(cx));
                out.extend(self.render_providers(cx));
                out.push(self.render_custom_models_section(page, cx));
                out.push(self.render_llama_section(page, cx));
                out
            }
            Section::Appearance | Section::Language => self.render_preferences(page, cx),
        };

        let gallery =
            (active == Section::Wallpaper).then(|| self.render_wallpaper_gallery(page, short, cx));
        let nav = self.settings_navigation(page, compact, cx);
        let header = h_flex()
            .flex_none()
            .w_full()
            .pl(px(inset))
            .pr(px(10.))
            .h(px(if wallpaper || small { 46. } else { 56. }))
            .gap(px(10.))
            .map(|bar| colors.wallpaper_block(bar))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .text_size(px(17.))
                    .line_height(px(23.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(active_title),
            )
            .when(active == Section::Wallpaper && wallpaper, |header| {
                header.child(self.reset_glass_button(cx))
            })
            .child(
                IconButton::new("close-settings-modal", IconName::Close)
                    .size(ButtonSize::Medium)
                    .icon_size(IconSize::Small)
                    .tooltip(Tooltip::with_keys(t!("hub-close-settings"), "Esc"))
                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
            );
        let right_pane = v_flex()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .when(wallpaper, |pane| pane.gap(px(8.)))
            .child(header)
            .children(notice)
            .child(
                v_flex()
                    .id("settings-page")
                    .flex_1()
                    .min_h(px(0.))
                    .track_scroll(&page.scroll)
                    .overflow_y_scroll()
                    .when(!wallpaper, |body| body.px(px(inset)))
                    .pb(px(16.))
                    .gap(px(8.))
                    .children(error_banner)
                    .children(quick_controls)
                    .children(active_body.into_iter().map(|content| {
                        if !wallpaper {
                            return content;
                        }
                        colors
                            .wallpaper_block(v_flex().flex_none().w_full().px(px(12.)).py(px(6.)))
                            .child(content)
                            .into_any_element()
                    }))
                    .children(gallery.into_iter().flatten()),
            );
        div()
            .id("settings-modal-backdrop")
            .when(active == Section::Wallpaper, |layer| {
                layer
                    .on_mouse_move(cx.listener(Self::drag_wallpaper_slider))
                    .capture_any_mouse_up(cx.listener(Self::release_wallpaper_slider))
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(Self::release_wallpaper_slider),
                    )
            })
            .track_focus(&page.focus_handle)
            .key_context(SETTINGS_MODAL_CONTEXT)
            .on_action(cx.listener(|this, _: &CloseSettings, _, cx| this.close_settings(cx)))
            .occlude()
            .absolute()
            .top(px(TITLE_BAR_HEIGHT))
            .left_0()
            .right_0()
            .bottom_0()
            .flex()
            .items_center()
            .justify_center()
            .p(px(if small { 10. } else { 24. }))
            .when(!wallpaper, |backdrop| backdrop.bg(gpui::rgba(0x00000066)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_settings(cx)),
            )
            .child(
                h_flex()
                    .id("settings-modal-card")
                    .w_full()
                    .max_w(px(if wallpaper { 870. } else { 940. }))
                    .h_full()
                    .max_h(px(660.))
                    .when(wallpaper, |group| group.gap(px(10.)))
                    .when(!wallpaper, |card| {
                        card.rounded(px(12.))
                            .overflow_hidden()
                            .bg(colors.editor_background)
                            .border_1()
                            .border_color(colors.border)
                            .shadow_md()
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(nav)
                    .child(right_pane),
            )
            .into_any_element()
    }
}
