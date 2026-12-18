//! [INPUT]: HubView、主题、项目的 Pi 配置、壁纸滑轨状态、原生微信桥接探测与各分类渲染器。
//! [OUTPUT]: 提供分类切换及壳内的助理口吻、外观、Windows 托盘/通知/自启、微信随软保活/桥接状态/模式与电脑同步手机开关和语言控件。
//! [POS]: 每次只构建当前分类，保持会话原位。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{
    AnyElement, App, Context, ElementId, Entity, FontWeight, SharedString, Window, div, point, px,
};
use serde_json::{Value, json};

use super::{
    HubView, ReloadAllSessions, SETTINGS_FIELD_CONTEXT, SettingsPage, WIDE_CONTENT_WIDTH,
    open_in_editor,
};
use crate::platform;
use crate::sessions;
use crate::settings::{self, BuiltinTheme, Settings, ThemeChoice, ThemeMode, VoiceMode};
#[cfg(target_os = "windows")]
use crate::settings::{CloseBehavior, WakeHotkeyStatus};
use crate::text_input::TextInput;
#[cfg(target_os = "windows")]
use crate::ui::toast;
use crate::ui::{pi_gui_theme, prelude::*};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Section {
    #[default]
    Engine,
    Models,
    Mcp,
    Setups,
    Wallpaper,
    Appearance,
    Language,
    Packages,
}

fn group(title: SharedString) -> impl IntoElement {
    div().pt(px(12.)).pb(px(4.)).child(
        Label::new(title)
            .color(Color::Muted)
            .weight(FontWeight::MEDIUM),
    )
}

impl HubView {
    fn commit_assistant_prompt(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let prompt = page.assistant_prompt.read(cx).text().trim().to_string();
        if prompt != Settings::get(cx).assistant_prompt {
            settings::set(cx, "assistant_prompt", json!(prompt));
        }
    }

