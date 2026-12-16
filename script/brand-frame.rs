//! [INPUT]: 1024 像素以上的方形小丑徽章原图（深灰板岩底面）。
//! [OUTPUT]: 保持 1:1 比例居中的线性光徽章，以及连通域去背透明通道。
//! [POS]: 构建头像和导出各平台图标共用同一份前景定位与去背规则。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::VecDeque;

use image::{DynamicImage, ImageBuffer, Rgb};

pub type LinearLogo = ImageBuffer<Rgb<u16>, Vec<u16>>;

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
}

pub fn is_foreground([r, g, b]: [u8; 3]) -> bool {
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    mx > 120 || mx - mn > 26
}

pub fn centered(source: DynamicImage) -> LinearLogo {
    let source = source.into_rgb8();
    let mut ink = InkBounds {
        left: source.width(),
        top: source.height(),
        right: 0,
        bottom: 0,
    };
    for (x, y, pixel) in source.enumerate_pixels() {
        if is_foreground(pixel.0) {
            ink.include(x, y);
        }
    }
    let InkBounds {
        left,
        top,
        right,
        bottom,
    } = ink;
    assert!(right > left && bottom > top, "找不到徽章轮廓");
    let extent = (right - left + 1).max(bottom - top + 1);
    let side = extent + 2 * (extent / 24);
    let start = |lo: u32, hi: u32, span: u32| (i64::from(lo + hi + 1) - i64::from(span)) / 2;
    let (x0, y0) = (start(left, right, side), start(top, bottom, side));
    let at = |v: i64, bound: u32| v.clamp(0, i64::from(bound) - 1) as u32;
    // 深色背景和过渡阴影也以 16 位线性光保存，避免缩放产生暗部色带。
    LinearLogo::from_fn(side, side, |x, y| {
        let x = at(x0 + i64::from(x), source.width());
        let y = at(y0 + i64::from(y), source.height());
        let pixel = source.get_pixel(x, y);
        Rgb(pixel.0.map(|v| u16::from(v).pow(2)))
    })
}

#[allow(dead_code)]
pub fn cutout_alpha(logo: &LinearLogo) -> Vec<u8> {
    let (w, h) = (logo.width() as usize, logo.height() as usize);
    let total = w * h;
    let mut srgb = Vec::with_capacity(total);
    let mut slate = Vec::with_capacity(total);
    for pixel in logo.pixels() {
        let rgb = pixel
            .0
            .map(|v| f32::from(v).sqrt().round().clamp(0., 255.) as u8);
        let [r, g, b] = rgb;
        let mx = r.max(g).max(b);
        let mn = r.min(g).min(b);
        let is_navy = b > r.saturating_add(20);
        slate.push(!is_navy && mx <= 116 && mx - mn <= 24);
        srgb.push(rgb);
    }

    let mut visited = vec![false; total];
    let mut bg = vec![false; total];
    let mut queue = VecDeque::new();
    let mut component = Vec::new();
    for start in 0..total {
        if !slate[start] || visited[start] {
            continue;
        }
        visited[start] = true;
        queue.clear();
        component.clear();
        queue.push_back(start);
        let mut touches_border = false;
        while let Some(cur) = queue.pop_front() {
            component.push(cur);
            let (x, y) = (cur % w, cur / w);
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                touches_border = true;
            }
            for nb in [
                (x > 0).then(|| cur - 1),
                (x + 1 < w).then(|| cur + 1),
                (y > 0).then(|| cur - w),
                (y + 1 < h).then(|| cur + w),
            ]
            .into_iter()
            .flatten()
            {
                if slate[nb] && !visited[nb] {
                    visited[nb] = true;
                    queue.push_back(nb);
                }
            }
        }
        // 外围和帽檐/眼眶等大块镂空区域透明，内部深蓝菱形和暗缝保持不透明。
        if touches_border || component.len() >= 1000 {
            for &idx in &component {
                bg[idx] = true;
            }
        }
    }

    let mut alpha = vec![255u8; total];
    for i in 0..total {
        if bg[i] {
            alpha[i] = 0;
            continue;
        }
        let (x, y) = (i % w, i / w);
        let mut touches_bg = false;
        for dy in -1isize..=1 {
            let ny = y as isize + dy;
            if ny < 0 || ny >= h as isize {
                continue;
            }
            for dx in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x as isize + dx;
                if nx >= 0 && nx < w as isize && bg[ny as usize * w + nx as usize] {
                    touches_bg = true;
                    break;
                }
            }
            if touches_bg {
                break;
            }
        }
        if touches_bg {
            let [r, g, b] = srgb[i];
            let mx = r.max(g).max(b);
            let mn = r.min(g).min(b);
            alpha[i] = ((i32::from(mx) - 48).max(i32::from(mx - mn) * 4 - 60)).clamp(0, 255) as u8;
        }
    }
    alpha
}
