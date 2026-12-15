//! [INPUT]: GPUI 点击事件、语义颜色、金箔贴图和图标。
//! [OUTPUT]: 通用文字和图标按钮。发送与重新发送共用金箔胶囊。
//! [POS]: 所有造型复用键盘焦点、禁用、等待和点击规则。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{
    AnyView, App, ClickEvent, ElementId, Hsla, MouseButton, Pixels, SharedString, Window, div,
    prelude::*, px,
};

use super::foil::Foil;
use super::icon::{Icon, IconName, IconSize, Spinner};
use super::label::{Label, LabelSize};
use super::theme::{ActiveTheme as _, Color};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Visible background at rest. For primary actions in a toolbar or form.
    Filled,
    /// Background only on hover. The default, like Zed.
    #[default]
    Subtle,
    Send,
    /// A colored background for the one action that matters most here.
    Tinted(TintColor),
    Outlined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TintColor {
    Accent,
    Error,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Large,
    Medium,
    #[default]
    Default,
    Compact,
}

impl ButtonSize {
    fn height(self) -> Pixels {
        match self {
            ButtonSize::Large => px(32.),
            ButtonSize::Medium => px(28.),
            ButtonSize::Default => px(22.),
            ButtonSize::Compact => px(18.),
        }
    }
}

struct StyleColors {
    background: Hsla,
    hover: Hsla,
    active: Hsla,
    border: Option<Hsla>,
}

impl ButtonStyle {
    fn colors(self, cx: &App) -> StyleColors {
        let colors = &cx.theme().colors;
        let transparent = gpui::transparent_black();
        match self {
            ButtonStyle::Filled => StyleColors {
                background: colors.element_background,
                hover: colors.element_hover,
                active: colors.element_active,
                border: None,
            },
            ButtonStyle::Subtle => StyleColors {
                background: transparent,
                hover: colors.ghost_element_hover,
                active: colors.ghost_element_active,
                border: None,
            },
            ButtonStyle::Outlined => StyleColors {
                background: transparent,
                hover: colors.ghost_element_hover,
                active: colors.ghost_element_active,
                border: Some(colors.border),
            },
            ButtonStyle::Send | ButtonStyle::Tinted(TintColor::Accent) => StyleColors {
                background: transparent,
                hover: transparent,
                active: transparent,
                border: (self != ButtonStyle::Send).then_some(transparent),
            },
            ButtonStyle::Tinted(TintColor::Error) => StyleColors {
                background: colors.error_background,
                hover: colors.error_background.blend(colors.error.opacity(0.15)),
                active: colors.error_background.blend(colors.error.opacity(0.28)),
                border: Some(colors.error.opacity(0.35)),
            },
        }
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type TooltipBuilder = Box<dyn Fn(&mut Window, &mut App) -> AnyView + 'static>;

/// Shared behavior of every button: states, click handling and tooltip.
/// Like Zed's `ButtonLike`, so `Button` and `IconButton` stay thin.
struct ButtonLike {
    id: ElementId,
    style: ButtonStyle,
    size: ButtonSize,
    disabled: bool,
    selected: bool,
    loading: bool,
    square: bool,
    circular: bool,
    full_width: bool,
    on_click: Option<ClickHandler>,
    tooltip: Option<TooltipBuilder>,
}

impl ButtonLike {
    fn new(id: ElementId) -> Self {
        Self {
            id,
            style: ButtonStyle::default(),
            size: ButtonSize::default(),
            disabled: false,
            selected: false,
            loading: false,
            square: false,
            circular: false,
            full_width: false,
            on_click: None,
            tooltip: None,
        }
    }

    fn foreground(&self, fallback: Color) -> Color {
        if self.disabled {
            Color::Disabled
        } else {
            self.style_foreground().unwrap_or(fallback)
        }
    }

    fn style_foreground(&self) -> Option<Color> {
        match self.style {
            ButtonStyle::Send => Some(Color::OnGold),
            ButtonStyle::Tinted(TintColor::Accent) => Some(Color::Brand),
            ButtonStyle::Tinted(TintColor::Error) => Some(Color::Error),
            _ => None,
        }
    }

    fn render(self, children: Vec<gpui::AnyElement>, cx: &App) -> impl IntoElement + use<> {
        let colors = self.style.colors(cx);
        let theme = &cx.theme().colors;
        let height = self.size.height();
        let interactive = !self.disabled && !self.loading;
        let send = self.style == ButtonStyle::Send;
        let tinted = self.style == ButtonStyle::Tinted(TintColor::Accent);
        let radius = if self.circular || send {
            f32::from(height) / 2.
        } else {
            5.
        };
        let background = if self.disabled && self.style == ButtonStyle::Send {
            theme.element_background
        } else if self.selected {
            theme.element_selected
        } else {
            colors.background
        };

        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .h(height)
            .rounded(px(radius))
            .bg(background)
            .when(self.square, |this| this.w(height))
            .when(!self.square, |this| this.px(px(8.)))
            .when(self.full_width, |this| this.w_full())
            .when_some(colors.border, |this, border| {
                this.border_1().border_color(border)
            })
            .when(!self.disabled && send, |this| {
                this.group("send-button")
                    .child(Foil::Natural.fill(radius))
                    .when(interactive, |button| {
                        button.child(
                            div()
                                .id("send-feedback")
                                .absolute()
                                .inset_0()
                                .rounded(px(radius))
                                .group_hover("send-button", |s| s.bg(gpui::white().opacity(0.14)))
                                .group_active("send-button", |s| s.bg(gpui::black().opacity(0.18))),
                        )
                    })
            })
            .when(!self.disabled && tinted, |this| {
                let foil = Foil::on(theme);
                this.group("accent-button")
                    .child(
                        foil.fill(radius - 1.)
                            .opacity(0.12)
                            .id("accent-finish")
                            .when(interactive, |face| {
                                face.group_hover("accent-button", |s| s.opacity(0.20))
                                    .group_active("accent-button", |s| s.opacity(0.29))
                            }),
                    )
                    .child(foil.rim(radius).opacity(0.46))
            })
            .when(interactive, |this| {
                this.cursor_pointer()
                    .hover(|style| style.bg(colors.hover))
                    .active(|style| style.bg(colors.active))
            })
            .when(self.disabled, |this| this.cursor_not_allowed())
            .when_some(self.on_click.filter(|_| interactive), |this, on_click| {
                // Keep focus where it is (e.g. in the composer) when pressing a button.
                this.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        on_click(event, window, cx);
                    })
            })
            .when_some(self.tooltip, |this, tooltip| {
                this.tooltip(move |window, cx| tooltip(window, cx))
            })
            .children(children)
    }
}

