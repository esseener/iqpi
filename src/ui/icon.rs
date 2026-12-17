//! [INPUT]: 内置 SVG、金箔贴图、屏幕缩放比和透明头像。
//! [OUTPUT]: 功能图标、会话置顶和稍后标记、无描边助理头像和加载指示器。
//! [POS]: 品牌图标以 SVG 为蒙版。按像素尺寸和曝光缓存，旋转复用预绘帧。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use gpui::{
    App, AssetSource, Pixels, SharedString, Transformation, Window, percentage, prelude::*, px, svg,
};

use super::animation::phase;
use super::foil::Foil;
use super::theme::{ActiveTheme as _, Color};

const SPINNER_PERIOD: Duration = Duration::from_millis(900);

fn avatar_texture(physical_side: usize) -> Arc<gpui::RenderImage> {
    const SIDE: usize = 128;
    const BGRA: &[u8; SIDE * SIDE * 4] =
        include_bytes!(concat!(env!("OUT_DIR"), "/iqpi-avatar.bgra"));
    // 按预乘透明度缩放，再恢复直通 BGRA。细笔触不会被纸面染黑。
    // 只初始化窗口用到的尺寸，同一尺寸下所有消息共享纹理。
    static SIZES: [OnceLock<Arc<gpui::RenderImage>>; SIDE + 1] =
        [const { OnceLock::new() }; SIDE + 1];
    let side = physical_side.clamp(1, SIDE);
    SIZES[side]
        .get_or_init(|| {
            let source = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                SIDE as u32,
                SIDE as u32,
                &BGRA[..],
            )
            .unwrap();
            let mut pixels = image::imageops::resize(
                &source,
                side as u32,
                side as u32,
                image::imageops::FilterType::Lanczos3,
            );
            for pixel in pixels.pixels_mut() {
                let alpha = pixel[3];
                if alpha < 4 {
                    pixel.0 = [0; 4];
                    continue;
                }
                for channel in &mut pixel.0[..3] {
                    *channel = (f32::from(*channel) / f32::from(alpha))
                        .sqrt()
                        .mul_add(255., 0.5) as u8;
                }
            }
            Arc::new(gpui::RenderImage::new(vec![image::Frame::new(pixels)]))
        })
        .clone()
}

/// 头像在气泡、标题栏和弹窗中直接贴合背景，不再画第二层底座。
pub fn assistant_avatar(side: f32, _cx: &App) -> impl IntoElement + use<> {
    gpui::canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let side = bounds.size.width.min(bounds.size.height);
            let physical = (f32::from(side) * window.scale_factor()).round() as usize;
            let image = avatar_texture(physical);
            let _ = window.paint_image(bounds, gpui::Corners::default(), image, 0, false);
        },
    )
    .flex_none()
    .size(px(side))
}

macro_rules! icons {
    ($($variant:ident => $file:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum IconName { $($variant),* }

        impl IconName {
            pub fn path(self) -> &'static str {
                match self { $(IconName::$variant => concat!("icons/", $file, ".svg")),* }
            }
        }

        /// Icons are compiled into the binary; there is nothing to install next to it.
        pub struct Assets;

        impl AssetSource for Assets {
            fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
                Ok(match path {
                    $(concat!("icons/", $file, ".svg") => Some(Cow::Borrowed(
                        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/", $file, ".svg")).as_slice(),
                    )),)*
                    _ => None,
                })
            }

            fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
                Ok(vec![$(SharedString::from(concat!("icons/", $file, ".svg"))),*])
            }
        }
    };
}

icons! {
    ArrowUp => "arrow_up",
    Archive => "archive",
    Pin => "pin",
    Clock => "clock",
    Check => "check",
    ChevronDown => "chevron_down",
    ChevronRight => "chevron_right",
    Close => "close",
    Compact => "compact",
    Copy => "copy",
    Dash => "dash",
    Diff => "diff",
    Ellipsis => "ellipsis",
    Eye => "eye",
    EyeOff => "eye_off",
    File => "file",
    Folder => "folder",
    Fork => "fork",
    Rewind => "rewind",
    FolderOpen => "folder_open",
    Info => "info",
    Image => "image",
    Languages => "languages",
    LoadCircle => "load_circle",
    Maximize => "maximize",
    ListTree => "list_tree",
    Message => "message",
    Microphone => "microphone",
    PanelLeft => "panel_left",
    PanelRight => "panel_right",
    Pencil => "pencil",
    Plus => "plus",
    Refresh => "refresh",
    Restore => "restore",
    Search => "search",
    Settings => "settings",
    Sparkle => "sparkle",
    Stop => "stop",
    Terminal => "terminal",
    Tool => "tool",
    Type => "type",
    Trash => "trash",
    Warning => "warning",
}

