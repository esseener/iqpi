//! [INPUT]: 用户提供的金箔笔触和红点原图。四边留白不等。
//! [OUTPUT]: 金色笔触居中，保持原宽并拉高 10%。两枚红点保持圆形。
//! [POS]: 构建头像和导出图标共用同一份定位数据。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use image::{DynamicImage, ImageBuffer, Rgb};

pub type LinearLogo = ImageBuffer<Rgb<u16>, Vec<u16>>;

const HEIGHT_PERCENT: u32 = 110;

#[derive(Clone, Copy)]
struct InkBounds {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

impl InkBounds {
    fn include(&mut self, x: u32, y: u32) {
        self.left = self.left.min(x);
        self.right = self.right.max(x);
        self.top = self.top.min(y);
        self.bottom = self.bottom.max(y);
    }

    // 红点中心跟随脸形移动。只在点的局部抵消纵向放大，保留原有圆度。
    fn dot_y(self, x: u32, y: u32, stretch: f32) -> u32 {
        if self.left >= self.right
            || x + 4 < self.left
            || x > self.right + 4
            || y + 4 < self.top
            || y > self.bottom + 4
        {
            return y;
        }
        let center = (self.top + self.bottom) as f32 * 0.5;
        (center + (y as f32 - center) * stretch).round() as u32
    }
}

pub fn centered(source: DynamicImage) -> LinearLogo {
    let source = source.into_rgb8();
    let mut ink = InkBounds {
        left: source.width(),
        top: source.height(),
        right: 0,
        bottom: 0,
    };
    let mut dots = [ink; 2];
    let half = |x| usize::from(x >= source.width() / 2);
    // 忽略近黑噪点。线性光缩放让 16～32 像素的细线不至于消失。
    for (x, y, pixel) in source.enumerate_pixels() {
        if pixel[0] > 90 && pixel[0].saturating_sub(pixel[2]) > 25 {
            ink.include(x, y);
            if pixel[0] / 2 > pixel[1].max(pixel[2]) {
                dots[half(x)].include(x, y);
            }
        }
    }
    let InkBounds {
        left,
        top,
        right,
        bottom,
    } = ink;
    assert!(right > left && bottom > top, "找不到金色轮廓");
    let extent = (right - left + 1).max(bottom - top + 1);
    // 以笔触中线定位，窄边留出抗锯齿余量。方形图标保留原纸面。
    let side = extent + 2 * (extent / 48);
    // 收窄纵向取景范围，后续直接缩放到方形。图标尺寸和横向留白保持不变。
    let height = (side * 100)
        .div_ceil(HEIGHT_PERCENT)
        .max(bottom - top + 1 + 2 * (extent / 48));
    let start = |lo: u32, hi: u32, span: u32| (i64::from(lo + hi + 1) - i64::from(span)) / 2;
    let (x0, y0) = (start(left, right, side), start(top, bottom, height));
    let at = |v: i64, bound: u32| v.clamp(0, i64::from(bound) - 1) as u32;
    let stretch = side as f32 / height as f32;
    // 深色纸面也用 16 位保存。提前量化到 8 位会在暗部留下黑斑。
    LinearLogo::from_fn(side, height, |x, y| {
        let x = at(x0 + i64::from(x), source.width());
        let y = at(y0 + i64::from(y), source.height());
        let y = dots[half(x)].dot_y(x, y, stretch).min(source.height() - 1);
        let pixel = source.get_pixel(x, y);
        Rgb(pixel.0.map(|v| u16::from(v).pow(2)))
    })
}
