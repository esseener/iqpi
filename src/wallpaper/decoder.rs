//! [INPUT]: 本地壁纸文件、视口物理尺寸、玻璃参数和 ui::raster。
//! [OUTPUT]: 返回壁纸纹理、共享磨砂纹理、缩略图和主题色。
//! [POS]: 先核验格式与尺寸，缩放后再应用方向和颜色。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

use crate::ui::raster::{self, DecodeError, Fit, texture};
use gpui::{Hsla, RenderImage, rgba};
use image::{ImageFormat, ImageReader, RgbaImage};

use super::{GlassSettings, MAX_FILE_BYTES, frost::Frost, library::is_supported_image_extension};

const MAX_DECODE_DIMENSION: u32 = 2560;
const FROST_EDGE: u32 = 256;
const THUMB_WIDTH: u32 = 176;
const THUMB_HEIGHT: u32 = 104;

pub(super) struct DecodedWallpaper {
    pub(super) image: Arc<RenderImage>,
    pub(super) frost: Frost,
    pub(super) accent: Option<Hsla>,
    pub(super) accent_hex: Option<String>,
    source: (u32, u32),
    edge: u32,
}

impl DecodedWallpaper {
    pub(super) fn fits(&self, viewport: (u32, u32)) -> bool {
        let needed = raster::cover_edge(self.source, viewport, MAX_DECODE_DIMENSION);
        // 放大后保证清晰。缩小时保留少量余量，避免反复跨档解码。
        needed <= self.edge && needed * 5 >= self.edge * 4
    }
}

fn decode(path: &Path, fit: Fit) -> Result<raster::Decoded, String> {
    let invalid = || {
        t!(
            "wallpaper-unreadable",
            name = path.file_name().unwrap_or_default().to_string_lossy()
        )
    };
    if !is_supported_image_extension(path) {
        return Err(invalid());
    }
    let file = File::open(path).map_err(|_| invalid())?;
    let metadata = file.metadata().map_err(|_| invalid())?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(invalid());
    }
    if metadata.len() > MAX_FILE_BYTES {
        return Err(t!("wallpaper-file-too-large"));
    }
    let reader = ImageReader::new(BufReader::new(file))
        .with_guessed_format()
        .map_err(|_| invalid())?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
    ) {
        return Err(invalid());
    }
    raster::decode(reader, fit).map_err(|error| match error {
        DecodeError::TooLarge => t!("wallpaper-pixel-limit"),
        DecodeError::Invalid => invalid(),
    })
}

/// 直接取网格中心的 2304 个样本，避免为取色再对整张原图做一次重采样。
fn sample(pixels: &RgbaImage) -> Vec<u8> {
    const SIDE: u32 = 48;
    let mut result = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    let center = |i: u32, length: u32| (2 * i + 1) * length / (2 * SIDE);
    for y in 0..SIDE {
        for x in 0..SIDE {
            result.extend_from_slice(
                &pixels
                    .get_pixel(center(x, pixels.width()), center(y, pixels.height()))
                    .0,
            );
        }
    }
    result
}

/// 在解码线程生成一次。把透明像素合成到窗口黑底上，防止隐藏的颜色渗进玻璃。
fn frost_source(pixels: &mut RgbaImage) -> RgbaImage {
    let edge = pixels.width().max(pixels.height());
    let side = |n: u32| ((n * edge.min(FROST_EDGE) + edge / 2) / edge).max(1);
    for pixel in pixels.pixels_mut() {
        let alpha = pixel[3];
        if alpha != 255 {
            for channel in &mut pixel.0[..3] {
                *channel = ((u16::from(*channel) * u16::from(alpha) + 127) / 255) as u8;
            }
            pixel[3] = 255;
        }
    }
    image::imageops::thumbnail(pixels, side(pixels.width()), side(pixels.height()))
}

pub(super) fn wallpaper(
    path: &Path,
    viewport: (u32, u32),
    glass: GlassSettings,
) -> Result<DecodedWallpaper, String> {
    let raster::Decoded { source, mut pixels } = decode(
        path,
        Fit::Cover {
            viewport,
            limit: MAX_DECODE_DIMENSION,
        },
    )?;
    let (accent, accent_hex) = extract_accent_from_rgba(&sample(&pixels));
    Ok(DecodedWallpaper {
        source,
        edge: pixels.width().max(pixels.height()),
        frost: Frost::new(frost_source(&mut pixels), glass),
        image: texture(pixels),
        accent,
        accent_hex,
    })
}

