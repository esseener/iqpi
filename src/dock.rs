//! [INPUT]: 保存的侧栏布局和当前窗口宽度。
//! [OUTPUT]: 计算实际可见面板、越界收起、边缘拉出、双击复位和切换顺序。
//! [POS]: 布局缩放不覆盖用户保存的偏好宽度。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! Side panels: two docks, left and right, around the main area. Each dock
//! holds some panels and shows one at a time. Panels can move between docks;
//! the layout is saved with the rest of the app state.

use serde_json::{Value, json};

use crate::ui::IconName;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PanelKind {
    Sessions,
    Files,
    Diff,
}

impl PanelKind {
    pub const ALL: [PanelKind; 3] = [PanelKind::Sessions, PanelKind::Files, PanelKind::Diff];

    fn key(self) -> &'static str {
        match self {
            PanelKind::Sessions => "sessions",
            PanelKind::Files => "files",
            PanelKind::Diff => "diff",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    pub fn title(self) -> String {
        match self {
            PanelKind::Sessions => t!("panel-projects"),
            PanelKind::Files => t!("panel-files"),
            PanelKind::Diff => t!("panel-changes"),
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            PanelKind::Sessions => IconName::Message,
            PanelKind::Files => IconName::Folder,
            PanelKind::Diff => IconName::Diff,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockSide {
    Left,
    Right,
}

impl DockSide {
    pub fn other(self) -> Self {
        match self {
            DockSide::Left => DockSide::Right,
            DockSide::Right => DockSide::Left,
        }
    }

    fn key(self) -> &'static str {
        match self {
            DockSide::Left => "left",
            DockSide::Right => "right",
        }
    }

    pub fn default_width(self) -> f32 {
        match self {
            DockSide::Left => 212.,
            DockSide::Right => 360.,
        }
    }

    pub fn min_width(self) -> f32 {
        match self {
            DockSide::Left => 168.,
            DockSide::Right => 260.,
        }
    }

    pub fn max_width(self) -> f32 {
        match self {
            DockSide::Left => 480.,
            DockSide::Right => 760.,
        }
    }
}

pub struct Dock {
    pub panels: Vec<PanelKind>,
    pub active: Option<PanelKind>,
    pub open: bool,
    pub width: f32,
}

impl Dock {
    /// Open and holding something to show.
    pub fn is_shown(&self) -> bool {
        self.open && self.active.is_some()
    }

    fn fix_active(&mut self) {
        if !self.active.is_some_and(|kind| self.panels.contains(&kind)) {
            self.active = self.panels.first().copied();
        }
    }
}

pub struct Docks {
    pub left: Dock,
    pub right: Dock,
    viewport: f32,
    preferred: DockSide,
}

#[derive(Clone, Copy)]
pub struct DockDrag {
    pub side: DockSide,
    pub offset: f32,
    pub original: f32,
    pub from_edge: bool,
}

const MIN_CHAT_WIDTH: f32 = 360.;

impl Default for Docks {
    /// Projects on the left as before; files and changes on the right,
    /// closed until asked for.
    fn default() -> Self {
        Self {
            viewport: f32::INFINITY,
            preferred: DockSide::Left,
            left: Dock {
                panels: vec![PanelKind::Sessions],
                active: Some(PanelKind::Sessions),
                open: true,
                width: DockSide::Left.default_width(),
            },
            right: Dock {
                panels: vec![PanelKind::Files, PanelKind::Diff],
                active: Some(PanelKind::Files),
                open: false,
                width: DockSide::Right.default_width(),
            },
        }
    }
}

impl Docks {
    /// 只在可见面板改变时重新读取文件或差异。
    pub fn set_viewport(&mut self, width: f32) -> bool {
        if self.viewport == width {
            return false;
        }
        let shown = |docks: &Self| {
            [DockSide::Left, DockSide::Right].map(|side| docks.visible_width(side).is_some())
        };
        let previous = shown(self);
        self.viewport = width;
        previous != shown(self)
    }

    pub fn visible_width(&self, side: DockSide) -> Option<f32> {
        let dock = self.dock(side);
        if !dock.is_shown() {
            return None;
        }
        let room = (self.viewport - MIN_CHAT_WIDTH).max(0.);
        let other = self.dock(side.other());
        if !other.is_shown() {
            return Some(dock.width.min(room));
        }
        let minimum = side.min_width() + side.other().min_width();
        if room < minimum {
            return (side == self.preferred).then_some(dock.width.min(room));
        }
        if dock.width + other.width <= room {
            return Some(dock.width);
        }
        let share = (dock.width - side.min_width()) / (dock.width + other.width - minimum);
        Some(side.min_width() + (room - minimum) * share)
    }

    pub fn is_narrow(&self, side: DockSide) -> bool {
        self.visible_width(side).is_some_and(|width| width < 238.)
    }

    pub fn chat_width(&self) -> f32 {
        self.viewport
            - self.visible_width(DockSide::Left).unwrap_or_default()
            - self.visible_width(DockSide::Right).unwrap_or_default()
    }

    pub fn resize(&mut self, side: DockSide, width: f32) -> bool {
        let dock = self.dock_mut(side);
        let width = width.clamp(side.min_width(), side.max_width());
        if dock.width == width {
            return false;
        }
        dock.width = width;
        true
    }

    /// 先留一小段缓冲。贴到最窄时仍可松手，继续向左才收起。
    pub fn drag_resize(&mut self, drag: &mut DockDrag, distance: f32) -> bool {
        let side = drag.side;
        let width = distance + drag.offset;
        if drag.from_edge {
            if width < side.min_width() {
                return false;
            }
            drag.from_edge = false;
        }
        if side == DockSide::Left && width < side.min_width() - 28. {
            self.resize(side, drag.original);
            return self.set_open(side, false);
        }
        self.resize(side, width)
    }

    pub fn set_open(&mut self, side: DockSide, open: bool) -> bool {
        if self.dock(side).panels.is_empty() || self.visible_width(side).is_some() == open {
            return false;
        }
        if open {
            self.preferred = side;
        }
        self.dock_mut(side).open = open;
        true
    }

    pub fn dock(&self, side: DockSide) -> &Dock {
        match side {
            DockSide::Left => &self.left,
            DockSide::Right => &self.right,
        }
    }

    pub fn dock_mut(&mut self, side: DockSide) -> &mut Dock {
        match side {
            DockSide::Left => &mut self.left,
            DockSide::Right => &mut self.right,
        }
    }

    pub fn side_of(&self, kind: PanelKind) -> DockSide {
        if self.left.panels.contains(&kind) {
            DockSide::Left
        } else {
            DockSide::Right
        }
    }

    pub fn is_visible(&self, kind: PanelKind) -> bool {
        let side = self.side_of(kind);
        self.visible_width(side).is_some() && self.dock(side).active == Some(kind)
    }

    /// Opens the panel's dock with the panel in front.
    pub fn show(&mut self, kind: PanelKind) {
        self.preferred = self.side_of(kind);
        let dock = self.dock_mut(self.side_of(kind));
        dock.open = true;
        dock.active = Some(kind);
    }

    pub fn move_panel(&mut self, kind: PanelKind, to: DockSide) {
        self.preferred = to;
        let from = self.side_of(kind);
        if from == to {
            return;
        }
        self.dock_mut(from).panels.retain(|panel| *panel != kind);
        self.dock_mut(from).fix_active();
        let dock = self.dock_mut(to);
        dock.panels.push(kind);
        dock.active = Some(kind);
        dock.open = true;
    }

    pub fn to_json(&self) -> Value {
        let dock = |dock: &Dock| {
            json!({
                "panels": dock.panels.iter().map(|kind| kind.key()).collect::<Vec<_>>(),
                "active": dock.active.map(PanelKind::key),
                "open": dock.open,
                "width": dock.width,
            })
        };
        json!({ "version": 2, "left": dock(&self.left), "right": dock(&self.right) })
    }

    /// Reads a saved layout. Unknown panels are dropped and panels missing
    /// from it (added in a newer version) go where the default puts them.
    pub fn from_json(value: &Value) -> Self {
        let mut docks = Docks::default();
        if !value.is_object() {
            return docks;
        }
        let mut placed = Vec::new();
        for side in [DockSide::Left, DockSide::Right] {
            let saved = &value[side.key()];
            let dock = docks.dock_mut(side);
            dock.panels = saved["panels"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|key| PanelKind::from_key(key.as_str()?))
                .filter(|kind| !placed.contains(kind))
                .collect();
            placed.extend(dock.panels.iter().copied());
            dock.active = saved["active"].as_str().and_then(PanelKind::from_key);
            if let Some(open) = saved["open"].as_bool() {
                dock.open = open;
            }
            if let Some(width) = saved["width"].as_f64() {
                // 旧格式把默认宽度也写入布局。只迁移旧默认值，保留自选宽度。
                let old_default =
                    value.get("version").is_none() && side == DockSide::Left && width == 272.;
                if !old_default {
                    dock.width = (width as f32).clamp(side.min_width(), side.max_width());
                }
            }
        }
        let defaults = Docks::default();
        for kind in PanelKind::ALL {
            if !placed.contains(&kind) {
                docks.dock_mut(defaults.side_of(kind)).panels.push(kind);
            }
        }
        docks.left.fix_active();
        docks.right.fix_active();
        docks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_past_the_left_limit_restores_the_previous_width_on_reopen() {
        let mut docks = Docks::default();
        let side = DockSide::Left;
        docks.resize(side, 242.);
        let mut drag = DockDrag {
            side,
            offset: 3.,
            original: 242.,
            from_edge: false,
        };
        assert!(docks.drag_resize(&mut drag, 156.));
        assert_eq!(docks.visible_width(side), Some(side.min_width()));
        assert!(docks.drag_resize(&mut drag, 110.));
        assert_eq!(docks.visible_width(side), None);
        assert!(docks.set_open(side, true));
        drag.from_edge = true;
        assert!(!docks.drag_resize(&mut drag, 14.));
        assert_eq!(docks.visible_width(side), Some(242.));
        assert!(docks.drag_resize(&mut drag, 237.));
        assert_eq!(docks.visible_width(side), Some(240.));
    }

    #[test]
    fn narrow_window_keeps_chat_usable_and_restores_both_preferences() {
        let mut docks = Docks::default();
        docks.show(PanelKind::Files);
        let saved = docks.to_json();
        assert!(docks.set_viewport(640.));
        assert!(docks.is_visible(PanelKind::Files));
        assert!(!docks.is_visible(PanelKind::Sessions));
        assert!(docks.set_open(DockSide::Left, true));
        assert!(docks.is_visible(PanelKind::Sessions));
        assert!(!docks.is_visible(PanelKind::Files));
        for width in [640., 800., 820., 900., 1080., 1500.] {
            docks.set_viewport(width);
            let total = [DockSide::Left, DockSide::Right]
                .into_iter()
                .filter_map(|side| docks.visible_width(side))
                .sum::<f32>();
            assert!(width - total >= MIN_CHAT_WIDTH - 0.01);
            assert!((docks.chat_width() - (width - total)).abs() < 0.01);
        }
        assert_eq!(docks.visible_width(DockSide::Left), Some(212.));
        assert_eq!(docks.visible_width(DockSide::Right), Some(360.));
        assert_eq!(docks.to_json(), saved);
    }

    #[test]
    fn narrower_project_default_only_migrates_the_legacy_default() {
        let old = |width| json!({"left":{"panels":["sessions"],"width":width}});
        assert_eq!(Docks::from_json(&old(272.)).left.width, 212.);
        assert_eq!(Docks::from_json(&old(251.)).left.width, 251.);
        let mut docks = Docks::default();
        let side = DockSide::Left;
        assert!(docks.resize(side, 1.));
        assert_eq!(docks.left.width, 168.);
        assert!(!docks.resize(side, 120.));
        assert!(docks.resize(side, 272.));
        let mut restored = Docks::from_json(&docks.to_json());
        assert_eq!(restored.left.width, 272.);
        assert!(restored.resize(side, side.default_width()));
        assert_eq!(restored.left.width, 212.);
        assert_eq!(restored.right.width, 360.);
    }

    #[test]
    fn layout_round_trips() {
        let mut docks = Docks::default();
        docks.move_panel(PanelKind::Sessions, DockSide::Right);
        docks.right.width = 400.;
        let restored = Docks::from_json(&docks.to_json());
        assert!(restored.left.panels.is_empty());
        assert_eq!(restored.left.active, None);
        assert_eq!(
            restored.right.panels,
            vec![PanelKind::Files, PanelKind::Diff, PanelKind::Sessions]
        );
        assert_eq!(restored.right.active, Some(PanelKind::Sessions));
        assert_eq!(restored.right.width, 400.);
    }

    #[test]
    fn missing_and_duplicate_panels_are_fixed() {
        let saved = json!({
            "left": { "panels": ["files", "bogus"], "active": "diff", "open": true },
            "right": { "panels": ["files"], "open": false },
        });
        let docks = Docks::from_json(&saved);
        assert_eq!(
            docks.left.panels,
            vec![PanelKind::Files, PanelKind::Sessions]
        );
        assert_eq!(docks.left.active, Some(PanelKind::Files));
        assert_eq!(docks.right.panels, vec![PanelKind::Diff]);
        assert_eq!(docks.right.active, Some(PanelKind::Diff));
    }

    #[test]
    fn moving_the_last_panel_empties_the_dock() {
        let mut docks = Docks::default();
        docks.move_panel(PanelKind::Sessions, DockSide::Right);
        assert!(!docks.left.is_shown());
        assert!(docks.is_visible(PanelKind::Sessions));
        docks.move_panel(PanelKind::Sessions, DockSide::Left);
        assert_eq!(docks.right.active, Some(PanelKind::Files));
    }
}
