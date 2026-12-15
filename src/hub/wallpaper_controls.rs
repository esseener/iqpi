//! [INPUT]: 壁纸库、百分比输入框、滑轨实际尺寸和弹窗鼠标事件。
//! [OUTPUT]: 提供全局默认值、当前图片压暗、玻璃透明度和模糊程度的调节入口。
//! [POS]: 单图滑轨绑定按下时的路径。全局输入框只编辑默认值。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
};

use gpui::{
    App, Bounds, Context, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Window, canvas, div, fill, point, px, size,
};

use super::{HubView, SETTINGS_FIELD_CONTEXT, SettingsPage};
use crate::text_input::TextInput;
use crate::ui::foil::Foil;
use crate::ui::prelude::*;
use crate::wallpaper::{GlassSettings, MAX_DIM, WallpaperStore};

const KNOB_RADIUS: f32 = 6.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Adjustment {
    Dim,
    Transparency,
    Blur,
}

impl Adjustment {
    pub(super) const ALL: [Self; 3] = [Self::Dim, Self::Transparency, Self::Blur];

    fn limit(self) -> u8 {
        if self == Self::Dim { MAX_DIM } else { 100 }
    }

    pub(super) fn label(self) -> (String, String) {
        match self {
            Self::Dim => (t!("wallpaper-dim"), t!("wallpaper-dim-about")),
            Self::Transparency => (
                t!("wallpaper-glass-transparency"),
                t!("wallpaper-glass-transparency-about"),
            ),
            Self::Blur => (t!("wallpaper-glass-blur"), t!("wallpaper-glass-blur-about")),
        }
    }

    fn value(self, cx: &App) -> u8 {
        let store = WallpaperStore::global(cx);
        let wp = store.read(cx);
        match self {
            Self::Dim => wp.default_dim(),
            Self::Transparency => wp.glass().transparency,
            Self::Blur => wp.glass().blur,
        }
    }

    fn parse(self, raw: &str) -> Option<u8> {
        let number = raw.trim().trim_end_matches(['%', '％']).trim();
        number
            .parse::<u64>()
            .ok()
            .map(|n| n.min(u64::from(self.limit())) as u8)
    }

    fn at(self, x: Pixels, bounds: Bounds<Pixels>) -> Option<u8> {
        let travel = f32::from(bounds.size.width) - 2. * KNOB_RADIUS;
        if travel <= 0. {
            return None;
        }
        let ratio = (f32::from(x - bounds.left()) - KNOB_RADIUS) / travel;
        Some((ratio.clamp(0., 1.) * f32::from(self.limit())).round() as u8)
    }
}

struct Field {
    input: Entity<TextInput>,
    track: Rc<Cell<Bounds<Pixels>>>,
}

#[derive(Clone)]
enum Slider {
    Global(Adjustment),
    Image(PathBuf),
}

impl Slider {
    fn kind(&self) -> Adjustment {
        match self {
            Self::Global(kind) => *kind,
            Self::Image(_) => Adjustment::Dim,
        }
    }

    fn value(&self, cx: &App) -> Option<u8> {
        match self {
            Self::Global(kind) => Some(kind.value(cx)),
            Self::Image(path) => WallpaperStore::global(cx).read(cx).image_dim(path),
        }
    }
}

pub(super) struct WallpaperControls {
    fields: [Field; 3],
    image_track: Rc<Cell<Bounds<Pixels>>>,
    dragging: Option<Slider>,
}

impl WallpaperControls {
    pub(super) fn new(cx: &mut Context<HubView>) -> Self {
        let fields = Adjustment::ALL.map(|kind| {
            let value = kind.value(cx).to_string();
            Field {
                input: cx.new(|cx| {
                    let mut input = TextInput::single_line("", cx);
                    input.set_text(value, cx);
                    input
                }),
                track: Default::default(),
            }
        });
        Self {
            fields,
            image_track: Default::default(),
            dragging: None,
        }
    }

    fn track(&self, target: &Slider) -> &Rc<Cell<Bounds<Pixels>>> {
        match target {
            Slider::Global(kind) => &self.fields[*kind as usize].track,
            Slider::Image(_) => &self.image_track,
        }
    }

