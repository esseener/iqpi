//! [INPUT]: 1024 像素方形透明底金箔猫头鹰原图（RGBA）。
//! [OUTPUT]: 居中的线性光透明徽章（应用头像）与深曜石底座徽章（平台图标）。
//! [POS]: 构建头像和导出各平台图标共用同一份前景定位。原图自带透明通道，无需去背。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use image::{DynamicImage, ImageBuffer, Rgb, Rgba, RgbaImage};

pub type LinearLogo = ImageBuffer<Rgb<u16>, Vec<u16>>;
pub type LinearRgbaLogo = ImageBuffer<Rgba<u16>, Vec<u16>>;

/// 透明度达到该值才算徽章前景。更低的像素是导出残留。
const INK_ALPHA: u8 = 16;
/// 曜石底座中心和边缘的 sRGB 颜色。
const OBSIDIAN_CENTER: [f32; 3] = [34., 31., 27.];
const OBSIDIAN_EDGE: [f32; 3] = [16., 15., 14.];

/// 返回前景包围盒 `(left, top, right, bottom)`。
fn ink_bounds(source: &RgbaImage) -> (u32, u32, u32, u32) {
    let (mut left, mut top) = (source.width(), source.height());
    let (mut right, mut bottom) = (0, 0);
    for (x, y, pixel) in source.enumerate_pixels() {
        if pixel[3] >= INK_ALPHA {
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    assert!(right > left && bottom > top, "找不到徽章轮廓");
    (left, top, right, bottom)
}

/// 以前景中心取一个 `side` 边长的方形窗口。窗口外的像素为全透明。
fn framed(source: &RgbaImage, divisor: u32) -> (u32, impl Fn(u32, u32) -> [u8; 4] + '_) {
    let (left, top, right, bottom) = ink_bounds(source);
    let extent = (right - left + 1).max(bottom - top + 1);
    let side = extent + 2 * (extent / divisor);
    let start = |lo: u32, hi: u32| (i64::from(lo + hi + 1) - i64::from(side)) / 2;
    let (x0, y0) = (start(left, right), start(top, bottom));
    let sample = move |x: u32, y: u32| {
        let (sx, sy) = (x0 + i64::from(x), y0 + i64::from(y));
        if sx < 0 || sy < 0 || sx >= i64::from(source.width()) || sy >= i64::from(source.height()) {
            return [0; 4];
        }
        source.get_pixel(sx as u32, sy as u32).0
    };
    (side, sample)
}

/// 应用内头像：纯透明底，不画底座。颜色以 16 位线性光保存。
#[allow(dead_code)]
pub fn centered_transparent(source: DynamicImage) -> LinearRgbaLogo {
    let source = source.into_rgba8();
    let (side, sample) = framed(&source, 24);
    LinearRgbaLogo::from_fn(side, side, |x, y| {
        let [r, g, b, a] = sample(x, y);
        let sq = |v: u8| u16::from(v).pow(2);
        Rgba([sq(r), sq(g), sq(b), u16::from(a)])
    })
}

/// 平台图标：猫头鹰落在深曜石径向底座上。在线性光中混合，细金丝不会发灰。
#[allow(dead_code)]
pub fn centered_on_obsidian(source: DynamicImage) -> LinearLogo {
    let source = source.into_rgba8();
    let (side, sample) = framed(&source, 12);
    let linear = |v: f32| v * v;
    LinearLogo::from_fn(side, side, |x, y| {
        let (u, v) = (
            (x as f32 + 0.5) / side as f32 - 0.5,
            (y as f32 + 0.5) / side as f32 - 0.48,
        );
        let t = (u.hypot(v) / 0.7).clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        let [r, g, b, a] = sample(x, y);
        let alpha = f32::from(a) / 255.;
        let mut out = [0u16; 3];
        for (i, fg) in [r, g, b].into_iter().enumerate() {
            let bg = linear(OBSIDIAN_CENTER[i] * (1. - t) + OBSIDIAN_EDGE[i] * t);
            let fg = linear(f32::from(fg));
            out[i] = (fg * alpha + bg * (1. - alpha)).round() as u16;
        }
        Rgb(out)
    })
}