impl IconName {
    /// Names plugins may use in their manifests (see docs/PLUGINS.md).
    pub fn from_plugin_name(name: &str) -> Option<Self> {
        Some(match name {
            "microphone" => IconName::Microphone,
            "terminal" => IconName::Terminal,
            "file" => IconName::File,
            "sparkle" => IconName::Sparkle,
            "message" => IconName::Message,
            "tool" => IconName::Tool,
            "folder" => IconName::Folder,
            "refresh" => IconName::Refresh,
            "check" => IconName::Check,
            "info" => IconName::Info,
            "warning" => IconName::Warning,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconSize {
    XSmall,
    #[default]
    Small,
    Medium,
    Large,
}

impl IconSize {
    pub fn pixels(self) -> Pixels {
        match self {
            IconSize::XSmall => px(12.),
            IconSize::Small => px(14.),
            IconSize::Medium => px(16.),
            IconSize::Large => px(24.),
        }
    }
}

#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: IconSize,
    color: Color,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: IconSize::default(),
            color: Color::default(),
        }
    }

    pub fn size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.color == Color::Brand
            && let Some(icon) = foil_icon(self.name, self.size, window, cx)
        {
            return icon;
        }
        svg()
            .path(self.name.path())
            .flex_none()
            .size(self.size.pixels())
            .text_color(self.color.icon(cx))
            .into_any_element()
    }
}

/// A rotating loader. Its angle comes from wall time, so the owning view only
/// needs an active [`super::AnimationTicker`] to keep it turning.
#[derive(IntoElement)]
pub struct Spinner {
    size: IconSize,
    color: Color,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: IconSize::Small,
            color: Color::Muted,
        }
    }

    pub fn size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.color == Color::Brand
            && let Some(icon) = foil_icon(IconName::LoadCircle, self.size, window, cx)
        {
            return icon;
        }
        svg()
            .path(IconName::LoadCircle.path())
            .flex_none()
            .size(self.size.pixels())
            .text_color(self.color.icon(cx))
            .with_transformation(Transformation::rotate(percentage(phase(SPINNER_PERIOD))))
            .into_any_element()
    }
}

#[derive(Default)]
struct FoilIcons(HashMap<(IconName, Foil, u32), Arc<gpui::RenderImage>>);
impl gpui::Global for FoilIcons {}