    pub(super) fn stop_drag(&mut self) {
        self.dragging = None;
    }

    fn sync(&self, kind: Adjustment, value: u8, cx: &mut App) {
        let input = &self.fields[kind as usize].input;
        let text = value.to_string();
        if input.read(cx).text() != text {
            input.update(cx, |field, cx| field.set_text(text, cx));
        }
    }
}

impl HubView {
    fn set_wallpaper_percent(&self, kind: Adjustment, value: u8, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let value = value.min(kind.limit());
        if kind.value(cx) != value {
            WallpaperStore::global(cx).update(cx, |wp, cx| {
                let mut glass = wp.glass();
                match kind {
                    Adjustment::Dim => return wp.set_dim(value, cx),
                    Adjustment::Transparency => glass.transparency = value,
                    Adjustment::Blur => glass.blur = value,
                }
                wp.set_glass(glass, cx);
            });
        }
        page.wallpaper_controls.sync(kind, value, cx);
    }

    fn commit_wallpaper_percent(&self, kind: Adjustment, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let input = &page.wallpaper_controls.fields[kind as usize].input;
        let raw = input.read(cx).text();
        let value = kind.parse(&raw).unwrap_or_else(|| kind.value(cx));
        self.set_wallpaper_percent(kind, value, cx);
    }

    fn reset_glass(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let defaults = GlassSettings::default();
        page.wallpaper_controls.stop_drag();
        WallpaperStore::global(cx).update(cx, |wp, cx| wp.set_glass(defaults, cx));
        page.wallpaper_controls
            .sync(Adjustment::Transparency, defaults.transparency, cx);
        page.wallpaper_controls
            .sync(Adjustment::Blur, defaults.blur, cx);
    }

    pub(super) fn reset_glass_button(&self, cx: &mut Context<Self>) -> Button {
        let glass = WallpaperStore::global(cx).read(cx).glass();
        Button::new("wp-reset-glass", t!("wallpaper-glass-reset"))
            .size(ButtonSize::Compact)
            .style(ButtonStyle::Subtle)
            .disabled(glass == GlassSettings::default())
            .tooltip(Tooltip::text(t!("wallpaper-glass-reset-about")))
            .on_click(cx.listener(|this, _, _, cx| this.reset_glass(cx)))
    }

    fn set_slider(&self, target: &Slider, value: u8, cx: &mut Context<Self>) {
        match target {
            Slider::Global(kind) => self.set_wallpaper_percent(*kind, value, cx),
            Slider::Image(path) => {
                WallpaperStore::global(cx).update(cx, |wp, cx| wp.set_image_dim(path, value, cx))
            }
        }
    }

    fn move_wallpaper_slider(&self, target: &Slider, x: Pixels, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let bounds = page.wallpaper_controls.track(target).get();
        if let Some(value) = target.kind().at(x, bounds)
            && target.value(cx).is_some_and(|current| current != value)
        {
            self.set_slider(target, value, cx);
        }
    }

