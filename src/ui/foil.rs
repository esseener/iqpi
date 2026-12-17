//! [INPUT]: build.rs 从原始金箔采样的 RGB 纹理、主题亮度和控件边界。
//! [OUTPUT]: 提供填充、空心圆角描边、按字簇采样的文字及 pub(crate) fn highlights_for 逐簇高亮区间。
//! [POS]: 各控件共用同一张箔面。描边按圆角和线宽缓存，与窗口宽度无关。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::sync::{Arc, OnceLock};

use gpui::{
    Bounds, Corners, Div, HighlightStyle, Hsla, Pixels, RenderImage, SharedString, StyledText,
    Window, canvas, div, point, prelude::*, px, rgb, size,
};
use image::{Frame, Rgba, RgbaImage};
use unicode_segmentation::UnicodeSegmentation;

use super::ThemeColors;

const SIDE: u32 = 256;
const RGB: &[u8; SIDE as usize * SIDE as usize * 3] =
    include_bytes!(concat!(env!("OUT_DIR"), "/gold-leaf.rgb"));

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Foil {
    Natural,
    Shade,
}

impl Foil {
    pub(crate) fn on(colors: &ThemeColors) -> Self {
        if colors.is_wallpaper_mode() || colors.editor_background.l < 0.5 {
            Self::Natural
        } else {
            Self::Shade
        }
    }

    // GPUI 的彩色图集接收直通 BGRA。浅色界面只降低曝光，不改变纹理。
    pub(super) fn pixel(self, x: u32, y: u32, alpha: u8) -> Rgba<u8> {
        let i = ((y * SIDE + x) * 3) as usize;
        let [r, g, b] = [RGB[i], RGB[i + 1], RGB[i + 2]];
        let [b, g, r] = match self {
            Self::Natural => [b, g, r],
            Self::Shade => [b, g, r].map(|v| v / 2),
        };
        Rgba([b, g, r, alpha])
    }

    fn texture(self) -> Arc<RenderImage> {
        static SHEETS: [OnceLock<Arc<RenderImage>>; 2] = [const { OnceLock::new() }; 2];
        SHEETS[self as usize]
            .get_or_init(|| {
                let pixels = RgbaImage::from_fn(SIDE, SIDE, |x, y| self.pixel(x, y * 3 / 5, 255));
                Arc::new(RenderImage::new(vec![Frame::new(pixels)]))
            })
            .clone()
    }

    /// 占据父控件的内容区。外层 div 只调节贴图透明度，文字和点击区域保持原状。
    pub(crate) fn fill(self, radius: f32) -> Div {
        div().absolute().inset_0().child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    if !visible(window, bounds) {
                        return;
                    }
                    let radius = px(radius).min(bounds.size.width.min(bounds.size.height) / 2.);
                    let _ =
                        window.paint_image(bounds, Corners::all(radius), self.texture(), 0, false);
                },
            )
            .size_full(),
        )
    }

    /// 父控件预留 1px 边框。四角固定，四边拉伸，中心留空让玻璃透出壁纸。
    pub(crate) fn rim(self, radius: f32) -> Div {
        div().absolute().inset_0().child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let bounds = bounds.dilate(px(1.));
                    if !visible(window, bounds) {
                        return;
                    }
                    let scale = window.scale_factor();
                    let snap = |v: Pixels| (f32::from(v) * scale).round();
                    let (x0, y0) = (snap(bounds.left()), snap(bounds.top()));
                    let (x1, y1) = (snap(bounds.right()), snap(bounds.bottom()));
                    let r = (radius * scale)
                        .round()
                        .min(((x1 - x0).min(y1 - y0) / 2.).floor());
                    if r < 1. {
                        return;
                    }
                    let w = scale.round().clamp(1., 3.).min(r);
                    let parts = self.parts(r as usize, w as usize);
                    let axis = |start: f32, end: f32| {
                        [(start, r), (start + r, end - start - r * 2.), (end - r, r)]
                    };
                    let mut frame = 0;
                    for (row, (y, height)) in axis(y0, y1).into_iter().enumerate() {
                        for (col, (x, width)) in axis(x0, x1).into_iter().enumerate() {
                            if row == 1 && col == 1 {
                                continue;
                            }
                            let (x, width) = if row == 1 {
                                (if col == 0 { x0 } else { x1 - w }, w)
                            } else {
                                (x, width)
                            };
                            let (y, height) = if col == 1 {
                                (if row == 0 { y0 } else { y1 - w }, w)
                            } else {
                                (y, height)
                            };
                            if width > 0. && height > 0. {
                                let dest = Bounds::new(
                                    point(px(x / scale), px(y / scale)),
                                    size(px(width / scale), px(height / scale)),
                                );
                                let _ = window.paint_image(
                                    dest,
                                    Corners::default(),
                                    parts.clone(),
                                    frame,
                                    false,
                                );
                            }
                            frame += 1;
                        }
                    }
                },
            )
            .size_full(),
        )
    }

    // 物理像素上生成抗锯齿圆角。窗口从 100% 移到 150% 时不放大旧蒙版。
    fn parts(self, radius: usize, stroke: usize) -> Arc<RenderImage> {
        const MAX: usize = 80;
        type RadiusCache = [OnceLock<Arc<RenderImage>>; MAX];
        static RIMS: [[RadiusCache; 3]; 2] =
            [const { [const { [const { OnceLock::new() }; MAX] }; 3] }; 2];
        let r = radius.clamp(1, MAX);
        RIMS[self as usize][stroke - 1][r - 1]
            .get_or_init(|| {
                let r = r as u32;
                let mut frames = Vec::with_capacity(8);
                for row in 0..3 {
                    for col in 0..3 {
                        if row == 1 && col == 1 {
                            continue;
                        }
                        let edge = row == 1 || col == 1;
                        let len = |index| {
                            if index == 1 {
                                SIDE - 2 * r
                            } else if edge {
                                1
                            } else {
                                r
                            }
                        };
                        let (width, height) = (len(col), len(row));
                        let offset = |index, n| match index {
                            0 => 0,
                            1 => r,
                            _ => SIDE - n,
                        };
                        let buf = RgbaImage::from_fn(width, height, |x, y| {
                            let (u, v) = (x + offset(col, width), y + offset(row, height));
                            let alpha = if edge {
                                255
                            } else {
                                let delta = |v: u32| (r - 1 - v.min(SIDE - 1 - v)) as f32 + 0.5;
                                let d = delta(u).hypot(delta(v));
                                let depth = r as f32 - d;
                                let coverage =
                                    (depth.min(stroke as f32 - depth) + 0.5).clamp(0., 1.);
                                (coverage * 255.).round() as u8
                            };
                            self.pixel(u, v * 2 / 5, alpha)
                        });
                        frames.push(Frame::new(buf));
                    }
                }
                Arc::new(RenderImage::new(frames))
            })
            .clone()
    }

    /// 保留系统字形抗锯齿。按字簇横向读取箔面高光带，避免拆开组合字符。
    pub(super) fn ink(self, x: u32) -> Hsla {
        let [b, g, r, _] = self.pixel(64 + x * 3 / 4, 32, 255).0;
        let [r, g, b] = [r, g, b].map(u32::from);
        let mut ink = Hsla::from(rgb((r << 16) | (g << 8) | b));
        // 单个深色裂纹落在细小字形上时，仍保留可读的亮度。
        ink.l = match self {
            Self::Natural => ink.l.max(0.61),
            Self::Shade => ink.l.min(0.35),
        };
        ink
    }

    pub(crate) fn highlights_for(
        &self,
        text: &str,
    ) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
        let spans = text.grapheme_indices(true).take(96);
        let n = spans.clone().count() as u32;
        if n == 0 {
            return Vec::new();
        }
        spans
            .enumerate()
            .map(|(i, (start, cluster))| {
                let x = (2 * i as u32 + 1) * SIDE / (2 * n);
                let style = HighlightStyle {
                    color: Some(self.ink(x)),
                    ..Default::default()
                };
                (start..start + cluster.len(), style)
            })
            .collect()
    }

    pub(super) fn text(self, text: SharedString) -> StyledText {
        let highlights = self.highlights_for(&text);
        StyledText::new(text).with_highlights(highlights)
    }
}

