//! [INPUT]: 主题、磨砂壁纸、金箔贴图、共享图片解码器、助理头像、按钮与列表组件。
//! [OUTPUT]: 提供会话与设置页共用的 GPUI 组件、窗口内确认框及布局。
//! [POS]: 视觉资源统一编译进程序，视图通过预导入模块复用组件。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! Small component library modeled on Zed's `ui` crate: semantic theme
//! tokens, `RenderOnce` builders and consistent interaction states.
//!
//! Components expose their full builder API (all sizes, styles, states) even
//! where the screens do not use every option yet.
#![allow(dead_code)]

pub mod activity_bar;
mod animation;
mod button;
pub(crate) mod code_block;
pub(crate) mod foil;
pub(crate) mod glass;
mod icon;
mod label;
pub(crate) mod lightbox;
mod list_item;
pub(crate) mod math;
pub(crate) mod media;
pub mod pi_gui_theme;
pub(crate) mod prompt;
pub(crate) mod raster;
mod theme;
pub(crate) mod toast;
pub mod user_theme;

pub use activity_bar::{ActivityCard, ActivityPhase, humanize_tool_stage};
pub use animation::{AnimationMode, AnimationTicker};
pub use button::{Button, ButtonSize, ButtonStyle, IconButton, TintColor};
pub use icon::{Assets, Icon, IconName, IconSize, Spinner, assistant_avatar};
pub use label::{Label, LabelSize, LoadingLabel, clamped_text};
pub use list_item::{Indicator, KeyHint, ListItem, Tooltip};
pub use theme::{ActiveTheme, Color, SyntaxColors, Theme, ThemeColors};

use gpui::{Div, div, prelude::*};

/// Horizontal stack with centered items, like Zed's `h_flex`.
pub fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

/// Vertical stack, like Zed's `v_flex`.
pub fn v_flex() -> Div {
    div().flex().flex_col()
}

pub mod prelude {
    pub use super::{
        ActiveTheme as _, ActivityCard, ActivityPhase, Button, ButtonSize, ButtonStyle, Color,
        Icon, IconButton, IconName, IconSize, Indicator, KeyHint, Label, LabelSize, ListItem,
        LoadingLabel, Spinner, TintColor, Tooltip, assistant_avatar, clamped_text, h_flex,
        humanize_tool_stage, v_flex,
    };
    pub use gpui::prelude::*;
}
