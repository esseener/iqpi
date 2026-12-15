//! [INPUT]: 已校正方向的壁纸小图、玻璃设置与 GPUI 后台任务。
//! [OUTPUT]: 按需更新单张磨砂纹理。零模糊复用清晰壁纸。
//! [POS]: 壁纸库合并连续拖动。只发布当前图片和当前强度的结果。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::sync::Arc;

use gpui::{AppContext, Context, RenderImage};
use image::RgbaImage;

use super::{GlassSettings, WallpaperStore};
use crate::ui::raster::texture;

pub(super) struct Frost {
    source: Arc<RgbaImage>,
    ready: Option<(u8, Arc<RenderImage>)>,
}

impl Frost {
    pub(super) fn new(source: RgbaImage, settings: GlassSettings) -> Self {
        let ready = requested_blur(settings).map(|level| (level, texture(blur(&source, level))));
        Self {
            source: Arc::new(source),
            ready,
        }
    }

    pub(super) fn release(&mut self, cx: &mut Context<WallpaperStore>) {
        if let Some((_, image)) = self.ready.take() {
            cx.drop_image(image, None);
        }
    }

    fn needs(&self, level: u8) -> bool {
        self.ready
            .as_ref()
            .is_none_or(|(current, _)| *current != level)
    }
}

fn requested_blur(settings: GlassSettings) -> Option<u8> {
    (settings.transparency > 0 && settings.blur > 0).then_some(settings.blur)
}

/// 50% 对应旧版的 2.4。高档位增加扩散半径，始终从同一张清晰小图取样。
pub(super) fn blur(source: &RgbaImage, level: u8) -> RgbaImage {
    let sigma = match level {
        0 => return source.clone(),
        1..=49 => 0.35 + 2.05 * f32::from(level) / 50.,
        _ => 2.4 + 4.8 * f32::from(level.min(100) - 50) / 50.,
    };
    image::imageops::blur(source, sigma)
}

impl WallpaperStore {
    pub(crate) fn glass(&self) -> GlassSettings {
        self.config.glass
    }

    pub(crate) fn set_glass(&mut self, settings: GlassSettings, cx: &mut Context<Self>) {
        let settings = settings.clamped();
        if self.config.glass == settings {
            return;
        }
        self.config.glass = settings;
        self.ensure_frost(cx);
        self.defer_save(cx);
        if self.current.is_some() {
            cx.refresh_windows();
        }
        cx.notify();
    }

    pub(crate) fn frost(&self) -> Option<Arc<RenderImage>> {
        let (_, image) = self.current.as_ref()?;
        if self.config.glass.transparency == 0 {
            return None;
        }
        // 从零开始调节时，首张磨砂纹理就绪前继续显示原图。
        Some(
            image
                .frost
                .ready
                .as_ref()
                .map_or(&image.image, |(_, ready)| ready)
                .clone(),
        )
    }

    /// 同时只计算一个强度。拖动或换图期间保留上一次预览，过期结果不上传。
    pub(super) fn ensure_frost(&mut self, cx: &mut Context<Self>) {
        let Some((_, image)) = &mut self.current else {
            return;
        };
        let Some(level) = requested_blur(self.config.glass) else {
            image.frost.release(cx);
            return;
        };
        if self.frost_busy || !image.frost.needs(level) {
            return;
        }
        self.frost_busy = true;
        let source = image.frost.source.clone();
        let job = cx.background_spawn(async move {
            let result = texture(blur(&source, level));
            (source, result)
        });
        cx.spawn(async move |this, cx| {
            let (source, result) = job.await;
            this.update(cx, |this, cx| {
                this.frost_busy = false;
                if let Some((_, image)) = &mut this.current
                    && Arc::ptr_eq(&image.frost.source, &source)
                    && requested_blur(this.config.glass) == Some(level)
                {
                    image.frost.release(cx);
                    image.frost.ready = Some((level, result));
                    cx.refresh_windows();
                    cx.notify();
                } else {
                    this.ensure_frost(cx);
                }
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn zero_and_opaque_skip_blurring_and_keep_the_source() {
        for (transparency, blur) in [(0, 100), (100, 0), (0, 0)] {
            let settings = GlassSettings { transparency, blur };
            let layer = Frost::new(RgbaImage::new(16, 9), settings);
            assert!(layer.ready.is_none());
            assert_eq!(layer.source.dimensions(), (16, 9));
        }
    }

    #[test]
    fn higher_blur_softens_edges_without_accumulating() {
        let pixels = RgbaImage::from_fn(96, 16, |x, _| {
            let c = if x < 48 { 0 } else { 255 };
            Rgba([c, c, c, 255])
        });
        let edge = |level| blur(&pixels, level).get_pixel(45, 8)[0];
        assert_eq!(blur(&pixels, 0), pixels);
        assert_eq!(blur(&pixels, 50), image::imageops::blur(&pixels, 2.4));
        assert!(edge(10) < edge(50) && edge(50) < edge(100));
        assert_eq!(edge(0), 0);
    }
}
