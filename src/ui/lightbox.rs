//! [INPUT]: MediaSource 图片列表、默认索引、窗口尺寸与原焦点句柄。
//! [OUTPUT]: 全窗毛玻璃大图灯箱，暴露 bind_keys/open/is_open/render，支持快捷键导航缩放、刷新重拉、复制、另存与定位文件并在关闭时归还焦点。
//! [POS]: 挂载在 HubView 顶层的图片浏览浮层，由消息内嵌图片与附件缩略图共同触发，通过 Lightbox 键位上下文隔离键盘事件。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::io::Cursor;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, Global, KeyBinding,
    MouseButton, RenderImage, ScrollDelta, ScrollWheelEvent, SharedString, Task, Window, actions,
    canvas, deferred, div, hsla, px,
};
use image::ImageReader;

use super::media::{self, MediaSource};
use super::prelude::*;
use super::raster::{self, Fit};

const LIGHTBOX_CONTEXT: &str = "Lightbox";

actions!(
    lightbox,
    [
        LightboxClose,
        LightboxPrev,
        LightboxNext,
        LightboxZoomIn,
        LightboxZoomOut,
        LightboxZoomReset,
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", LightboxClose, Some(LIGHTBOX_CONTEXT)),
        KeyBinding::new("left", LightboxPrev, Some(LIGHTBOX_CONTEXT)),
        KeyBinding::new("right", LightboxNext, Some(LIGHTBOX_CONTEXT)),
        KeyBinding::new("+", LightboxZoomIn, Some(LIGHTBOX_CONTEXT)),
        KeyBinding::new("=", LightboxZoomIn, Some(LIGHTBOX_CONTEXT)),
        KeyBinding::new("-", LightboxZoomOut, Some(LIGHTBOX_CONTEXT)),
        KeyBinding::new("0", LightboxZoomReset, Some(LIGHTBOX_CONTEXT)),
    ]);
}

#[derive(Clone)]
pub struct LightboxItem {
    pub source: MediaSource,
    pub label: SharedString,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ZoomMode {
    Fit,
    Factor(f32),
}

enum LoadedView {
    Loading,
    Raster(Arc<RenderImage>, (u32, u32)),
    Svg(Arc<gpui::Image>),
    Failed(SharedString),
}

struct ActiveLightbox(Entity<LightboxState>);
impl Global for ActiveLightbox {}

pub struct LightboxState {
    items: Vec<LightboxItem>,
    index: usize,
    zoom: ZoomMode,
    loaded: LoadedView,
    focus_handle: FocusHandle,
    previous_focus: Option<FocusHandle>,
    needs_focus: bool,
    _task: Task<()>,
}

impl LightboxState {
    fn current(&self) -> Option<&LightboxItem> {
        self.items.get(self.index)
    }

    fn clear_texture(&mut self, cx: &mut Context<Self>) {
        if let LoadedView::Raster(image, _) =
            std::mem::replace(&mut self.loaded, LoadedView::Loading)
        {
            cx.drop_image(image, None);
        }
    }

    fn open_gallery(&mut self, items: Vec<LightboxItem>, index: usize, cx: &mut Context<Self>) {
        if items.is_empty() {
            return;
        }
        self.items = items;
        self.index = index.min(self.items.len() - 1);
        self.zoom = ZoomMode::Fit;
        self.needs_focus = true;
        self.load_current(cx);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.clear_texture(cx);
        self.items.clear();
        self.index = 0;
        self.previous_focus = None;
        self.needs_focus = false;
        self._task = Task::ready(());
        cx.notify();
    }

