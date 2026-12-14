//! Wallpaper management section rendered inside Settings.
//!
//! Pure Rust + GPUI UI mirroring Hermes's `umi-wallpaper` workflow:
//! zero image copying, external folder linking, global 0..=95% darkening
//! slider + direct numeric input, fit mode, timed rotation, wallpaper accent
//! color, and paginated lightweight thumbnails (released immediately when
//! leaving Settings). Uses soft translucent cards without harsh divider lines.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent,
    ObjectFit, Pixels, SharedString, canvas, div, img, px,
};

use super::{HubView, SETTINGS_FIELD_CONTEXT, SettingsPage};
use crate::ui::prelude::*;
use crate::wallpaper::{AccentMode, DisplayMode, MAX_DIM, WallpaperFit, WallpaperStore};

impl HubView {
    pub(super) fn commit_wallpaper_dim_input(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let raw = page.wallpaper_dim_input.read(cx).text().trim().to_string();
        let cleaned = raw.trim_end_matches('%').trim();
        let store = WallpaperStore::global(cx);
        if let Ok(val) = cleaned.parse::<u16>() {
            let clamped = (val.min(u16::from(MAX_DIM))) as u8;
            store.update(cx, |wp, cx| wp.set_dim(clamped, cx));
            let formatted = clamped.to_string();
            if raw != formatted {
                page.wallpaper_dim_input
                    .update(cx, |input, cx| input.set_text(formatted, cx));
            }
        } else {
            let current = store.read(cx).current_dim().to_string();
            page.wallpaper_dim_input
                .update(cx, |input, cx| input.set_text(current, cx));
        }
    }

    pub(super) fn set_wallpaper_dim_from_ui(&mut self, dim: u8, cx: &mut Context<Self>) {
        let clamped = dim.min(MAX_DIM);
        WallpaperStore::global(cx).update(cx, |wp, cx| wp.set_dim(clamped, cx));
        if let Some(page) = &self.settings_page {
            let text = clamped.to_string();
            if page.wallpaper_dim_input.read(cx).text() != text {
                page.wallpaper_dim_input
                    .update(cx, |input, cx| input.set_text(text, cx));
            }
        }
    }