    /// 在弹窗范围内继续跟踪同一条滑轨，鼠标斜向拖出滑轨时不会串到另一项。
    pub(super) fn drag_wallpaper_slider(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left) {
            if let Some(page) = &mut self.settings_page {
                page.wallpaper_controls.stop_drag();
            }
        } else if let Some(page) = &self.settings_page
            && let Some(target) = &page.wallpaper_controls.dragging
        {
            self.move_wallpaper_slider(target, event.position.x, cx);
        }
    }

    pub(super) fn release_wallpaper_slider(
        &mut self,
        event: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button == MouseButton::Left
            && let Some(page) = &mut self.settings_page
            && let Some(target) = page.wallpaper_controls.dragging.take()
        {
            self.move_wallpaper_slider(&target, event.position.x, cx);
        }
    }

    fn slider_with_steps(
        &self,
        page: &SettingsPage,
        target: Slider,
        value: u8,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let colors = cx.theme().colors.clone();
        let track = page.wallpaper_controls.track(&target).clone();
        let kind = target.kind();
        let local = matches!(target, Slider::Image(_));
        let drag = target.clone();
        let ratio = f32::from(value) / f32::from(kind.limit());
        let active = if colors.is_wallpaper_mode() {
            colors.text
        } else {
            colors.text_accent
        };
        let slider = div()
            .id(match target {
                Slider::Image(_) => "wp-image-slider",
                Slider::Global(Adjustment::Dim) => "wp-dim-slider",
                Slider::Global(Adjustment::Transparency) => "wp-transparency-slider",
                Slider::Global(Adjustment::Blur) => "wp-blur-slider",
            })
            .flex_1()
            .min_w(px(48.))
            .h(px(28.))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if let Some(page) = &mut this.settings_page {
                        page.wallpaper_controls.dragging = Some(drag.clone());
                        this.move_wallpaper_slider(&drag, event.position.x, cx);
                    }
                }),
            )
            .child(
                canvas(
                    move |bounds, _, _| track.set(bounds),
                    move |bounds, _, window, _| {
                        let center = bounds.center().y;
                        let start = bounds.left() + px(KNOB_RADIUS);
                        let width = (bounds.size.width - px(KNOB_RADIUS * 2.)).max(px(0.));
                        let position = width * ratio;
                        let bar = |length| {
                            Bounds::new(point(start, center - px(2.)), size(length, px(4.)))
                        };
                        window.paint_quad(
                            fill(bar(width), colors.text.opacity(0.2)).corner_radii(px(2.)),
                        );
                        if position > px(0.) {
                            window.paint_quad(fill(bar(position), active).corner_radii(px(2.)));
                        }
                        let r = px(KNOB_RADIUS);
                        let knob = Bounds::new(
                            point(start + position - r, center - r),
                            size(r * 2., r * 2.),
                        );
                        window.paint_quad(fill(knob, colors.text).corner_radii(r));
                    },
                )
                .size_full(),
            );

        let step = |up: bool| {
            let target = target.clone();
            let index = if local {
                Adjustment::ALL.len()
            } else {
                kind as usize
            };
            IconButton::new(
                (if up { "wp-up" } else { "wp-down" }, index),
                if up { IconName::Plus } else { IconName::Dash },
            )
            .size(if local {
                ButtonSize::Compact
            } else {
                ButtonSize::Default
            })
            .style(ButtonStyle::Subtle)
            .disabled(if up {
                value == kind.limit()
            } else {
                value == 0
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                let Some(current) = target.value(cx) else {
                    return;
                };
                this.set_slider(
                    &target,
                    if up {
                        current.saturating_add(1)
                    } else {
                        current.saturating_sub(1)
                    },
                    cx,
                );
            }))
        };
        h_flex()
            .flex_1()
            .min_w(px(0.))
            .gap(px(if local { 2. } else { 5. }))
            .child(step(false))
            .child(slider)
            .child(step(true))
    }

    pub(super) fn wallpaper_percent_control(
        &self,
        page: &SettingsPage,
        kind: Adjustment,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let colors = &cx.theme().colors;
        let field = &page.wallpaper_controls.fields[kind as usize];
        let input = div()
            .flex_none()
            .w(px(52.))
            .rounded(px(8.))
            .border_1()
            .border_color(colors.border)
            .bg(if colors.is_wallpaper_mode() {
                colors.text.opacity(0.06)
            } else {
                colors.element_background
            })
            .key_context(SETTINGS_FIELD_CONTEXT)
            .on_action(cx.listener(move |this, _: &crate::chat::Submit, _, cx| {
                this.commit_wallpaper_percent(kind, cx);
            }))
            .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                this.commit_wallpaper_percent(kind, cx);
            }))
            .child(field.input.clone());

        h_flex()
            .w_full()
            .gap(px(5.))
            .child(self.slider_with_steps(page, Slider::Global(kind), kind.value(cx), cx))
            .child(input)
            .child(Label::new("%").size(LabelSize::Small).color(Color::Muted))
    }

    pub(super) fn dim_switch(
        &self,
        image: Option<&Path>,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = &cx.theme().colors;
        let store = WallpaperStore::global(cx);
        let wp = store.read(cx);
        let (id, label, hint, enabled) = if let Some(path) = image {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            (
                "wp-use-local-dim",
                t!("wallpaper-dim-image"),
                t!("wallpaper-dim-current", name = name.as_ref()),
                wp.image_dim(path).is_some(),
            )
        } else {
            (
                "wp-use-uniform-dim",
                t!("wallpaper-dim-uniform"),
                t!("wallpaper-dim-uniform-about"),
                wp.uniform_dim(),
            )
        };
        let image = image.map(Path::to_owned);
        let knob = h_flex()
            .relative()
            .flex_none()
            .w(px(26.))
            .h(px(14.))
            .rounded(px(7.))
            .bg(colors.text.opacity(0.24))
            .when(enabled, |bar| bar.child(Foil::on(colors).fill(7.)))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .ml(px(if enabled { 14. } else { 2. }))
                    .size(px(10.))
                    .rounded_full()
                    .bg(if enabled {
                        colors.elevated_surface_background
                    } else {
                        colors.text
                    }),
            );
        h_flex()
            .id(id)
            .flex_none()
            .gap(px(6.))
            .h(px(20.))
            .px(px(4.))
            .rounded(px(5.))
            .cursor_pointer()
            .hover(|s| s.bg(colors.ghost_element_hover))
            .tooltip(Tooltip::text(hint))
            .on_click(cx.listener(move |_, _, _, cx| {
                cx.stop_propagation();
                WallpaperStore::global(cx).update(cx, |wp, cx| {
                    if let Some(path) = &image {
                        wp.toggle_image_dim(path, cx);
                    } else {
                        wp.set_uniform_dim(!wp.uniform_dim(), cx);
                    }
                });
            }))
            .child(
                Label::new(label)
                    .size(LabelSize::XSmall)
                    .color(Color::Muted),
            )
            .child(knob)
    }

    pub(super) fn image_dim_slider(
        &self,
        page: &SettingsPage,
        path: &Path,
        value: u8,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let target = Slider::Image(path.to_owned());
        h_flex()
            .id("wp-image-adjustment")
            .absolute()
            .left(px(6.))
            .right(px(6.))
            .bottom(px(6.))
            .h(px(30.))
            .px(px(6.))
            .gap(px(4.))
            .rounded(px(8.))
            .bg(cx.theme().colors.elevated_surface_background.opacity(0.94))
            .cursor_default()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(self.slider_with_steps(page, target, value, cx))
            .child(
                h_flex()
                    .flex_none()
                    .w(px(32.))
                    .justify_end()
                    .child(Label::new(format!("{value}%")).size(LabelSize::Small)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_maps_the_actual_track_and_clamps_when_dragging_outside() {
        for kind in Adjustment::ALL {
            for width in [60., 148., 310.] {
                let bounds = Bounds::new(point(px(123.), px(1.)), size(px(width), px(28.)));
                assert_eq!(kind.at(px(-10.), bounds), Some(0));
                assert_eq!(kind.at(bounds.left() + px(KNOB_RADIUS), bounds), Some(0));
                assert_eq!(
                    kind.at(bounds.center().x, bounds),
                    Some(kind.limit().div_ceil(2))
                );
                assert_eq!(
                    kind.at(bounds.right() - px(KNOB_RADIUS), bounds),
                    Some(kind.limit())
                );
                assert_eq!(kind.at(px(900.), bounds), Some(kind.limit()));
            }
            assert_eq!(kind.at(px(0.), Bounds::default()), None);
        }
    }

    #[test]
    fn percent_input_accepts_both_percent_signs_and_keeps_dimming_separate() {
        assert_eq!(Adjustment::Dim.parse("100%"), Some(95));
        assert_eq!(Adjustment::Transparency.parse(" 70 ％ "), Some(70));
        assert_eq!(Adjustment::Blur.parse("999"), Some(100));
        assert_eq!(Adjustment::Blur.parse("0"), Some(0));
        for raw in ["", "你好", "-2", "10.0"] {
            assert_eq!(Adjustment::Transparency.parse(raw), None);
        }
    }
}