    fn close_in_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prev) = self.previous_focus.take() {
            window.focus(&prev);
        }
        self.close(cx);
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.items.len() <= 1 {
            return;
        }
        let len = self.items.len() as isize;
        let next = (self.index as isize + delta).rem_euclid(len) as usize;
        if next != self.index {
            self.index = next;
            self.zoom = ZoomMode::Fit;
            self.load_current(cx);
            cx.notify();
        }
    }

    fn adjust_zoom(&mut self, factor_mul: f32, cx: &mut Context<Self>) {
        let base = match self.zoom {
            ZoomMode::Fit => 1.0,
            ZoomMode::Factor(f) => f,
        };
        self.zoom = ZoomMode::Factor((base * factor_mul).clamp(0.25, 4.0));
        cx.notify();
    }

    fn set_zoom(&mut self, zoom: ZoomMode, cx: &mut Context<Self>) {
        self.zoom = zoom;
        cx.notify();
    }

    fn load_current(&mut self, cx: &mut Context<Self>) {
        self.clear_texture(cx);
        let Some(item) = self.current().cloned() else {
            self._task = Task::ready(());
            return;
        };
        let target_index = self.index;
        let job = cx.background_spawn(async move { decode_full(&item.source).await });
        self._task = cx.spawn(async move |this, cx| {
            let decoded = job.await;
            let _ = this.update(cx, |state, cx| {
                if state.index != target_index || state.items.is_empty() {
                    if let Ok(DecodedFull::Raster(img, _)) = decoded {
                        cx.drop_image(img, None);
                    }
                    return;
                }
                state.loaded = match decoded {
                    Ok(DecodedFull::Raster(img, size)) => LoadedView::Raster(img, size),
                    Ok(DecodedFull::Svg(bytes)) => LoadedView::Svg(Arc::new(
                        gpui::Image::from_bytes(gpui::ImageFormat::Svg, bytes),
                    )),
                    Err(err) => LoadedView::Failed(err.into()),
                };
                cx.notify();
            });
        });
    }
}

enum DecodedFull {
    Raster(Arc<RenderImage>, (u32, u32)),
    Svg(Vec<u8>),
}

async fn decode_full(source: &MediaSource) -> Result<DecodedFull, String> {
    let raw = source.load_raw_bytes().await?;
    if source.is_svg_hint() || {
        let head = String::from_utf8_lossy(&raw[..raw.len().min(256)])
            .trim_start()
            .to_ascii_lowercase();
        head.starts_with("<svg") || (head.starts_with("<?xml") && head.contains("<svg"))
    } {
        return Ok(DecodedFull::Svg(raw));
    }
    let reader = ImageReader::new(Cursor::new(&raw))
        .with_guessed_format()
        .map_err(|_| "unsupported image format".to_string())?;
    let decoded = raster::decode(
        reader,
        Fit::Cover {
            viewport: (2400, 1600),
            limit: 2560,
        },
    )
    .map_err(|e| match e {
        raster::DecodeError::TooLarge => "image exceeds maximum dimensions".to_string(),
        raster::DecodeError::Invalid => "invalid image data".to_string(),
    })?;
    let size = decoded.source;
    Ok(DecodedFull::Raster(raster::texture(decoded.pixels), size))
}

pub fn init(cx: &mut App) -> Entity<LightboxState> {
    if let Some(existing) = cx.try_global::<ActiveLightbox>() {
        return existing.0.clone();
    }
    let entity = cx.new(|cx| LightboxState {
        items: Vec::new(),
        index: 0,
        zoom: ZoomMode::Fit,
        loaded: LoadedView::Loading,
        focus_handle: cx.focus_handle(),
        previous_focus: None,
        needs_focus: false,
        _task: Task::ready(()),
    });
    cx.set_global(ActiveLightbox(entity.clone()));
    entity
}

pub fn open(items: Vec<LightboxItem>, index: usize, cx: &mut App) {
    let entity = init(cx);
    entity.update(cx, |state, cx| state.open_gallery(items, index, cx));
}

pub fn is_open(cx: &App) -> bool {
    cx.try_global::<ActiveLightbox>()
        .is_some_and(|g| !g.0.read(cx).items.is_empty())
}

