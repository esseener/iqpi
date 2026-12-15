//! [INPUT]: 根视图的壁纸投影、磨砂纹理、玻璃透明度与控件圆角。
//! [OUTPUT]: 绘制清晰的全窗壁纸和局部中性玻璃。
//! [POS]: 共用窗口坐标和纹理。滚动或调整布局只改变裁剪范围。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::{cell::Cell, sync::Arc};

use gpui::{
    BorderStyle, Bounds, ContentMask, Global, Hsla, ObjectFit, Pixels, RenderImage, Window, canvas,
    hsla, linear_color_stop, linear_gradient, point, prelude::*, px, quad, size,
};

use crate::wallpaper::WallpaperStore;

/// 根画布先于同一帧内的前景绘制。只记录布局结果，不持有壁纸资源。
struct Projection(Cell<Bounds<Pixels>>);
impl Global for Projection {}

pub(crate) fn wallpaper(image: Arc<RenderImage>, fit: ObjectFit) -> impl IntoElement {
    let image_size = image.size(0);
    canvas(
        move |bounds, _, _| fit.get_bounds(bounds, image_size),
        move |_, dest, window, cx| {
            if let Some(projection) = cx.try_global::<Projection>() {
                projection.0.set(dest);
            } else {
                cx.set_global(Projection(Cell::new(dest)));
            }
            let _ = window.paint_image(dest, Default::default(), image, 0, false);
        },
    )
    .size_full()
}

#[derive(Clone, Copy)]
pub(super) enum Material {
    Panel,
    Reply,
    User,
    Composer,
}

impl Material {
    /// 中点保持旧版效果。向左收至实底，向右减淡中性色，亮图上限制透光以保护文字。
    fn film(self, dim: u8, transparency: u8) -> Hsla {
        let (base, ceiling, clear) = match self {
            Self::Panel => (0.056, 0.32, 0.008),
            Self::Reply => (0.065, 0.325, 0.01),
            Self::User => (0.202, 0.40, 0.068),
            Self::Composer => (0.083, 0.33, 0.016),
        };
        let light = 1. - f32::from(dim.min(100)) / 100.;
        let normal = (ceiling - base) * light / (0.18 + 0.82 * light);
        let offset = (f32::from(transparency.min(100)) - 50.) / 50.;
        let (tint, pass) = if offset <= 0. {
            (base * (1. - 0.6 * offset), normal * (1. + offset))
        } else {
            let limit = light.min(0.36).max(normal);
            (
                base + (clear - base) * offset,
                normal + (limit - normal) * offset,
            )
        };
        let alpha = 1. - pass;
        hsla(0., 0., tint / alpha, alpha)
    }

    /// 轻微的中性明暗变化给玻璃上沿留出反光。
    fn finish(self, dim: u8, transparency: u8) -> gpui::Background {
        let film = self.film(dim, transparency);
        let stop = |delta: f32, offset| {
            linear_color_stop(
                Hsla {
                    l: film.l + delta,
                    ..film
                },
                offset,
            )
        };
        linear_gradient(180., stop(0.016, 0.), stop(-0.008, 1.))
    }