    /// 口吻是外壳偏好。只在创建 Pi 对话进程时读取，不写入 Pi 配置。
    pub(super) fn render_voice_setting(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let mode = Settings::get(cx).assistant_voice;
        let choices = [
            (
                VoiceMode::Personal,
                json!(true),
                "voice-personal",
                t!("assistant-voice-personal"),
            ),
            (
                VoiceMode::Pi,
                json!(false),
                "voice-pi",
                t!("assistant-voice-original"),
            ),
            (
                VoiceMode::Custom,
                json!("custom"),
                "voice-custom",
                t!("assistant-voice-custom"),
            ),
        ];
        let voice = h_flex()
            .flex_wrap()
            .gap(px(4.))
            .children(choices.into_iter().map(|(choice, raw, id, label)| {
                Button::new(id, label)
                    .toggle_state(mode == choice)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        if Settings::get(cx).assistant_voice != choice {
                            settings::set(cx, "assistant_voice", raw.clone());
                        }
                    }))
            }));
        let header = super::wallpaper_page::borderless_row(
            t!("assistant-voice-title"),
            t!("assistant-voice-about"),
            voice.into_any_element(),
        );
        if mode != VoiceMode::Custom {
            return header.into_any_element();
        }
        let agents_md_path = Settings::get(cx)
            .launch(&self.viewed_setup(cx))
            .agent_directory()
            .map(|dir| dir.join("AGENTS.md"));
        let editor = v_flex()
            .gap(px(6.))
            .pb(px(8.))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.editor_background)
                            .key_context(SETTINGS_FIELD_CONTEXT)
                            .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                                this.commit_assistant_prompt(cx);
                            }))
                            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                this.commit_assistant_prompt(cx);
                            }))
                            .child(page.assistant_prompt.clone()),
                    )
                    .child(
                        Button::new("assistant-prompt-save", t!("assistant-prompt-save"))
                            .icon(IconName::Check)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Filled)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.commit_assistant_prompt(cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(
                        Button::new("assistant-prompt-reload", t!("assistant-prompt-reload"))
                            .icon(IconName::Refresh)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.commit_assistant_prompt(cx);
                                window.dispatch_action(Box::new(ReloadAllSessions), cx);
                            })),
                    )
                    .when_some(agents_md_path, |row, path| {
                        row.child(
                            Button::new(
                                "assistant-prompt-agents",
                                t!("assistant-prompt-open-agents"),
                            )
                            .icon(IconName::File)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(move |_, _, _| {
                                if !path.exists() {
                                    if let Some(parent) = path.parent() {
                                        let _ = std::fs::create_dir_all(parent);
                                    }
                                    let _ = std::fs::write(&path, "# AGENTS.md\n\n");
                                }
                                open_in_editor(&path);
                            }),
                        )
                    })
                    .child(
                        Button::new("assistant-prompt-setups", t!("assistant-prompt-per-setup"))
                            .icon(IconName::ListTree)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.select_settings_section(Section::Setups, window, cx);
                            })),
                    ),
            );
        v_flex()
            .border_b_1()
            .border_color(colors.border_variant)
            .child(header)
            .child(editor)
            .into_any_element()
    }

    pub(super) fn select_settings_section(
        &mut self,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(section, Section::Engine | Section::Packages | Section::Mcp) {
            self.follow_pi_scope(cx);
        }
        let Some(page) = &mut self.settings_page else {
            return;
        };
        self.settings_section = section;
        page.more_categories |= section.is_secondary();
        page.recording_hotkey = false;
        page.hotkey_hint = None;
        page.scroll.set_offset(point(px(0.), px(0.)));
        page.wallpaper_controls.stop_drag();
        window.focus(&page.focus_handle);
        self.focus_active_chat = false;
        let load_mcp = section == Section::Mcp && page.mcp.overview.is_none();
        if section == Section::Models {
            self.show_providers_of(self.viewed_setup(cx), cx);
            self.ensure_providers(cx);
            self.load_custom_models(cx);
        } else if load_mcp {
            self.load_mcp_overview(true, cx);
        } else if section == Section::Setups {
            self.ensure_setup_fields(cx);
        } else if section == Section::Language {
            self.ensure_plugin_fields(cx);
        }
        crate::wallpaper::WallpaperStore::global(cx).update(cx, |store, cx| {
            store.set_gallery_open(section == Section::Wallpaper, cx)
        });
        cx.notify();
    }

    pub(super) fn render_preferences(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let current = Settings::get(cx).clone();
        let row = |title: SharedString, description: SharedString, control: AnyElement| {
            super::wallpaper_page::borderless_row(title, description, control).into_any_element()
        };
        // A segmented control, as in Zed's settings.
        let segmented =
            |key: &'static str, options: Vec<(Value, String, bool)>, cx: &mut Context<Self>| {
                h_flex()
                    .when(options.len() > 3, |this| this.flex_wrap().max_w(px(320.)))
                    .p(px(2.))
                    .gap(px(2.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .bg(colors.element_background)
                    .children(options.into_iter().map(|(value, label, selected)| {
                        div()
                            .id(ElementId::Name(format!("{key}-{label}").into()))
                            .h(px(28.))
                            .px(px(8.))
                            .flex()
                            .items_center()
                            .rounded(px(6.))
                            .border_1()
                            .cursor_pointer()
                            .when(selected, |this| {
                                this.bg(colors.elevated_surface_background)
                                    .border_color(colors.border)
                            })
                            .when(!selected, |this| {
                                this.border_color(gpui::transparent_black())
                                    .hover(|style| style.bg(colors.ghost_element_hover))
                            })
                            .on_click(cx.listener(move |_, _, _, cx| {
                                settings::set(cx, key, value.clone());
                            }))
                            .child(Label::new(label).size(LabelSize::Small).color(if selected {
                                Color::Default
                            } else {
                                Color::Muted
                            }))
                    }))
                    .into_any_element()
            };
        if self.settings_section == Section::Language {
            // The language of the interface: what the system has, or one of the
            // catalogs.
            let languages = cx.global::<crate::i18n::UserLanguages>();
            let language_setting = current.language.clone();
            let follows_system = language_setting.eq_ignore_ascii_case(crate::i18n::SYSTEM);
            let language_options: Vec<(Value, String, bool)> = std::iter::once((
                json!(crate::i18n::SYSTEM),
                t!("settings-language-system"),
                follows_system,
            ))
            .chain(languages.available.iter().map(|language| {
                (
                    json!(language.code),
                    language.name.clone(),
                    !follows_system && language.code.eq_ignore_ascii_case(&language_setting),
                )
            }))
            .collect();
            let language_problems = languages.problems.clone();
            let languages_directory = languages.directory.clone().unwrap_or_default();
            let languages_label = sessions::display_path(&languages_directory);
            let language_control = segmented("language", language_options, cx);
            let own_languages_control = h_flex()
                .gap(px(8.))
                .child(
                    Button::new("new-language", t!("settings-new-language"))
                        .icon(IconName::Plus)
                        .on_click(cx.listener({
                            let directory = languages_directory.clone();
                            move |this, _, _, cx| match crate::i18n::create_language_file(
                                &directory,
                            ) {
                                Ok((path, code)) => {
                                    settings::set(cx, "language", json!(code));
                                    open_in_editor(&path);
                                }
                                Err(error) => {
                                    this.notice = Some((
                                        t!("settings-could-not-create-a-language", error = error),
                                        Color::Warning,
                                    ));
                                    cx.notify();
                                }
                            }
                        })),
                )
                .child(
                    IconButton::new("open-languages-folder", IconName::FolderOpen)
                        .tooltip(Tooltip::text(t!("settings-open-the-languages-folder")))
                        .on_click(move |_, _, _| {
                            std::fs::create_dir_all(&languages_directory).ok();
                            platform::reveal_in_file_manager(&languages_directory);
                        }),
                )
                .into_any_element();
            let language_banner = (!language_problems.is_empty()).then(|| {
                v_flex()
                    .mt(px(8.))
                    .gap(px(4.))
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(6.))
                    .bg(colors.warning_background)
                    .children(language_problems.into_iter().map(|problem| {
                        h_flex()
                            .gap(px(8.))
                            .child(
                                Icon::new(IconName::Warning)
                                    .size(IconSize::XSmall)
                                    .color(Color::Warning),
                            )
                            .child(Label::new(problem).size(LabelSize::Small))
                    }))
            });

            // Each plugin with settings gets its own group after the app's own.
            let mut plugin_rows: Vec<AnyElement> = Vec::new();
            for (name, settings) in self.plugins.read(cx).settings_sections() {
                plugin_rows.push(group(name).into_any_element());
                for setting in settings {
                    let control = self.render_plugin_setting(page, &setting, &current, cx);
                    plugin_rows.push(row(
                        setting.title.clone(),
                        setting.description.clone().unwrap_or_default(),
                        control,
                    ));
                }
            }
            let mut out: Vec<AnyElement> = vec![
                row(
                    t!("settings-language").into(),
                    t!("settings-language-about").into(),
                    language_control,
                ),
                row(
                    t!("settings-your-languages").into(),
                    t!("settings-your-languages-about", folder = languages_label).into(),
                    own_languages_control,
                ),
            ];
            if let Some(banner) = language_banner {
                out.push(banner.into_any_element());
            }
            out.extend(plugin_rows);
            return out;
        }
        let user_themes = cx.global::<settings::UserThemes>();
        let (selected_builtin, selected_custom) =
            match ThemeChoice::from_setting(&current.theme, &user_themes.themes) {
                ThemeChoice::Builtin(theme) => (Some(theme), None),
                ThemeChoice::Custom(theme) => (None, Some(theme.name.clone())),
                ThemeChoice::Missing => (None, None),
            };
        let themes_directory = user_themes.directory.clone();
        let theme_names: Vec<SharedString> = user_themes
            .themes
            .iter()
            .map(|theme| theme.name.clone())
            .collect();
        let theme_problems: Vec<String> = user_themes
            .theme_error
            .iter()
            .cloned()
            .chain(
                user_themes
                    .errors
                    .iter()
                    .map(|error| t!("settings-theme-not-loaded", error = error)),
            )
            .collect();
        let builtin = selected_builtin.unwrap_or_default();
        let palette_control = segmented(
            "theme",
            {
                // Ayu, the default, comes first; the rest keep their order.
                let mut presets: Vec<_> = pi_gui_theme::presets().collect();
                presets.sort_by_key(|(preset, _)| *preset != "ayu");
                presets
                    .into_iter()
                    .map(|(preset, name)| {
                        let choice = BuiltinTheme { preset, ..builtin };
                        let selected = selected_builtin == Some(choice);
                        (json!(choice.setting()), name.to_string(), selected)
                    })
                    .collect()
            },
            cx,
        );
        let mode_control = segmented(
            "theme",
            ThemeMode::OPTIONS
                .into_iter()
                .map(|mode| {
                    let choice = BuiltinTheme { mode, ..builtin };
                    let selected = selected_builtin == Some(choice);
                    (json!(choice.setting()), mode.label(), selected)
                })
                .collect(),
            cx,
        );
        // A width typed into the file that is none of these selects nothing.
        let width_control = segmented(
            "content_max_width",
            vec![
                (
                    json!(settings::DEFAULT_CONTENT_WIDTH),
                    t!("settings-width-standard"),
                    current.content_max_width == Some(settings::DEFAULT_CONTENT_WIDTH),
                ),
                (
                    json!(WIDE_CONTENT_WIDTH),
                    t!("settings-width-wide"),
                    current.content_max_width == Some(WIDE_CONTENT_WIDTH),
                ),
                (
                    json!(settings::CONTENT_WIDTH_FULL),
                    t!("settings-width-full"),
                    current.content_max_width.is_none(),
                ),
            ],
            cx,
        );

        let custom_chips = (!theme_names.is_empty()).then(|| {
            h_flex()
                .flex_wrap()
                .min_w(px(0.))
                .max_w(px(320.))
                .p(px(2.))
                .gap(px(2.))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .children(theme_names.into_iter().map(|name| {
                    let selected = selected_custom.as_ref() == Some(&name);
                    div()
                        .id(ElementId::Name(format!("user-theme-{name}").into()))
                        .h(px(28.))
                        .px(px(8.))
                        .flex()
                        .items_center()
                        .rounded(px(6.))
                        .border_1()
                        .cursor_pointer()
                        .when(selected, |this| {
                            this.bg(colors.elevated_surface_background)
                                .border_color(colors.border)
                        })
                        .when(!selected, |this| {
                            this.border_color(gpui::transparent_black())
                                .hover(|style| style.bg(colors.ghost_element_hover))
                        })
                        .on_click({
                            let name = name.clone();
                            cx.listener(move |_, _, _, cx| {
                                settings::set(cx, "theme", json!(name.to_string()));
                            })
                        })
                        .child(Label::new(name).size(LabelSize::Small).color(if selected {
                            Color::Default
                        } else {
                            Color::Muted
                        }))
                }))
        });
        let custom_control = h_flex()
            .flex_wrap()
            .justify_end()
            .gap(px(8.))
            .children(custom_chips)
            .child(
                Button::new("new-theme", t!("settings-new-theme"))
                    .icon(IconName::Plus)
                    .on_click(
                        cx.listener(|this, _, _, cx| match settings::create_theme_file() {
                            Ok((path, name)) => {
                                settings::set(cx, "theme", json!(name));
                                open_in_editor(&path);
                            }
                            Err(error) => {
                                this.notice = Some((
                                    t!("settings-could-not-create-a-theme", error = error),
                                    Color::Warning,
                                ));
                                cx.notify();
                            }
                        }),
                    ),
            )
            .child(
                IconButton::new("open-themes-folder", IconName::FolderOpen)
                    .tooltip(Tooltip::text(t!("settings-open-the-themes-folder")))
                    .on_click(move |_, _, _| {
                        std::fs::create_dir_all(&themes_directory).ok();
                        platform::reveal_in_file_manager(&themes_directory);
                    }),
            )
            .into_any_element();
        let themes_label = sessions::display_path(&settings::themes_directory());
        let theme_banner = (!theme_problems.is_empty()).then(|| {
            v_flex()
                .mt(px(8.))
                .gap(px(4.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .bg(colors.warning_background)
                .children(theme_problems.into_iter().map(|problem| {
                    h_flex()
                        .gap(px(8.))
                        .child(
                            Icon::new(IconName::Warning)
                                .size(IconSize::XSmall)
                                .color(Color::Warning),
                        )
                        .child(Label::new(problem).size(LabelSize::Small))
                }))
        });

        let stepper = |key: &'static str, value: f32, cx: &mut Context<Self>| {
            let step = |delta: f32| {
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    let next = (value + delta).clamp(8., 32.);
                    settings::set(cx, key, json!(next as u64));
                }
            };
            let _ = cx;
            h_flex()
                .gap(px(4.))
                .child(
                    IconButton::new(
                        ElementId::Name(format!("{key}-down").into()),
                        IconName::Dash,
                    )
                    .tooltip(Tooltip::text(t!("settings-smaller")))
                    .on_click(step(-1.)),
                )
                .child(
                    div()
                        .w(px(44.))
                        .flex()
                        .justify_center()
                        .child(Label::new(format!("{} px", value as u64))),
                )
                .child(
                    IconButton::new(ElementId::Name(format!("{key}-up").into()), IconName::Plus)
                        .tooltip(Tooltip::text(t!("settings-larger")))
                        .on_click(step(1.)),
                )
                .into_any_element()
        };

        let field = |key: &'static str, input: &Entity<TextInput>, cx: &mut Context<Self>| {
            div()
                .w(px(220.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.border)
                .bg(colors.editor_background)
                .key_context(SETTINGS_FIELD_CONTEXT)
                .on_action(cx.listener(move |this, _: &crate::chat::Submit, _, cx| {
                    this.commit_font_field(key, cx)
                }))
                .on_mouse_down_out(
                    cx.listener(move |this, _, _, cx| this.commit_font_field(key, cx)),
                )
                .child(input.clone())
                .into_any_element()
        };
        let mut out: Vec<AnyElement> = vec![
            row(
                t!("settings-theme-palette").into(),
                t!("settings-theme-palette-about").into(),
                palette_control,
            ),
            row(
                t!("settings-theme-mode").into(),
                t!("settings-theme-mode-about").into(),
                mode_control,
            ),
            row(
                t!("settings-your-themes").into(),
                t!("settings-your-themes-about", folder = themes_label).into(),
                custom_control,
            ),
        ];
        if let Some(banner) = theme_banner {
            out.push(banner.into_any_element());
        }
        out.push(row(
            t!("settings-chat-width").into(),
            match current.content_max_width {
                Some(width) => t!("settings-chat-width-about", width = width),
                None => t!("settings-chat-width-full-about"),
            }
            .into(),
            width_control,
        ));
        out.push(group(t!("settings-fonts").into()).into_any_element());
        out.push(row(
            t!("settings-interface-font").into(),
            t!("settings-interface-font-about").into(),
            field("ui_font_family", &page.ui_font, cx),
        ));
        out.push(row(
            t!("settings-message-size").into(),
            t!("settings-message-size-about").into(),
            stepper("agent_font_size", current.agent_font_size, cx),
        ));
        out.push(row(
            t!("settings-code-font").into(),
            t!("settings-code-font-about").into(),
            field("buffer_font_family", &page.code_font, cx),
        ));
        out.push(row(
            t!("settings-code-size").into(),
            t!("settings-code-size-about").into(),
            stepper("buffer_font_size", current.buffer_font_size, cx),
        ));
        out.push(group(t!("settings-performance-group").into()).into_any_element());
        out.push(row(
            t!("settings-idle-hibernate").into(),
            t!("settings-idle-hibernate-about").into(),
            segmented(
                "idle_hibernate_minutes",
                vec![
                    (
                        json!(0),
                        t!("settings-hibernate-off"),
                        current.idle_hibernate_minutes == 0,
                    ),
                    (
                        json!(5),
                        t!("settings-hibernate-minutes", minutes = 5),
                        current.idle_hibernate_minutes == 5,
                    ),
                    (
                        json!(10),
                        t!("settings-hibernate-minutes", minutes = 10),
                        current.idle_hibernate_minutes == 10,
                    ),
                    (
                        json!(30),
                        t!("settings-hibernate-minutes", minutes = 30),
                        current.idle_hibernate_minutes == 30,
                    ),
                ],
                cx,
            ),
        ));
        #[cfg(target_os = "windows")]
        {
            out.push(group(t!("settings-tray-group").into()).into_any_element());
            out.push(row(
                t!("settings-tray-icon").into(),
                t!("settings-tray-icon-about").into(),
                segmented(
                    "tray_icon",
                    vec![
                        (json!(true), t!("wallpaper-on"), current.tray_icon),
                        (json!(false), t!("wallpaper-off"), !current.tray_icon),
                    ],
                    cx,
                ),
            ));
            if current.tray_icon {
                out.push(row(
                    t!("settings-close-behavior").into(),
                    t!("settings-close-behavior-about").into(),
                    segmented(
                        "close_behavior",
                        vec![
                            (
                                json!("ask"),
                                t!("settings-close-ask"),
                                current.close_behavior == CloseBehavior::Ask,
                            ),
                            (
                                json!("tray"),
                                t!("settings-close-tray"),
                                current.close_behavior == CloseBehavior::Tray,
                            ),
                            (
                                json!("quit"),
                                t!("settings-close-quit"),
                                current.close_behavior == CloseBehavior::Quit,
                            ),
                        ],
                        cx,
                    ),
                ));
            }
            out.push(self.render_wake_hotkey_row(page, &current, cx));
            out.push(row(
                t!("settings-bg-notify").into(),
                t!("settings-bg-notify-about").into(),
                segmented(
                    "background_notifications",
                    vec![
                        (
                            json!(true),
                            t!("wallpaper-on"),
                            current.background_notifications,
                        ),
                        (
                            json!(false),
                            t!("wallpaper-off"),
                            !current.background_notifications,
                        ),
                    ],
                    cx,
                ),
            ));
            let autostart_control = if platform::autostart::available() {
                let enabled = page.autostart_enabled;
                h_flex()
                    .gap(px(4.))
                    .child(
                        Button::new("autostart-on", t!("wallpaper-on"))
                            .size(ButtonSize::Compact)
                            .style(if enabled {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                match platform::autostart::set_enabled(true) {
                                    Ok(()) => {
                                        if let Some(p) = &mut this.settings_page {
                                            p.autostart_enabled = true;
                                        }
                                        toast::success(t!("toast-autostart-enabled"), cx);
                                    }
                                    Err(error) => toast::error(
                                        t!("toast-autostart-failed", error = error),
                                        cx,
                                    ),
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("autostart-off", t!("wallpaper-off"))
                            .size(ButtonSize::Compact)
                            .style(if !enabled {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                match platform::autostart::set_enabled(false) {
                                    Ok(()) => {
                                        if let Some(p) = &mut this.settings_page {
                                            p.autostart_enabled = false;
                                        }
                                        toast::info(t!("toast-autostart-disabled"), cx);
                                    }
                                    Err(error) => toast::error(
                                        t!("toast-autostart-failed", error = error),
                                        cx,
                                    ),
                                }
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            } else {
                Label::new(t!("settings-autostart-portable-only"))
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
                    .into_any_element()
            };
            out.push(row(
                t!("settings-autostart").into(),
                t!("settings-autostart-about").into(),
                autostart_control,
            ));
        }
        if self.weixin_bridge_probe.installed {
            let probe = &self.weixin_bridge_probe;
            let mut parts = vec![crate::weixin_bridge::status_label(probe)];
            if let Some(pid) = probe.pid {
                let label = format!("PID {pid}");
                if !parts[0].contains(&label) {
                    parts.push(label);
                }
            }
            if let Some(workspace) = &probe.workspace {
                parts.push(sessions::display_path(workspace));
            }
            if let Some(error) = &self.weixin_bridge_error {
                parts.push(error.clone());
            }
            let description: SharedString = parts.join(" · ").into();
            let busy = self.weixin_bridge_busy;
            let stopped = matches!(
                probe.state,
                crate::weixin_bridge::BridgeState::Stopped
                    | crate::weixin_bridge::BridgeState::NotInstalled
            );
            let mut controls = h_flex().flex_wrap().justify_end().gap(px(6.)).child(
                Button::new("settings-weixin-open-live", t!("weixin-action-open-live"))
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Filled)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_or_focus_weixin_mirror(true, cx);
                    })),
            );
            if stopped {
                controls = controls.child(
                    Button::new("settings-weixin-start", t!("weixin-action-start"))
                        .size(ButtonSize::Compact)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.run_weixin_bridge_action(
                                crate::weixin_bridge::BridgeAction::Start,
                                cx,
                            );
                        })),
                );
            } else {
                controls = controls
                    .child(
                        Button::new("settings-weixin-restart", t!("weixin-action-restart"))
                            .size(ButtonSize::Compact)
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.run_weixin_bridge_action(
                                    crate::weixin_bridge::BridgeAction::Restart,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("settings-weixin-stop", t!("weixin-action-stop"))
                            .size(ButtonSize::Compact)
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.run_weixin_bridge_action(
                                    crate::weixin_bridge::BridgeAction::Stop,
                                    cx,
                                );
                            })),
                    );
            }
            if let Some(log) = probe.log_path.clone() {
                controls = controls.child(
                    Button::new("settings-weixin-log", t!("weixin-action-log"))
                        .size(ButtonSize::Compact)
                        .disabled(busy)
                        .on_click(move |_, _, _| {
                            platform::reveal_in_file_manager(&log);
                        }),
                );
            }
            out.push(row(
                t!("settings-weixin-bridge").into(),
                description,
                controls.into_any_element(),
            ));
            out.push(row(
                t!("settings-weixin-bridge-mode").into(),
                t!("settings-weixin-bridge-mode-about").into(),
                segmented(
                    "wechat_bridge_mode",
                    vec![
                        (
                            json!("independent"),
                            t!("settings-weixin-mode-independent"),
                            current.wechat_bridge_mode
                                == crate::settings::WechatBridgeMode::Independent,
                        ),
                        (
                            json!("follow_iqpi"),
                            t!("settings-weixin-mode-follow"),
                            current.wechat_bridge_mode
                                == crate::settings::WechatBridgeMode::FollowIqpi,
                        ),
                    ],
                    cx,
                ),
            ));
            out.push(row(
                t!("settings-weixin-sync-phone").into(),
                t!("settings-weixin-sync-phone-about").into(),
                segmented(
                    "wechat_sync_pc_to_phone",
                    vec![
                        (
                            json!(true),
                            t!("wallpaper-on"),
                            current.wechat_sync_pc_to_phone,
                        ),
                        (
                            json!(false),
                            t!("wallpaper-off"),
                            !current.wechat_sync_pc_to_phone,
                        ),
                    ],
                    cx,
                ),
            ));
        } else {
            out.push(row(
                t!("settings-wechat-auto-connect").into(),
                t!("settings-wechat-auto-connect-about").into(),
                segmented(
                    "wechat_auto_connect",
                    vec![
                        (json!(true), t!("wallpaper-on"), current.wechat_auto_connect),
                        (
                            json!(false),
                            t!("wallpaper-off"),
                            !current.wechat_auto_connect,
                        ),
                    ],
                    cx,
                ),
            ));
        }
        out
    }

    pub fn is_recording_hotkey(&self) -> bool {
        self.settings_page
            .as_ref()
            .is_some_and(|p| p.recording_hotkey)
    }

    pub(super) fn capture_wake_hotkey(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        if !page.recording_hotkey {
            return;
        }
        let mods = keystroke.modifiers;
        let plain = !mods.control && !mods.alt && !mods.shift && !mods.platform;
        if plain && keystroke.key == "escape" {
            page.recording_hotkey = false;
            page.hotkey_hint = None;
            cx.notify();
            return;
        }
        if plain && matches!(keystroke.key.as_str(), "backspace" | "delete") {
            page.recording_hotkey = false;
            page.hotkey_hint = None;
            page.wake_hotkey_input
                .update(cx, |i, cx| i.set_text("", cx));
            settings::set(cx, "wake_hotkey", json!(null));
            cx.notify();
            return;
        }
        let Some(candidate) = crate::platform::hotkey::format_gpui_keystroke(keystroke) else {
            return;
        };
        match crate::platform::hotkey::parse_hotkey(&candidate) {
            Ok(spec) => {
                let canonical = crate::platform::hotkey::format_hotkey(spec);
                page.recording_hotkey = false;
                page.hotkey_hint = None;
                page.wake_hotkey_input
                    .update(cx, |i, cx| i.set_text(canonical.clone(), cx));
                settings::set(cx, "wake_hotkey", json!(canonical));
            }
            Err(err) => {
                page.hotkey_hint = Some(err);
            }
        }
        cx.notify();
    }

    #[cfg(target_os = "windows")]
    fn commit_wake_hotkey_field(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let raw = page.wake_hotkey_input.read(cx).text().trim().to_string();
        if raw.is_empty() {
            page.hotkey_hint = None;
            if Settings::get(cx).wake_hotkey.is_some() {
                settings::set(cx, "wake_hotkey", json!(null));
            }
            cx.notify();
            return;
        }
        match crate::platform::hotkey::parse_hotkey(&raw) {
            Ok(spec) => {
                let canonical = crate::platform::hotkey::format_hotkey(spec);
                page.hotkey_hint = None;
                page.wake_hotkey_input
                    .update(cx, |i, cx| i.set_text(canonical.clone(), cx));
                if Settings::get(cx).wake_hotkey.as_deref() != Some(canonical.as_str()) {
                    settings::set(cx, "wake_hotkey", json!(canonical));
                }
            }
            Err(err) => {
                page.hotkey_hint = Some(err);
            }
        }
        cx.notify();
    }

    #[cfg(target_os = "windows")]
    fn render_wake_hotkey_row(
        &self,
        page: &SettingsPage,
        current: &Settings,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let status = cx.global::<WakeHotkeyStatus>().clone();
        let input = page.wake_hotkey_input.clone();
        let recording = page.recording_hotkey;

        let controls = h_flex()
            .flex_wrap()
            .justify_end()
            .gap(px(6.))
            .child(
                div()
                    .w(px(164.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(if recording {
                        colors.border_focused
                    } else {
                        colors.border
                    })
                    .bg(colors.editor_background)
                    .key_context(SETTINGS_FIELD_CONTEXT)
                    .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                        this.commit_wake_hotkey_field(cx);
                    }))
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.commit_wake_hotkey_field(cx);
                    }))
                    .child(input.clone()),
            )
            .child(
                Button::new(
                    "wake-hotkey-record",
                    if recording {
                        t!("settings-hotkey-recording")
                    } else {
                        t!("settings-hotkey-record")
                    },
                )
                .size(ButtonSize::Compact)
                .style(if recording {
                    ButtonStyle::Filled
                } else {
                    ButtonStyle::Subtle
                })
                .toggle_state(recording)
                .on_click(cx.listener(|this, _, window, cx| {
                    if let Some(page) = &mut this.settings_page {
                        page.recording_hotkey = !page.recording_hotkey;
                        page.hotkey_hint = None;
                        if page.recording_hotkey {
                            window.focus(&page.focus_handle);
                        }
                        cx.notify();
                    }
                })),
            )
            .when(current.wake_hotkey.is_some(), |row| {
                row.child(
                    Button::new("wake-hotkey-clear", t!("settings-hotkey-clear"))
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(page) = &mut this.settings_page {
                                page.recording_hotkey = false;
                                page.hotkey_hint = None;
                            }
                            input.update(cx, |i, cx| i.set_text("", cx));
                            settings::set(cx, "wake_hotkey", json!(null));
                            cx.notify();
                        })),
                )
            });

        let note = if let Some(hint) = &page.hotkey_hint {
            Some(
                Label::new(hint.clone())
                    .size(LabelSize::XSmall)
                    .color(Color::Warning)
                    .into_any_element(),
            )
        } else if let Some(err) = &status.error {
            Some(
                Label::new(err.clone())
                    .size(LabelSize::XSmall)
                    .color(Color::Error)
                    .into_any_element(),
            )
        } else {
            status.registered.as_ref().map(|key| {
                h_flex()
                    .gap(px(6.))
                    .child(Indicator::dot(Color::Success))
                    .child(
                        Label::new(t!("settings-hotkey-active", key = key))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                    .into_any_element()
            })
        };

        v_flex()
            .gap(px(4.))
            .child(super::wallpaper_page::borderless_row(
                t!("settings-wake-hotkey"),
                t!("settings-wake-hotkey-about"),
                controls.into_any_element(),
            ))
            .children(note)
            .into_any_element()
    }
}
