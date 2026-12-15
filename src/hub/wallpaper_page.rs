//! [INPUT]: 壁纸库、玻璃与压暗控件、GPUI 输入事件。
//! [OUTPUT]: 提供背景模式、默认压暗、全部统一开关、玻璃与图库选项。
//! [POS]: 本页编辑全局设置。单图压暗由图库中的选中项编辑。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, SharedString, div, px};

use super::{HubView, SettingsPage, wallpaper_controls::Adjustment};
use crate::ui::prelude::*;
use crate::wallpaper::{AccentMode, DisplayMode, WallpaperFit, WallpaperStore};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Detail {
    Display,
    Library,
}

impl HubView {
    pub(super) fn render_wallpaper_section(
        &self,
        page: &SettingsPage,
        short: bool,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<AnyElement>) {
        let colors = cx.theme().colors.clone();
        let store = WallpaperStore::global(cx);
        let wp = store.read(cx);

        let mode = wp.mode();
        let fit = wp.fit();
        let accent_mode = wp.accent_mode();
        let accent_hex = wp.accent_hex().map(str::to_string);
        let accent_swatch = wp.effective_accent();
        let scanning = wp.scanning();
        let total_items = wp.items().len();
        let rotation_enabled = wp.rotation_enabled();
        let rotation_minutes = wp.rotation_minutes();
        let error = wp.error().map(str::to_string);
        let can_advance = total_items >= 2;

        let sub_card_bg = if colors.is_wallpaper_mode() {
            gpui::rgba(0xffffff0d).into()
        } else {
            colors.element_background
        };

        let mut elements: Vec<AnyElement> = Vec::new();

        if let Some(error) = error {
            elements.push(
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
                    .child(Label::new(error).size(LabelSize::Small))
                    .into_any_element(),
            );
        }

        // Row 1: Display mode (Normal / Wallpaper / Solid Black).
        let mode_segment = |id: &'static str, label: String, target: DisplayMode| {
            let active = mode == target;
            Button::new(id, label)
                .size(ButtonSize::Compact)
                .style(if active {
                    ButtonStyle::Filled
                } else {
                    ButtonStyle::Subtle
                })
                .toggle_state(active)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if target == DisplayMode::Wallpaper && total_items == 0 && !scanning {
                        this.prompt_wallpaper_files(cx);
                        return;
                    }
                    WallpaperStore::global(cx).update(cx, |wp, cx| wp.set_mode(target, cx));
                }))
        };
        let modes = h_flex()
            .flex_wrap()
            .gap(px(4.))
            .child(mode_segment(
                "wp-mode-normal",
                t!("wallpaper-mode-normal"),
                DisplayMode::Normal,
            ))
            .child(mode_segment(
                "wp-mode-image",
                t!("wallpaper-mode-wallpaper"),
                DisplayMode::Wallpaper,
            ))
            .child(mode_segment(
                "wp-mode-black",
                t!("wallpaper-mode-black"),
                DisplayMode::SolidBlack,
            ));

        let quick_control =
            |title: String, hint: String, min: f32, control: AnyElement, dim: bool| {
                v_flex()
                    .flex_1()
                    .min_w(px(min))
                    .gap(px(if short { 4. } else { 6. }))
                    .px(px(12.))
                    .py(px(if short { 4. } else { 10. }))
                    .map(|item| colors.wallpaper_block(item))
                    .when(!colors.is_wallpaper_mode(), |item| {
                        item.rounded(px(10.)).bg(colors.element_background)
                    })
                    .child(
                        h_flex()
                            .w_full()
                            .min_h(px(20.))
                            .flex_wrap()
                            .justify_between()
                            .child(
                                div()
                                    .id(gpui::ElementId::Name(title.clone().into()))
                                    .tooltip(Tooltip::text(hint))
                                    .child(
                                        Label::new(title)
                                            .size(LabelSize::Small)
                                            .color(Color::Muted),
                                    ),
                            )
                            .when(dim, |row| row.child(self.dim_switch(None, cx))),
                    )
                    .child(h_flex().w_full().min_h(px(30.)).child(control))
            };
        let quick = div()
            .flex()
            .flex_row()
            .flex_none()
            .w_full()
            .flex_wrap()
            .gap(px(8.))
            .child(quick_control(
                t!("wallpaper-mode"),
                t!("wallpaper-mode-about"),
                214.,
                modes.into_any_element(),
                false,
            ))
            .when(mode == DisplayMode::Wallpaper, |row| {
                row.children(Adjustment::ALL.map(|kind| {
                    let (title, hint) = kind.label();
                    let control = self.wallpaper_percent_control(page, kind, cx);
                    quick_control(
                        title,
                        hint,
                        252.,
                        control.into_any_element(),
                        kind == Adjustment::Dim,
                    )
                }))
            })
            .into_any_element();
        let option = |id: &'static str, label: String, detail: Detail| {
            let active = page.wallpaper_detail == Some(detail);
            Button::new(id, label)
                .size(ButtonSize::Compact)
                .icon(if active {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .toggle_state(active)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(page) = &mut this.settings_page {
                        page.wallpaper_detail = (!active).then_some(detail);
                        cx.notify();
                    }
                }))
        };
        let source_actions = h_flex()
            .flex_wrap()
            .gap(px(6.))
            .child(
                Button::new("wp-connect-folder", t!("wallpaper-connect-folder"))
                    .icon(IconName::FolderOpen)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Filled)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.prompt_wallpaper_folders(cx);
                    })),
            )
            .child(
                Button::new("wp-add-image", t!("wallpaper-add-image"))
                    .icon(IconName::Plus)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.prompt_wallpaper_files(cx);
                    })),
            )
            .when(can_advance, |this| {
                this.child(
                    Button::new("wp-next", t!("wallpaper-next"))
                        .icon(IconName::ChevronRight)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(|_, _, _, cx| {
                            WallpaperStore::global(cx).update(cx, |wp, cx| wp.advance(cx));
                        })),
                )
            });
        elements.push(
            h_flex()
                .flex_none()
                .w_full()
                .justify_between()
                .flex_wrap()
                .gap(px(8.))
                .py(px(4.))
                .child(source_actions)
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(4.))
                        .child(option(
                            "wp-display-options",
                            t!("wallpaper-more-options"),
                            Detail::Display,
                        ))
                        .child(option(
                            "wp-library-options",
                            if total_items > 0 {
                                format!("{} · {total_items}", t!("wallpaper-library-options"))
                            } else {
                                t!("wallpaper-library-options")
                            },
                            Detail::Library,
                        )),
                )
                .into_any_element(),
        );
        if page.wallpaper_detail == Some(Detail::Library) {
            elements.push(
                borderless_row(
                    t!("wallpaper-sources"),
                    t!("wallpaper-sources-about"),
                    h_flex()
                        .child(
                            Button::new("wp-refresh", t!("wallpaper-refresh"))
                                .icon(IconName::Refresh)
                                .loading(scanning)
                                .disabled(scanning)
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(cx.listener(|_, _, _, cx| {
                                    WallpaperStore::global(cx)
                                        .update(cx, |wp, cx| wp.refresh_folders(true, cx));
                                })),
                        )
                        .into_any_element(),
                )
                .into_any_element(),
            );
            let folders = wp.folders().to_vec();
            if !folders.is_empty() {
                let folder_list =
                    v_flex()
                        .gap(px(6.))
                        .children(folders.into_iter().enumerate().map(|(index, folder)| {
                            let path_for_disconnect = folder.path.clone();
                            let subtitle = if folder.missing {
                                t!("wallpaper-folder-missing")
                            } else {
                                t!("wallpaper-folder-count", count = folder.count)
                            };
                            h_flex()
                                .id(("wp-folder-row", index))
                                .w_full()
                                .justify_between()
                                .gap(px(8.))
                                .px(px(10.))
                                .py(px(7.))
                                .rounded(px(8.))
                                .bg(sub_card_bg)
                                .child(
                                    h_flex()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .gap(px(8.))
                                        .child(
                                            Icon::new(IconName::Folder)
                                                .size(IconSize::Small)
                                                .color(if folder.missing {
                                                    Color::Warning
                                                } else {
                                                    Color::Muted
                                                }),
                                        )
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .w_full()
                                                .min_w(px(0.))
                                                .overflow_hidden()
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .text_size(px(12.))
                                                        .truncate()
                                                        .child(folder.name),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .text_size(px(11.))
                                                        .text_color(colors.text_muted)
                                                        .truncate()
                                                        .child(format!(
                                                            "{} · {}",
                                                            folder.path.display(),
                                                            subtitle
                                                        )),
                                                ),
                                        ),
                                )
                                .child(
                                    Button::new(
                                        ("wp-disconnect", index),
                                        t!("wallpaper-disconnect"),
                                    )
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Subtle)
                                    .on_click(cx.listener(
                                        move |_, _, _, cx| {
                                            let path = path_for_disconnect.clone();
                                            WallpaperStore::global(cx).update(cx, |wp, cx| {
                                                wp.disconnect_folder(&path, cx)
                                            });
                                        },
                                    )),
                                )
                        }));
                elements.push(folder_list.into_any_element());
            }
        }
        if page.wallpaper_detail == Some(Detail::Display) {
            // Row 3: Fit mode (Cover / Contain / Stretch).
            let fit_segment = |id: &'static str, label: String, target: WallpaperFit| {
                let active = fit == target;
                Button::new(id, label)
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        WallpaperStore::global(cx).update(cx, |wp, cx| wp.set_fit(target, cx));
                    }))
            };
            elements.push(
                borderless_row(
                    t!("wallpaper-fit"),
                    t!("wallpaper-fit-about"),
                    h_flex()
                        .gap(px(4.))
                        .child(fit_segment(
                            "wp-fit-cover",
                            t!("wallpaper-fit-cover"),
                            WallpaperFit::Cover,
                        ))
                        .child(fit_segment(
                            "wp-fit-contain",
                            t!("wallpaper-fit-contain"),
                            WallpaperFit::Contain,
                        ))
                        .child(fit_segment(
                            "wp-fit-stretch",
                            t!("wallpaper-fit-stretch"),
                            WallpaperFit::Stretch,
                        ))
                        .into_any_element(),
                )
                .into_any_element(),
            );
            // Row 5: Auto rotation.
            let rotation_presets: [u32; 4] = [10, 20, 30, 60];
            let rotation_controls = h_flex()
                .gap(px(4.))
                .flex_wrap()
                .max_w(px(336.))
                .justify_end()
                .child(
                    Button::new("wp-rotation-off", t!("wallpaper-off"))
                        .size(ButtonSize::Compact)
                        .style(if !rotation_enabled {
                            ButtonStyle::Filled
                        } else {
                            ButtonStyle::Subtle
                        })
                        .toggle_state(!rotation_enabled)
                        .on_click(cx.listener(move |_, _, _, cx| {
                            WallpaperStore::global(cx).update(cx, |wp, cx| {
                                wp.set_rotation(false, wp.rotation_minutes(), cx);
                            });
                        })),
                )
                .children(rotation_presets.into_iter().map(|mins| {
                    let active = rotation_enabled && rotation_minutes == mins;
                    Button::new(
                        ("wp-rot-mins", mins as usize),
                        t!("wallpaper-minutes", count = mins),
                    )
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        WallpaperStore::global(cx)
                            .update(cx, |wp, cx| wp.set_rotation(true, mins, cx));
                    }))
                }));
            elements.push(
                borderless_row(
                    t!("wallpaper-rotation"),
                    t!("wallpaper-rotation-about"),
                    rotation_controls.into_any_element(),
                )
                .into_any_element(),
            );

            // Row 6: Accent color extraction.
            let accent_segment = |id: &'static str, label: String, target: AccentMode| {
                let active = accent_mode == target;
                Button::new(id, label)
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        WallpaperStore::global(cx)
                            .update(cx, |wp, cx| wp.set_accent_mode(target, cx));
                    }))
            };
            let accent_controls = h_flex()
                .gap(px(6.))
                .when_some(accent_swatch, |this, swatch| {
                    this.child(
                        h_flex()
                            .gap(px(5.))
                            .px(px(7.))
                            .h(px(24.))
                            .rounded(px(6.))
                            .bg(sub_card_bg)
                            .child(div().size(px(10.)).rounded_full().bg(swatch))
                            .when_some(accent_hex.clone(), |row, hex| {
                                row.child(
                                    Label::new(hex).size(LabelSize::XSmall).color(Color::Muted),
                                )
                            }),
                    )
                })
                .child(accent_segment(
                    "wp-accent-wallpaper",
                    t!("wallpaper-accent-wallpaper"),
                    AccentMode::Wallpaper,
                ))
                .child(accent_segment(
                    "wp-accent-theme",
                    t!("wallpaper-accent-theme"),
                    AccentMode::Theme,
                ));
            elements.push(
                borderless_row(
                    t!("wallpaper-accent"),
                    t!("wallpaper-accent-about"),
                    accent_controls.into_any_element(),
                )
                .into_any_element(),
            );
        }

        (quick, elements)
    }

    pub(super) fn prompt_wallpaper_folders(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_os = "macos")]
        let picker = crate::platform::pick_folders(t!("wallpaper-connect-folder"));
        #[cfg(not(target_os = "macos"))]
        let picker = {
            let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
                files: false,
                directories: true,
                multiple: true,
                prompt: Some(t!("wallpaper-connect-folder").into()),
            });
            async move {
                match paths.await {
                    Ok(Ok(paths)) => Ok(paths),
                    Ok(Err(error)) => Err(error.to_string()),
                    Err(_) => Ok(None),
                }
            }
        };
        self._prompt_task = cx.spawn(async move |_, cx| {
            if let Ok(Some(paths)) = picker.await {
                cx.update(|cx| {
                    WallpaperStore::global(cx).update(cx, |wp, cx| wp.connect_folders(paths, cx));
                })
                .ok();
            }
        });
    }

    pub(super) fn prompt_wallpaper_files(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t!("wallpaper-add-image").into()),
        });
        self._prompt_task = cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(paths))) = paths.await {
                cx.update(|cx| {
                    WallpaperStore::global(cx).update(cx, |wp, cx| wp.add_files(paths, cx));
                })
                .ok();
            }
        });
    }
}

/// 文字和控件在宽屏两端对齐，空间不足时整组控件换行。
pub(super) fn borderless_row(
    title: impl Into<SharedString>,
    about: impl Into<SharedString>,
    control: AnyElement,
) -> impl IntoElement {
    let about: SharedString = about.into();
    h_flex()
        .w_full()
        .flex_none()
        .flex_wrap()
        .py(px(8.))
        .gap(px(12.))
        .rounded(px(8.))
        .justify_between()
        .child(
            v_flex()
                .flex_1()
                .min_w(px(180.))
                .gap(px(2.))
                .child(Label::new(title))
                .when(!about.is_empty(), |this| {
                    this.child(Label::new(about).size(LabelSize::Small).color(Color::Muted))
                }),
        )
        .child(div().min_w(px(0.)).max_w_full().child(control))
}
