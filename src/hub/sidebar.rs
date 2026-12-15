//! [INPUT]: 已核对的 Pi 会话路径、活动状态和本机 state.json。
//! [OUTPUT]: 计算分区、分组、顺序、未读与到期时间。绑定组内草稿和新分支。整理操作共用撤销。
//! [POS]: 分区和分组不移动 Pi 文件。旧 hiddenSessions 兼容映射为本地归档。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Lane {
    Pinned,
    Working,
    #[default]
    Active,
    Snoozed,
    Settled,
    Archived,
}

impl Lane {
    pub const ALL: [Self; 6] = [
        Self::Pinned,
        Self::Working,
        Self::Active,
        Self::Snoozed,
        Self::Settled,
        Self::Archived,
    ];

    pub fn title(self) -> String {
        match self {
            Self::Pinned => t!("sidebar-pinned"),
            Self::Working => t!("sidebar-working"),
            Self::Active => t!("sidebar-active"),
            Self::Snoozed => t!("sidebar-snoozed"),
            Self::Settled => t!("sidebar-settled"),
            Self::Archived => t!("sidebar-archived"),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Pinned => "pinned",
            Self::Working => "working",
            Self::Active => "active",
            Self::Snoozed => "snoozed",
            Self::Settled => "settled",
            Self::Archived => "archived",
        }
    }

