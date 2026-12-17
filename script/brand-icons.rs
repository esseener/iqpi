//! [INPUT]: 金箔猫头鹰徽章原图、构建期箔面纹理、brand-frame 轮廓定位。
//! [OUTPUT]: 按 1:1 比例生成桌面图标、站点标记及分享图。校验箔面。
//! [POS]: 只在维护图标时运行。正常启动直接读取编译好的资源。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::BTreeMap;
use std::io::{self, Cursor};
use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{ImageFormat, imageops};

#[path = "brand-frame.rs"]
mod brand_frame;

const WINDOWS: &[u32] = &[16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
const MACOS: &[(&[u8; 4], u32)] = &[
    (b"icp4", 16),
    (b"icp5", 32),
    (b"icp6", 64),
    (b"ic07", 128),
    (b"ic08", 256),
    (b"ic09", 512),
    (b"ic10", 1024),
    (b"ic11", 32),
    (b"ic12", 64),
    (b"ic13", 256),
    (b"ic14", 512),
];

type Sizes = BTreeMap<u32, Vec<u8>>;

fn encode(source: &brand_frame::LinearLogo, side: u32) -> image::ImageResult<Vec<u8>> {
    let scaled = imageops::resize(source, side, side, imageops::FilterType::Lanczos3);
    let display = image::RgbaImage::from_fn(side, side, |x, y| {
        let [r, g, b] = scaled
            .get_pixel(x, y)
            .0
            .map(|v| f32::from(v).sqrt().round() as u8);
        // 在目标像素网格中计算圆角覆盖率。深曜石底座和金箔笔触保留原色。
        let half = side as f32 * 0.5;
        let radius = side as f32 * 0.235;
        let delta = |i: u32| ((i as f32 + 0.5 - half).abs() - (half - radius)).max(0.);
        let alpha = ((radius + 0.5 - delta(x).hypot(delta(y))).clamp(0., 1.) * 255.).round();
        image::Rgba([r, g, b, alpha as u8])
    });
    let mut buffer = Cursor::new(Vec::new());
    display.write_to(&mut buffer, ImageFormat::Png)?;
    Ok(buffer.into_inner())
}

fn web_foil() -> image::ImageResult<Vec<u8>> {
    let rgb = include_bytes!(concat!(env!("OUT_DIR"), "/gold-leaf.rgb"));
    let mut output = Cursor::new(Vec::new());
    image::write_buffer_with_format(
        &mut output,
        rgb,
        256,
        256,
        image::ColorType::Rgb8,
        ImageFormat::Png,
    )?;
    Ok(output.into_inner())
}

fn share_card(source: &brand_frame::LinearLogo) -> image::ImageResult<Vec<u8>> {
    // 站点分享图为 2:1。完整徽章居中缩放至 600px，外围柔和过渡至深曜石底色。
    let logo = imageops::resize(source, 600, 600, imageops::FilterType::Lanczos3);
    let backdrop = [16u16 * 16, 15 * 15, 14 * 14];
    let card = image::RgbImage::from_fn(1280, 640, |x, y| {
        let u = x.saturating_sub(340).min(599);
        let v = y.saturating_sub(20).min(599);
        let distance = x.abs_diff(u + 340).max(y.abs_diff(v + 20));
        let edge = logo.get_pixel(u, v).0;
        let pixel = if distance == 0 {
            edge
        } else {
            let t = (distance as f32 / 96.).clamp(0., 1.);
            let blend = t * t * (3. - 2. * t);
            std::array::from_fn(|i| {
                (f32::from(edge[i]) * (1. - blend) + f32::from(backdrop[i]) * blend).round() as u16
            })
        };
        image::Rgb(pixel.map(|v| f32::from(v).sqrt().round() as u8))
    });
    let mut output = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut output, 94).encode_image(&card)?;
    Ok(output)
}