// 只允许图标枚举中的内置资源进入蒙版。保留 SVG 的笔画宽度和圆头。
fn foil_icon(
    name: IconName,
    size: IconSize,
    window: &Window,
    cx: &mut App,
) -> Option<gpui::AnyElement> {
    let side = (f32::from(size.pixels()) * window.scale_factor())
        .round()
        .clamp(1., 64.) as u32;
    let foil = Foil::on(&cx.theme().colors);
    let key = (name, foil, side);
    let count = if name == IconName::LoadCircle { 24 } else { 1 };
    let texture = if let Some(cached) = cx.try_global::<FoilIcons>().and_then(|c| c.0.get(&key)) {
        cached.clone()
    } else {
        let bytes = Assets.load(name.path()).ok()??;
        let symbol = std::str::from_utf8(&bytes).ok()?;
        let mut frames = Vec::with_capacity(count);
        for step in 0..count {
            let angle = 360 * step / count;
            let source = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" viewBox="0 0 16 16"><g transform="rotate({angle} 8 8)">{symbol}</g></svg>"#
            );
            let mask = gpui::Image::from_bytes(gpui::ImageFormat::Svg, source.into_bytes())
                .to_image_data(cx.svg_renderer())
                .ok()?;
            let pixels = mask.as_bytes(0)?;
            let uv = |v| (v * 2 + 1) * 128 / side;
            let frame = image::RgbaImage::from_fn(side, side, |x, y| {
                let alpha = pixels[((y * side + x) * 4 + 3) as usize];
                foil.pixel(uv(x), uv(y), alpha)
            });
            frames.push(image::Frame::new(frame));
        }
        let texture = Arc::new(gpui::RenderImage::new(frames));
        cx.default_global::<FoilIcons>()
            .0
            .insert(key, texture.clone());
        texture
    };
    let frame = if count == 1 {
        0
    } else {
        (phase(SPINNER_PERIOD) * count as f32) as usize % count
    };
    Some(
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let _ = window.paint_image(bounds, gpui::Corners::default(), texture, frame, false);
            },
        )
        .flex_none()
        .size(size.pixels())
        .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_shares_each_dpi_size_and_keeps_the_mark_centered() {
        for side in [20, 22, 24, 32, 40, 42, 48, 64, 84, 128] {
            let texture = avatar_texture(side);
            assert!(Arc::ptr_eq(&texture, &avatar_texture(side)));
            let bytes = texture.as_bytes(0).unwrap();
            assert_eq!(bytes.len(), side * side * 4);
            for index in [0, side - 1, (side - 1) * side, side * side - 1] {
                assert_eq!(bytes[index * 4 + 3], 0, "{side}px 头像四角应透明");
            }
            let top_limit = if side >= 32 { 0 } else { 8 };
            assert!(
                bytes[(side / 2) * 4 + 3] <= top_limit,
                "{side}px 顶部中点应透明 (alpha={})",
                bytes[(side / 2) * 4 + 3]
            );
            // 上方猫头鹰冠羽与嘴尖中轴是不透明暖金；两眼及 q/p 内六边形孔中心镂空，大尺寸下应透出背景。
            let crown = (side * 12 / 100..=side * 46 / 100).any(|y| {
                let px = &bytes[(y * side + side / 2) * 4..][..4];
                px[3] >= 120 && px[2] > 90 && px[2] > px[0]
            });
            assert!(crown, "{side}px 猫头鹰冠羽中轴缺少不透明暖金");
            for (qx, qy) in [
                (side * 318 / 1000, side * 612 / 1000),
                (side * 680 / 1000, side * 612 / 1000),
            ] {
                let alpha = bytes[(qy * side + qx) * 4 + 3];
                assert!(alpha < 32, "{side}px q/p 内孔镂空未透明 {alpha}");
            }
            if side >= 64 {
                for eye_x in [side * 391 / 1000, side * 608 / 1000] {
                    let alpha = bytes[((side * 293 / 1000) * side + eye_x) * 4 + 3];
                    assert!(alpha < 64, "{side}px 眼眶镂空未透明 {alpha}");
                }
            }
            let mut gold = [false; 2];
            let (mut left, mut right, mut top, mut bottom) = (side, 0, side, 0);
            for (i, bgra) in bytes.chunks_exact(4).enumerate() {
                let (x, y) = (i % side, i / side);
                if bgra[3] >= 48 {
                    left = left.min(x);
                    right = right.max(x);
                    top = top.min(y);
                    bottom = bottom.max(y);
                    if bgra[2] > 130 && bgra[1] > 90 && bgra[2] > bgra[0].saturating_add(40) {
                        gold[2 * x / side] = true;
                    }
                }
            }
            assert_eq!(gold, [true, true], "{side}px 两侧金箔应完整");
            assert!(right - left > side * 4 / 5);
            let width = right - left + 1;
            let height = bottom - top + 1;
            let ratio = height as f32 / width as f32;
            let min_ratio = if side >= 32 { 0.86 } else { 0.78 };
            let max_ratio = if side >= 32 { 0.96 } else { 0.99 };
            assert!(
                (min_ratio..=max_ratio).contains(&ratio),
                "{side}px 比例异常 {ratio} ({height} / {width})"
            );
            assert!(
                left.abs_diff(side - 1 - right) <= 1,
                "{side}px: {left}..{right}"
            );
            assert!(
                top.abs_diff(side - 1 - bottom) <= 1,
                "{side}px: {top}..{bottom}"
            );
        }
    }
}
