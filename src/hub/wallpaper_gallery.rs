//! [INPUT]: WallpaperStore 的当前页、单图偏好与缩略图。设置页提供滑轨状态。
//! [OUTPUT]: 提供选图、单图压暗、图库翻页和移除引用的操作。
//! [POS]: 只为选中的壁纸绘制滑轨。其他缩略图标注独立压暗值。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, FontWeight, ObjectFit, SharedString, div, img, px};

use super::{HubView, SettingsPage};
use crate::ui::prelude::*;
use crate::wallpaper::{DisplayMode, WallpaperStore};

impl HubView {
    fn wallpaper_dim_caption(
        &self,
        path: &std::path::Path,
        selected: bool,
        wp: &WallpaperStore,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let label = |text: String| Label::new(text).size(LabelSize::XSmall).color(Color::Muted);
        if wp.uniform_dim() {
            return selected.then(|| {
                div()
                    .id("wp-uniform-value")
                    .flex_none()
                    .tooltip(Tooltip::text(t!("wallpaper-dim-locked")))
                    .child(label(t!(
                        "wallpaper-dim-using-default",
                        percent = u32::from(wp.default_dim())
                    )))
                    .into_any_element()
            });
        }
        if selected {
            return Some(self.dim_switch(Some(path), cx).into_any_element());
        }
        let percent = u32::from(wp.image_dim(path)?);
        Some(
            div()
                .flex_none()
                .child(label(t!("wallpaper-preview", percent = percent)))
                .into_any_element(),
        )
    }

    pub(super) fn render_wallpaper_gallery(
        &self,
        page: &SettingsPage,
        short: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = &cx.theme().colors;
        let store = WallpaperStore::global(cx);
        let wp = store.read(cx);
        let mode = wp.mode();
        let selected_path = wp.selected_path();
        let uniform = wp.uniform_dim();
        let scanning = wp.scanning();
        let gallery_page = wp.gallery_page();
        let page_count = wp.page_count();
        let total_items = wp.items().len();
        let sub_card_bg = if colors.is_wallpaper_mode() {
            gpui::rgba(0xffffff0d).into()
        } else {
            colors.element_background
        };
        let mut elements = Vec::new();
        if total_items == 0 {
            elements.push(
                div()
                    .mt(px(4.))
                    .px(px(12.))
                    .py(px(14.))
                    .rounded(px(8.))
                    .bg(sub_card_bg)
                    .map(|empty| colors.wallpaper_block(empty))
                    .child(
                        Label::new(if scanning {
                            t!("wallpaper-scanning")
                        } else {
                            t!("wallpaper-empty")
                        })
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    )
                    .into_any_element(),
            );
        } else {
            if page_count > 1 {
                let pages = h_flex()
                    .gap(px(6.))
                    .child(
                        Button::new("wp-page-prev", t!("wallpaper-prev-page"))
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .disabled(gallery_page == 0)
                            .on_click(cx.listener(move |_, _, _, cx| {
                                WallpaperStore::global(cx).update(cx, |wp, cx| {
                                    wp.set_gallery_page(gallery_page.saturating_sub(1), cx);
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
                    );
                elements.push(
                    h_flex()
                        .flex_none()
                        .justify_between()
                        .gap(px(6.))
                        .flex_wrap()
                        .when(colors.is_wallpaper_mode(), |header| {
                            colors.wallpaper_block(header).px(px(12.)).py(px(4.))
                        })
                        .child(
                            Label::new(t!("wallpaper-library-count", count = total_items))
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        )
                        .child(pages)
                        .into_any_element(),
                );
            }

            let rows = v_flex().flex_none().gap(px(8.)).children(
                wp.page_items()
                    .chunks(3)
                    .enumerate()
                    .map(|(row_idx, chunk)| {
                        h_flex()
                            .gap(px(8.))
                            .w_full()
                            .children(chunk.iter().enumerate().map(|(col_idx, item)| {
                                let thumb = wp.thumbnail(&item.path);
                                let failed = wp.thumbnail_failed(&item.path);
                                let idx = row_idx * 3 + col_idx;
                                let is_selected = !failed
                                    && selected_path == Some(item.path.as_path())
                                    && mode == DisplayMode::Wallpaper;
                                let dim = wp.image_dim(&item.path);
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
                                    .bg(if colors.is_wallpaper_mode() {
                                        colors.elevated_surface_background
                                    } else {
                                        sub_card_bg
                                    })
                                    .border_1()
                                    .border_color(gpui::transparent_black())
                                    .when(is_selected, |this| this.border_color(colors.text_accent))
                                    .hover(|style| style.bg(colors.element_hover))
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        let path = select_path.clone();
                                        WallpaperStore::global(cx)
                                            .update(cx, |wp, cx| wp.select(path, cx));
                                    }))
                                    .child(
                                        div()
                                            .relative()
                                            .w_full()
                                            .h(px(if short { 76. } else { 96. }))
                                            .bg(colors.element_background)
                                            .overflow_hidden()
                                            .when_some(thumb.clone(), |this, image| {
                                                this.child(
                                                    img(image)
                                                        .rounded_tl(px(7.))
                                                        .rounded_tr(px(7.))
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover),
                                                )
                                            })
                                            .when(thumb.is_none(), |this| {
                                                this.flex().items_center().justify_center().child(
                                                    Icon::new(if failed {
                                                        IconName::Warning
                                                    } else {
                                                        IconName::Image
                                                    })
                                                    .size(IconSize::Small)
                                                    .color(if failed {
                                                        Color::Warning
                                                    } else {
                                                        Color::Muted
                                                    }),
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
                                                            Label::new(t!(
                                                                "wallpaper-active-badge"
                                                            ))
                                                            .size(LabelSize::XSmall)
                                                            .color(Color::Accent),
                                                        ),
                                                )
                                            })
                                            .when_some(
                                                dim.filter(|_| is_selected && !uniform),
                                                |this, value| {
                                                    this.child(self.image_dim_slider(
                                                        page, &item.path, value, cx,
                                                    ))
                                                },
                                            )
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
                                            .h(px(34.))
                                            .px(px(8.))
                                            .gap(px(4.))
                                            .child(
                                                div()
                                                    .flex_1()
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
                                            )
                                            .children(self.wallpaper_dim_caption(
                                                &item.path,
                                                is_selected,
                                                wp,
                                                cx,
                                            )),
                                    )
                            }))
                            .children((chunk.len()..3).map(|_| div().flex_1().min_w(px(0.))))
                    }),
            );
            elements.push(rows.into_any_element());
        }

        elements
    }
}