pub(super) fn thumbnail(path: &Path) -> Result<Arc<RenderImage>, String> {
    decode(path, Fit::Thumbnail(THUMB_WIDTH, THUMB_HEIGHT)).map(|decoded| texture(decoded.pixels))
}

/// 36-bin HSL hue cluster accent extraction (ported from Hermes `umi-wallpaper`).
/// Normalizes relative luminance to ~0.32 so the accent reads cleanly on dark
/// translucent surfaces for text, borders, and active toggles.
fn extract_accent_from_rgba(pixels: &[u8]) -> (Option<Hsla>, Option<String>) {
    #[derive(Clone, Copy, Default)]
    struct Bin {
        weight: f64,
        x: f64,
        y: f64,
        saturation: f64,
    }

    let mut bins = [Bin::default(); 36];
    let mut colored = 0usize;
    let total_pixels = pixels.len() / 4;

    for px in pixels.chunks_exact(4) {
        if px[3] < 128 {
            continue;
        }
        let r = f64::from(px[0]) / 255.0;
        let g = f64::from(px[1]) / 255.0;
        let b = f64::from(px[2]) / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let light = (max + min) * 0.5;
        if delta < 0.04 || !(0.08..=0.92).contains(&light) {
            continue;
        }
        let saturation = delta / (1.0 - (2.0 * light - 1.0).abs());
        if saturation < 0.16 {
            continue;
        }
        let mut hue = if (max - r).abs() < f64::EPSILON {
            ((g - b) / delta) % 6.0
        } else if (max - g).abs() < f64::EPSILON {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        } * 60.0;
        hue = (hue + 360.0) % 360.0;
        let weight = saturation * (0.5 + 0.5 * (1.0 - (2.0 * light - 1.0).abs()));
        let idx = ((hue / 10.0).floor() as usize).min(35);
        let rad = hue.to_radians();
        bins[idx].weight += weight;
        bins[idx].x += rad.cos() * weight;
        bins[idx].y += rad.sin() * weight;
        bins[idx].saturation += saturation * weight;
        colored += 1;
    }

    if colored < (total_pixels as f64 * 0.005).max(1.0) as usize {
        return (None, None);
    }

    let mut winner = 0usize;
    let mut best = 0.0f64;
    for i in 0..36 {
        let score = bins[(i + 35) % 36].weight + bins[i].weight + bins[(i + 1) % 36].weight;
        if score > best {
            best = score;
            winner = i;
        }
    }
    if best <= 0.0 {
        return (None, None);
    }

    let cluster = [
        bins[(winner + 35) % 36],
        bins[winner],
        bins[(winner + 1) % 36],
    ];
    let sum_x: f64 = cluster.iter().map(|b| b.x).sum();
    let sum_y: f64 = cluster.iter().map(|b| b.y).sum();
    let sum_sat: f64 = cluster.iter().map(|b| b.saturation).sum();
    let hue = (sum_y.atan2(sum_x).to_degrees() + 360.0) % 360.0;
    let saturation = (sum_sat / best).clamp(0.35, 0.72);

    // Binary search lightness for relative luminance ~0.32 (crisp on dark surfaces).
    let mut low = 0.0f64;
    let mut high = 1.0f64;
    for _ in 0..16 {
        let mid = (low + high) * 0.5;
        let rgb = hsl_to_rgb(hue, saturation, mid);
        if relative_luminance(rgb) < 0.32 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let [r, g, b] = hsl_to_rgb(hue, saturation, (low + high) * 0.5);
    let hex_str = format!("#{r:02X}{g:02X}{b:02X}");
    let packed = (u32::from(r) << 24) | (u32::from(g) << 16) | (u32::from(b) << 8) | 0xff;
    (Some(rgba(packed).into()), Some(hex_str))
}

fn hsl_to_rgb(hue: f64, sat: f64, light: f64) -> [u8; 3] {
    let chroma = (1.0 - (2.0 * light - 1.0).abs()) * sat;
    let x = chroma * (1.0 - (((hue / 60.0) % 2.0) - 1.0).abs());
    let m = light - chroma * 0.5;
    let (r, g, b) = match (hue / 60.0).floor() as i32 % 6 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    [
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

fn relative_luminance([r, g, b]: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let v = f64::from(c) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frost_preserves_neutral_tones_and_softens_detail_at_bounded_size() {
        let mut grid = RgbaImage::from_fn(1024, 512, |x, y| {
            let value = if (x / 4 + y / 4) % 2 == 0 { 255 } else { 0 };
            image::Rgba([value, value, value, 255])
        });
        let soft = crate::wallpaper::frost::blur(&frost_source(&mut grid), 50);
        assert_eq!(soft.dimensions(), (256, 128));
        for (x, y, pixel) in soft.enumerate_pixels() {
            let [r, g, b, a] = pixel.0;
            assert_eq!((r, r, 255), (g, b, a));
            // 高斯核在边缘复制边界像素。内部棋盘应接近均匀的中灰。
            let margin = x
                .min(y)
                .min(soft.width() - x - 1)
                .min(soft.height() - y - 1);
            let tolerance = if margin < 5 { 34 } else { 2 };
            assert!(r.abs_diff(128) <= tolerance, "({x}, {y}) = {r}");
        }
    }

    #[test]
    fn frost_honors_transparency_and_extreme_aspect_ratios() {
        let mut strip = RgbaImage::from_pixel(1, 2560, image::Rgba([0, 0, 255, 0]));
        let soft = frost_source(&mut strip);
        assert_eq!(soft.dimensions(), (1, 256));
        assert!(soft.pixels().all(|p| p.0 == [0, 0, 0, 255]));
        let mut warm = RgbaImage::from_pixel(1, 1, image::Rgba([240, 120, 60, 128]));
        assert_eq!(
            frost_source(&mut warm).get_pixel(0, 0).0,
            [120, 60, 30, 255]
        );
    }

    #[test]
    fn extracts_dominant_hue_and_normalizes_luminance() {
        // Pure deep teal pixels (RGB 20, 120, 160)
        let mut pixels = Vec::with_capacity(48 * 48 * 4);
        for _ in 0..(48 * 48) {
            pixels.extend_from_slice(&[20, 120, 160, 255]);
        }
        let (accent, hex) = extract_accent_from_rgba(&pixels);
        assert!(accent.is_some());
        let hex = hex.expect("hex color");
        assert!(hex.starts_with('#') && hex.len() == 7, "got {hex}");
        let r = u8::from_str_radix(&hex[1..3], 16).unwrap();
        let g = u8::from_str_radix(&hex[3..5], 16).unwrap();
        let b = u8::from_str_radix(&hex[5..7], 16).unwrap();
        assert!(b > r && g > r, "expected teal/cyan accent, got {hex}");
        let lum = relative_luminance([r, g, b]);
        assert!(
            (0.25..=0.40).contains(&lum),
            "luminance out of range: {lum}"
        );
    }

    #[test]
    fn gray_image_falls_back_to_none() {
        let mut pixels = Vec::with_capacity(16 * 16 * 4);
        for _ in 0..(16 * 16) {
            pixels.extend_from_slice(&[80, 80, 80, 255]);
        }
        assert_eq!(extract_accent_from_rgba(&pixels), (None, None));
    }

    #[test]
    fn samples_even_a_single_pixel_and_converts_only_the_render_texture_to_bgra() {
        let pixels = RgbaImage::from_pixel(1, 1, image::Rgba([40, 110, 170, 255]));
        let sampled = sample(&pixels);
        assert_eq!(sampled.len(), 48 * 48 * 4);
        assert_eq!(&sampled[..4], &[40, 110, 170, 255]);
        assert_eq!(texture(pixels).as_bytes(0).unwrap(), &[170, 110, 40, 255]);
    }

    #[test]
    fn both_decoders_validate_the_file_again_when_it_changes() {
        let path = std::env::temp_dir().join(format!("iqpi-decode-{}.png", std::process::id()));
        let pixels = RgbaImage::from_pixel(320, 200, image::Rgba([50, 100, 130, 255]));
        pixels.save(&path).unwrap();
        let small = wallpaper(&path, (150, 100), GlassSettings::default()).unwrap();
        assert!(small.accent.is_some());
        assert_eq!(small.edge, 192);
        assert!(small.fits((152, 101)));
        assert!(!small.fits((75, 50)));
        assert!(!small.fits((640, 420)));
        let full = wallpaper(&path, (640, 420), GlassSettings::default()).unwrap();
        assert_eq!(full.edge, 320);
        assert!(full.fits((3840, 2160)));
        assert!(
            thumbnail(&path).unwrap().as_bytes(0).unwrap().len()
                <= (THUMB_WIDTH * THUMB_HEIGHT * 4) as usize
        );
        File::create(&path)
            .unwrap()
            .set_len(MAX_FILE_BYTES + 1)
            .unwrap();
        assert!(thumbnail(&path).is_err());
        assert!(wallpaper(&path, (640, 420), GlassSettings::default()).is_err());
        std::fs::write(&path, b"not an image").unwrap();
        assert!(thumbnail(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
