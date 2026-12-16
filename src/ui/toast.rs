//! [INPUT]: 操作反馈文案与语气级别。
//! [OUTPUT]: 在窗口底部居中渲染 2 秒自动消隐的毛玻璃轻提示（Toast）。
//! [POS]: 全局唯一轻量反馈层，由 HubView 监听并挂载在所有弹窗与视图之上。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, Global, MouseButton, SharedString, Task,
    deferred, px,
};

use super::prelude::*;

const TOAST_TTL: Duration = Duration::from_millis(2200);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTone {
    Info,
    Success,
    Warning,
    Error,
}

struct ActiveToast(Entity<ToastState>);
impl Global for ActiveToast {}

pub struct ToastState {
    current: Option<(ToastTone, SharedString)>,
    _clear: Task<()>,
}

impl ToastState {
    fn set(&mut self, tone: ToastTone, message: SharedString, cx: &mut Context<Self>) {
        self.current = Some((tone, message));
        self._clear = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TOAST_TTL).await;
            let _ = this.update(cx, |state, cx| {
                state.current = None;
                cx.notify();
            });
        });
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.current = None;
        self._clear = Task::ready(());
        cx.notify();
    }
}

pub fn init(cx: &mut App) -> Entity<ToastState> {
    if let Some(existing) = cx.try_global::<ActiveToast>() {
        return existing.0.clone();
    }
    let entity = cx.new(|_| ToastState {
        current: None,
        _clear: Task::ready(()),
    });
    cx.set_global(ActiveToast(entity.clone()));
    entity
}

pub fn show(tone: ToastTone, message: impl Into<SharedString>, cx: &mut App) {
    let message = message.into();
    let Some(entity) = cx.try_global::<ActiveToast>().map(|g| g.0.clone()) else {
        return;
    };
    entity.update(cx, |state, cx| state.set(tone, message, cx));
}

pub fn info(message: impl Into<SharedString>, cx: &mut App) {
    show(ToastTone::Info, message, cx);
}

pub fn success(message: impl Into<SharedString>, cx: &mut App) {
    show(ToastTone::Success, message, cx);
}

pub fn warning(message: impl Into<SharedString>, cx: &mut App) {
    show(ToastTone::Warning, message, cx);
}

pub fn error(message: impl Into<SharedString>, cx: &mut App) {
    show(ToastTone::Error, message, cx);
}

pub fn render(cx: &App) -> Option<AnyElement> {
    let entity = cx.try_global::<ActiveToast>()?.0.clone();
    let (tone, message) = entity.read(cx).current.clone()?;
    let colors = &cx.theme().colors;
    let (icon, color) = match tone {
        ToastTone::Info => (IconName::Info, Color::Accent),
        ToastTone::Success => (IconName::Check, Color::Success),
        ToastTone::Warning => (IconName::Warning, Color::Warning),
        ToastTone::Error => (IconName::Warning, Color::Error),
    };
    let pill = colors
        .popup_block(h_flex())
        .id("global-toast")
        .max_w(px(460.))
        .gap(px(8.))
        .px(px(12.))
        .py(px(7.))
        .rounded(px(10.))
        .occlude()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, cx| {
            entity.update(cx, |state, cx| state.clear(cx));
            cx.stop_propagation();
        })
        .child(Icon::new(icon).size(IconSize::Small).color(color))
        .child(Label::new(message).size(LabelSize::Small).truncate());

    Some(
        deferred(
            h_flex()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(86.))
                .justify_center()
                .px(px(16.))
                .child(pill),
        )
        .with_priority(10)
        .into_any_element(),
    )
}