    fn parse(key: &Value) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|lane| key.as_str() == Some(lane.key()))
    }

    fn collapsed(self) -> bool {
        matches!(self, Self::Settled | Self::Archived | Self::Snoozed)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Mark {
    pub lane: Lane,
    pub unread: bool,
    pub wake: u64,
    pub group: String,
    pub order: Option<usize>,
}

impl Mark {
    pub fn group_draft(lane: Lane, name: &str) -> Option<Self> {
        let group = group_name(name);
        if group.is_empty() || !matches!(lane, Lane::Active | Lane::Pinned) {
            return None;
        }
        Some(Self {
            lane,
            group,
            ..Self::default()
        })
    }

    pub fn section(&self, status: SessionActivity) -> Lane {
        if self.lane == Lane::Active
            && matches!(status, SessionActivity::Working | SessionActivity::Terminal)
            && self.group.is_empty()
        {
            Lane::Working
        } else {
            self.lane
        }
    }

    pub fn assign(&mut self, lane: Lane, wake: u64) {
        if self.lane != lane {
            self.order = None;
        }
        self.lane = lane;
        self.wake = if lane == Lane::Snoozed { wake } else { 0 };
        if lane == Lane::Archived {
            self.unread = false;
        }
    }

    fn from_json(value: &Value) -> Self {
        let mut lane = Lane::parse(&value["section"]).unwrap_or_default();
        let wake = value["wakeAt"].as_u64().unwrap_or_default();
        if lane == Lane::Working || (lane == Lane::Snoozed && wake == 0) {
            lane = Lane::Active;
        }
        Self {
            lane,
            wake: if lane == Lane::Snoozed { wake } else { 0 },
            unread: value["unread"] == true && lane != Lane::Archived,
            group: group_name(value["group"].as_str().unwrap_or_default()),
            order: value["order"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok()),
        }
    }

    fn update_for_event(&mut self, status: SessionActivity, event: &ChatEvent, foreground: bool) {
        let attention = matches!(status, SessionActivity::Waiting | SessionActivity::Failed);
        if (attention || matches!(event, ChatEvent::Submitted))
            && matches!(self.lane, Lane::Snoozed | Lane::Settled)
            || status == SessionActivity::Working && self.lane == Lane::Settled
        {
            self.assign(Lane::Active, 0);
        }
        if self.lane != Lane::Archived && (matches!(event, ChatEvent::Settled) || attention) {
            self.unread = !foreground;
        }
    }
}

pub(super) fn group_name(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(36)
        .collect()
}

#[derive(Clone)]
pub(super) enum Change {
    Move(Lane),
    Snooze(u64),
    Group(String),
    Read(bool),
}

impl Change {
    pub(super) fn allowed(&self, activity: SessionActivity) -> bool {
        match self {
            Self::Move(Lane::Settled | Lane::Archived) => !matches!(
                activity,
                SessionActivity::Working | SessionActivity::Waiting | SessionActivity::Terminal
            ),
            Self::Snooze(_) => activity != SessionActivity::Waiting,
            _ => true,
        }
    }

    pub(super) fn apply(self, mark: &mut Mark, time: u64) {
        match self {
            Self::Move(lane) => mark.assign(lane, 0),
            Self::Snooze(seconds) => mark.assign(Lane::Snoozed, time.saturating_add(seconds)),
            Self::Read(read) => mark.unread = !read,
            Self::Group(name) => {
                mark.group = group_name(&name);
                mark.order = None;
            }
        }
    }
}

struct Undo {
    changes: Vec<(PathBuf, Mark, Mark)>,
    _timer: Task<()>,
    pub keyboard: bool,
}

fn archive_changed(changes: &[(PathBuf, Mark, Mark)]) -> bool {
    changes
        .iter()
        .any(|(_, before, after)| (before.lane == Lane::Archived) != (after.lane == Lane::Archived))
}

#[derive(Default)]
pub(super) struct Sidebar {
    marks: BTreeMap<PathBuf, Mark>,
    // 默认展开常用分区。仅保存相反的选择。
    toggled: BTreeSet<(PathBuf, Lane, String)>,
    undo: Option<Undo>,
    timer: Option<Task<()>>,
}

impl Sidebar {
    pub fn accepts_undo(&self) -> bool {
        self.undo.as_ref().is_some_and(|undo| undo.keyboard)
    }
    pub fn load(path: Option<&Path>) -> Self {
        path.and_then(|p| fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .map_or_else(Self::default, |v: Value| Self::from_state(&v))
    }

    fn from_state(state: &Value) -> Self {
        let mut this = Self::default();
        for path in state["hiddenSessions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            this.marks.entry(PathBuf::from(path)).or_default().lane = Lane::Archived;
        }
        for entry in state["sessionLayout"]["items"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if let Some(file) = entry["file"].as_str().filter(|s| !s.is_empty()) {
                this.store(PathBuf::from(file), Mark::from_json(entry));
            }
        }
        for entry in state["sessionLayout"]["toggles"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if let (Some(project), Some(lane)) =
                (entry["project"].as_str(), Lane::parse(&entry["section"]))
            {
                this.toggled.insert((
                    PathBuf::from(project),
                    lane,
                    group_name(entry["group"].as_str().unwrap_or_default()),
                ));
            }
        }
        this
    }

    pub fn layout(&self) -> Value {
        let items: Vec<_> = self
            .marks
            .iter()
            .map(|(path, mark)| {
                json!({
                    "file":path,"section":mark.lane.key(),"wakeAt":mark.wake,"unread":mark.unread,
                    "group":mark.group,"order":mark.order
                })
            })
            .collect();
        let toggles: Vec<_> = self
            .toggled
            .iter()
            .map(|(path, lane, group)| {
                json!({
                    "project":path,"section":lane.key(),"group":group
                })
            })
            .collect();
        json!({"items":items,"toggles":toggles})
    }

    pub fn archived_files(&self) -> Vec<&PathBuf> {
        self.marks
            .iter()
            .filter_map(|(path, m)| (m.lane == Lane::Archived).then_some(path))
            .collect()
    }

    pub fn keep_visible(&self) -> HashSet<PathBuf> {
        self.marks
            .iter()
            .filter(|(_, mark)| mark.lane != Lane::Active || mark.unread || !mark.group.is_empty())
            .map(|(path, _)| path.clone())
            .collect()
    }

    pub fn mark_waiting(&mut self, file: &Path) -> bool {
        self.mutate(file, |mark| {
            mark.update_for_event(SessionActivity::Waiting, &ChatEvent::Changed, false)
        })
    }

    pub fn groups(&self, entry: &WorkspaceEntry) -> BTreeSet<String> {
        entry
            .sessions
            .iter()
            .filter_map(|s| self.marks.get(&s.path))
            .filter(|m| m.lane != Lane::Archived && !m.group.is_empty())
            .map(|m| m.group.clone())
            .collect()
    }

    pub fn archived(&self, file: &Path) -> bool {
        self.marks
            .get(file)
            .is_some_and(|m| m.lane == Lane::Archived)
    }

    pub fn mark(&self, file: Option<&Path>) -> Mark {
        file.and_then(|path| self.marks.get(path))
            .cloned()
            .unwrap_or_default()
    }

    pub fn inherit_group(&mut self, parent: &Path, file: &Path) -> bool {
        if parent.parent() != file.parent() || self.marks.contains_key(file) {
            return false;
        }
        let source = self.marks.get(parent);
        let lane = match source.map(|mark| mark.lane) {
            None | Some(Lane::Archived) => return false,
            Some(Lane::Pinned) => Lane::Pinned,
            _ => Lane::Active,
        };
        let Some(child) = source.and_then(|m| Mark::group_draft(lane, &m.group)) else {
            return false;
        };
        self.store(file.to_owned(), child);
        true
    }

    pub fn forget(&mut self, file: &Path) {
        self.marks.remove(file);
        if self
            .undo
            .as_ref()
            .is_some_and(|undo| undo.changes.iter().any(|(path, ..)| path == file))
        {
            self.undo = None;
        }
    }

    fn store(&mut self, file: PathBuf, mark: Mark) {
        if mark == Mark::default() {
            self.marks.remove(&file);
        } else {
            self.marks.insert(file, mark);
        }
    }

    fn mutate(&mut self, file: &Path, edit: impl FnOnce(&mut Mark)) -> bool {
        let original = self.mark(Some(file));
        let mut changed = original.clone();
        edit(&mut changed);
        if changed == original {
            return false;
        }
        self.store(file.to_owned(), changed);
        true
    }

    pub fn collapsed(&self, workspace: &Path, lane: Lane, group: &str) -> bool {
        let default = group.is_empty() && lane.collapsed();
        default
            ^ self
                .toggled
                .contains(&(workspace.to_owned(), lane, group.to_owned()))
    }

    pub fn toggle(&mut self, workspace: &Path, lane: Lane, group: &str) {
        let key = (workspace.to_owned(), lane, group.to_owned());
        if !self.toggled.remove(&key) {
            self.toggled.insert(key);
        }
    }

    fn wake_due(&mut self, time: u64) -> bool {
        let mut changed = false;
        self.marks.retain(|_, m| {
            if m.lane == Lane::Snoozed && m.wake <= time {
                m.assign(Lane::Active, 0);
                m.unread = true;
                changed = true;
            }
            *m != Mark::default()
        });
        changed
    }

    fn revert(&mut self, changes: Vec<(PathBuf, Mark, Mark)>) {
        for (file, mut previous, after) in changes {
            let current = self.mark(Some(&file));
            // 撤销布局时不覆盖刚刚收到的新答复，也不让已唤醒的会话再次沉底。
            if after.lane != current.lane {
                continue;
            }
            if after.unread != current.unread {
                previous.unread = current.unread;
            }
            self.store(file, previous);
        }
    }
}

impl HubView {
    pub(super) fn schedule_wake(&mut self, cx: &mut Context<Self>) {
        let time = now();
        if self.sidebar.wake_due(time) {
            self.save(cx);
            cx.notify();
        }
        self.sidebar.timer = self
            .sidebar
            .marks
            .values()
            .filter(|m| m.lane == Lane::Snoozed)
            .map(|m| m.wake)
            .min()
            .map(|next| {
                cx.spawn(async move |this, cx| {
                    let seconds = next.saturating_sub(time).clamp(1, 24 * 3600);
                    cx.background_executor()
                        .timer(Duration::from_secs(seconds))
                        .await;
                    this.update(cx, |this, cx| this.schedule_wake(cx)).ok();
                })
            });
    }

    pub(super) fn mark_viewed(&mut self, view: &Entity<ChatView>, cx: &mut Context<Self>) {
        let Some(file) = view.read(cx).session_file() else {
            return;
        };
        if self.sidebar.mutate(file, |mark| {
            mark.unread = false;
        }) {
            self.save(cx);
        }
    }

    pub(super) fn update_sidebar(
        &mut self,
        view: &Entity<ChatView>,
        event: &ChatEvent,
        cx: &mut Context<Self>,
    ) {
        let chat = view.read(cx);
        let Some(file) = chat.session_file() else {
            return;
        };
        let status = chat.session_activity();
        let foreground = self.active_chat.as_ref() == Some(view)
            && !self.showing_settings()
            && !self.search_open;
        let draft =
            if matches!(event, ChatEvent::Submitted | ChatEvent::Settled) || chat.is_running() {
                self.entry_mut(chat.workspace())
                    .and_then(|entry| entry.chats.iter_mut().find(|open| &open.view == view))
                    .and_then(|open| open.group_draft.take())
            } else {
                None
            };
        if self.sidebar.mutate(file, |m| {
            if let Some(draft) = draft
                && m == &Mark::default()
            {
                *m = draft;
            }
            m.update_for_event(status, event, foreground);
        }) {
            self.schedule_wake(cx);
            self.save(cx);
            cx.notify();
        }
    }

    pub(super) fn organize(&mut self, row: &SessionRow, change: Change, cx: &mut Context<Self>) {
        self.session_menu = None;
        self.selection.clear();
        cx.notify();
        let Some(file) = row.file.as_ref() else {
            return;
        };
        if !self.current_session_row(row, cx) {
            self.notice = Some((t!("sidebar-row-changed"), Color::Warning));
            return;
        }
        if matches!(change, Change::Move(Lane::Archived))
            && row.open_chat.is_some()
            && !file.is_file()
        {
            self.notice = Some((t!("sidebar-archive-empty"), Color::Warning));
            return;
        }
        if let Some(view) = &row.open_chat {
            let chat = view.read(cx);
            if matches!(change, Change::Move(Lane::Archived)) && !chat.can_archive(cx) {
                self.notice = Some((t!("sidebar-archive-busy"), Color::Warning));
                return;
            }
            if !change.allowed(chat.session_activity()) {
                self.notice = Some((t!("sidebar-row-changed"), Color::Warning));
                return;
            }
        }
        let mut mark = self.sidebar.mark(Some(file));
        change.apply(&mut mark, now());
        let archive = mark.lane == Lane::Archived;
        self.commit_layout(vec![(file.to_owned(), mark)], cx);
        if archive && let Some(view) = &row.open_chat {
            self.close_chat(view, cx);
        }
    }

    pub(super) fn commit_layout(&mut self, updates: Vec<(PathBuf, Mark)>, cx: &mut Context<Self>) {
        let mut changes = Vec::new();
        for (file, after) in updates {
            let before = self.sidebar.mark(Some(&file));
            if before == after {
                continue;
            }
            self.sidebar.store(file.clone(), after.clone());
            changes.push((file, before, after));
        }
        if changes.is_empty() {
            return;
        }
        if archive_changed(&changes) {
            self.invalidate_search(cx);
        }
        self.sidebar.undo = Some(Undo {
            changes,
            keyboard: true,
            _timer: cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(5)).await;
                this.update(cx, |this, cx| {
                    this.sidebar.undo = None;
                    cx.notify();
                })
                .ok();
            }),
        });
        self.schedule_wake(cx);
        self.save(cx);
        cx.notify();
    }

    pub(super) fn undo_sidebar(&mut self, cx: &mut Context<Self>) {
        if let Some(undo) = self.sidebar.undo.take() {
            let refresh = archive_changed(&undo.changes);
            if refresh
                && undo.changes.iter().any(|(file, before, _)| {
                    before.lane == Lane::Archived
                        && (self.opening_session.as_ref() == Some(file)
                            || self
                                .workspaces
                                .iter()
                                .flat_map(|entry| &entry.chats)
                                .any(|chat| {
                                    chat.view.read(cx).session_file() == Some(file.as_path())
                                }))
                })
            {
                self.notice = Some((t!("sidebar-row-changed"), Color::Warning));
                cx.notify();
                return;
            }
            self.sidebar.revert(undo.changes);
            if refresh {
                self.invalidate_search(cx);
            }
            self.schedule_wake(cx);
            self.save(cx);
            cx.notify();
        }
    }

    pub(super) fn sidebar_undo_keys(
        &mut self,
        key: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(undo) = &mut self.sidebar.undo else {
            return false;
        };
        let modifiers = key.modifiers;
        let shortcut = if cfg!(target_os = "macos") {
            modifiers.platform
        } else {
            modifiers.control
        };
        if undo.keyboard
            && shortcut
            && !modifiers.alt
            && !modifiers.shift
            && key.key == "z"
            && !crate::ui::prompt::is_active(&window.context_stack())
        {
            self.undo_sidebar(cx);
            window.prevent_default();
            cx.stop_propagation();
            true
        } else {
            undo.keyboard = false;
            false
        }
    }

    pub(super) fn render_sidebar_undo(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.sidebar.undo.as_ref()?;
        let colors = &cx.theme().colors;
        Some(
            h_flex()
                .flex_none()
                .min_w(px(0.))
                .px(px(6.))
                .py(px(4.))
                .gap(px(3.))
                .map(|bar| colors.wallpaper_block(bar))
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(t!("sidebar-organized"))
                            .size(LabelSize::XSmall)
                            .truncate(),
                    ),
                )
                .child(
                    Button::new("undo-session-change", t!("sidebar-undo"))
                        .size(ButtonSize::Compact)
                        .icon(IconName::Rewind)
                        .on_click(cx.listener(|this, _, _, cx| this.undo_sidebar(cx))),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_draft_inherits_only_its_active_or_pinned_destination() {
        for lane in [Lane::Active, Lane::Pinned] {
            let draft = Mark::group_draft(lane, "  日程  ").unwrap();
            assert_eq!(draft.group, "日程");
            assert_eq!(draft.section(SessionActivity::Working), lane);
            assert!(!draft.unread && draft.order.is_none() && draft.wake == 0);
            assert!(Mark::group_draft(lane, "  ").is_none());
        }
        for lane in [Lane::Archived, Lane::Snoozed, Lane::Settled, Lane::Working] {
            assert!(Mark::group_draft(lane, "日程").is_none());
        }
    }

    #[test]
    fn branch_inherits_only_the_group_in_its_own_session_directory() {
        let mut state = Sidebar::from_state(&json!({"sessionLayout":{"items":[
            {"file":"a/src","group":"日程","section":"snoozed","wakeAt":9,"unread":true}
        ]}}));
        let (source, child) = (Path::new("a/src"), Path::new("a/new"));
        assert!(!state.inherit_group(source, Path::new("b/new")));
        assert!(state.inherit_group(source, child));
        assert!(!state.inherit_group(source, child));
        assert_eq!(
            state.mark(Some(child)),
            Mark::group_draft(Lane::Active, "日程").unwrap()
        );
        assert!(state.mark(Some(source)).unread);
    }

    #[test]
    fn saved_groups_order_and_old_hidden_files_round_trip_without_touching_pi() {
        let mut state = Sidebar::from_state(&json!({
            "hiddenSessions":["old.jsonl"],
            "sessionLayout":{"items":[
                {"file":"one.jsonl","group":"  工作   计划  ","order":0,"section":"pinned","unread":true},
                {"file":"ignored.jsonl","section":"unknown"},
                {"file":"invalid.jsonl","section":"snoozed"}
            ]}
        }));
        let project = Path::new("one");
        state.toggle(project, Lane::Pinned, "工作 计划");
        let saved = json!({"sessionLayout":state.layout(),"hiddenSessions":state.archived_files()});
        let restored = Sidebar::from_state(&saved);
        assert_eq!(restored.marks.len(), 2);
        assert!(restored.archived(Path::new("old.jsonl")));
        let pinned = restored.mark(Some(Path::new("one.jsonl")));
        assert!(pinned.unread);
        assert_eq!(pinned.order, Some(0));
        assert_eq!(pinned.group, "工作 计划");
        assert_eq!(pinned.lane, Lane::Pinned);
        assert!(restored.collapsed(project, Lane::Pinned, "工作 计划"));
        assert!(!restored.collapsed(Path::new("two"), Lane::Pinned, "工作 计划"));
        assert!(restored.collapsed(project, Lane::Archived, ""));
    }

    #[test]
    fn only_the_right_events_wake_and_mark_sessions() {
        let file = PathBuf::from("one.jsonl");
        let mut state = Sidebar::default();
        let mut m = Mark::default();
        Change::Snooze(60).apply(&mut m, 100);
        m.update_for_event(SessionActivity::Working, &ChatEvent::Changed, false);
        assert_eq!(m.lane, Lane::Snoozed);
        state.store(file.clone(), m.clone());
        assert!(!state.wake_due(159));
        assert!(state.wake_due(160));
        assert!(state.mark(Some(&file)).unread);
        assert_eq!(state.mark(Some(&file)).lane, Lane::Active);
        assert!(!state.wake_due(161));
        m.update_for_event(SessionActivity::Waiting, &ChatEvent::Changed, false);
        assert!(m.unread);
        assert_eq!(m.lane, Lane::Active);
        assert_eq!(m.wake, 0);
        m.assign(Lane::Settled, 0);
        m.update_for_event(SessionActivity::Working, &ChatEvent::Changed, true);
        assert_eq!(m.lane, Lane::Active);
        m.update_for_event(SessionActivity::Idle, &ChatEvent::Settled, true);
        assert!(!m.unread);
        m.assign(Lane::Pinned, 0);
        m.update_for_event(SessionActivity::Idle, &ChatEvent::Settled, false);
        assert_eq!(m.lane, Lane::Pinned);
        assert!(m.unread);
        m.assign(Lane::Archived, 0);
        m.update_for_event(SessionActivity::Failed, &ChatEvent::Settled, false);
        assert!(!m.unread);
        assert_eq!(m.lane, Lane::Archived);
    }

    #[test]
    fn snooze_survives_ongoing_output_but_never_mutes_a_new_prompt_or_question() {
        let mut m = Mark::default();
        Change::Snooze(60).apply(&mut m, 100);
        m.update_for_event(SessionActivity::Working, &ChatEvent::Changed, false);
        assert_eq!(m.lane, Lane::Snoozed);
        m.update_for_event(SessionActivity::Working, &ChatEvent::Submitted, true);
        assert_eq!(m.lane, Lane::Active);
        assert_eq!(m.wake, 0);
        assert_eq!(m.section(SessionActivity::Working), Lane::Working);
        assert_eq!(m.section(SessionActivity::Waiting), Lane::Active);
        let file = Path::new("wait");
        let mut state = Sidebar::default();
        assert!(state.mark_waiting(file));
        assert!(state.mark(Some(file)).unread);
        assert!(!state.mark_waiting(file));
    }

    #[test]
    fn manual_order_alone_does_not_pin_the_entire_history_into_every_page() {
        let mut state = Sidebar::default();
        let path = PathBuf::from("old");
        state.store(
            path.clone(),
            Mark {
                order: Some(2),
                ..Mark::default()
            },
        );
        assert!(state.keep_visible().is_empty());
        state.mutate(&path, |mark| mark.unread = true);
        assert!(state.keep_visible().contains(&path));
        state.mutate(&path, |mark| {
            mark.unread = false;
            mark.group = "A".to_owned();
        });
        assert!(state.keep_visible().contains(&path));
    }

    #[test]
    fn undo_does_not_roll_back_an_incoming_answer_or_a_wake_event() {
        let file = PathBuf::from("one.jsonl");
        let mut state = Sidebar::default();
        let mut pin = Mark::default();
        Change::Move(Lane::Pinned).apply(&mut pin, 1);
        state.store(file.clone(), pin.clone());
        state.mutate(&file, |m| {
            m.update_for_event(SessionActivity::Idle, &ChatEvent::Settled, false)
        });
        state.revert(vec![(file.clone(), Mark::default(), pin)]);
        let mark = state.mark(Some(&file));
        assert_eq!(mark.lane, Lane::Active);
        assert!(mark.unread);
        let mut later = mark.clone();
        Change::Snooze(60).apply(&mut later, 1);
        state.store(file.clone(), later.clone());
        state.wake_due(62);
        state.revert(vec![(file.clone(), Mark::default(), later)]);
        assert!(state.mark(Some(&file)).unread);
    }
}