    pub(super) fn render_wallpaper_section(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let store = WallpaperStore::global(cx);
        let wp = store.read(cx);

        let mode = wp.mode();
        let fit = wp.fit();
        let accent_mode = wp.accent_mode();
        let accent_hex = wp.accent_hex().map(str::to_string);
        let accent_swatch = wp.effective_accent();
        let current_dim = wp.current_dim();
        let selected_path = wp.selected_path().map(|p| p.to_path_buf());
        let folders = wp.folders().to_vec();
        let gallery_page = wp.gallery_page();
        let page_count = wp.page_count();
        let total_items = wp.items().len();
        let page_items: Vec<_> = wp
            .page_items()
            .iter()
            .map(|item| (item.clone(), wp.thumbnail(&item.path)))
            .collect();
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
                .on_click(cx.listener(move |_, _, _, cx| {
                    WallpaperStore::global(cx).update(cx, |wp, cx| wp.set_mode(target, cx));
                }))
        };
        elements.push(
            borderless_row(
                t!("wallpaper-mode"),
                t!("wallpaper-mode-about"),
                h_flex()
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
                    ))
                    .into_any_element(),
            )
            .into_any_element(),
        );

        // Row 2: Source actions (Connect folder / Add image / Refresh / Next).
        let source_actions = h_flex()
            .gap(px(6.))
            .flex_wrap()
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
            .child(
                Button::new("wp-refresh", t!("wallpaper-refresh"))
                    .icon(IconName::Refresh)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .on_click(cx.listener(|_, _, _, cx| {
                        WallpaperStore::global(cx)
                            .update(cx, |wp, cx| wp.refresh_folders(true, cx));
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
            borderless_row(
                t!("wallpaper-sources"),
                t!("wallpaper-sources-about"),
                source_actions.into_any_element(),
            )
            .into_any_element(),
        );

        // Connected folder pills (zero-copy links, frameless soft background).
        if !folders.is_empty() {
            let folder_list = v_flex().gap(px(6.)).children(
                folders.into_iter().enumerate().map(|(index, folder)| {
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
                            Button::new(("wp-disconnect", index), t!("wallpaper-disconnect"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    let path = path_for_disconnect.clone();
                                    WallpaperStore::global(cx)
                                        .update(cx, |wp, cx| wp.disconnect_folder(&path, cx));
                                })),
                        )
                }),
            );
            elements.push(folder_list.into_any_element());
        }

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

        // Row 4: Global dimming (0..=95%) — smooth draggable slider + free numeric input + -1/+1.
        let slider_bounds: Rc<Cell<Bounds<Pixels>>> = page.wallpaper_dim_slider.clone();
        let slider_bounds_for_canvas = slider_bounds.clone();
        let slider_bounds_for_down = slider_bounds.clone();
        let slider_bounds_for_move = slider_bounds.clone();
        let fill_ratio = (f32::from(current_dim) / f32::from(MAX_DIM)).clamp(0.0, 1.0);
        let track_width: f32 = 148.;
        let fill_px = (track_width * fill_ratio).clamp(0.0, track_width);

        let slider = div()
            .id("wp-dim-slider")
            .relative()
            .w(px(track_width))
            .h(px(24.))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if let Some(p) = &mut this.settings_page {
                        p.wallpaper_dim_dragging = true;
                    }
                    let dim = dim_from_position(event.position.x, slider_bounds_for_down.get());
                    this.set_wallpaper_dim_from_ui(dim, cx);
                }),
            )
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                let dragging = this
                    .settings_page
                    .as_ref()
                    .is_some_and(|p| p.wallpaper_dim_dragging);
                if !dragging {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    if let Some(p) = &mut this.settings_page {
                        p.wallpaper_dim_dragging = false;
                    }
                    return;
                }
                let dim = dim_from_position(event.position.x, slider_bounds_for_move.get());
                this.set_wallpaper_dim_from_ui(dim, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    if let Some(p) = &mut this.settings_page {
                        p.wallpaper_dim_dragging = false;
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    if let Some(p) = &mut this.settings_page {
                        p.wallpaper_dim_dragging = false;
                    }
                }),
            )
            .child(
                // Invisible canvas captures exact slider track bounds every frame.
                canvas(
                    move |bounds, _, _| {
                        slider_bounds_for_canvas.set(bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .w_full()
                    .h(px(5.))
                    .rounded_full()
                    .bg(gpui::rgba(0xffffff22))
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(px(fill_px))
                            .rounded_full()
                            .bg(colors.text_accent),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px((fill_px - 6.).clamp(0., track_width - 12.)))
                    .size(px(12.))
                    .rounded_full()
                    .bg(colors.text)
                    .shadow_sm(),
            );

        let dim_input = div()
            .w(px(52.))
            .rounded(px(6.))
            .bg(sub_card_bg)
            .key_context(SETTINGS_FIELD_CONTEXT)
            .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                this.commit_wallpaper_dim_input(cx);
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.commit_wallpaper_dim_input(cx);
            }))
            .child(page.wallpaper_dim_input.clone());

        let dim_controls = h_flex()
            .gap(px(6.))
            .child(
                IconButton::new("wp-dim-down", IconName::Dash)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(current_dim == 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let cur = WallpaperStore::global(cx).read(cx).current_dim();
                        this.set_wallpaper_dim_from_ui(cur.saturating_sub(1), cx);
                    })),
            )
            .child(slider)
            .child(
                IconButton::new("wp-dim-up", IconName::Plus)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(current_dim >= MAX_DIM)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let cur = WallpaperStore::global(cx).read(cx).current_dim();
                        this.set_wallpaper_dim_from_ui(cur.saturating_add(1), cx);
                    })),
            )
            .child(
                h_flex()
                    .gap(px(3.))
                    .child(dim_input)
                    .child(Label::new("%").size(LabelSize::Small).color(Color::Muted)),
            );

        elements.push(
            borderless_row(
                t!("wallpaper-dim"),
                t!("wallpaper-dim-about"),
                dim_controls.into_any_element(),
            )
            .into_any_element(),
        );

        // Row 5: Auto rotation.
        let rotation_presets: [u32; 4] = [10, 20, 30, 60];
        let rotation_controls = h_flex()
            .gap(px(4.))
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
                    WallpaperStore::global(cx).update(cx, |wp, cx| wp.set_accent_mode(target, cx));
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
                            row.child(Label::new(hex).size(LabelSize::XSmall).color(Color::Muted))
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

        // Gallery grid (3 columns, 12 items per page).
        if total_items == 0 {
            elements.push(
                div()
                    .mt(px(4.))
                    .px(px(12.))
                    .py(px(14.))
                    .rounded(px(8.))
                    .bg(sub_card_bg)
                    .child(
                        Label::new(t!("wallpaper-empty"))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                    .into_any_element(),
            );
        } else {
            let header = h_flex()
                .mt(px(6.))
                .justify_between()
                .child(
                    Label::new(t!("wallpaper-library-count", count = total_items))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .when(page_count > 1, |this| {
                    this.child(
                        h_flex()
                            .gap(px(6.))
                            .child(
                                Button::new("wp-page-prev", t!("wallpaper-prev-page"))
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Subtle)
                                    .disabled(gallery_page == 0)
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        WallpaperStore::global(cx).update(cx, |wp, cx| {
                                            wp.set_gallery_page(
                                                gallery_page.saturating_sub(1),
                                                cx,
                                            );
                                        });
                                    })),
                            )
                            .child(
                                Label::new(format!("{} / {}", gallery_page + 1, page_count))
                                    .size(LabelSize::Small)
                                    .color(Color::Muted),
                            )
                            .child(
                                Button::new("wp-page-next", t!("wallpaper-next-page"))
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Subtle)
                                    .disabled(gallery_page + 1 >= page_count)
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        WallpaperStore::global(cx).update(cx, |wp, cx| {
                                            wp.set_gallery_page(gallery_page + 1, cx);
                                        });
                                    })),
                            ),
                    )
                });
            elements.push(header.into_any_element());

            let rows = v_flex().gap(px(8.)).children(
                page_items.chunks(3).enumerate().map(|(row_idx, chunk)| {
                    h_flex()
                        .gap(px(8.))
                        .w_full()
                        .children(chunk.iter().enumerate().map(|(col_idx, (item, thumb))| {
                            let idx = row_idx * 3 + col_idx;
                            let is_selected = selected_path.as_ref() == Some(&item.path)
                                && mode == DisplayMode::Wallpaper;
                            let select_path = item.path.clone();
                            let remove_path = item.folder.is_none().then(|| item.path.clone());
                            let item_name = item.name.clone();
                            let group_name: SharedString = format!("wp-card-{idx}").into();

                            v_flex()
                                .id(("wp-card", idx))
                                .group(group_name.clone())
                                .flex_1()
                                .min_w(px(0.))
                                .rounded(px(8.))
                                .overflow_hidden()
                                .cursor_pointer()
                                .bg(sub_card_bg)
                                .when(is_selected, |this| {
                                    this.border_1().border_color(colors.text_accent)
                                })
                                .hover(|style| style.bg(colors.element_hover))
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    let path = select_path.clone();
                                    WallpaperStore::global(cx)
                                        .update(cx, |wp, cx| wp.select(path, true, cx));
                                }))
                                .child(
                                    div()
                                        .relative()
                                        .w_full()
                                        .h(px(96.))
                                        .bg(gpui::black())
                                        .overflow_hidden()
                                        .when_some(thumb.clone(), |this, image| {
                                            this.child(
                                                img(image)
                                                    .size_full()
                                                    .object_fit(ObjectFit::Cover),
                                            )
                                        })
                                        .when(thumb.is_none(), |this| {
                                            this.flex()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    Label::new("…")
                                                        .size(LabelSize::Small)
                                                        .color(Color::Muted),
                                                )
                                        })
                                        .when(is_selected, |this| {
                                            this.child(
                                                div()
                                                    .absolute()
                                                    .top(px(6.))
                                                    .left(px(6.))
                                                    .px(px(6.))
                                                    .py(px(2.))
                                                    .rounded(px(4.))
                                                    .bg(colors.elevated_surface_background)
                                                    .child(
                                                        Label::new(t!("wallpaper-active-badge"))
                                                            .size(LabelSize::XSmall)
                                                            .color(Color::Accent),
                                                    ),
                                            )
                                        })
                                        .when_some(remove_path, |this, path| {
                                            this.child(
                                                div()
                                                    .absolute()
                                                    .top(px(4.))
                                                    .right(px(4.))
                                                    .opacity(0.)
                                                    .group_hover(group_name, |style| {
                                                        style.opacity(1.)
                                                    })
                                                    .child(
                                                        IconButton::new(
                                                            ("wp-rm-file", idx),
                                                            IconName::Close,
                                                        )
                                                        .size(ButtonSize::Compact)
                                                        .icon_size(IconSize::XSmall)
                                                        .style(ButtonStyle::Filled)
                                                        .on_click(cx.listener(
                                                            move |_, _, _, cx| {
                                                                cx.stop_propagation();
                                                                let p = path.clone();
                                                                WallpaperStore::global(cx)
                                                                    .update(cx, |wp, cx| {
                                                                        wp.remove_direct_file(
                                                                            &p, cx,
                                                                        );
                                                                    });
                                                            },
                                                        )),
                                                    ),
                                            )
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .w_full()
                                        .px(px(8.))
                                        .py(px(5.))
                                        .child(
                                            div()
                                                .flex_1()
                                                .w_full()
                                                .min_w(px(0.))
                                                .text_size(px(12.))
                                                .font_weight(if is_selected {
                                                    FontWeight::MEDIUM
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(if is_selected {
                                                    colors.text_accent
                                                } else {
                                                    colors.text
                                                })
                                                .truncate()
                                                .child(item_name),
                                        ),
                                )
                        }))
                        .children((chunk.len()..3).map(|_| div().flex_1().min_w(px(0.))))
                }),
            );
            elements.push(rows.into_any_element());
        }

        elements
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

fn dim_from_position(mouse_x: Pixels, bounds: Bounds<Pixels>) -> u8 {
    let width = f32::from(bounds.size.width);
    if width <= 1.0 {
        return crate::wallpaper::DEFAULT_DIM;
    }
    let ratio = ((f32::from(mouse_x) - f32::from(bounds.origin.x)) / width).clamp(0.0, 1.0);
    (ratio * f32::from(MAX_DIM)).round() as u8
}

/// Clean frameless row used inside collapsible Settings cards (no dividing border lines).
pub(super) fn borderless_row(
    title: impl Into<SharedString>,
    about: impl Into<SharedString>,
    control: AnyElement,
) -> impl IntoElement {
    let about: SharedString = about.into();
    h_flex()
        .w_full()
        .py(px(8.))
        .px(px(6.))
        .gap(px(14.))
        .rounded(px(8.))
        .justify_between()
        .child(
            v_flex()
                .flex_1()
                .min_w(px(0.))
                .gap(px(2.))
                .child(Label::new(title))
                .when(!about.is_empty(), |this| {
                    this.child(
                        Label::new(about)
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                }),
        )
        .child(div().flex_none().child(control))
}