fn ico(images: &Sizes) -> Vec<u8> {
    let mut out = vec![0, 0, 1, 0];
    out.extend_from_slice(&(WINDOWS.len() as u16).to_le_bytes());
    let mut offset = (6 + 16 * WINDOWS.len()) as u32;
    for &size in WINDOWS {
        let length = images[&size].len() as u32;
        // ICO 以 0 表示 256。每个目录项指向一张完整的 32 位 PNG。
        out.extend_from_slice(&[size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += length;
    }
    for size in WINDOWS {
        out.extend_from_slice(&images[size]);
    }
    out
}

fn icns(images: &Sizes) -> Vec<u8> {
    let mut out = b"icns\0\0\0\0".to_vec();
    for &(kind, side) in MACOS {
        let png = &images[&side];
        out.extend_from_slice(kind);
        out.extend_from_slice(&(png.len() as u32 + 8).to_be_bytes());
        out.extend_from_slice(png);
    }
    let len = out.len() as u32;
    out[4..8].copy_from_slice(&len.to_be_bytes());
    out
}

fn svg(images: &Sizes, side: u32) -> Vec<u8> {
    let data = STANDARD.encode(&images[&side]);
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" viewBox="0 0 {side} {side}">
  <title>iqpi</title>
  <image width="{side}" height="{side}" href="data:image/png;base64,{data}"/>
</svg>
"#).into_bytes()
}

fn matches_resource(path: &str, actual: &[u8], expected: &[u8]) -> bool {
    // Git 在 Windows 上会把文本文件检出为 CRLF。二进制资源必须逐字节一致。
    actual == expected
        || (path.ends_with(".svg")
            && std::str::from_utf8(actual)
                .is_ok_and(|svg| svg.replace("\r\n", "\n").as_bytes() == expected))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let check = args == ["--check"];
    if !args.is_empty() && !check {
        return Err("使用 cargo run --locked --example brand-icons [-- --check]".into());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = image::open(root.join("assets/iqpi.png"))?;
    if source.width().min(source.height()) < 1024 {
        return Err("原图短边至少需要 1024 像素".into());
    }
    let source = brand_frame::centered_on_obsidian(source);
    let mut images = Sizes::new();
    for &side in WINDOWS.iter().chain(&[180, 512, 1024]) {
        images.insert(side, encode(&source, side)?);
    }
    let windows = ico(&images);
    let macos = icns(&images);
    let application = svg(&images, 512);
    let icon = svg(&images, 256);
    let mark = svg(&images, 128);
    let foil = web_foil()?;
    let card = share_card(&source)?;
    for (path, bytes) in [
        ("resources/windows/pi-gpui.ico", &windows),
        ("resources/linux/pi-gpui.png", &images[&512]),
        ("resources/AppIcon.icns", &macos),
        ("resources/AppIcon.svg", &application),
        ("site/img/favicon-64.png", &images[&64]),
        ("site/img/apple-touch-icon.png", &images[&180]),
        ("site/img/icon-512.png", &images[&512]),
        ("site/img/icon.svg", &icon),
        ("site/img/mark.svg", &mark),
        ("site/img/gold-leaf.png", &foil),
        ("site/img/og.jpg", &card),
    ] {
        let target = root.join(path);
        if !std::fs::read(&target).is_ok_and(|actual| matches_resource(path, &actual, bytes)) {
            if check {
                return Err(io::Error::other(format!("图标与定稿不一致 {path}")).into());
            }
            std::fs::write(target, bytes)?;
        }
        println!("{path}  {} bytes", bytes.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 金箔或暗金描边为前景。曜石底座最亮约 (34, 31, 27)，不会被误判。
    fn is_foreground([r, g, b]: [u8; 3]) -> bool {
        let mx = r.max(g).max(b);
        mx > 56 || (mx > 40 && r > b.saturating_add(14))
    }

    #[test]
    fn check_only_tolerates_windows_line_endings_in_svg() {
        assert!(matches_resource("icon.svg", b"<svg/>\r\n", b"<svg/>\n"));
        assert!(!matches_resource("icon.svg", b"<svg/>\r\n", b"<img/>\n"));
        assert!(!matches_resource("icon.png", b"png\r\n", b"png\n"));
    }

    #[test]
    fn square_icon_centers_the_owl_with_balanced_margins() {
        let icon = image::load_from_memory(include_bytes!("../resources/linux/pi-gpui.png"))
            .unwrap()
            .into_rgba8();
        let (w, h) = icon.dimensions();
        let (mut left, mut right, mut top, mut bottom) = (w, 0, h, 0);
        for (x, y, pixel) in icon.enumerate_pixels() {
            if pixel[3] >= 128 && is_foreground([pixel[0], pixel[1], pixel[2]]) {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x);
                bottom = bottom.max(y);
            }
        }
        assert!(right > left && bottom > top);
        assert!(left.abs_diff(w - right - 1) <= 2);
        assert!(top.abs_diff(h - bottom - 1) <= 2);
        // 切面猫头鹰与 iqpi 字标组合保持原图宽高比（约 0.91），圆角内留出均衡边距。
        let ratio = (bottom - top + 1) as f32 / (right - left + 1) as f32;
        assert!((0.86..=0.95).contains(&ratio), "图案高宽比 {ratio}");
        assert!(left >= w / 20 && left <= w / 8 && top >= h / 11);
    }

    fn check_png(bytes: &[u8], side: u32) {
        let png = image::load_from_memory_with_format(bytes, ImageFormat::Png).unwrap();
        assert_eq!((png.width(), png.height()), (side, side));
        let rgba = png.to_rgba8();
        for x in [0, side - 1] {
            for y in [0, side - 1] {
                assert_eq!(rgba.get_pixel(x, y)[3], 0);
            }
        }
        assert_eq!(rgba.get_pixel(0, side / 2)[3], 255);
        assert!(rgba.pixels().any(|pixel| (1..255).contains(&pixel[3])));
        assert!(
            rgba.pixels()
                .any(|p| p[0] > 150 && p[1] > 110 && p[1] > p[2])
        );
        for half in 0..2 {
            assert!(
                rgba.enumerate_pixels().any(|(x, y, p)| {
                    x * 2 / side == half
                        && y > side / 3
                        && p[0] > 140
                        && p[1] > 100
                        && p[0] > p[2].saturating_add(40)
                }),
                "{side}px 第 {half} 侧缺少金箔"
            );
        }
    }

    #[test]
    fn owl_emblem_keeps_both_i_dots_and_dark_eye_centers() {
        let icon = image::load_from_memory(include_bytes!("../resources/linux/pi-gpui.png"))
            .unwrap()
            .into_rgb8();
        let (w, h) = icon.dimensions();
        let mut dot_sizes = Vec::new();
        for (x_min, x_max) in [(w * 7 / 100, w * 16 / 100), (w * 84 / 100, w * 94 / 100)] {
            let (mut left, mut top, mut right, mut bottom) = (w, h, 0, 0);
            for (x, y, p) in icon.enumerate_pixels() {
                if (x_min..x_max).contains(&x)
                    && (h * 33 / 100..h * 44 / 100).contains(&y)
                    && is_foreground(p.0)
                {
                    left = left.min(x);
                    top = top.min(y);
                    right = right.max(x);
                    bottom = bottom.max(y);
                }
            }
            assert!(right > left && bottom > top, "缺少 i 点");
            let dot_w = right - left + 1;
            let dot_h = bottom - top + 1;
            assert!(
                dot_w >= 30 && dot_h >= 40 && dot_h.abs_diff(dot_w) <= 20,
                "i dot aspect mismatch: {dot_w}x{dot_h}"
            );
            dot_sizes.push((dot_w, dot_h));
        }
        assert!(
            dot_sizes[0].0.abs_diff(dot_sizes[1].0) <= 2
                && dot_sizes[0].1.abs_diff(dot_sizes[1].1) <= 2,
            "两侧 i 点不对称: {dot_sizes:?}"
        );
        // 上方猫头鹰眼眶中心与下方 q/p 内六边形中心均为深曜石镂空，不应被当作前景。
        for (nx, ny) in [
            (w * 399 / 1000, h * 308 / 1000),
            (w * 600 / 1000, h * 308 / 1000),
            (w * 332 / 1000, h * 604 / 1000),
            (w * 667 / 1000, h * 604 / 1000),
        ] {
            assert!(
                !is_foreground(icon.get_pixel(nx, ny).0),
                "镂空中心 ({nx}, {ny}) 不应被前景覆盖"
            );
        }
        // 上半部猫头鹰冠羽与下半部 iqpi 笔画均保持完整暖金。
        assert!((h * 12 / 100..h * 46 / 100).any(|y| is_foreground(icon.get_pixel(w / 2, y).0)));
        assert!(
            icon.enumerate_pixels()
                .any(|(x, y, p)| { y > h * 60 / 100 && x < w * 48 / 100 && is_foreground(p.0) })
        );
        assert!(
            icon.enumerate_pixels()
                .any(|(x, y, p)| { y > h * 60 / 100 && x > w * 52 / 100 && is_foreground(p.0) })
        );
    }
    #[test]
    fn windows_resource_has_all_dpi_sizes_from_the_chosen_logo() {
        let bytes = include_bytes!("../resources/windows/pi-gpui.ico");
        assert_eq!(&bytes[..6], &[0, 0, 1, 0, WINDOWS.len() as u8, 0]);
        let mut offset = 6 + 16 * WINDOWS.len();
        for (i, &size) in WINDOWS.iter().enumerate() {
            let entry = &bytes[6 + i * 16..6 + (i + 1) * 16];
            assert_eq!(&entry[..2], &[size as u8, size as u8]);
            let length = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
            assert_eq!(
                u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize,
                offset
            );
            check_png(&bytes[offset..offset + length], size);
            offset += length;
        }
        assert_eq!(offset, bytes.len());
    }

    #[test]
    fn web_assets_match_the_native_texture_and_the_wide_card_keeps_both_sides() {
        let texture = image::load_from_memory(include_bytes!("../site/img/gold-leaf.png"))
            .unwrap()
            .into_rgb8();
        assert_eq!(texture.dimensions(), (256, 256));
        assert_eq!(
            texture.as_raw().as_slice(),
            include_bytes!(concat!(env!("OUT_DIR"), "/gold-leaf.rgb"))
        );
        let card = image::load_from_memory(include_bytes!("../site/img/og.jpg"))
            .unwrap()
            .into_rgb8();
        assert_eq!(card.dimensions(), (1280, 640));
        assert!(!is_foreground(card.get_pixel(640, 4).0));
        assert!(!is_foreground(card.get_pixel(640, 635).0));
        for half in 0..2 {
            assert!(card.enumerate_pixels().any(|(x, y, p)| {
                x / 640 == half
                    && y > 320
                    && p[0] > 140
                    && p[1] > 100
                    && p[0] > p[2].saturating_add(40)
            }));
        }
    }

    #[test]
    fn macos_entries_and_the_linux_and_web_icons_decode() {
        let bytes = include_bytes!("../resources/AppIcon.icns");
        assert_eq!(&bytes[..4], b"icns");
        assert_eq!(
            u32::from_be_bytes(bytes[4..8].try_into().unwrap()) as usize,
            bytes.len()
        );
        let mut offset = 8;
        for &(tag, size) in MACOS {
            assert_eq!(&bytes[offset..offset + 4], tag);
            let length =
                u32::from_be_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
            check_png(&bytes[offset + 8..offset + length], size);
            offset += length;
        }
        assert_eq!(offset, bytes.len());
        check_png(include_bytes!("../resources/linux/pi-gpui.png"), 512);
        check_png(include_bytes!("../site/img/favicon-64.png"), 64);
        check_png(include_bytes!("../site/img/apple-touch-icon.png"), 180);
    }
}
