//! [INPUT]: 已识别格式的 image 读取器、原图像素上限及目标尺寸。
//! [OUTPUT]: 校正方向，按物理像素缩放。返回原始尺寸和限幅后的像素。
//! [POS]: 壁纸、缩略图和要发送的图片共用像素检查。调用方限定来源和格式。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::io::{BufRead, Seek};
use std::sync::Arc;

use gpui::RenderImage;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, RgbaImage};

// 文件体积不能代表像素内存。保留 8K 照片支持并约束单次解码。
const MAX_PIXELS: u64 = 40_000_000;
const MAX_PIXEL_BYTES: u64 = 160 * 1024 * 1024;

pub(crate) enum Fit {
    Thumbnail(u32, u32),
    Cover { viewport: (u32, u32), limit: u32 },
}

pub(crate) struct Decoded {
    pub source: (u32, u32),
    pub pixels: RgbaImage,
}

/// 等比铺满要求两边都足够长。向上对齐减少窗口微调时的重新采样。
pub(crate) fn cover_edge(source: (u32, u32), viewport: (u32, u32), limit: u32) -> u32 {
    let (w, h) = source;
    let (vw, vh) = viewport;
    let edge = w.max(h);
    if w == 0 || h == 0 {
        return 0;
    }
    if vw == 0 || vh == 0 {
        return edge.min(limit);
    }
    let needed = |view: u32, original: u32| {
        (u64::from(edge) * u64::from(view)).div_ceil(u64::from(original))
    };
    needed(vw, w)
        .max(needed(vh, h))
        .min(u64::from(edge))
        .next_multiple_of(64)
        .min(u64::from(edge.min(limit))) as u32
}

#[derive(Debug)]
pub(crate) enum DecodeError {
    Invalid,
    TooLarge,
}

fn image_size_allowed(width: u32, height: u32, bytes: u64) -> bool {
    width > 0
        && height > 0
        && u64::from(width) * u64::from(height) <= MAX_PIXELS
        && bytes <= MAX_PIXEL_BYTES
}

pub(crate) fn decode<R: BufRead + Seek>(
    mut reader: ImageReader<R>,
    fit: Fit,
) -> Result<Decoded, DecodeError> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(MAX_PIXEL_BYTES);
    reader.limits(limits);
    let decoder = reader.into_decoder().map_err(|_| DecodeError::Invalid)?;
    decode_pixels(decoder, fit)
}

pub(crate) fn decode_pixels(
    mut decoder: impl ImageDecoder,
    fit: Fit,
) -> Result<Decoded, DecodeError> {
    let (width, height) = decoder.dimensions();
    if !image_size_allowed(width, height, decoder.total_bytes()) {
        return Err(DecodeError::TooLarge);
    }
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let rotate = matches!(
        orientation,
        image::metadata::Orientation::Rotate90
            | image::metadata::Orientation::Rotate270
            | image::metadata::Orientation::Rotate90FlipH
            | image::metadata::Orientation::Rotate270FlipH
    );
    let source = if rotate {
        (height, width)
    } else {
        (width, height)
    };
    let decoded = DynamicImage::from_decoder(decoder).map_err(|_| DecodeError::Invalid)?;
    let mut resized = match fit {
        Fit::Thumbnail(w, h) => {
            let (w, h) = if rotate { (h, w) } else { (w, h) };
            if width > w || height > h {
                decoded.thumbnail(w, h)
            } else {
                decoded
            }
        }
        Fit::Cover { viewport, limit } => {
            let max = cover_edge(source, viewport, limit);
            let long = width.max(height);
            if long <= max {
                decoded
            } else if long >= max * 2 {
                // 大幅缩小时直接平均每块像素，省去整张浮点中间图。
                decoded.thumbnail(max, max)
            } else {
                decoded.resize(max, max, image::imageops::FilterType::Triangle)
            }
        }
    };
    resized.apply_orientation(orientation);
    Ok(Decoded {
        source,
        pixels: resized.into_rgba8(),
    })
}

pub(crate) fn texture(mut pixels: RgbaImage) -> Arc<RenderImage> {
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_excessive_decoded_sizes_before_allocating_pixels() {
        assert!(image_size_allowed(7680, 4320, 7680 * 4320 * 4));
        assert!(!image_size_allowed(0, 20, 0));
        assert!(!image_size_allowed(8192, 8192, 8192 * 8192));
        assert!(!image_size_allowed(6000, 5000, 6000 * 5000 * 8));
    }

    #[test]
    fn small_previews_are_not_enlarged_and_keep_their_aspect_ratio() {
        let raw = RgbaImage::from_pixel(150, 75, image::Rgba([1, 2, 3, 255]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        raw.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        let read = |fit| {
            let source = ImageReader::with_format(
                std::io::Cursor::new(bytes.get_ref()),
                image::ImageFormat::Png,
            );
            let image = decode(source, fit).unwrap();
            assert_eq!(image.source, (150, 75));
            image.pixels.dimensions()
        };
        assert_eq!(read(Fit::Thumbnail(360, 240)), (150, 75));
        assert_eq!(read(Fit::Thumbnail(80, 80)), (80, 40));
        assert_eq!(
            read(Fit::Cover {
                viewport: (60, 30),
                limit: 2560
            }),
            (64, 32)
        );
        assert_eq!(
            read(Fit::Cover {
                viewport: (120, 50),
                limit: 100
            }),
            (100, 50)
        );
    }

    #[test]
    fn wallpaper_keeps_enough_pixels_for_both_axes_without_upscaling() {
        let source = (1920, 1080);
        assert_eq!(cover_edge(source, (1180, 800), 2560), 1472);
        assert_eq!(cover_edge((1080, 1920), (800, 1180), 2560), 1472);
        assert_eq!(cover_edge((1080, 1920), (1180, 800), 2560), 1920);
        assert_eq!(cover_edge(source, (2360, 1600), 2560), 1920);
        assert_eq!(cover_edge((7680, 4320), (3840, 2160), 2560), 2560);
        assert_eq!(cover_edge((13, 17), (0, 0), 2560), 17);
        assert_eq!(cover_edge((0, 17), (640, 420), 2560), 0);
        assert_eq!(cover_edge((16384, 1), (640, 420), 2560), 2560);
    }
}