macro_rules! button_builder {
    () => {
        pub fn style(mut self, style: ButtonStyle) -> Self {
            self.base.style = style;
            self
        }

        pub fn size(mut self, size: ButtonSize) -> Self {
            self.base.size = size;
            self
        }

        pub fn disabled(mut self, disabled: bool) -> Self {
            self.base.disabled = disabled;
            self
        }

        pub fn toggle_state(mut self, selected: bool) -> Self {
            self.base.selected = selected;
            self
        }

        /// Shows a spinner and ignores clicks while work is in flight.
        pub fn loading(mut self, loading: bool) -> Self {
            self.base.loading = loading;
            self
        }

        pub fn on_click(
            mut self,
            handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.base.on_click = Some(Box::new(handler));
            self
        }

        pub fn tooltip(
            mut self,
            tooltip: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
        ) -> Self {
            self.base.tooltip = Some(Box::new(tooltip));
            self
        }
    };
}

#[derive(IntoElement)]
pub struct Button {
    base: ButtonLike,
    label: SharedString,
    icon: Option<IconName>,
    label_size: LabelSize,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            base: ButtonLike::new(id.into()),
            label: label.into(),
            icon: None,
            label_size: LabelSize::Small,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn full_width(mut self) -> Self {
        self.base.full_width = true;
        self
    }

    button_builder!();
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.base.foreground(Color::Default);
        let mut children = Vec::new();
        if self.base.loading {
            children.push(
                Spinner::new()
                    .size(IconSize::XSmall)
                    .color(color)
                    .into_any_element(),
            );
        } else if let Some(icon) = self.icon {
            children.push(
                Icon::new(icon)
                    .size(IconSize::XSmall)
                    .color(color)
                    .into_any_element(),
            );
        }
        children.push(
            Label::new(self.label)
                .size(self.label_size)
                .color(color)
                .into_any_element(),
        );
        self.base.render(children, cx)
    }
}

#[derive(IntoElement)]
pub struct IconButton {
    base: ButtonLike,
    icon: IconName,
    icon_size: IconSize,
    icon_color: Color,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: IconName) -> Self {
        let mut base = ButtonLike::new(id.into());
        base.square = true;
        Self {
            base,
            icon,
            icon_size: IconSize::Small,
            icon_color: Color::Muted,
        }
    }

    pub fn circular(mut self) -> Self {
        self.base.circular = true;
        self
    }

    pub fn icon_size(mut self, size: IconSize) -> Self {
        self.icon_size = size;
        self
    }

    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = color;
        self
    }

    button_builder!();
}

impl RenderOnce for IconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.base.foreground(self.icon_color);
        let child = if self.base.loading {
            Spinner::new()
                .size(self.icon_size)
                .color(color)
                .into_any_element()
        } else {
            Icon::new(self.icon)
                .size(self.icon_size)
                .color(color)
                .into_any_element()
        };
        self.base.render(vec![child], cx)
    }
}