    /// 绝对定位的第一层只负责绘制，不占布局空间，也不接收鼠标事件。
    pub(super) fn surface<E: Styled + ParentElement>(
        self,
        view: E,
        radius: f32,
        border: Hsla,
    ) -> E {
        view.rounded(px(radius))
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(gpui::transparent_black())
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let visible = bounds.intersect(&window.content_mask().bounds);
                        if visible.is_empty() {
                            return;
                        }
                        let radius = (radius - 1.)
                            .min(f32::from(bounds.size.width) / 2.)
                            .min(f32::from(bounds.size.height) / 2.)
                            .max(0.);
                        let film = if let Some(store) = WallpaperStore::try_global(cx) {
                            let wp = store.read(cx);
                            if let (Some(projection), Some(frost)) =
                                (cx.try_global::<Projection>(), wp.frost())
                            {
                                let dest = projection.0.get();
                                if !visible.intersect(&dest).is_empty() {
                                    paint_frost(window, bounds, radius, dest, frost);
                                }
                            }
                            self.finish(wp.current_dim(), wp.glass().transparency)
                        } else {
                            self.finish(100, 0)
                        };
                        // 遮罩退进一条描边。外轮廓由同一个抗锯齿圆角绘制，避免露出未压暗的像素。
                        window.paint_quad(quad(
                            bounds.dilate(px(1.)),
                            px(radius + 1.),
                            film,
                            px(1.),
                            border,
                            BorderStyle::Solid,
                        ));
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}

fn paint_frost(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: f32,
    dest: Bounds<Pixels>,
    image: Arc<RenderImage>,
) {
    let visible = dest.intersect(&window.content_mask().bounds);
    window.paint_layer(bounds, |window| {
        strips(bounds, radius, window.scale_factor(), |part| {
            if !part.intersect(&visible).is_empty() {
                window.with_content_mask(Some(ContentMask { bounds: part }), |window| {
                    let _ = window.paint_image(dest, Default::default(), image.clone(), 0, false);
                });
            }
        });
    });
}

/// GPUI 的图片圆角作用于整张图。改用不重叠的水平遮罩裁出玻璃圆角。
/// 合并相同宽度的相邻像素行。中央区域不论多高都只画一次。
fn strips(bounds: Bounds<Pixels>, r: f32, scale: f32, mut draw: impl FnMut(Bounds<Pixels>)) {
    let rows = (r * scale).ceil().min(64.) as usize;
    let mut start = 0.;
    let mut inset = 0.;
    for row in 0..=rows {
        let end = if rows == 0 {
            0.
        } else {
            r * row as f32 / rows as f32
        };
        let next = if row == rows {
            0.
        } else {
            let dy = r - (row as f32 + 0.5) * r / rows as f32;
            ((r - (r * r - dy * dy).max(0.).sqrt()) * scale).round() / scale
        };
        if next == inset && next > 0. {
            continue;
        }
        if end > start && inset > 0. {
            let x = bounds.left() + px(inset);
            let extent = size(bounds.size.width - px(2. * inset), px(end - start));
            draw(Bounds::new(point(x, bounds.top() + px(start)), extent));
            draw(Bounds::new(point(x, bounds.bottom() - px(end)), extent));
        }
        inset = next;
        start = end;
        if inset == 0. {
            break;
        }
    }
    if bounds.size.height > px(2. * start) {
        draw(Bounds::new(
            point(bounds.left(), bounds.top() + px(start)),
            size(bounds.size.width, bounds.size.height - px(2. * start)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn films_are_neutral_follow_dim_and_keep_white_text_legible() {
        for material in [
            Material::Panel,
            Material::Reply,
            Material::User,
            Material::Composer,
        ] {
            let mut previous = 1.;
            for dim in 0..=100 {
                let film = material.film(dim, 50);
                assert_eq!(film.s, 0.);
                let white = film.l * film.a + 1. - film.a;
                assert!(white <= 0.401 && white <= previous);
                previous = white;
            }
        }
    }

    #[test]
    fn transparency_controls_only_the_neutral_surface_and_keeps_text_legible() {
        for kind in [
            Material::Panel,
            Material::Reply,
            Material::User,
            Material::Composer,
        ] {
            for dim in [0, 25, 58, 75, 95] {
                assert_eq!(kind.film(dim, 0).a, 1.);
                let mut prev = 1.;
                for t in 0..=100 {
                    let film = kind.film(dim, t);
                    assert!(film.a <= prev && film.a > 0.);
                    assert_eq!(film.s, 0.);
                    assert!((film.l + 0.016) * film.a + 1. - film.a < 0.44);
                    prev = film.a;
                }
                assert!(kind.film(dim, 100).l < kind.film(dim, 50).l);
            }
        }
    }

    #[test]
    fn user_is_lighter_than_reply_even_on_a_white_wallpaper() {
        for dim in 0..=100 {
            for pixel in [0., 0.5, 1.] {
                let shade = |material: Material| {
                    let film = material.film(dim, 50);
                    film.l * film.a + (1. - film.a) * pixel
                };
                assert!(shade(Material::User) - shade(Material::Reply) > 0.07);
            }
        }
    }

    #[test]
    fn rounded_masks_cover_each_row_once_and_keep_corners_clear() {
        for scale in [1., 1.25, 1.5, 2., 3.] {
            for (width, height, radius) in [
                (40., 40., 20.),
                (600., 340., 21.),
                (112., 28., 9.),
                (35., 18., 0.),
                (17., 1., 0.5),
            ] {
                let rect = Bounds::new(point(px(10.), px(-5.)), size(px(width), px(height)));
                let mut bands = Vec::new();
                strips(rect, radius, scale, |band| bands.push(band));
                bands.sort_by_key(|b| b.top());
                let mut bottom = rect.top();
                for band in &bands {
                    assert!(!band.is_empty());
                    assert!((band.top() - bottom).abs() < px(0.001));
                    assert!(band.left() >= rect.left() && band.right() <= rect.right());
                    assert!((band.center().x - rect.center().x).abs() < px(0.001));
                    bottom = band.bottom();
                }
                assert!((rect.bottom() - bottom).abs() < px(0.001));
                assert_eq!(bands[bands.len() / 2].size.width, rect.size.width);
                if radius * scale > 2. {
                    assert!(bands[0].left() > rect.left());
                }
            }
        }
    }
}