fn visible(window: &Window, bounds: Bounds<Pixels>) -> bool {
    !bounds.intersect(&window.content_mask().bounds).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_share_the_original_foil_and_keep_its_grain() {
        let image = Foil::Natural.texture();
        assert!(Arc::ptr_eq(&image, &Foil::Natural.texture()));
        let pixels = image.as_bytes(0).unwrap();
        let side = SIDE as usize;
        assert_eq!(pixels.len(), side * side * 4);
        for (x, y) in [(0, 0), (53, 75), (241, 172), (255, 255)] {
            let dst = (y * side + x) * 4;
            let src = ((y * 3 / 5) * side + x) * 3;
            assert_eq!(
                &pixels[dst..dst + 4],
                &[RGB[src + 2], RGB[src + 1], RGB[src], 255]
            );
        }
        let mut levels = [false; 256];
        for p in pixels.chunks_exact(4) {
            levels[p[1] as usize] = true;
        }
        assert!(levels.iter().filter(|v| **v).count() > 75);
    }

    #[test]
    fn corners_are_hollow_and_the_straight_edges_use_the_same_sheet() {
        for (r, stroke) in [
            (5, 1),
            (10, 1),
            (20, 1),
            (26, 1),
            (33, 1),
            (39, 2),
            (52, 2),
            (78, 3),
        ] {
            let rim = Foil::Natural.parts(r, stroke);
            assert!(Arc::ptr_eq(&rim, &Foil::Natural.parts(r, stroke)));
            let corner = rim.as_bytes(0).unwrap();
            assert_eq!(corner.len(), r * r * 4);
            assert_eq!(corner[3], 0);
            assert_eq!(corner.last(), Some(&0));
            assert!(corner.chunks_exact(4).any(|px| (1..255).contains(&px[3])));
            let edge = rim.as_bytes(1).unwrap();
            assert_eq!(edge.len(), (SIDE as usize - r * 2) * 4);
            assert_eq!(&edge[..4], &Foil::Natural.pixel(r as u32, 0, 255).0);
            assert!(edge.chunks_exact(4).all(|p| p[3] == 255));
            assert_ne!(edge, rim.as_bytes(6).unwrap());
        }
    }

    #[test]
    fn small_text_uses_multiple_samples_with_readable_exposure() {
        for x in 0..SIDE {
            assert!(Foil::Natural.ink(x).l >= 0.60);
            assert!(Foil::Shade.ink(x).l <= 0.35);
        }
        assert_ne!(Foil::Natural.ink(0), Foil::Natural.ink(128));
        let _ = Foil::Natural.text("".into());
        let _ = Foil::Shade.text("已复制 • e\u{301} • 👩‍💻".into());
    }
}