pub fn render(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let entity = cx.try_global::<ActiveLightbox>()?.0.clone();
    if entity.read(cx).items.is_empty() {
        return None;
    }
    if entity.read(cx).needs_focus {
        let prev = window.focused(cx);
        let focus = entity.read(cx).focus_handle.clone();
        entity.update(cx, |s, _| {
            if prev.as_ref() != Some(&s.focus_handle) {
                s.previous_focus = prev;
            }
            s.needs_focus = false;
        });
        window.focus(&focus);
    }
    let state = entity.read(cx);
    let item = state.current()?.clone();
    let total = state.items.len();
    let index = state.index;
    let zoom = state.zoom;
    let focus_handle = state.focus_handle.clone();
    let is_svg = matches!(state.loaded, LoadedView::Svg(_)) || item.source.is_svg_hint();
    let colors = cx.theme().colors.clone();

    let (dims_label, fit_size) = match &state.loaded {
        LoadedView::Raster(_, (w, h)) => (Some(format!("{w} × {h}")), (*w, *h)),
        LoadedView::Svg(_) => (Some("SVG".to_string()), (640, 480)),
        _ => (None, (480, 320)),
    };

    let viewport = window.viewport_size();
    let avail_w = (f32::from(viewport.width) - 88.).max(240.);
    let avail_h = (f32::from(viewport.height) - 136.).max(200.);
    let iw = fit_size.0.max(1) as f32;
    let ih = fit_size.1.max(1) as f32;
    let fit_scale = (avail_w / iw).min(avail_h / ih).min(3.0);
    let active_scale = match zoom {
        ZoomMode::Fit => fit_scale,
        ZoomMode::Factor(f) => f,
    };
    let disp_w = (iw * active_scale).max(48.);
    let disp_h = (ih * active_scale).max(48.);
    let zoom_label = match zoom {
        ZoomMode::Fit => t!("media-fit"),
        ZoomMode::Factor(f) => format!("{}%", (f * 100.).round() as u32),
    };

    let body: AnyElement = match &state.loaded {
        LoadedView::Loading => h_flex()
            .gap(px(10.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(Spinner::new().size(IconSize::Large).color(Color::Brand))
            .child(Label::new(t!("media-loading")).size(LabelSize::Default))
            .into_any_element(),
        LoadedView::Failed(error) => {
            let e = entity.clone();
            v_flex()
                .items_center()
                .gap(px(10.))
                .p(px(20.))
                .rounded(px(12.))
                .bg(colors.elevated_surface_background)
                .border_1()
                .border_color(colors.border_variant)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Icon::new(IconName::Warning)
                        .size(IconSize::Large)
                        .color(Color::Warning),
                )
                .child(Label::new(t!("media-load-failed", error = error.clone())))
                .child(
                    Button::new("lb-retry", t!("media-retry"))
                        .style(ButtonStyle::Subtle)
                        .on_click(move |_, _, cx| {
                            e.update(cx, |s, cx| {
                                if let Some(cur) = s.current()
                                    && let MediaSource::Remote(url) = &cur.source
                                {
                                    media::remove_cached_remote(url.as_ref(), cx);
                                }
                                s.load_current(cx);
                            });
                            cx.stop_propagation();
                        }),
                )
                .into_any_element()
        }
        LoadedView::Raster(image, _) => {
            let image = image.clone();
            let e = entity.clone();
            div()
                .id("lightbox-image-frame")
                .w(px(disp_w))
                .h(px(disp_h))
                .flex_none()
                .rounded(px(8.))
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    if event.click_count >= 2 {
                        e.update(cx, |s, cx| {
                            let next = match s.zoom {
                                ZoomMode::Fit => ZoomMode::Factor(1.0),
                                ZoomMode::Factor(_) => ZoomMode::Fit,
                            };
                            s.set_zoom(next, cx);
                        });
                    }
                    cx.stop_propagation();
                })
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let dest = gpui::ObjectFit::Contain.get_bounds(bounds, image.size(0));
                            let _ = window.paint_image(
                                dest,
                                gpui::Corners::all(px(6.)),
                                image,
                                0,
                                false,
                            );
                        },
                    )
                    .size_full(),
                )
                .into_any_element()
        }
        LoadedView::Svg(image) => {
            let e = entity.clone();
            div()
                .id("lightbox-svg-frame")
                .w(px(disp_w))
                .h(px(disp_h))
                .flex_none()
                .p(px(12.))
                .rounded(px(10.))
                .bg(colors.elevated_surface_background)
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    if event.click_count >= 2 {
                        e.update(cx, |s, cx| {
                            let next = match s.zoom {
                                ZoomMode::Fit => ZoomMode::Factor(1.0),
                                ZoomMode::Factor(_) => ZoomMode::Fit,
                            };
                            s.set_zoom(next, cx);
                        });
                    }
                    cx.stop_propagation();
                })
                .child(
                    gpui::img(image.clone())
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain),
                )
                .into_any_element()
        }
    };

    let copy_source = item.source.clone();
    let save_source = item.source.clone();
    let suggested = item.source.label();
    let reveal_path = match &item.source {
        MediaSource::Local(p) => Some(p.clone()),
        _ => None,
    };
    let remote_url = match &item.source {
        MediaSource::Remote(u) => Some(u.clone()),
        _ => None,
    };

    let e_prev = entity.clone();
    let e_next = entity.clone();
    let e_out = entity.clone();
    let e_in = entity.clone();
    let e_fit = entity.clone();
    let e_close = entity.clone();
    let e_wheel = entity.clone();
    let e_backdrop = entity.clone();

    let toolbar = colors
        .popup_block(h_flex())
        .w_full()
        .max_w(px(960.))
        .gap(px(8.))
        .px(px(12.))
        .py(px(6.))
        .rounded(px(12.))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .when(total > 1, |bar| {
            bar.child(
                Button::new("lb-prev", "<")
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .tooltip(Tooltip::text(t!("media-prev")))
                    .on_click(move |_, _, cx| {
                        e_prev.update(cx, |s, cx| s.step(-1, cx));
                        cx.stop_propagation();
                    }),
            )
            .child(
                Label::new(format!("{} / {total}", index + 1))
                    .size(LabelSize::XSmall)
                    .color(Color::Muted),
            )
            .child(
                Button::new("lb-next", ">")
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .tooltip(Tooltip::text(t!("media-next")))
                    .on_click(move |_, _, cx| {
                        e_next.update(cx, |s, cx| s.step(1, cx));
                        cx.stop_propagation();
                    }),
            )
        })
        .child(
            h_flex()
                .flex_1()
                .min_w(px(0.))
                .gap(px(8.))
                .child(Label::new(item.label).size(LabelSize::Small).truncate())
                .when_some(dims_label, |row, dims| {
                    row.child(Label::new(dims).size(LabelSize::XSmall).color(Color::Muted))
                }),
        )
        .child(
            IconButton::new("lb-zoom-out", IconName::Dash)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::text(t!("media-zoom-out")))
                .on_click(move |_, _, cx| {
                    e_out.update(cx, |s, cx| s.adjust_zoom(0.8, cx));
                    cx.stop_propagation();
                }),
        )
        .child(
            Button::new("lb-zoom-fit", zoom_label)
                .size(ButtonSize::Compact)
                .style(ButtonStyle::Subtle)
                .tooltip(Tooltip::text(t!("media-fit")))
                .on_click(move |_, _, cx| {
                    e_fit.update(cx, |s, cx| s.set_zoom(ZoomMode::Fit, cx));
                    cx.stop_propagation();
                }),
        )
        .child(
            IconButton::new("lb-zoom-in", IconName::Plus)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::text(t!("media-zoom-in")))
                .on_click(move |_, _, cx| {
                    e_in.update(cx, |s, cx| s.adjust_zoom(1.25, cx));
                    cx.stop_propagation();
                }),
        )
        .when(!is_svg, |bar| {
            bar.child(
                Button::new("lb-copy", t!("media-copy-image"))
                    .icon(IconName::Copy)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .on_click(move |_, _, cx| {
                        media::copy_image(copy_source.clone(), cx);
                        cx.stop_propagation();
                    }),
            )
        })
        .child(
            Button::new("lb-save", t!("media-save-image"))
                .icon(IconName::FolderOpen)
                .size(ButtonSize::Compact)
                .style(ButtonStyle::Subtle)
                .on_click(move |_, _, cx| {
                    media::save_image(save_source.clone(), suggested.clone(), cx);
                    cx.stop_propagation();
                }),
        )
        .when_some(reveal_path, |bar, path| {
            bar.child(
                IconButton::new("lb-reveal", IconName::Folder)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::Small)
                    .tooltip(Tooltip::text(t!("media-reveal-file")))
                    .on_click(move |_, _, cx| {
                        crate::platform::reveal_in_file_manager(&path);
                        cx.stop_propagation();
                    }),
            )
        })
        .when_some(remote_url, |bar, url| {
            bar.child(
                IconButton::new("lb-open-browser", IconName::Maximize)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::Small)
                    .tooltip(Tooltip::text(t!("media-open-browser")))
                    .on_click(move |_, _, cx| {
                        cx.open_url(url.as_ref());
                        cx.stop_propagation();
                    }),
            )
        })
        .child(
            IconButton::new("lb-close", IconName::Close)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::Small)
                .on_click(move |_, window, cx| {
                    e_close.update(cx, |s, cx| s.close_in_window(window, cx));
                    cx.stop_propagation();
                }),
        );

    let k_close = entity.clone();
    let k_prev = entity.clone();
    let k_next = entity.clone();
    let k_in = entity.clone();
    let k_out = entity.clone();
    let k_reset = entity.clone();

    let overlay = v_flex()
        .id("lightbox-overlay")
        .key_context(LIGHTBOX_CONTEXT)
        .track_focus(&focus_handle)
        .on_action(move |_: &LightboxClose, window, cx| {
            k_close.update(cx, |s, cx| s.close_in_window(window, cx));
        })
        .on_action(move |_: &LightboxPrev, _, cx| {
            k_prev.update(cx, |s, cx| s.step(-1, cx));
        })
        .on_action(move |_: &LightboxNext, _, cx| {
            k_next.update(cx, |s, cx| s.step(1, cx));
        })
        .on_action(move |_: &LightboxZoomIn, _, cx| {
            k_in.update(cx, |s, cx| s.adjust_zoom(1.25, cx));
        })
        .on_action(move |_: &LightboxZoomOut, _, cx| {
            k_out.update(cx, |s, cx| s.adjust_zoom(0.8, cx));
        })
        .on_action(move |_: &LightboxZoomReset, _, cx| {
            k_reset.update(cx, |s, cx| s.set_zoom(ZoomMode::Fit, cx));
        })
        .absolute()
        .inset_0()
        .occlude()
        .bg(hsla(0., 0., 0., 0.82))
        .p(px(16.))
        .gap(px(12.))
        .items_center()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            e_backdrop.update(cx, |s, cx| s.close_in_window(window, cx));
            cx.stop_propagation();
        })
        .on_scroll_wheel(move |event: &ScrollWheelEvent, _, cx| {
            let dy = match event.delta {
                ScrollDelta::Lines(p) => p.y,
                ScrollDelta::Pixels(p) => f32::from(p.y),
            };
            if dy > 0. {
                e_wheel.update(cx, |s, cx| s.adjust_zoom(1.15, cx));
            } else if dy < 0. {
                e_wheel.update(cx, |s, cx| s.adjust_zoom(0.87, cx));
            }
            cx.stop_propagation();
        })
        .child(toolbar)
        .child(
            div()
                .id("lightbox-stage")
                .flex_1()
                .w_full()
                .min_h(px(0.))
                .flex()
                .items_center()
                .justify_center()
                .overflow_scroll()
                .child(body),
        );

    Some(deferred(overlay).with_priority(8).into_any_element())
}
