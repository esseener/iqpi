//! [INPUT]: GPUI 窗口尺寸、壁纸投影与调节控件、会话、Pi 安装信息、wechat_guard、原生微信桥接状态与设置。
//! [OUTPUT]: 按 Pi 事件更新侧栏并协调微信自连、断线退避重连、跨标签页接管、微信专用标签 127.0.0.1 直连调试与启停、托盘隐藏内存回收与退出前并发停机。关闭前核对未发内容。
//! [POS]: 按启动配置隔离首页状态。微信专用标签始终以零子进程方式直连外部桥接会话。Windows 会话每帧重新登记输入焦点。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! Root view: side panels (projects and sessions, files, changes)
//! around the active chat.
//!
//! Every opened session owns its own pi process. Switching between them never
//! stops work; closing the app closes stdin of each process.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use gpui::{
    AnyElement, AnyView, App, ClickEvent, Context, ElementId, Entity, FocusHandle, Focusable,
    FontWeight, KeyBinding, ModifiersChangedEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, Point, ScrollHandle, SharedString, StyleRefinement, Subscription, Task, WeakEntity,
    Window, actions, anchored, deferred, div, px,
};
use serde_json::{Value, json};

use crate::chat::{ChatEvent, ChatView, DetailsExpanded, SessionActivity, TreePreviewHeight};
use crate::diff::DiffPanel;
use crate::dock::{DockDrag, DockSide, Docks, PanelKind};
use crate::file_tree::{FilesEvent, FilesPanel};
use crate::pi::{self, Installation};
use crate::pi_updates;
use crate::platform;
use crate::plugins::{
    CommandContext, PluginEvent, PluginRegistry, PluginReply, PluginRequest, PluginSetting,
    RunPluginCommand, SettingKind,
};
use crate::sessions::{self, SessionSummary};
use crate::settings::{self, Settings};
use crate::setups::{self, PiSetup, SetupKey};
use crate::text_input::TextInput;
use crate::ui::AnimationTicker;
use crate::ui::prelude::*;
use crate::updater::{AutoUpdater, UpdateStatus};

actions!(
    hub,
    [
        AddWorkspace,
        NewChat,
        CloseChat,
        ToggleDetails,
        CancelRename,
        OpenSettings,
        OpenPiSettings,
        OpenMcpSettings,
        OpenLlamaManager,
        CloseSettings,
        Minimize,
        Zoom,
        ToggleFullScreen,
        ToggleLeftDock,
        ToggleRightDock,
        ToggleFiles,
        ToggleChanges,
        ReloadSessions,
        ReloadAllSessions,
        SwitchSessions,
        SearchSessions,
        CloseSessionSearch,
        ToggleSearchCase,
        ToggleSearchWord,
        ToggleSearchRegex
    ]
);

mod closing;
mod llama_page;
mod login;
mod mcp_page;
mod models_editor;
mod panels;
mod pi_engine;
mod pi_extra;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod pi_install;
mod pi_monitor;
mod pi_packages;
mod pi_profile;
mod pi_settings_page;
mod pi_status;
mod quick_switch;
mod reload;
mod search;
mod session_list;
mod session_menu;
mod session_selection;
mod settings_frame;
mod settings_page;
mod setups_page;
mod sidebar;
mod start;
mod title_bar;
mod updates;
mod wallpaper_controls;
mod wallpaper_gallery;
mod wallpaper_page;
mod weixin_bridge;

use settings_page::Section;

/// ⌘1…⌘9: the n-th open session tab (1-based).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = hub, no_json)]
pub struct SelectSession {
    pub index: usize,
}

const KEY_CONTEXT: &str = "Hub";
const RENAME_CONTEXT: &str = "SessionRename";
const SETTINGS_FIELD_CONTEXT: &str = "SettingsField";
const SETTINGS_MODAL_CONTEXT: &str = "SettingsModal";
/// The "Wide" choice of the chat width setting, in pixels.
const WIDE_CONTENT_WIDTH: f32 = 1200.;
/// Height of the strip of open session tabs above the chat.
const TAB_BAR_HEIGHT: f32 = 34.;
const SESSIONS_PER_WORKSPACE: usize = 20;
/// How long the first sessions wait for plugin manifests to be read.
const PLUGIN_LOAD_PATIENCE: std::time::Duration = std::time::Duration::from_secs(3);
/// Our own title bar replaces the native one (see `main.rs`). The traffic
/// lights are placed at (12, 11) so they sit centered in this height.
pub const TITLE_BAR_HEIGHT: f32 = 38.;
/// Room for the macOS traffic lights, as in Zed's `TRAFFIC_LIGHT_PADDING`.
const TRAFFIC_LIGHT_PADDING: f32 = 84.;

pub fn bind_keys(cx: &mut App) {
    // GPUI 先派发快捷键动作，再派发按键。菜单必须先于聊天的 Esc 取消动作响应。
    cx.intercept_keystrokes(|event, window, cx| {
        if crate::ui::prompt::is_active(&event.context_stack) {
            if !crate::ui::prompt::accepts_key(&event.keystroke) {
                window.prevent_default();
                cx.stop_propagation();
            }
            return;
        }
        let Some(Some(hub)) = window.root::<HubView>() else {
            return;
        };
        if hub.read(cx).is_recording_hotkey() {
            window.prevent_default();
            cx.stop_propagation();
            hub.update(cx, |hub, cx| hub.capture_wake_hotkey(&event.keystroke, cx));
            return;
        }
        if hub.read(cx).sidebar.accepts_undo()
            && hub.update(cx, |hub, cx| {
                hub.sidebar_undo_keys(&event.keystroke, window, cx)
            })
        {
            return;
        }
        if event.keystroke.key != "escape" {
            return;
        }
        if hub.read(cx).switcher.is_some() {
            window.prevent_default();
            cx.stop_propagation();
            hub.update(cx, |hub, cx| hub.close_switcher(window, cx));
            return;
        }
        if hub.read(cx).has_open_menu() {
            window.prevent_default();
            cx.stop_propagation();
            hub.update(cx, |hub, cx| {
                if !hub.session_menu_step_back(window, cx) {
                    hub.dismiss_menus(cx);
                }
            });
        } else if !hub.read(cx).selection.is_empty() {
            window.prevent_default();
            cx.stop_propagation();
            hub.update(cx, |hub, cx| {
                hub.selection.clear();
                cx.notify();
            });
        }
    })
    .detach();
    cx.bind_keys([
        KeyBinding::new(
            &crate::keys::binding("cmd-o"),
            AddWorkspace,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(&crate::keys::binding("cmd-n"), NewChat, Some(KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-k"),
            SwitchSessions,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(&crate::keys::binding("cmd-w"), CloseChat, Some(KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-e"),
            ToggleDetails,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("escape", CancelRename, Some(RENAME_CONTEXT)),
        KeyBinding::new("escape", CloseSettings, Some(SETTINGS_MODAL_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-,"),
            OpenSettings,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-b"),
            ToggleLeftDock,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-r"),
            ToggleRightDock,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-r"),
            ReloadSessions,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-f"),
            SearchSessions,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("escape", CloseSessionSearch, Some(search::SEARCH_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("alt-cmd-c"),
            ToggleSearchCase,
            Some(search::SEARCH_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("alt-cmd-w"),
            ToggleSearchWord,
            Some(search::SEARCH_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("alt-cmd-x"),
            ToggleSearchRegex,
            Some(search::SEARCH_CONTEXT),
        ),
    ]);
    #[cfg(target_os = "macos")]
    cx.bind_keys([
        KeyBinding::new("cmd-m", Minimize, Some(KEY_CONTEXT)),
        KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, Some(KEY_CONTEXT)),
    ]);
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([KeyBinding::new("f11", ToggleFullScreen, Some(KEY_CONTEXT))]);
    cx.bind_keys((1..=9).map(|index| {
        KeyBinding::new(
            &crate::keys::binding(&format!("cmd-{index}")),
            SelectSession { index },
            Some(KEY_CONTEXT),
        )
    }));
}

enum InstallationState {
    Checking,
    Ready(Installation),
    Failed(pi::CheckError),
}

/// What a setup's pi is until its first check has run.
static CHECKING: InstallationState = InstallationState::Checking;

/// What the app knows about the pi of one setup (see `setups.rs`).
struct SetupState {
    installation: InstallationState,
    profile: pi_profile::Home,
    /// Available pi and extension updates (applied only on request).
    updates: pi_updates::Updates,
    monitor: pi_monitor::Monitor,
    changed_from: Option<pi::Version>,
    _check_task: Task<()>,
    _updates_task: Task<()>,
}

impl SetupState {
    fn new() -> Self {
        Self {
            installation: InstallationState::Checking,
            profile: pi_profile::Home::default(),
            updates: pi_updates::Updates::default(),
            monitor: pi_monitor::Monitor::default(),
            changed_from: None,
            _check_task: Task::ready(()),
            _updates_task: Task::ready(()),
        }
    }
}

#[derive(PartialEq, Eq)]
enum SessionsState {
    NotLoaded,
    Loading,
    Loaded,
}

/// One session line in the sidebar.
#[derive(Clone)]
struct SessionRow {
    id: ElementId,
    title: String,
    open_chat: Option<Entity<ChatView>>,
    workspace: PathBuf,
    file: Option<PathBuf>,
    /// "3h" for listed sessions.
    age: Option<String>,
    mark: sidebar::Mark,
    activity: SessionActivity,
    /// 当前会话绑定的 Pi 扩展状态徽章（如微信等外部渠道）。
    badges: Vec<crate::chat::RuntimeBadge>,
}

struct SessionMenu {
    row: SessionRow,
    batch: Vec<SessionRow>,
    position: Point<Pixels>,
    page: session_menu::MenuPage,
}

struct Renaming {
    row: SessionRow,
    input: Entity<TextInput>,
}

impl Renaming {
    fn matches(&self, row: &SessionRow) -> bool {
        match (&self.row.file, &row.file) {
            (Some(left), Some(right)) => left == right,
            _ => self.row.open_chat.is_some() && self.row.open_chat == row.open_chat,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UpdatePopover {
    Pi,
    Extensions,
}

type ContextFilesCache = Option<(
    (Option<PathBuf>, Option<PathBuf>),
    Vec<crate::pi::context_files::ContextFile>,
)>;

/// 仅在弹窗打开期间保留编辑器和滚动状态。
struct SettingsPage {
    more_categories: bool,
    wallpaper_detail: Option<wallpaper_page::Detail>,
    engine_advanced: bool,
    pi_details: bool,
    ui_font: Entity<TextInput>,
    code_font: Entity<TextInput>,
    pub(in crate::hub) app_update_mirror: Entity<TextInput>,
    pub(in crate::hub) assistant_prompt: Entity<TextInput>,
    pub(in crate::hub) wake_hotkey_input: Entity<TextInput>,
    pub(in crate::hub) recording_hotkey: bool,
    pub(in crate::hub) hotkey_hint: Option<String>,
    /// Text and number fields of plugin settings, by settings.json key.
    plugin_fields: std::collections::HashMap<String, Entity<TextInput>>,
    /// The fields of each setup, by setup name and field.
    setup_fields: HashMap<String, Entity<TextInput>>,
    wallpaper_controls: wallpaper_controls::WallpaperControls,
    /// Full Pi CLI settings & package/plugin manager state.
    pub(in crate::hub) pi: pi_settings_page::PiSettingsState,
    pub(in crate::hub) mcp: mcp_page::McpPageState,
    pub(in crate::hub) custom_models: models_editor::CustomModelsState,
    pub(in crate::hub) llama: llama_page::LlamaPageState,
    pub(in crate::hub) autostart_enabled: bool,
    pub(in crate::hub) context_files_cache: RefCell<ContextFilesCache>,
    focus_handle: FocusHandle,
    scroll: ScrollHandle,
}

struct OpenChat {
    view: Entity<ChatView>,
    /// Pi 可以提前分配文件名。组内新会话在首次发送前不写入布局。
    group_draft: Option<sidebar::Mark>,
    last_active: std::time::Instant,
    /// 记录本会话是否经历过运行态，用于过滤打开历史或返回终端导致的 Settled 事件。
    was_working: bool,
    /// 避免同一轮等待审批/输入期间重复弹出桌面通知。
    notified_waiting: bool,
    _subscription: Subscription,
}

/// A project being dragged in the sidebar to reorder it; also its drag preview.
#[derive(Clone)]
struct DraggedWorkspace {
    path: PathBuf,
    name: SharedString,
    index: usize,
}

impl Render for DraggedWorkspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        h_flex()
            .gap(px(6.))
            .h(px(26.))
            .px(px(8.))
            .rounded(px(5.))
            .bg(colors.elevated_surface_background)
            .border_1()
            .border_color(colors.border)
            .shadow_md()
            .child(
                Icon::new(IconName::Folder)
                    .size(IconSize::Small)
                    .color(Color::Muted),
            )
            .child(
                Label::new(self.name.clone())
                    .size(LabelSize::Small)
                    .weight(FontWeight::MEDIUM),
            )
    }
}

/// A session tab being dragged to reorder it; also its drag preview.
#[derive(Clone)]
struct DraggedTab {
    id: gpui::EntityId,
    title: SharedString,
    index: usize,
}

impl Render for DraggedTab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        h_flex()
            .h(px(26.))
            .max_w(px(220.))
            .px(px(10.))
            .rounded(px(5.))
            .bg(colors.elevated_surface_background)
            .border_1()
            .border_color(colors.border)
            .shadow_md()
            .child(
                Label::new(self.title.clone())
                    .size(LabelSize::Small)
                    .truncate(),
            )
    }
}

struct WorkspaceEntry {
    path: PathBuf,
    name: SharedString,
    expanded: bool,
    sessions: Vec<SessionSummary>,
    limit: usize,
    more: bool,
    sessions_state: SessionsState,
    /// A listing is in flight; the previous list stays visible meanwhile.
    refreshing: bool,
    chats: Vec<OpenChat>,
    _load_task: Task<()>,
}

impl WorkspaceEntry {
    fn new(path: PathBuf, expanded: bool) -> Self {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        Self {
            path,
            name: name.into(),
            expanded,
            sessions: Vec::new(),
            limit: SESSIONS_PER_WORKSPACE,
            more: false,
            sessions_state: SessionsState::NotLoaded,
            refreshing: false,
            chats: Vec::new(),
            _load_task: Task::ready(()),
        }
    }

    fn has_running_chat(&self, cx: &App) -> bool {
        self.chats
            .iter()
            .any(|chat| chat.view.read(cx).is_running())
    }
}

pub struct HubView {
    workspaces: Vec<WorkspaceEntry>,
    active_chat: Option<Entity<ChatView>>,
    /// 最近一次在后台触发桌面通知的会话，点击托盘通知唤起时优先切回。
    last_notified_chat: Option<WeakEntity<ChatView>>,
    /// The pi of each setup; the default setup has the key `None`.
    setups: HashMap<SetupKey, SetupState>,
    known_versions: HashMap<SetupKey, pi::Version>,
    /// The project that was used last. While no session is in view, the
    /// footer and the main area show the pi of its setup.
    last_project: Option<PathBuf>,
    /// Message bar above the main area; the color picks its style.
    notice: Option<(String, Color)>,
    /// Session whose lease check is in flight; its row shows a spinner.
    opening_session: Option<PathBuf>,
    state_path: Option<PathBuf>,
    /// Workspace from the command line or an open link, and the session to
    /// open in it (a new one when absent), started once pi is verified.
    pending_open: Option<(PathBuf, Option<PathBuf>)>,
    focus_active_chat: bool,
    /// Mouse went down in the title bar; the next move starts a window drag.
    title_bar_drag_pending: bool,
    sidebar: sidebar::Sidebar,
    selection: session_selection::Selection,
    session_menu: Option<SessionMenu>,
    /// 未打开会话时，删除确认框暂时取代居中的项目欢迎卡片。
    confirming_delete: bool,
    confirming_close: bool,
    /// Linux has no menu bar: Settings, updates and Quit live in this menu,
    /// opened from the title bar. Holds where it opens.
    app_menu: Option<title_bar::TitleMenu>,
    app_menu_closed_at: Option<(std::time::Instant, bool)>,
    renaming: Option<Renaming>,
    /// Sessions being renamed through a short-lived pi process.
    renaming_sessions: HashSet<PathBuf>,
    /// ⌘ is held: the tabs show ⌘1…⌘9.
    command_held: bool,
    /// 设置弹窗覆盖会话，不加入标签页。
    settings_page: Option<SettingsPage>,
    /// 记住上次使用的分类，关闭弹窗后不保留文本输入框。
    settings_section: Section,
    /// Model providers on the Settings page (logging pi in), once opened.
    providers: Option<login::Providers>,
    /// `/login` asked for the providers; `Some(None)` without a provider.
    pending_login: Option<Option<String>>,
    /// Session search (⌘⇧F); kept when hidden, so it comes back as it was.
    search: Option<search::SearchPage>,
    switcher: Option<quick_switch::Switcher>,
    /// The search page replaces the main area.
    search_open: bool,
    /// A session opened from search: scroll to this line once it is shown.
    pending_reveal: Option<(PathBuf, String)>,
    docks: Docks,
    diff_panel: Entity<DiffPanel>,
    files_panel: Entity<FilesPanel>,
    /// Right-click menu of a side panel.
    panel_menu: Option<PanelMenu>,
    /// Right-click on a project: which setup it runs on.
    project_menu: Option<setups_page::ProjectMenu>,
    /// 拖动开始时记录指针和分隔线的偏移，点击热区不会让面板跳动。
    resizing_dock: Option<DockDrag>,
    /// The chat the panels last followed; they catch up in the next render.
    panels_follow: Option<gpui::EntityId>,
    /// Tab order set by dragging; open sessions missing here go last.
    tab_order: Vec<gpui::EntityId>,

    update_popover: Option<UpdatePopover>,
    update_popover_closed_at: Option<std::time::Instant>,
    /// What `pi update` is doing right now.
    pi_updating: Option<(SetupKey, String)>,
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    installer: pi_install::Installer,
    package_job: Option<String>,
    /// The setup whose providers Settings shows and logs in to.
    providers_setup: SetupKey,
    /// `pi_setups` as the app last acted on it, to see what an edit changed.
    known_setups: Vec<PiSetup>,
    focus_handle: FocusHandle,
    plugins: Entity<PluginRegistry>,
    _plugin_subscriptions: Vec<Subscription>,
    _wallpaper_subscription: Subscription,
    _ui_subscriptions: Vec<Subscription>,
    _prompt_task: Task<()>,
    _open_task: Task<()>,
    wechat_boot_attempted: bool,
    wechat_host: Option<WeakEntity<ChatView>>,
    wechat_reconnect_attempts: u8,
    known_wechat_auto_connect: bool,
    _wechat_boot_task: Task<()>,
    _wechat_reconnect_task: Task<()>,
    _wechat_takeover_task: Task<()>,
    weixin_bridge_probe: crate::weixin_bridge::BridgeProbe,
    weixin_bridge_busy: bool,
    weixin_bridge_error: Option<String>,
    weixin_bridge_boot_started: bool,
    known_wechat_bridge_mode: crate::settings::WechatBridgeMode,
    _weixin_bridge_poll_task: Task<()>,
    _weixin_bridge_action_task: Task<()>,
    /// The projects whose pi is checked before their open sessions get a
    /// fresh one.
    reloading: HashSet<PathBuf>,
    state_save: crate::storage::PendingSave,
    _save_task: Task<()>,
    animation: AnimationTicker,
}

impl HubView {
    pub fn new(
        initial_workspace: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::protect_window(window, cx);
        // "theme": "system" follows the system light and dark mode.
        cx.observe_window_appearance(window, |_, window, cx| {
            settings::apply_theme_for(window.appearance(), cx)
        })
        .detach();
        // The page shows the current values; refresh fields not being edited.
        cx.observe_global::<Settings>(|this: &mut Self, cx| {
            if let Some(page) = &this.settings_page {
                let settings = Settings::get(cx).clone();
                for (key, input) in &page.plugin_fields {
                    let Some(setting) = this.plugins.read(cx).setting(key).cloned() else {
                        continue;
                    };
                    let value = setting.text(&setting.value(&settings));
                    input.update(cx, |input, cx| {
                        if input.text() != value {
                            input.set_text(value, cx);
                        }
                    });
                }
                for (input, value) in [
                    (page.ui_font.clone(), settings.ui_font_family),
                    (page.code_font.clone(), settings.buffer_font_family),
                    (
                        page.assistant_prompt.clone(),
                        settings.assistant_prompt.clone().into(),
                    ),
                    (
                        page.wake_hotkey_input.clone(),
                        settings.wake_hotkey.clone().unwrap_or_default().into(),
                    ),
                    (
                        page.app_update_mirror.clone(),
                        settings
                            .app_update_mirror
                            .clone()
                            .unwrap_or_default()
                            .into(),
                    ),
                ] {
                    input.update(cx, |input, cx| {
                        if input.text() != value {
                            input.set_text(value, cx);
                        }
                    });
                }
            }
            if Settings::get(cx).pi_setups != this.known_setups {
                this.setups_changed(cx);
                this.follow_pi_scope(cx);
            }
            let want_wechat = Settings::get(cx).wechat_auto_connect;
            if want_wechat != this.known_wechat_auto_connect {
                this.known_wechat_auto_connect = want_wechat;
                if want_wechat {
                    this.wechat_boot_attempted = false;
                    let keys: Vec<SetupKey> = this.setups.keys().cloned().collect();
                    for key in keys {
                        this.maybe_autostart_wechat(&key, cx);
                    }
                } else {
                    this._wechat_boot_task = Task::ready(());
                    this._wechat_reconnect_task = Task::ready(());
                    for open in this.open_chats() {
                        open.update(cx, |chat, _| chat.set_wechat_auto_start(false));
                    }
                }
            }
            let bridge_mode = Settings::get(cx).wechat_bridge_mode;
            if bridge_mode != this.known_wechat_bridge_mode {
                this.on_wechat_bridge_mode_changed(bridge_mode, cx);
            }
            if Settings::get(cx).pi_update_reminders {
                for key in this.setups.keys().cloned().collect::<Vec<_>>() {
                    this.check_pi_updates(&key, cx);
                }
            }
            if this.showing_settings() && this.settings_section == Section::Setups {
                this.ensure_setup_fields(cx);
            }
            cx.notify();
        })
        .detach();
        cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            if window.is_window_active() {
                this.poll_pi(cx);
                this.poll_visible_profile(cx);
                this.refresh_weixin_bridge_now(cx);
            }
        })
        .detach();
        Self::start_pi_monitor(cx);
        Self::start_profile_monitor(cx);
        let state_path = state_file_path();
        let expanded = state_path.as_deref().is_some_and(load_expand_details);
        cx.set_global(DetailsExpanded { expanded });
        cx.set_global(TreePreviewHeight(
            state_path.as_deref().and_then(load_tree_preview_height),
        ));
        // Set when a drag of the preview in a session tree ends.
        cx.observe_global::<TreePreviewHeight>(|this: &mut Self, cx| this.save(cx))
            .detach();
        // Another language: the fields that are open say so too.
        cx.observe_global::<crate::i18n::UserLanguages>(|this: &mut Self, cx| {
            if let Some(providers) = &this.providers {
                providers.filter.update(cx, |filter, cx| {
                    filter.set_placeholder(t!("login-filter-placeholder"), cx)
                });
            }
            if let Some(search) = &this.search {
                search.input.update(cx, |input, cx| {
                    input.set_placeholder(t!("search-placeholder"), cx)
                });
            }
            cx.notify();
        })
        .detach();
        let plugins = cx.new(|cx| PluginRegistry::new(KEY_CONTEXT, cx));
        let plugin_subscriptions = vec![
            cx.subscribe(&plugins, Self::on_plugin_event),
            // Plugin statuses live in the title bar.
            cx.observe(&plugins, |this, _, cx| {
                // Plugins load after the window opens; their fields may be new.
                this.ensure_plugin_fields(cx);
                cx.notify();
            }),
            // The update chip lives in the title bar; manual checks report here.
            cx.observe(&AutoUpdater::global(cx), |this, updater, cx| {
                let result = updater.update(cx, |updater, _| updater.take_manual_result());
                if let Some(result) = result {
                    let current = updater.read(cx).current_version();
                    this.notice = match result {
                        UpdateStatus::UpToDate | UpdateStatus::Idle => {
                            Some((t!("hub-up-to-date", version = current), Color::Default))
                        }
                        UpdateStatus::Available(version) => {
                            Some((t!("hub-update-available", version = version), Color::Accent))
                        }
                        UpdateStatus::Ready(version) => {
                            Some((t!("hub-update-ready", version = version), Color::Default))
                        }
                        UpdateStatus::Failed(error) => {
                            Some((t!("hub-update-failed", error = error), Color::Warning))
                        }
                        UpdateStatus::Checking | UpdateStatus::Downloading(_) => None,
                    };
                }
                cx.notify();
            }),
        ];
        let docks = state_path.as_deref().map(load_docks).unwrap_or_default();
        let diff_panel = cx.new(|_| DiffPanel::new());
        let files_panel = cx.new(FilesPanel::new);
        cx.subscribe(
            &files_panel,
            |this: &mut Self, _, event: &FilesEvent, cx| {
                let FilesEvent::InsertPath(path) = event;
                if let Some(chat) = &this.active_chat {
                    let edit = PluginEvent::ComposerInsert {
                        text: format!("{path} "),
                        replace_last: false,
                        space_before: true,
                    };
                    chat.update(cx, |chat, cx| chat.apply_plugin_edit(&edit, cx));
                    this.focus_active_chat = true;
                    cx.notify();
                }
            },
        )
        .detach();
        // Changes made in an editor show up when coming back to the app.
        cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            if window.is_window_active() {
                this.refresh_visible_panels(cx);
                if let Some(store) = crate::wallpaper::WallpaperStore::try_global(cx) {
                    store.update(cx, |wp, cx| wp.refresh_folders(false, cx));
                }
            }
        })
        .detach();
        let wallpaper_store = crate::wallpaper::WallpaperStore::global(cx);
        wallpaper_store.update(cx, |wp, cx| wp.fit_window(window, cx));
        cx.observe_window_bounds(window, |_, window, cx| {
            crate::wallpaper::WallpaperStore::global(cx)
                .update(cx, |wp, cx| wp.fit_window(window, cx));
        })
        .detach();
        // 调光和缩略图只影响根视图。主题变化由 settings::apply_theme 更新所有视图。
        let wallpaper_subscription = cx.observe(&wallpaper_store, |_, _, cx| cx.notify());
        let toast = crate::ui::toast::init(cx);
        let media = crate::ui::media::init(cx);
        let lightbox = crate::ui::lightbox::init(cx);
        let ui_subscriptions = vec![
            cx.observe(&toast, |_, _, cx| cx.notify()),
            cx.observe(&media, |_, _, cx| cx.notify()),
            cx.observe(&lightbox, |_, _, cx| cx.notify()),
        ];
        let state_save = crate::storage::PendingSave::default();
        let final_save = state_save.clone();
        cx.on_app_quit(move |this, cx| {
            this.shutdown_open_chats(cx);
            if let Err(error) = final_save.flush() {
                eprintln!("iqpi: saving workspace failed: {error}");
            }
            async {}
        })
        .detach();
        let mut this = Self {
            workspaces: Vec::new(),
            active_chat: None,
            last_notified_chat: None,
            setups: HashMap::new(),
            known_versions: pi_monitor::load_versions(state_path.as_deref()),
            last_project: None,
            notice: None,
            opening_session: None,
            state_path,
            pending_open: None,
            focus_active_chat: false,
            title_bar_drag_pending: false,
            sidebar: sidebar::Sidebar::default(),
            selection: session_selection::Selection::default(),
            session_menu: None,
            confirming_delete: false,
            confirming_close: false,
            app_menu: None,
            app_menu_closed_at: None,
            renaming: None,
            renaming_sessions: HashSet::new(),
            command_held: false,
            settings_page: None,
            settings_section: Section::default(),
            providers: None,
            pending_login: None,
            search: None,
            switcher: None,
            search_open: false,
            pending_reveal: None,
            docks,
            diff_panel,
            files_panel,
            panel_menu: None,
            project_menu: None,
            resizing_dock: None,
            panels_follow: None,
            tab_order: Vec::new(),

            update_popover: None,
            update_popover_closed_at: None,
            pi_updating: None,
            #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
            installer: pi_install::Installer::default(),
            package_job: None,
            providers_setup: None,
            known_setups: Settings::get(cx).pi_setups.clone(),
            focus_handle: cx.focus_handle(),
            plugins,
            _plugin_subscriptions: plugin_subscriptions,
            _wallpaper_subscription: wallpaper_subscription,
            _ui_subscriptions: ui_subscriptions,
            _prompt_task: Task::ready(()),
            _open_task: Task::ready(()),
            wechat_boot_attempted: false,
            wechat_host: None,
            wechat_reconnect_attempts: 0,
            known_wechat_auto_connect: Settings::get(cx).wechat_auto_connect,
            _wechat_boot_task: Task::ready(()),
            _wechat_reconnect_task: Task::ready(()),
            _wechat_takeover_task: Task::ready(()),
            weixin_bridge_probe: crate::weixin_bridge::BridgeProbe::default(),
            weixin_bridge_busy: false,
            weixin_bridge_error: None,
            weixin_bridge_boot_started: false,
            known_wechat_bridge_mode: Settings::get(cx).wechat_bridge_mode,
            _weixin_bridge_poll_task: Task::ready(()),
            _weixin_bridge_action_task: Task::ready(()),
            reloading: HashSet::new(),
            state_save,
            _save_task: Task::ready(()),
            animation: AnimationTicker::default(),
        };

        // The state file is tiny; reading it before the first frame avoids an
        // empty flash. Project folders are not touched here: they may need a
        // macOS permission prompt, which must not block startup.
        for (path, expanded) in this
            .state_path
            .as_deref()
            .map(load_state)
            .unwrap_or_default()
        {
            this.workspaces.push(WorkspaceEntry::new(path, expanded));
        }
        this.sidebar = sidebar::Sidebar::load(this.state_path.as_deref());
        this.schedule_wake(cx);
        this.start_hibernation_sweep(cx);
        if let Some(path) = initial_workspace {
            this.add_workspace(path.clone(), cx);
            this.pending_open = Some((path, None));
            this.save(cx);
        }
        this.publish_projects(cx);
        let expanded: Vec<PathBuf> = this
            .workspaces
            .iter()
            .filter(|entry| entry.expanded)
            .map(|entry| entry.path.clone())
            .collect();
        for path in expanded {
            this.load_sessions(&path, cx);
        }
        this.check_installation(cx);
        this.start_weixin_bridge_monitor(cx);
        let updated_from =
            AutoUpdater::global(cx).update(cx, |updater, _| updater.take_updated_from());
        if let Some(previous) = updated_from {
            this.notice = Some((
                t!(
                    "hub-updated",
                    version = env!("CARGO_PKG_VERSION"),
                    previous = previous
                ),
                Color::Default,
            ));
        }
        this
    }

    fn restart_to_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm_restart_to_update(window, cx);
    }

    fn open_chats(&self) -> Vec<Entity<ChatView>> {
        self.workspaces
            .iter()
            .flat_map(|entry| entry.chats.iter().map(|chat| chat.view.clone()))
            .collect()
    }

    /// 退出前同步关闭所有活跃 Pi 子进程写端并等待收尾，避免外部通道扩展（如微信）残留 `.mutex` 死锁或孤儿进程。
    pub(in crate::hub) fn shutdown_open_chats(&mut self, cx: &mut Context<Self>) {
        let processes: Vec<_> = self
            .open_chats()
            .into_iter()
            .filter_map(|chat| chat.update(cx, |view, _| view.take_process_for_shutdown()))
            .collect();
        crate::jsonl::JsonlProcess::shutdown_all(processes, std::time::Duration::from_secs(8));
    }

    /// 隐藏到 Windows 系统托盘并安全收缩后台缓存与物理工作集，不影响微信保活与前台响应速度。
    #[cfg(target_os = "windows")]
    pub fn hide_to_tray(&mut self, window: &Window, cx: &mut Context<Self>) {
        crate::platform::hide_window(window);
        let active = self.active_chat.as_ref();
        for chat in self.open_chats() {
            if Some(&chat) != active {
                chat.update(cx, |view, _| view.trim_inactive_caches());
            }
        }
        crate::ui::media::trim_background(cx);
        crate::highlight::clear_cache();
        crate::platform::trim_working_set();
    }

    // The pi of each setup.

    /// `pi_setups` was edited, in Settings or in the file. Checks the pi of
    /// the setups that changed and moves the affected projects over: open
    /// sessions restart, unless pi is working in one of them.
    fn setups_changed(&mut self, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.known_setups, Settings::get(cx).pi_setups.clone());
        let new = self.known_setups.clone();
        let launch_in = |setups: &[PiSetup], key: &SetupKey| {
            setups::named(setups, key).map(|setup| setup.launch.clone())
        };

        // Setups that are new or run pi differently get checked; those
        // that are gone are forgotten.
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(new.iter().map(|setup| Some(setup.name.clone())));
        self.setups.retain(|key, _| keys.contains(key));
        self.known_versions.retain(|key, _| keys.contains(key));
        for key in &keys {
            if !self.setups.contains_key(key) || launch_in(&old, key) != launch_in(&new, key) {
                self.check_setup(key.clone(), cx);
            }
        }
        // The providers are those of one agent directory: list them again
        // when it changed, but leave a login in progress alone otherwise.
        let providers_changed = !keys.contains(&self.providers_setup)
            || launch_in(&old, &self.providers_setup) != launch_in(&new, &self.providers_setup);
        if !keys.contains(&self.providers_setup) {
            self.providers_setup = None;
        }
        if providers_changed {
            self.providers = None;
            if self.showing_settings() && self.settings_section == Section::Models {
                self.ensure_providers(cx);
            }
        }

        // A project runs differently when it moved to another setup or its
        // setup changed.
        let runs = |setups: &[PiSetup], project: &Path| {
            setups::of_project(setups, project)
                .map(|setup| (setup.name.clone(), setup.launch.clone()))
        };
        let mut moved = Vec::new();
        let mut busy = Vec::new();
        for entry in &self.workspaces {
            if runs(&old, &entry.path) == runs(&new, &entry.path) || entry.chats.is_empty() {
                continue;
            }
            if entry.has_running_chat(cx) {
                busy.push(entry.name.to_string());
            } else {
                moved.push(entry.path.clone());
            }
        }
        if !moved.is_empty() {
            // The notice about busy projects stays.
            self.restart_projects(moved, busy.is_empty(), cx);
        }
        if !busy.is_empty() {
            self.notice = Some((
                t!("setups-reload-to-apply", projects = busy.join(", ")),
                Color::Warning,
            ));
        }
        // Sessions are listed from the folders of every setup.
        let listed: Vec<PathBuf> = self
            .workspaces
            .iter()
            .filter(|entry| entry.sessions_state != SessionsState::NotLoaded)
            .map(|entry| entry.path.clone())
            .collect();
        for path in listed {
            self.load_sessions(&path, cx);
        }
        cx.notify();
    }

    /// The setup `project` runs on: its name, or `None` for the default one.
    fn setup_key(&self, project: &Path, cx: &App) -> SetupKey {
        Settings::get(cx).setup_key(project)
    }

    /// The project in view: the one of the session in the main area, else
    /// the one that was used last.
    fn viewed_project(&self, cx: &App) -> Option<PathBuf> {
        self.active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf())
            .or_else(|| self.last_project.clone())
    }

    /// The setup the footer, the setup screen and the update buttons are
    /// about: that of the project in view.
    fn viewed_setup(&self, cx: &App) -> SetupKey {
        self.viewed_project(cx)
            .and_then(|project| self.setup_key(&project, cx))
    }

    fn installation_of(&self, key: &SetupKey) -> &InstallationState {
        self.setups
            .get(key)
            .map_or(&CHECKING, |setup| &setup.installation)
    }

    /// The pi of the setup in view.
    fn installation(&self, cx: &App) -> &InstallationState {
        self.installation_of(&self.viewed_setup(cx))
    }

    /// The updates found for the setup in view.
    fn pi_updates(&self, cx: &App) -> &pi_updates::Updates {
        static EMPTY: std::sync::LazyLock<pi_updates::Updates> =
            std::sync::LazyLock::new(Default::default);
        self.setups
            .get(&self.viewed_setup(cx))
            .map_or(&EMPTY, |setup| &setup.updates)
    }

    fn set_installation(
        &mut self,
        key: &SetupKey,
        state: InstallationState,
        cx: &mut Context<Self>,
    ) {
        if let InstallationState::Ready(installation) = &state {
            self.remember_version(key, installation.version, cx);
        }
        let setup = self
            .setups
            .entry(key.clone())
            .or_insert_with(SetupState::new);
        if !matches!((&setup.installation, &state),
            (InstallationState::Ready(a), InstallationState::Ready(b)) if a == b)
        {
            setup._updates_task = Task::ready(());
            setup.updates = pi_updates::Updates::default();
            setup.monitor = pi_monitor::Monitor::default();
            setup.profile = pi_profile::Home::default();
        }
        setup.installation = state;
        // The app only updates itself to a release that supports every pi
        // in use, so the updater hears about the oldest one.
        let in_use = self.setups_in_use(cx);
        let oldest = self
            .setups
            .iter()
            .filter(|(key, _)| in_use.contains(key))
            .filter_map(|(_, setup)| match &setup.installation {
                InstallationState::Ready(installation) => Some(installation.version),
                _ => None,
            })
            .min();
        if let Some(version) = oldest {
            let remind = Settings::get(cx).pi_update_reminders;
            AutoUpdater::global(cx).update(cx, |updater, cx| {
                updater.set_pi_version(version);
                if remind {
                    updater.check_if_due(cx);
                }
            });
        }
    }

    /// The setups that projects run on; the default one when there is no
    /// project yet.
    fn setups_in_use(&self, cx: &App) -> Vec<SetupKey> {
        let mut keys: Vec<SetupKey> = Vec::new();
        for entry in &self.workspaces {
            let key = self.setup_key(&entry.path, cx);
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        if keys.is_empty() {
            keys.push(None);
        }
        keys
    }

    fn toggle_details(&mut self, _: &ToggleDetails, _: &mut Window, cx: &mut Context<Self>) {
        let expanded = !cx.global::<DetailsExpanded>().expanded;
        cx.set_global(DetailsExpanded { expanded });
        self.save(cx);
        cx.notify();
    }

    fn on_plugin_event(
        &mut self,
        _: Entity<PluginRegistry>,
        event: &PluginEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            PluginEvent::Notify { message, color } => {
                self.notice = Some((message.clone(), *color));
                cx.notify();
            }
            PluginEvent::Request(request) => self.handle_plugin_request(request.clone(), cx),
            PluginEvent::ComposerInsert { .. } | PluginEvent::ComposerSetText(_) => {
                match &self.active_chat {
                    Some(chat) => chat.update(cx, |chat, cx| chat.apply_plugin_edit(event, cx)),
                    None => {
                        self.notice =
                            Some((t!("hub-plugin-needs-session").to_string(), Color::Warning));
                        cx.notify();
                    }
                }
            }
        }
    }

    fn run_plugin_command(
        &mut self,
        action: &RunPluginCommand,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let context = match &self.active_chat {
            Some(chat) => {
                let chat = chat.read(cx);
                CommandContext {
                    workspace: Some(chat.workspace().to_path_buf()),
                    session: chat.session_file().map(Path::to_path_buf),
                }
            }
            None => CommandContext::default(),
        };
        self.plugins.update(cx, |registry, cx| {
            registry.run_command(&action.command, context, cx)
        });
    }

    /// Checks the pi of every setup: the default one and those of
    /// `pi_setups`. A setup that is gone from the settings is forgotten.
    fn check_installation(&mut self, cx: &mut Context<Self>) {
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(
            Settings::get(cx)
                .pi_setups
                .iter()
                .map(|setup| Some(setup.name.clone())),
        );
        self.setups.retain(|key, _| keys.contains(key));
        for key in keys {
            self.check_setup(key, cx);
        }
    }

    /// Finds the pi of one setup and reads its version.
    fn check_setup(&mut self, key: SetupKey, cx: &mut Context<Self>) {
        let launch = Settings::get(cx).launch(&key);
        let check = cx.background_spawn(async move { pi::check_installation(&launch) });
        // Sessions start once plugins are known, so pi gets their extensions.
        // Reading a plugin folder can wait on a macOS permission prompt; do
        // not hold the sessions for that.
        let plugins_loaded = self.plugins.read(cx).loaded();
        let patience = cx.background_executor().timer(PLUGIN_LOAD_PATIENCE);
        let task = cx.spawn({
            let key = key.clone();
            async move |this, cx| {
                let result = check.await;
                futures::future::select(Box::pin(plugins_loaded), Box::pin(patience)).await;
                this.update(cx, |this, cx| {
                    match result {
                        Ok(installation) => {
                            eprintln!(
                                "iqpi: using pi {} from {}{}",
                                installation.version,
                                installation.executable.display(),
                                key.as_ref()
                                    .map(|name| format!(" for the setup {name}"))
                                    .unwrap_or_default()
                            );
                            this.set_installation(
                                &key,
                                InstallationState::Ready(installation.clone()),
                                cx,
                            );
                            this.activate_updated_pi(&key, &installation, cx);
                            this.check_pi_updates(&key, cx);
                            // Settings asked this pi for its providers too early.
                            if this.providers_setup == key && this.providers.is_some() {
                                this.refresh_providers(cx);
                            }
                            // What was waiting for this pi to be known.
                            let waiting = this
                                .pending_open
                                .as_ref()
                                .is_some_and(|(path, _)| this.setup_key(path, cx) == key);
                            if waiting {
                                match this.pending_open.take() {
                                    Some((path, Some(session))) => {
                                        this.open_session(&path, session, cx)
                                    }
                                    Some((path, None)) => this.start_chat(&path, None, cx),
                                    None => {}
                                }
                            }
                            if this.viewed_setup(cx) == key {
                                this.poll_visible_profile(cx);
                            }
                            this.maybe_autostart_wechat(&key, cx);
                        }
                        Err(error) => {
                            eprintln!("iqpi: {error}");
                            this.set_installation(&key, InstallationState::Failed(error), cx);
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
        });
        let setup = self.setups.entry(key).or_insert_with(SetupState::new);
        setup._updates_task = Task::ready(());
        setup.updates = pi_updates::Updates::default();
        setup.monitor = pi_monitor::Monitor::default();
        setup.installation = InstallationState::Checking;
        setup._check_task = task;
        cx.notify();
    }

    fn entry_mut(&mut self, workspace: &Path) -> Option<&mut WorkspaceEntry> {
        self.workspaces
            .iter_mut()
            .find(|entry| entry.path == workspace)
    }

    /// Handles a `pi-gpui://open` link (see `open_url.rs`): adds the project
    /// and opens the session, or a new one when the link names none.
    pub fn open_url(&mut self, url: &str, cx: &mut Context<Self>) {
        let request = crate::open_url::parse(url);
        let Some(workspace) = request
            .as_ref()
            .and_then(|request| platform::canonical(Path::new(&request.workspace)).ok())
            .filter(|path| path.is_dir())
        else {
            self.notice = Some((t!("hub-link-no-project", url = url), Color::Warning));
            cx.notify();
            return;
        };
        let session = request
            .and_then(|request| request.session)
            .map(PathBuf::from)
            .filter(|path| path.is_file());
        self.add_workspace(workspace.clone(), cx);
        self.save(cx);
        let key = self.setup_key(&workspace, cx);
        if matches!(self.installation_of(&key), InstallationState::Checking) {
            self.pending_open = Some((workspace, session));
            cx.notify();
            return;
        }
        match session {
            Some(session) => self.open_session(&workspace, session, cx),
            None => self.start_chat(&workspace, None, cx),
        }
    }

    fn add_workspace(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let path = platform::canonical(&path).unwrap_or(path);
        if let Some(entry) = self.entry_mut(&path) {
            entry.expanded = true;
        } else {
            self.workspaces
                .push(WorkspaceEntry::new(path.clone(), true));
        }
        self.load_sessions(&path, cx);
    }

    fn prompt_add_workspace(&mut self, _: &AddWorkspace, _: &mut Window, cx: &mut Context<Self>) {
        // On macOS our own picker reuses one panel; gpui's builds a new one each
        // time and blocks the main thread while doing it.
        #[cfg(target_os = "macos")]
        let picker = platform::pick_folders(t!("hub-add"));
        #[cfg(not(target_os = "macos"))]
        let picker = {
            let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
                files: false,
                directories: true,
                multiple: true,
                prompt: Some(t!("hub-add").into()),
            });
            async move {
                match paths.await {
                    Ok(Ok(paths)) => Ok(paths),
                    Ok(Err(error)) => Err(error.to_string()),
                    Err(_) => Ok(None),
                }
            }
        };
        self._prompt_task = cx.spawn(async move |this, cx| {
            let selection = picker.await;
            this.update(cx, |this, cx| {
                match selection {
                    Ok(Some(paths)) => {
                        for path in paths {
                            this.add_workspace(path, cx);
                        }
                        this.save(cx);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        this.notice =
                            Some((t!("hub-picker-failed", error = error), Color::Warning));
                    }
                }
                cx.notify();
            })
            .ok();
        });
    }

    fn remove_workspace(&mut self, workspace: &Path, cx: &mut Context<Self>) {
        let Some(index) = self
            .workspaces
            .iter()
            .position(|entry| entry.path == workspace)
        else {
            return;
        };
        if self.workspaces[index].has_running_chat(cx) {
            self.notice = Some((
                t!(
                    "hub-project-still-running",
                    project = self.workspaces[index].name
                ),
                Color::Warning,
            ));
            cx.notify();
            return;
        }
        // Dropping the chats closes their pi processes. Session files stay untouched.
        let removed = self.workspaces.remove(index);
        self.selection.clear();
        for chat in &removed.chats {
            let id = chat.view.entity_id();
            self.tab_order.retain(|tab| *tab != id);
            if self
                .last_notified_chat
                .as_ref()
                .is_some_and(|weak| weak.entity_id() == id)
            {
                self.last_notified_chat = None;
            }
            if self
                .wechat_host
                .as_ref()
                .is_some_and(|weak| weak.entity_id() == id)
            {
                self.wechat_host = None;
                self._wechat_reconnect_task = Task::ready(());
            }
            let handle = chat.view.read(cx).handle().to_string();
            self.plugins
                .update(cx, |registry, cx| registry.session_closed(&handle, cx));
        }
        if let Some(active) = &self.active_chat
            && removed.chats.iter().any(|chat| chat.view == *active)
        {
            self.active_chat = None;
        }
        self.save(cx);
        cx.notify();
    }

    /// Moves a project to `target`'s place in the sidebar, like Zed does for
    /// dragged worktrees.
    fn move_workspace(&mut self, workspace: &Path, target: usize, cx: &mut Context<Self>) {
        let Some(from) = self
            .workspaces
            .iter()
            .position(|entry| entry.path == workspace)
        else {
            return;
        };
        let target = target.min(self.workspaces.len() - 1);
        if from == target {
            return;
        }
        let entry = self.workspaces.remove(from);
        self.workspaces.insert(target, entry);
        self.save(cx);
        cx.notify();
    }

    fn toggle_workspace(&mut self, workspace: &Path, cx: &mut Context<Self>) {
        self.selection.clear();
        let Some(entry) = self.entry_mut(workspace) else {
            return;
        };
        entry.expanded = !entry.expanded;
        let needs_load = entry.expanded && entry.sessions_state == SessionsState::NotLoaded;
        if needs_load {
            self.load_sessions(workspace, cx);
        }
        self.save(cx);
        cx.notify();
    }

    fn load_sessions(&mut self, workspace: &Path, cx: &mut Context<Self>) {
        let path = workspace.to_path_buf();
        let Some(entry) = self.workspaces.iter().find(|e| e.path == path) else {
            return;
        };
        let previous = entry.sessions.clone();
        let keep = self.sidebar.keep_visible();
        let limit = entry.limit;
        let listing = cx.background_spawn({
            let path = path.clone();
            async move { sessions::sidebar_sessions(&path, limit, &keep, previous) }
        });
        let task = cx.spawn(async move |this, cx| {
            let (summaries, more) = listing.await;
            this.update(cx, |this, cx| {
                if let Some(entry) = this.entry_mut(&path) {
                    entry.sessions = summaries;
                    entry.more = more;
                    entry.sessions_state = SessionsState::Loaded;
                    entry.refreshing = false;
                    cx.notify();
                }
            })
            .ok();
        });
        if let Some(entry) = self.entry_mut(workspace) {
            if entry.sessions_state == SessionsState::NotLoaded {
                entry.sessions_state = SessionsState::Loading;
            }
            entry.refreshing = true;
            // Replacing the task cancels an older, possibly stale listing.
            entry._load_task = task;
        }
    }

    fn new_chat(&mut self, _: &NewChat, window: &mut Window, cx: &mut Context<Self>) {
        let workspace = self
            .viewed_project(cx)
            .filter(|path| self.workspaces.iter().any(|entry| &entry.path == path))
            .or_else(|| self.workspaces.first().map(|entry| entry.path.clone()));
        match workspace {
            Some(workspace) => self.start_chat(&workspace, None, cx),
            None => self.prompt_add_workspace(&AddWorkspace, window, cx),
        }
    }

    /// Activates an already open chat for `session`, otherwise starts pi on it
    /// unless pi-gui currently holds the session.
    fn open_session(&mut self, workspace: &Path, session: PathBuf, cx: &mut Context<Self>) {
        if crate::weixin_bridge::is_bridge_session_path(&session) {
            self.open_or_focus_weixin_mirror(true, cx);
            return;
        }
        self.open_and_attach(workspace, session, Vec::new(), cx)
    }

    fn open_and_attach(
        &mut self,
        workspace: &Path,
        session: PathBuf,
        paths: Vec<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if crate::weixin_bridge::is_bridge_session_path(&session) {
            self.open_or_focus_weixin_mirror(true, cx);
            if let Some(view) = self
                .open_chats()
                .into_iter()
                .find(|chat| chat.read(cx).is_weixin_bridge_tab())
            {
                self.attach_to_session(&view, paths, cx);
            }
            return;
        }
        if self.sidebar.archived(&session) {
            self.notice = Some((t!("sidebar-restore-first"), Color::Warning));
            cx.notify();
            return;
        }
        let existing = self.entry_mut(workspace).and_then(|entry| {
            entry
                .chats
                .iter()
                .find(|chat| chat.view.read(cx).session_file() == Some(session.as_path()))
                .map(|chat| chat.view.clone())
        });
        if let Some(view) = existing {
            self.activate(view.clone(), cx);
            self.attach_to_session(&view, paths, cx);
            return;
        }

        self.opening_session = Some(session.clone());
        cx.notify();
        let workspace = workspace.to_path_buf();
        let lease = cx.background_spawn({
            let session = session.clone();
            async move { sessions::foreign_lease_holder(&session) }
        });
        self._open_task = cx.spawn(async move |this, cx| {
            let holder = lease.await;
            this.update(cx, |this, cx| {
                this.opening_session = None;
                match holder {
                    Some(holder) => {
                        this.notice =
                            Some((t!("hub-open-elsewhere", holder = holder), Color::Warning));
                        cx.notify();
                    }
                    None if this.sidebar.archived(&session) => {
                        this.notice = Some((t!("sidebar-restore-first"), Color::Warning));
                        cx.notify();
                    }
                    None => {
                        if let Some(view) =
                            this.start_chat_with(&workspace, Some(session), true, cx)
                        {
                            this.attach_to_session(&view, paths, cx);
                        }
                    }
                }
            })
            .ok();
        });
    }

    fn attach_to_session(
        &mut self,
        view: &Entity<ChatView>,
        paths: Vec<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if !paths.is_empty() && !view.update(cx, |chat, cx| chat.attach_paths(paths, cx)) {
            self.notice = Some((t!("sidebar-attach-busy"), Color::Warning));
            cx.notify();
        }
    }

    fn start_chat(&mut self, workspace: &Path, session: Option<PathBuf>, cx: &mut Context<Self>) {
        self.start_chat_with(workspace, session, true, cx);
    }

    /// Starts pi on a session; `activate` shows it in the main area.
    fn start_chat_with(
        &mut self,
        workspace: &Path,
        session: Option<PathBuf>,
        activate: bool,
        cx: &mut Context<Self>,
    ) -> Option<Entity<ChatView>> {
        if let Some(file) = session.as_deref() {
            if self.sidebar.archived(file) {
                return None;
            }
            if let Some(view) = self
                .entry_mut(workspace)?
                .chats
                .iter()
                .find(|chat| chat.view.read(cx).session_file() == Some(file))
                .map(|chat| chat.view.clone())
            {
                if activate {
                    self.activate(view.clone(), cx);
                }
                return Some(view);
            }
        }
        // The main area shows what is wrong with this project's pi, if
        // anything is.
        self.last_project = Some(workspace.to_path_buf());
        let key = self.setup_key(workspace, cx);
        let installation = match self.installation_of(&key) {
            InstallationState::Ready(installation) => installation.clone(),
            InstallationState::Checking => {
                self.notice = Some((t!("hub-pi-being-checked"), Color::Warning));
                cx.notify();
                return None;
            }
            InstallationState::Failed(_) => {
                if activate {
                    // A session of a project on another setup may be in
                    // view; the steps are about this project's pi.
                    self.active_chat = None;
                    self.close_settings(cx);
                    self.search_open = false;
                }
                self.notice = Some((t!("hub-pi-not-ready-steps"), Color::Warning));
                cx.notify();
                return None;
            }
        };
        let workspace_path = workspace.to_path_buf();
        let plugins = self.plugins.clone();
        let reveal = self
            .pending_reveal
            .take_if(|(file, _)| session.as_deref() == Some(file.as_path()))
            .map(|(_, line)| line);
        let view = cx.new(|cx| ChatView::new(workspace_path, session, installation, plugins, cx));
        if let Some(line) = reveal {
            view.update(cx, |view, cx| view.reveal_line(line, cx));
        }
        let subscription = cx.subscribe(&view, Self::on_chat_event);
        let entry = self.entry_mut(workspace)?;
        entry.expanded = true;
        entry.chats.push(OpenChat {
            view: view.clone(),
            group_draft: None,
            last_active: std::time::Instant::now(),
            was_working: false,
            notified_waiting: false,
            _subscription: subscription,
        });
        self.report_session_state(&view, cx);
        if activate {
            self.activate(view.clone(), cx);
        } else {
            cx.notify();
        }
        Some(view)
    }

    /// Tells plugins that follow this session about its new summary.
    fn report_session_state(&mut self, chat: &Entity<ChatView>, cx: &mut Context<Self>) {
        let handle = chat.read(cx).handle().to_string();
        if !self.plugins.read(cx).wants_session_events(&handle) {
            return;
        }
        let info = self.session_info(chat, cx);
        self.plugins
            .update(cx, |registry, cx| registry.session_state(&handle, info, cx));
    }

    fn session_info(&self, chat: &Entity<ChatView>, cx: &App) -> Value {
        let mut info = chat.read(cx).info();
        info["active"] = json!(self.active_chat.as_ref() == Some(chat));
        info
    }

    fn chat_by_handle(&self, handle: &str, cx: &App) -> Option<Entity<ChatView>> {
        self.workspaces
            .iter()
            .flat_map(|entry| entry.chats.iter())
            .find(|chat| chat.view.read(cx).handle() == handle)
            .map(|chat| chat.view.clone())
    }

    /// `sessions.*` requests from plugins with the `sessions` permission.
    fn handle_plugin_request(&mut self, request: PluginRequest, cx: &mut Context<Self>) {
        let PluginRequest {
            reply,
            method,
            params,
        } = request;
        let plugins = self.plugins.clone();
        match method.as_str() {
            "sessions.list" => self.list_sessions_for_plugin(&params, reply, cx),
            "sessions.open" => self.open_session_for_plugin(&params, reply, cx),
            "sessions.rename" => self.rename_session_for_plugin(&params, reply, cx),
            "app.checkUpdates" => self.check_updates_for_plugin(reply, cx),
            "app.restart" => self.restart_app_for_plugin(&params, reply, cx),
            _ if method.starts_with("app.") => {
                reply.finish(&plugins, Err(format!("unknown method {method}")), cx)
            }
            _ => {
                let handle = params["session"].as_str().unwrap_or_default();
                let Some(chat) = self.chat_by_handle(handle, cx) else {
                    let error = format!("no open session \"{handle}\"; see sessions.list");
                    reply.finish(&plugins, Err(error), cx);
                    return;
                };
                match method.as_str() {
                    "sessions.get" => {
                        let info = self.session_info(&chat, cx);
                        reply.finish(&plugins, Ok(info), cx);
                    }
                    "sessions.focus" => {
                        self.activate(chat.clone(), cx);
                        let info = self.session_info(&chat, cx);
                        reply.finish(&plugins, Ok(info), cx);
                    }
                    "sessions.prompt" => {
                        if chat.read(cx).is_external_mirror() {
                            reply.finish(
                                &plugins,
                                Err("cannot send a prompt to a read-only external WeChat bridge session"
                                    .into()),
                                cx,
                            );
                        } else {
                            chat.update(cx, |chat, cx| chat.plugin_prompt(&params, reply, cx))
                        }
                    }
                    "sessions.abort" => chat.update(cx, |chat, cx| chat.plugin_abort(reply, cx)),
                    "sessions.answer" => {
                        chat.update(cx, |chat, cx| chat.plugin_answer(&params, reply, cx))
                    }
                    "sessions.rpc" => {
                        chat.update(cx, |chat, cx| chat.plugin_rpc(&params, reply, cx))
                    }
                    "sessions.reload" => self.reload_session_for_plugin(chat, &params, reply, cx),
                    _ => reply.finish(&plugins, Err(format!("unknown method {method}")), cx),
                }
            }
        }
    }

    /// `sessions.rename`: an open session (by id or file) through its pi, a
    /// closed one through a short-lived pi, like renaming in the sidebar.
    fn rename_session_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let plugins = self.plugins.clone();
        let file = params["file"]
            .as_str()
            .filter(|file| !file.is_empty())
            .map(PathBuf::from);
        let target_chat = params["session"]
            .as_str()
            .filter(|handle| !handle.is_empty())
            .and_then(|handle| self.chat_by_handle(handle, cx));
        let mirror_target = file
            .as_deref()
            .is_some_and(crate::weixin_bridge::is_bridge_session_path)
            || target_chat
                .as_ref()
                .is_some_and(|chat| chat.read(cx).is_weixin_bridge_tab())
            || file.as_deref().is_some_and(|file| {
                self.open_chats().into_iter().any(|chat| {
                    let chat = chat.read(cx);
                    chat.is_weixin_bridge_tab() && chat.session_file() == Some(file)
                })
            });
        if mirror_target {
            reply.finish(
                &plugins,
                Err("cannot rename a read-only external WeChat bridge session".into()),
                cx,
            );
            return;
        }
        let name = params["name"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        if name.is_empty() {
            reply.finish(&plugins, Err("name is empty".into()), cx);
            return;
        }
        let open = match (params["session"].as_str(), &file) {
            (Some(handle), _) if !handle.is_empty() => match target_chat.clone() {
                Some(chat) => Some(chat),
                None => {
                    let error = format!("no open session \"{handle}\"; see sessions.list");
                    reply.finish(&plugins, Err(error), cx);
                    return;
                }
            },
            (_, Some(file)) => self
                .open_chats()
                .into_iter()
                .find(|chat| chat.read(cx).session_file() == Some(file.as_path())),
            _ => {
                reply.finish(&plugins, Err("give a session id or a file".into()), cx);
                return;
            }
        };
        if let Some(chat) = open {
            let command = json!({ "type": "set_session_name", "name": name });
            chat.update(cx, |chat, cx| {
                chat.plugin_rpc(&json!({ "command": command }), reply, cx)
            });
            return;
        }
        let Some(file) = file.filter(|file| file.is_file()) else {
            reply.finish(&plugins, Err("no such session file".into()), cx);
            return;
        };
        // The project whose session folder holds the file.
        let workspace = params["workspace"].as_str().map(PathBuf::from).or_else(|| {
            let folder = file.parent()?;
            self.workspaces
                .iter()
                .find(|entry| {
                    sessions::session_directories(&entry.path)
                        .iter()
                        .any(|directory| directory == folder)
                })
                .map(|entry| entry.path.clone())
        });
        let Some(workspace) = workspace else {
            reply.finish(
                &plugins,
                Err("give the session's project as workspace".into()),
                cx,
            );
            return;
        };
        let key = self.setup_key(&workspace, cx);
        let InstallationState::Ready(installation) = self.installation_of(&key) else {
            reply.finish(&plugins, Err("pi is not ready yet".into()), cx);
            return;
        };
        let installation = installation.clone();
        self.renaming_sessions.insert(file.clone());
        cx.notify();
        let task = cx.background_spawn({
            let file = file.clone();
            let workspace = workspace.clone();
            async move {
                if let Some(holder) = sessions::foreign_lease_holder(&file) {
                    return Err(format!("the session is open in {holder}"));
                }
                pi::rename_session(installation, workspace, file, name).await
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.renaming_sessions.remove(&file);
                this.load_sessions(&workspace, cx);
                reply.finish(&this.plugins, result.map(|()| json!({})), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 向插件分别报告外壳发布源、当前 Pi 和扩展的检查结果。
    fn check_updates_for_plugin(&mut self, reply: PluginReply, cx: &mut Context<Self>) {
        let key = self.viewed_setup(cx);
        let installation = match self.installation_of(&key) {
            InstallationState::Ready(installation) => Some(installation.clone()),
            _ => None,
        };
        let pi_version = installation
            .as_ref()
            .map(|installation| installation.version);
        let checked = installation.clone();
        let pi_check = cx.background_spawn(async move {
            installation.map(|installation| pi_updates::check(&installation))
        });
        let updater = AutoUpdater::global(cx);
        let current = updater.read(cx).current_version();
        let app_check = updater.update(cx, |updater, cx| updater.check_and_wait(cx));
        cx.spawn(async move |this, cx| {
            let pi = pi_check.await;
            let status = app_check.await.unwrap_or(UpdateStatus::Idle);
            this.update(cx, |this, cx| {
                let mut app = json!({ "version": current.to_string() });
                match status {
                    UpdateStatus::Available(version) => {
                        app["status"] = json!("available");
                        app["available"] = json!(version.to_string());
                    }
                    UpdateStatus::Ready(version) => {
                        app["status"] = json!("ready");
                        app["available"] = json!(version.to_string());
                    }
                    UpdateStatus::Failed(error) => {
                        app["status"] = json!("failed");
                        app["error"] = json!(error);
                    }
                    UpdateStatus::Idle => app["status"] = json!("idle"),
                    UpdateStatus::UpToDate => app["status"] = json!("upToDate"),
                    _ => app["status"] = json!("checking"),
                }
                let mut result = json!({ "app": app });
                if let Some(updates) = pi {
                    result["pi"] = json!({
                        "version": pi_version.map(|version| version.to_string()),
                        "status": updates.pi.status(),
                        "source": updates.source,
                        "tested": pi_version.is_some_and(|v| pi::supports(v) && !pi::is_untested(v)),
                        "available": updates.pi.available().map(|version| version.to_string()),
                    });
                    if let pi_updates::CoreUpdate::Failed(reason) = &updates.pi {
                        result["pi"]["error"] = json!(reason);
                    }
                    result["packages"] = updates
                        .packages
                        .iter()
                        .map(|package| {
                            json!({
                                "source": package.source,
                                "name": package.name,
                                "current": package.current,
                                "available": package.latest,
                            })
                        })
                        .collect();
                    if let Some(setup) = this.setups.get_mut(&key)
                        && matches!(&setup.installation, InstallationState::Ready(current) if Some(current) == checked.as_ref())
                    {
                        setup.updates.packages = updates.packages;
                        if !matches!(setup.updates.pi, pi_updates::CoreUpdate::Checking)
                            && this.pi_updating.is_none() {
                            setup.monitor.checked();
                            setup.updates.source=updates.source;
                            setup.updates.pi = updates.pi;
                        }
                    }
                }
                reply.finish(&this.plugins, Ok(result), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `app.restart`: quits and starts the app again, applying a downloaded
    /// update. Answers first, so the plugin can report it.
    fn restart_app_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let running = self
            .open_chats()
            .iter()
            .filter(|chat| chat.read(cx).is_running())
            .count();
        if running > 0 && params["force"].as_bool() != Some(true) {
            let error = format!(
                "pi is working in {running} session(s); running work would stop. Pass force to restart anyway"
            );
            reply.finish(&self.plugins, Err(error), cx);
            return;
        }
        let updater = AutoUpdater::global(cx);
        let hub = cx.entity().downgrade();
        let update = match updater.read(cx).status() {
            UpdateStatus::Ready(version) => Some(version.to_string()),
            _ => None,
        };
        reply.finish(
            &self.plugins,
            Ok(json!({ "restarting": true, "update": update })),
            cx,
        );
        cx.spawn(async move |_, cx| {
            // Time for the answer to reach the plugin and its client.
            cx.background_executor()
                .timer(std::time::Duration::from_millis(800))
                .await;
            let _ = hub.update(cx, |this, cx| this.shutdown_open_chats(cx));
            updater.update(cx, |updater, cx| updater.restart(cx)).ok();
        })
        .detach();
    }

    /// Projects in the sidebar with their recent sessions, and the open ones.
    fn list_sessions_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let limit = params["limit"].as_u64().unwrap_or(20).clamp(1, 200) as usize;
        let projects: Vec<PathBuf> = self
            .workspaces
            .iter()
            .map(|entry| entry.path.clone())
            .collect();
        let listing = cx.background_spawn(async move {
            projects
                .into_iter()
                .map(|path| {
                    let sessions = sessions::list_sessions(&path, limit);
                    (path, sessions)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let listed = listing.await;
            this.update(cx, |this, cx| {
                let open: Vec<Entity<ChatView>> = this
                    .workspaces
                    .iter()
                    .flat_map(|entry| entry.chats.iter().map(|chat| chat.view.clone()))
                    .collect();
                let projects: Vec<Value> = listed
                    .iter()
                    .map(|(path, summaries)| {
                        let name = this
                            .workspaces
                            .iter()
                            .find(|entry| entry.path == *path)
                            .map(|entry| entry.name.to_string());
                        let sessions: Vec<Value> = summaries
                            .iter()
                            .map(|summary| {
                                let handle = open
                                    .iter()
                                    .find(|chat| {
                                        chat.read(cx).session_file() == Some(summary.path.as_path())
                                    })
                                    .map(|chat| chat.read(cx).handle().to_string());
                                json!({
                                    "file": summary.path,
                                    "title": summary.title,
                                    "modified": summary
                                        .modified
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|age| age.as_millis() as u64)
                                        .unwrap_or_default(),
                                    "hidden": this.sidebar.archived(&summary.path),
                                    "open": handle,
                                })
                            })
                            .collect();
                        json!({ "path": path, "name": name, "sessions": sessions })
                    })
                    .collect();
                let open: Vec<Value> = open
                    .iter()
                    .map(|chat| this.session_info(chat, cx))
                    .collect();
                let result = json!({ "projects": projects, "open": open });
                reply.finish(&this.plugins, Ok(result), cx);
            })
            .ok();
        })
        .detach();
    }

    /// Opens a session file (or a new session when `file` is absent) in a
    /// project, adding the project to the sidebar if needed.
    fn open_session_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let plugins = self.plugins.clone();
        let focus = params["focus"].as_bool().unwrap_or(false);
        let file = params["file"]
            .as_str()
            .filter(|file| !file.is_empty())
            .map(PathBuf::from);
        if let Some(file) = file.as_ref()
            && crate::weixin_bridge::is_bridge_session_path(file)
        {
            self.open_or_focus_weixin_mirror(focus, cx);
            let result = self
                .open_chats()
                .into_iter()
                .find(|chat| chat.read(cx).is_weixin_bridge_tab())
                .map(|chat| self.session_info(&chat, cx))
                .ok_or_else(|| "could not open the WeChat bridge mirror".to_string());
            reply.finish(&plugins, result, cx);
            return;
        }
        if file
            .as_ref()
            .is_some_and(|file| self.sidebar.archived(file))
        {
            reply.finish(
                &plugins,
                Err("restore the archived session before opening it".into()),
                cx,
            );
            return;
        }
        if let Some(file) = &file
            && let Some(chat) = self
                .workspaces
                .iter()
                .flat_map(|entry| entry.chats.iter())
                .find(|chat| chat.view.read(cx).session_file() == Some(file.as_path()))
                .map(|chat| chat.view.clone())
        {
            if focus {
                self.activate(chat.clone(), cx);
            }
            let info = self.session_info(&chat, cx);
            reply.finish(&plugins, Ok(info), cx);
            return;
        }
        let Some(workspace) = params["workspace"]
            .as_str()
            .and_then(|path| platform::canonical(Path::new(path)).ok())
            .filter(|path| path.is_dir())
        else {
            reply.finish(
                &plugins,
                Err("workspace: give the path of an existing project folder".into()),
                cx,
            );
            return;
        };
        if self.entry_mut(&workspace).is_none() {
            self.add_workspace(workspace.clone(), cx);
            self.save(cx);
        }
        let Some(file) = file else {
            let result = self
                .start_chat_with(&workspace, None, focus, cx)
                .map(|chat| self.session_info(&chat, cx))
                .ok_or_else(|| "pi is not ready yet".to_string());
            reply.finish(&plugins, result, cx);
            return;
        };
        if !file.is_file() {
            let error = format!("no session file {}", file.display());
            reply.finish(&plugins, Err(error), cx);
            return;
        }
        let lease = cx.background_spawn({
            let file = file.clone();
            async move { sessions::foreign_lease_holder(&file) }
        });
        cx.spawn(async move |this, cx| {
            let holder = lease.await;
            this.update(cx, |this, cx| {
                let result = match holder {
                    Some(holder) => Err(format!("the session is open in {holder}")),
                    None => this
                        .start_chat_with(&workspace, Some(file), focus, cx)
                        .map(|chat| this.session_info(&chat, cx))
                        .ok_or_else(|| "pi is not ready yet".to_string()),
                };
                reply.finish(&plugins, result, cx);
            })
            .ok();
        })
        .detach();
    }

    fn showing_settings(&self) -> bool {
        self.settings_page.is_some()
    }

    fn activate(&mut self, view: Entity<ChatView>, cx: &mut Context<Self>) {
        self.selection.clear();
        // 已经切到其他会话时，旧的占用检查不能再抢走焦点。
        if self.opening_session.take().is_some() {
            self._open_task = Task::ready(());
            self.pending_reveal = None;
        }
        if let Some(previous) = self.active_chat.clone()
            && previous != view
        {
            self.touch_chat(&previous);
            previous.update(cx, |chat, cx| chat.suspend_animation(cx));
            let previous = previous.read(cx);
            if previous.session_activity() == SessionActivity::Waiting
                && let Some(file) = previous.session_file()
                && self.sidebar.mark_waiting(file)
            {
                self.save(cx);
            }
        }
        self.close_settings(cx);
        self.search_open = false;
        self.touch_chat(&view);
        view.update(cx, |chat, cx| chat.wake(cx));
        self.mark_viewed(&view, cx);
        self.active_chat = Some(view);
        self.focus_active_chat = true;
        self.notice = None;
        cx.notify();
    }

    fn touch_chat(&mut self, view: &Entity<ChatView>) {
        let now = std::time::Instant::now();
        for entry in &mut self.workspaces {
            if let Some(chat) = entry.chats.iter_mut().find(|chat| &chat.view == view) {
                chat.last_active = now;
                return;
            }
        }
    }

    fn start_hibernation_sweep(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(60))
                    .await;
                let ok = this.update(cx, |this, cx| this.sweep_idle_chats(cx));
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn sweep_idle_chats(&mut self, cx: &mut Context<Self>) {
        let minutes = Settings::get(cx).idle_hibernate_minutes;
        if minutes == 0 {
            return;
        }
        let threshold = std::time::Duration::from_secs(minutes * 60);
        let active = self.active_chat.clone();
        let mut changed = false;
        for entry in &self.workspaces {
            for chat in &entry.chats {
                if Some(&chat.view) == active.as_ref() {
                    continue;
                }
                if chat.last_active.elapsed() >= threshold && chat.view.read(cx).can_hibernate() {
                    changed |= chat.view.update(cx, |view, _| view.hibernate());
                }
            }
        }
        if changed {
            cx.notify();
        }
    }

    fn on_chat_event(&mut self, chat: Entity<ChatView>, event: &ChatEvent, cx: &mut Context<Self>) {
        match event {
            ChatEvent::Changed | ChatEvent::Submitted => {
                self.sync_wechat_host(&chat, cx);
                self.update_sidebar(&chat, event, cx);
                self.resume_updated_chat(&chat, cx);
                self.report_session_state(&chat, cx);
                let activity = chat.read(cx).session_activity();
                let mut should_notify_waiting = false;
                if let Some(open) = self
                    .workspaces
                    .iter_mut()
                    .flat_map(|entry| entry.chats.iter_mut())
                    .find(|open| open.view == chat)
                {
                    if matches!(activity, SessionActivity::Working)
                        || matches!(event, ChatEvent::Submitted)
                    {
                        open.was_working = true;
                        open.notified_waiting = false;
                    } else if matches!(activity, SessionActivity::Waiting) {
                        if !open.notified_waiting {
                            open.notified_waiting = true;
                            should_notify_waiting = true;
                        }
                    } else {
                        open.notified_waiting = false;
                    }
                }
                if should_notify_waiting
                    && Settings::get(cx).background_notifications
                    && !platform::is_main_window_foreground()
                {
                    let title = self.session_display_title(&chat, cx);
                    platform::notify_background(
                        &t!("notify-waiting-title"),
                        &t!("notify-waiting-body", title = title),
                        true,
                    );
                    self.last_notified_chat = Some(chat.downgrade());
                }
                cx.notify();
            }
            ChatEvent::Login { provider } => {
                // The accounts of the agent folder this chat's pi uses.
                let key = self.setup_key(chat.read(cx).workspace(), cx);
                self.show_providers_of(key, cx);
                // Needs the window: done in the next render.
                self.pending_login = Some(provider.clone());
                cx.notify();
            }
            ChatEvent::OpenSession { workspace, file } => {
                let (workspace, file) = (workspace.clone(), file.clone());
                self.open_session(&workspace, file, cx);
            }
            ChatEvent::Imported { workspace, file } => {
                self.add_workspace(workspace.clone(), cx);
                self.save(cx);
                self.open_session(workspace, file.clone(), cx);
            }
            ChatEvent::AssistantApplied => {
                if self.active_chat.as_ref() == Some(&chat) {
                    self.focus_active_chat = true;
                }
                self.resume_updated_chat(&chat, cx);
                cx.notify();
            }
            ChatEvent::NewSession => {
                let workspace = chat.read(cx).workspace().to_path_buf();
                self.start_chat(&workspace, None, cx);
            }
            ChatEvent::Branched { parent, file } => {
                if chat.read(cx).session_file() == Some(file.as_path())
                    && self.sidebar.inherit_group(parent, file)
                {
                    self.save(cx);
                    cx.notify();
                }
            }
            ChatEvent::InstallationChanged => {
                let key = self.setup_key(chat.read(cx).workspace(), cx);
                if self.pi_updating.is_none() && self.package_job.is_none() {
                    self.check_setup(key, cx);
                }
            }
            ChatEvent::Settled => {
                self.sync_wechat_host(&chat, cx);
                self.update_sidebar(&chat, event, cx);
                self.resume_updated_chat(&chat, cx);
                let activity = chat.read(cx).session_activity();
                let should_notify = self
                    .workspaces
                    .iter_mut()
                    .flat_map(|entry| entry.chats.iter_mut())
                    .find(|open| open.view == chat)
                    .is_some_and(|open| {
                        open.notified_waiting = false;
                        std::mem::take(&mut open.was_working) || activity == SessionActivity::Failed
                    });
                if should_notify
                    && Settings::get(cx).background_notifications
                    && !platform::is_main_window_foreground()
                {
                    let title = self.session_display_title(&chat, cx);
                    if activity == SessionActivity::Failed {
                        platform::notify_background(
                            &t!("notify-failed-title"),
                            &t!("notify-failed-body", title = title),
                            true,
                        );
                    } else {
                        platform::notify_background(
                            &t!("notify-done-title"),
                            &t!("notify-done-body", title = title),
                            false,
                        );
                    }
                    self.last_notified_chat = Some(chat.downgrade());
                }
                // The run is written to disk now; refresh titles and order.
                let workspace = chat.read(cx).workspace().to_path_buf();
                self.load_sessions(&workspace, cx);
                // The agent may have changed files.
                if self.diff_panel.read(cx).workspace() == Some(workspace.as_path()) {
                    self.refresh_diff(cx);
                }
                if self.files_panel.read(cx).workspace() == Some(workspace.as_path()) {
                    self.refresh_files(cx);
                }
            }
            ChatEvent::WechatCommand { command } => {
                self.run_wechat_command(chat, command.clone(), cx);
            }
            ChatEvent::WechatStopped => {
                self.stop_wechat_host(&chat, cx);
            }
            ChatEvent::ProcessExited => {
                if !chat.read(cx).is_weixin_bridge_tab() {
                    self.schedule_wechat_reconnect(chat, cx);
                }
            }
            ChatEvent::WeixinAction(action) => {
                self.run_weixin_bridge_action(*action, cx);
            }
            ChatEvent::WeixinSend {
                text,
                images,
                sync_to_weixin,
            } => {
                self.send_weixin_direct_message(
                    chat.clone(),
                    text.clone(),
                    images.clone(),
                    *sync_to_weixin,
                    cx,
                );
            }
            ChatEvent::WeixinAbort => {
                self.abort_weixin_direct(chat.clone(), cx);
            }
            ChatEvent::WeixinRequestModels { refresh } => {
                self.fetch_weixin_models(chat.clone(), *refresh, cx);
            }
            ChatEvent::WeixinSetModel { provider, model_id } => {
                self.set_weixin_model(chat.clone(), provider.clone(), model_id.clone(), cx);
            }
            ChatEvent::WeixinSetThinkingLevel { level } => {
                self.set_weixin_thinking_level(chat.clone(), level.clone(), cx);
            }
            ChatEvent::WeixinNewSession => {
                self.reset_weixin_new_session(chat.clone(), cx);
            }
        }
    }

    fn has_any_wechat_active(&self, cx: &App) -> bool {
        self.open_chats()
            .into_iter()
            .any(|chat| chat.read(cx).has_wechat_active())
    }

    fn workspace_for_wechat(&self, saved: Option<&str>) -> Option<PathBuf> {
        if let Some(saved) = saved.map(str::trim).filter(|s| !s.is_empty()) {
            #[cfg(target_os = "windows")]
            let normalize = |p: &Path| {
                p.to_string_lossy()
                    .replace('/', "\\")
                    .trim_end_matches('\\')
                    .to_ascii_lowercase()
            };
            if let Some(found) = self.workspaces.iter().find(|entry| {
                #[cfg(target_os = "windows")]
                {
                    normalize(&entry.path) == normalize(Path::new(saved))
                }
                #[cfg(not(target_os = "windows"))]
                {
                    entry.path == Path::new(saved)
                }
            }) {
                return Some(found.path.clone());
            }
        }
        self.workspaces.first().map(|entry| entry.path.clone())
    }

    fn sync_wechat_host(&mut self, chat: &Entity<ChatView>, cx: &mut Context<Self>) {
        if !chat.read(cx).has_wechat_active() {
            return;
        }
        self.wechat_host = Some(chat.downgrade());
        self.wechat_reconnect_attempts = 0;
        let ws = chat.read(cx).workspace().to_string_lossy().into_owned();
        if Settings::get(cx).wechat_workspace.as_deref() != Some(ws.as_str()) {
            settings::set(cx, "wechat_workspace", json!(ws));
        }
    }

    fn maybe_autostart_wechat(&mut self, ready_key: &SetupKey, cx: &mut Context<Self>) {
        if self.weixin_bridge_probe.installed {
            return;
        }
        if !Settings::get(cx).wechat_auto_connect
            || self.wechat_boot_attempted
            || self.has_any_wechat_active(cx)
        {
            return;
        }
        let saved_ws = Settings::get(cx).wechat_workspace.clone();
        let Some(workspace) = self.workspace_for_wechat(saved_ws.as_deref()) else {
            return;
        };
        let ws_key = self.setup_key(&workspace, cx);
        if &ws_key != ready_key {
            return;
        }
        let InstallationState::Ready(installation) = self.installation_of(&ws_key) else {
            return;
        };
        let installation = installation.clone();
        let Some(agent_dir) = installation
            .launch
            .agent_directory()
            .or_else(|| sessions::home_directory().map(|h| h.join(".pi").join("agent")))
        else {
            return;
        };
        self.wechat_boot_attempted = true;
        let keep = self.sidebar.keep_visible();
        self._wechat_boot_task = cx.spawn(async move |this, cx| {
            let latest = cx
                .background_spawn(async move {
                    if crate::weixin_bridge::is_installed() {
                        return None;
                    }
                    if !crate::wechat_guard::has_credentials(&agent_dir) {
                        return None;
                    }
                    let _ = crate::wechat_guard::heal_stale_locks(&agent_dir);
                    let (list, _) = sessions::sidebar_sessions(&workspace, 1, &keep, Vec::new());
                    Some((workspace, list.into_iter().next().map(|s| s.path)))
                })
                .await;
            let Some((workspace, session)) = latest else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if !Settings::get(cx).wechat_auto_connect
                    || this.wechat_host.is_some()
                    || this.has_any_wechat_active(cx)
                {
                    return;
                }
                if let Some(existing) = this
                    .entry_mut(&workspace)
                    .and_then(|e| e.chats.first().map(|c| c.view.clone()))
                {
                    existing.update(cx, |chat, _| {
                        if chat.has_slash_command("wechat") {
                            if !chat.has_wechat_active() {
                                let _ = chat.send_extension_command("/wechat start");
                            }
                        } else {
                            chat.set_wechat_auto_start(true);
                        }
                    });
                    this.wechat_host = Some(existing.downgrade());
                    cx.notify();
                    return;
                }
                let activate =
                    this.active_chat.is_none() && !this.showing_settings() && !this.search_open;
                if let Some(view) = this.start_chat_with(&workspace, session, activate, cx) {
                    view.update(cx, |chat, _| chat.set_wechat_auto_start(true));
                    this.wechat_host = Some(view.downgrade());
                }
            });
        });
    }

    fn schedule_wechat_reconnect(&mut self, chat: Entity<ChatView>, cx: &mut Context<Self>) {
        if !Settings::get(cx).wechat_auto_connect
            || self
                .wechat_host
                .as_ref()
                .is_none_or(|weak| weak.entity_id() != chat.entity_id())
            || chat.read(cx).wechat_session_expired()
        {
            return;
        }
        const BACKOFF_SECS: [u64; 5] = [5, 15, 30, 60, 60];
        let idx = usize::from(self.wechat_reconnect_attempts);
        let Some(&delay_secs) = BACKOFF_SECS.get(idx) else {
            return;
        };
        self.wechat_reconnect_attempts += 1;
        let Some(agent_dir) = chat.read(cx).agent_directory() else {
            return;
        };
        let key = self.setup_key(chat.read(cx).workspace(), cx);
        let InstallationState::Ready(installation) = self.installation_of(&key) else {
            return;
        };
        let installation = installation.clone();
        self.notice = Some((t!("hub-wechat-reconnecting"), Color::Default));
        cx.notify();
        self._wechat_reconnect_task = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(delay_secs))
                .await;
            cx.background_spawn(async move {
                let _ = crate::wechat_guard::heal_stale_locks(&agent_dir);
            })
            .await;
            let _ = this.update(cx, |this, cx| {
                if !Settings::get(cx).wechat_auto_connect
                    || this.has_any_wechat_active(cx)
                    || this
                        .wechat_host
                        .as_ref()
                        .is_none_or(|w| w.entity_id() != chat.entity_id())
                {
                    return;
                }
                let still_open = this.open_chats().iter().any(|open| open == &chat);
                if !still_open {
                    return;
                }
                chat.update(cx, |view, cx| {
                    if !view.wechat_session_expired() {
                        view.set_wechat_auto_start(true);
                        view.restart(installation.clone(), cx);
                    }
                });
                cx.notify();
            });
        });
    }

    fn stop_wechat_host(&mut self, chat: &Entity<ChatView>, cx: &mut Context<Self>) {
        chat.update(cx, |view, _| view.set_wechat_auto_start(false));
        if self
            .wechat_host
            .as_ref()
            .is_some_and(|weak| weak.entity_id() == chat.entity_id())
        {
            self.wechat_host = None;
            self.wechat_reconnect_attempts = 0;
            self._wechat_reconnect_task = Task::ready(());
            self._wechat_boot_task = Task::ready(());
        }
    }

    fn run_wechat_command(
        &mut self,
        chat: Entity<ChatView>,
        command: String,
        cx: &mut Context<Self>,
    ) {
        let mut tokens = command.split_whitespace();
        let is_start_or_login =
            tokens.next() == Some("/wechat") && matches!(tokens.next(), Some("start" | "login"));
        if !is_start_or_login {
            chat.update(cx, |view, cx| {
                let _ = view.send_extension_command(&command);
                cx.notify();
            });
            return;
        }
        // 手动触发启动/登录时取消任何滞留重连或开机自启任务，防止中途重连杀掉新会话。
        self._wechat_reconnect_task = Task::ready(());
        self._wechat_boot_task = Task::ready(());
        self.wechat_reconnect_attempts = 0;
        for open in self.open_chats() {
            if open != chat {
                open.update(cx, |view, _| view.set_wechat_auto_start(false));
            }
        }
        let other = self
            .open_chats()
            .into_iter()
            .find(|open| open != &chat && open.read(cx).has_wechat_active());
        let Some(agent_dir) = chat.read(cx).agent_directory() else {
            chat.update(cx, |view, cx| {
                let _ = view.send_extension_command(&command);
                cx.notify();
            });
            return;
        };
        if let Some(old_chat) = other {
            self.notice = Some((t!("hub-wechat-taking-over"), Color::Default));
            self.wechat_host = Some(chat.downgrade());
            old_chat.update(cx, |view, cx| {
                view.set_wechat_auto_start(false);
                let _ = view.send_extension_command("/wechat stop");
                cx.notify();
            });
            cx.notify();
            self._wechat_takeover_task = cx.spawn(async move |this, cx| {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
                while std::time::Instant::now() < deadline {
                    let old_still_active = this
                        .update(cx, |_, cx| old_chat.read(cx).has_wechat_active())
                        .unwrap_or(false);
                    let lock_free = {
                        let dir = agent_dir.clone();
                        cx.background_spawn(async move { crate::wechat_guard::is_lock_free(&dir) })
                            .await
                    };
                    if !old_still_active && lock_free {
                        break;
                    }
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(150))
                        .await;
                }
                cx.background_spawn(async move {
                    let _ = crate::wechat_guard::heal_stale_locks(&agent_dir);
                })
                .await;
                let _ = this.update(cx, |this, cx| {
                    if this.open_chats().iter().any(|open| open == &chat) {
                        chat.update(cx, |view, cx| {
                            let _ = view.send_extension_command(&command);
                            cx.notify();
                        });
                        this.wechat_host = Some(chat.downgrade());
                    }
                });
            });
        } else {
            self.wechat_host = Some(chat.downgrade());
            self._wechat_takeover_task = cx.spawn(async move |this, cx| {
                cx.background_spawn(async move {
                    let _ = crate::wechat_guard::heal_stale_locks(&agent_dir);
                })
                .await;
                let _ = this.update(cx, |this, cx| {
                    if this.open_chats().iter().any(|open| open == &chat) {
                        chat.update(cx, |view, cx| {
                            let _ = view.send_extension_command(&command);
                            cx.notify();
                        });
                    }
                });
            });
        }
    }

    /// Tells session links in the transcripts which projects are in the sidebar.
    fn publish_projects(&self, cx: &mut Context<Self>) {
        let projects: Vec<PathBuf> = self
            .workspaces
            .iter()
            .map(|entry| entry.path.clone())
            .collect();
        if cx
            .try_global::<crate::session_links::KnownProjects>()
            .is_none_or(|known| known.0 != projects)
        {
            cx.set_global(crate::session_links::KnownProjects(projects));
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.publish_projects(cx);
        let Some(state_path) = self.state_path.clone() else {
            return;
        };
        let state = json!({
            "version": 1,
            "piVersions": pi_monitor::versions_json(&self.known_versions),
            "expandDetails": cx.global::<DetailsExpanded>().expanded,
            "treePreviewHeight": cx.global::<TreePreviewHeight>().0,
            "docks": self.docks.to_json(),
            "hiddenSessions": self.sidebar.archived_files(),
            "sessionLayout": self.sidebar.layout(),
            "workspaces": self.workspaces.iter().map(|entry| json!({
                "path": entry.path,
                "expanded": entry.expanded,
            })).collect::<Vec<_>>(),
        });
        self.state_save.replace(state_path, state);
        let save = self.state_save.clone();
        let write = cx.background_spawn(async move { save.flush() });
        self._save_task = cx.spawn(async move |this, cx| {
            if let Err(error) = write.await {
                eprintln!("iqpi: saving workspaces failed: {error}");
                this.update(cx, |this, cx| {
                    this.notice =
                        Some((t!("hub-projects-not-saved", error = error), Color::Warning));
                    cx.notify();
                })
                .ok();
            }
        });
    }

    /// Spinners in the sidebar. A running active chat already re-renders the
    /// hub (notifying a view also dirties its ancestors), so it does not count.
    fn sidebar_is_animating(&self, cx: &App) -> bool {
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        if self.installer.busy() && !self.showing_settings() {
            return true;
        }
        if self.active_chat.is_none()
            && !self.showing_settings()
            && self
                .setups
                .get(&self.viewed_setup(cx))
                .is_some_and(|s| s.profile.loading())
        {
            return true;
        }
        self.setups
            .values()
            .any(|setup| matches!(setup.installation, InstallationState::Checking))
            || (self.showing_settings()
                && self.settings_section == Section::Engine
                && self
                    .setups
                    .get(&self.viewed_setup(cx))
                    .is_some_and(|s| matches!(s.updates.pi, pi_updates::CoreUpdate::Checking)))
            || (self.showing_settings()
                && self.settings_section == Section::Wallpaper
                && crate::wallpaper::WallpaperStore::global(cx)
                    .read(cx)
                    .scanning())
            || (self.settings_section == Section::Packages
                && self
                    .settings_page
                    .as_ref()
                    .is_some_and(|page| self.package_job.is_some() || page.pi.registry_loading))
            || (self.showing_settings()
                && self.settings_section == Section::Models
                && self.providers_busy())
            || self.pi_updating.is_some()
            || !self.reloading.is_empty()
            || !self.renaming_sessions.is_empty()
            || self.search.as_ref().is_some_and(|s| s.searching)
            || self.files_panel.read(cx).is_refreshing()
            || self.opening_session.is_some()
            || self.plugins.read(cx).has_busy_status()
            || self.workspaces.iter().any(|entry| {
                entry.refreshing
                    || entry.chats.iter().any(|chat| {
                        Some(&chat.view) != self.active_chat.as_ref()
                            && chat.view.read(cx).is_running()
                    })
            })
    }

    fn open_panel_menu(
        &mut self,
        kind: PanelKind,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.panel_menu = Some(PanelMenu { kind, position });
        cx.notify();
    }

    fn render_panel_menu(&self, menu: &PanelMenu, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let kind = menu.kind;
        let target = self.docks.side_of(kind).other();
        let item = |id: &'static str, icon: IconName, label: String| {
            h_flex()
                .id(id)
                .h(px(28.))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .child(Icon::new(icon).size(IconSize::XSmall).color(Color::Default))
                .child(Label::new(label).size(LabelSize::Small))
        };
        let move_item = match target {
            DockSide::Left => item(
                "menu-move-panel",
                IconName::PanelLeft,
                t!("hub-move-to-the-left"),
            ),
            DockSide::Right => item(
                "menu-move-panel",
                IconName::PanelRight,
                t!("hub-move-to-the-right"),
            ),
        }
        .on_click(cx.listener(move |this, _, _, cx| {
            this.panel_menu = None;
            this.move_panel(kind, target, cx);
        }));
        let hide = item("menu-hide-panel", IconName::Close, t!("hub-hide-panel")).on_click(
            cx.listener(move |this, _, _, cx| {
                this.panel_menu = None;
                let side = this.docks.side_of(kind);
                this.set_dock_open(side, false, cx);
            }),
        );
        deferred(
            anchored()
                .position(menu.position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    colors
                        .popup_block(v_flex())
                        .id("panel-menu")
                        .w(px(180.))
                        .p(px(4.))
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.panel_menu = None;
                            cx.notify();
                        }))
                        .child(move_item)
                        .child(hide),
                ),
        )
        .with_priority(1)
        .into_any_element()
    }

    fn has_open_menu(&self) -> bool {
        self.app_menu.is_some()
            || self.session_menu.is_some()
            || self.project_menu.is_some()
            || self.panel_menu.is_some()
            || self.update_popover.is_some()
    }

    fn dismiss_menus(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.session_menu.as_ref().map(|m| &m.page),
            Some(session_menu::MenuPage::Group(_))
        ) {
            self.focus_active_chat = true;
        }
        self.app_menu = None;
        self.session_menu = None;
        self.project_menu = None;
        self.panel_menu = None;
        self.update_popover = None;
        cx.notify();
    }

    /// What the macOS menu bar holds, for platforms without one.
    fn render_app_menu(&self, position: Point<Pixels>, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let item = |id: &'static str, label: String, keys: Option<&'static str>| {
            h_flex()
                .id(id)
                .h(px(28.))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .child(
                    div()
                        .flex_1()
                        .child(Label::new(label).size(LabelSize::Small)),
                )
                .children(keys.map(KeyHint::new))
        };
        let assistant = self.assistant_menu_id(cx).map(|id| {
            item("app-menu-assistant", t!("cmd-assistant-menu"), None)
                .child(
                    Icon::new(IconName::ChevronRight)
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.assistant_menu_id(cx) == Some(id) {
                        this.app_menu = Some(title_bar::TitleMenu::Assistant(
                            position,
                            id,
                            gpui::Corner::TopRight,
                        ));
                    } else {
                        this.app_menu = None;
                    }
                    cx.notify();
                }))
        });
        let settings = item("app-menu-settings", t!("hub-settings"), Some("⌘,")).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                this.app_menu = None;
                this.open_settings(&OpenSettings, window, cx);
            }),
        );
        let wallpaper = item("app-menu-wallpaper", t!("settings-sec-wallpaper"), None)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.app_menu = None;
                    this.open_settings_at(Section::Wallpaper, window, cx);
                }),
            );
        let details = self.active_chat.is_some().then(|| {
            let expanded = cx.global::<DetailsExpanded>().expanded;
            let title = if expanded {
                t!("titlebar-collapse-step-details")
            } else {
                t!("titlebar-expand-step-details")
            };
            item("app-menu-details", title, Some("⌘⇧E")).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.app_menu = None;
                    this.toggle_details(&ToggleDetails, window, cx);
                }),
            )
        });
        let updates = item("app-menu-updates", t!("hub-check-for-updates"), None).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                this.app_menu = None;
                this.open_pi_updates(&crate::CheckForUpdates, window, cx);
            }),
        );
        let about = item("app-menu-about", t!("hub-about"), None).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                this.app_menu = None;
                this.show_about(cx);
            }),
        );
        let quit = item("app-menu-quit", t!("hub-quit"), Some("⌘Q")).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                this.app_menu = None;
                this.request_quit(window, cx);
            }),
        );
        deferred(
            anchored()
                .position(position)
                .anchor(gpui::Corner::TopRight)
                .child(
                    colors
                        .popup_block(v_flex())
                        .id("app-menu")
                        .w(px(220.))
                        .p(px(4.))
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.app_menu = None;
                            this.app_menu_closed_at = Some((std::time::Instant::now(), false));
                            cx.notify();
                        }))
                        .children(assistant)
                        .child(settings)
                        .child(wallpaper)
                        .children(details)
                        .child(updates)
                        .child(about)
                        .child(div().my(px(4.)).h(px(1.)).bg(colors.border_variant))
                        .child(quit),
                ),
        )
        .with_priority(1)
        .into_any_element()
    }

    fn move_panel(&mut self, kind: PanelKind, to: DockSide, cx: &mut Context<Self>) {
        self.docks.move_panel(kind, to);
        self.save(cx);
        self.refresh_visible_panels(cx);
        cx.notify();
    }

    fn set_dock_open(&mut self, side: DockSide, open: bool, cx: &mut Context<Self>) {
        if !self.docks.set_open(side, open) {
            return;
        }
        self.refresh_visible_panels(cx);
        if !open {
            if self.docks.side_of(PanelKind::Sessions) == side {
                self.selection.clear();
            }
            // The keyboard may have been inside the closed panel.
            self.focus_active_chat = true;
        }
        self.save(cx);
        cx.notify();
    }

    fn toggle_left_dock(&mut self, _: &ToggleLeftDock, _: &mut Window, cx: &mut Context<Self>) {
        let open = self.docks.visible_width(DockSide::Left).is_none();
        self.set_dock_open(DockSide::Left, open, cx);
    }

    fn toggle_right_dock(&mut self, _: &ToggleRightDock, _: &mut Window, cx: &mut Context<Self>) {
        let open = self.docks.visible_width(DockSide::Right).is_none();
        self.set_dock_open(DockSide::Right, open, cx);
    }

    /// Shows the panel, or hides its dock when the panel is already showing.
    fn toggle_panel(&mut self, kind: PanelKind, cx: &mut Context<Self>) {
        if self.docks.is_visible(kind) {
            let side = self.docks.side_of(kind);
            self.set_dock_open(side, false, cx);
        } else {
            self.show_panel(kind, cx);
        }
    }

    fn toggle_files(&mut self, _: &ToggleFiles, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle_panel(PanelKind::Files, cx);
    }

    fn toggle_changes(&mut self, _: &ToggleChanges, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle_panel(PanelKind::Diff, cx);
    }

    fn show_panel(&mut self, kind: PanelKind, cx: &mut Context<Self>) {
        self.docks.show(kind);
        self.save(cx);
        match kind {
            PanelKind::Files => self.refresh_files(cx),
            PanelKind::Diff => self.refresh_diff(cx),
            PanelKind::Sessions => {}
        }
        cx.notify();
    }

    /// Follows the active session's project; reads the disk only while visible.
    fn refresh_files(&mut self, cx: &mut Context<Self>) {
        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf());
        let visible = self.docks.is_visible(PanelKind::Files);
        self.files_panel.update(cx, |panel, cx| {
            panel.set_workspace(workspace, cx);
            if visible {
                panel.refresh(cx);
            }
        });
    }

    /// Follows the active session's project; reads git only while visible.
    fn refresh_diff(&mut self, cx: &mut Context<Self>) {
        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf());
        let visible = self.docks.is_visible(PanelKind::Diff);
        self.diff_panel.update(cx, |panel, cx| {
            panel.set_workspace(workspace, cx);
            if visible {
                panel.refresh(cx);
            }
        });
    }

    fn refresh_visible_panels(&mut self, cx: &mut Context<Self>) {
        self.refresh_files(cx);
        self.refresh_diff(cx);
    }

    fn render_workspace(
        &self,
        index: usize,
        entry: &WorkspaceEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let path = entry.path.clone();
        // Keyed by path, not position, so hover and tooltip state follow a
        // project when it is dragged to another place.
        let workspace_id =
            |kind: &str| ElementId::Name(format!("{kind}:{}", entry.path.display()).into());
        let narrow = self
            .docks
            .is_narrow(self.docks.side_of(PanelKind::Sessions));
        let running = entry.has_running_chat(cx);
        let status: Option<AnyElement> = if entry.refreshing || self.reloading.contains(&path) {
            Some(Spinner::new().size(IconSize::XSmall).into_any_element())
        } else if running {
            Some(Indicator::dot(Color::Accent).into_any_element())
        } else {
            None
        };
        let (chevron, folder) = if entry.expanded {
            (IconName::ChevronDown, IconName::FolderOpen)
        } else {
            (IconName::ChevronRight, IconName::Folder)
        };

        let new_chat_button = |id: &'static str, cx: &mut Context<Self>| {
            IconButton::new((id, index), IconName::Plus)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::with_keys(t!("hub-new-session"), "⌘N"))
                .on_click(cx.listener({
                    let path = path.clone();
                    move |this, _, _, cx| this.start_chat(&path, None, cx)
                }))
        };
        // 新建按钮始终靠右，悬停时只在它左边出现次要动作。
        let status = if self.command_held || status.is_none() {
            Some(new_chat_button("new-chat-shortcut", cx).into_any_element())
        } else {
            Some(
                h_flex()
                    .gap(px(4.))
                    .children(status)
                    .child(new_chat_button("new-chat-shortcut", cx))
                    .into_any_element(),
            )
        };
        let menu_open = self
            .project_menu
            .as_ref()
            .is_some_and(|menu| menu.project == path);
        let row_actions = h_flex()
            .gap(px(2.))
            .child(
                IconButton::new(("project-more", index), IconName::Ellipsis)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("hub-more")))
                    .on_click(cx.listener({
                        let path = path.clone();
                        move |this, _, window, cx| {
                            this.open_project_menu(path.clone(), window.mouse_position(), cx)
                        }
                    })),
            )
            .child(new_chat_button("new-chat", cx));

        let header = ListItem::new(workspace_id("workspace"))
            .start_slot(
                h_flex()
                    .gap(px(4.))
                    .child(
                        Icon::new(chevron)
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                    )
                    .when(!narrow, |row| {
                        row.child(Icon::new(folder).size(IconSize::Small).color(Color::Muted))
                    }),
            )
            .child(
                Label::new(entry.name.clone())
                    .size(LabelSize::Small)
                    .weight(FontWeight::MEDIUM)
                    .truncate(),
            )
            .when(!narrow, |row| {
                row.children(self.render_setup_tag(&path, cx))
            })
            .when_some(status, |this, status| this.end_slot(status))
            .when(!self.command_held, |this| this.end_hover_slot(row_actions))
            // The path would cover the project's menu.
            .when(!menu_open, |this| {
                let tip = match self.setup_key(&path, cx) {
                    Some(name) if narrow => format!("{} · {}", path.display(), name),
                    _ => path.display().to_string(),
                };
                this.tooltip(Tooltip::text(tip))
            })
            .on_click(cx.listener({
                let path = path.clone();
                move |this, _, _, cx| this.toggle_workspace(&path, cx)
            }));

        let mut rows = Vec::new();
        if entry.expanded {
            rows = self.sidebar_rows(index, entry, narrow, cx);
            if rows.is_empty() {
                let placeholder = match entry.sessions_state {
                    SessionsState::Loaded => h_flex().child(
                        Label::new(t!("hub-no-sessions-yet"))
                            .size(LabelSize::Small)
                            .color(Color::Placeholder),
                    ),
                    SessionsState::Loading | SessionsState::NotLoaded => h_flex()
                        .gap(px(6.))
                        .child(Spinner::new().size(IconSize::XSmall))
                        .child(
                            LoadingLabel::new(t!("hub-loading-sessions")).size(LabelSize::Small),
                        ),
                };
                rows.push(
                    div()
                        .id(("sessions-placeholder", index))
                        .h(px(26.))
                        .pl(px(26.))
                        .flex()
                        .items_center()
                        .child(placeholder)
                        .into_any_element(),
                );
            }
        }

        let dragged = DraggedWorkspace {
            path: path.clone(),
            name: entry.name.clone(),
            index,
        };
        let header = div()
            .id(workspace_id("workspace-drag"))
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            // Right-click: which pi setup the project runs on.
            .on_mouse_down(
                MouseButton::Right,
                cx.listener({
                    let path = path.clone();
                    move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_project_menu(path.clone(), event.position, cx);
                    }
                }),
            )
            .child(header);

        let colors = &cx.theme().colors;
        let drop_target = colors.text_accent.opacity(0.12);
        let drop_border = colors.is_wallpaper_mode().then_some(colors.border_focused);
        v_flex()
            .id(workspace_id("workspace-block"))
            .when(cx.theme().colors.is_wallpaper_mode(), |group| {
                cx.theme()
                    .colors
                    .wallpaper_block(group)
                    .p(px(4.))
                    .mb(px(8.))
            })
            .when(!cx.theme().colors.is_wallpaper_mode(), |group| {
                group.mb(px(2.)).rounded(px(5.))
            })
            .drag_over::<DraggedWorkspace>(move |style, dragged, _, _| {
                if dragged.index == index {
                    style
                } else if let Some(border) = drop_border {
                    style.border_color(border)
                } else {
                    style.bg(drop_target)
                }
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedWorkspace, _, cx| {
                this.move_workspace(&dragged.path, index, cx);
            }))
            .child(header)
            .children(rows)
            .into_any_element()
    }

    /// ⌘1…⌘9: switches to the n-th open session tab.
    fn select_session(&mut self, action: &SelectSession, _: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, view)) = self
            .tab_chats()
            .into_iter()
            .nth(action.index.saturating_sub(1))
        {
            self.activate(view, cx);
        }
    }

    fn start_rename(&mut self, row: SessionRow, window: &mut Window, cx: &mut Context<Self>) {
        if row
            .open_chat
            .as_ref()
            .is_some_and(|v| v.read(cx).is_weixin_bridge_tab())
            || row
                .file
                .as_deref()
                .is_some_and(crate::weixin_bridge::is_bridge_session_path)
        {
            return;
        }
        self.focus_active_chat = false;
        let input = cx.new(|cx| {
            let mut input = TextInput::single_line(t!("hub-session-name"), cx);
            input.set_text(row.title.clone(), cx);
            input
        });
        window.focus(&input.read(cx).focus_handle(cx));
        input.update(cx, |input, cx| input.select_all_text(cx));
        self.renaming = Some(Renaming { row, input });
        cx.notify();
    }

    fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.renaming.take().is_some() {
            self.focus_active_chat = true;
            window.refresh();
            cx.notify();
        }
    }

    /// Applies the name through pi: the open chat's process, or a short-lived
    /// pi process for a session that is not open.
    fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some(renaming) = self.renaming.take() else {
            return;
        };
        self.focus_active_chat = true;
        cx.notify();
        let name = renaming.input.read(cx).text().trim().to_string();
        let row = renaming.row;
        if row
            .open_chat
            .as_ref()
            .is_some_and(|v| v.read(cx).is_weixin_bridge_tab())
            || row
                .file
                .as_deref()
                .is_some_and(crate::weixin_bridge::is_bridge_session_path)
        {
            return;
        }
        if name.is_empty() || name == row.title {
            return;
        }
        if let Some(view) = &row.open_chat
            && view.update(cx, |chat, _| chat.rename(&name))
        {
            return;
        }
        let open_chat = row.open_chat.clone();
        let renamed_title = name.clone();
        let Some(file) = row.file.clone() else {
            return;
        };
        let key = self.setup_key(&row.workspace, cx);
        let InstallationState::Ready(installation) = self.installation_of(&key) else {
            self.notice = Some((t!("hub-pi-not-ready"), Color::Warning));
            return;
        };
        let installation = installation.clone();
        self.renaming_sessions.insert(file.clone());
        let workspace = row.workspace.clone();
        let task = cx.background_spawn({
            let file = file.clone();
            let workspace = workspace.clone();
            async move {
                if let Some(holder) = sessions::foreign_lease_holder(&file) {
                    return Err(t!("hub-rename-open-elsewhere", holder = holder));
                }
                pi::rename_session(installation, workspace, file, name).await
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.renaming_sessions.remove(&file);
                match result {
                    Ok(()) => {
                        if let Some(chat) = &open_chat {
                            chat.update(cx, |chat, _| chat.set_session_name(&renamed_title));
                        }
                    }
                    Err(error) => {
                        this.notice =
                            Some((t!("hub-could-not-rename", error = error), Color::Warning));
                    }
                }
                this.load_sessions(&workspace, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// ⌘W: closes the tab on screen, a session or Settings.
    fn close_active_chat(&mut self, _: &CloseChat, window: &mut Window, cx: &mut Context<Self>) {
        if self.showing_settings() {
            self.close_settings(cx);
        } else if let Some(view) = self.active_chat.clone() {
            self.confirm_close(view, window, cx);
        }
    }

    /// Stops the session's pi (dropping the chat closes its stdin) and keeps
    /// the session file, so it can be opened again from the sidebar.
    fn close_chat(&mut self, view: &Entity<ChatView>, cx: &mut Context<Self>) {
        if view.read(cx).in_terminal() {
            return;
        }
        let Some(index) = self
            .workspaces
            .iter()
            .position(|entry| entry.chats.iter().any(|chat| &chat.view == view))
        else {
            return;
        };
        let id = view.entity_id();
        let handle = view.read(cx).handle().to_string();
        self.plugins
            .update(cx, |registry, cx| registry.session_closed(&handle, cx));
        self.tab_order.retain(|tab| *tab != id);
        if self
            .last_notified_chat
            .as_ref()
            .is_some_and(|weak| weak.entity_id() == id)
        {
            self.last_notified_chat = None;
        }
        if self
            .wechat_host
            .as_ref()
            .is_some_and(|weak| weak.entity_id() == id)
        {
            self.wechat_host = None;
            self._wechat_reconnect_task = Task::ready(());
        }
        let entry = &mut self.workspaces[index];
        let position = entry.chats.iter().position(|chat| &chat.view == view);
        entry.chats.retain(|chat| &chat.view != view);
        let workspace = entry.path.clone();
        if self.active_chat.as_ref() == Some(view) {
            // The neighbour in the same project takes its place, if any.
            let next = position.and_then(|position| {
                let chats = &self.workspaces[index].chats;
                chats
                    .get(position)
                    .or_else(|| chats.last())
                    .map(|chat| chat.view.clone())
            });
            match next {
                // Closed from its tab while Settings is on screen: Settings
                // stays, and the neighbour waits behind it.
                Some(next) if self.showing_settings() => {
                    self.touch_chat(&next);
                    next.update(cx, |chat, cx| chat.wake(cx));
                    self.active_chat = Some(next);
                }
                Some(next) => self.activate(next, cx),
                None => {
                    self.active_chat = None;
                    self.focus_active_chat = !self.showing_settings();
                }
            }
        }
        // A session started here may have just been written; list it.
        self.load_sessions(&workspace, cx);
        cx.notify();
    }

    fn confirm_delete(
        &mut self,
        row: SessionRow,
        running: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if running || row.file.is_none() || self.confirming_delete {
            return;
        }
        self.confirming_delete = true;
        cx.notify();
        let mut detail = t!("hub-delete-about");
        if row
            .open_chat
            .as_ref()
            .is_some_and(|chat| chat.read(cx).has_unsent(cx))
        {
            detail.push('\n');
            detail.push_str(&t!("hub-unsent-warning"));
        }
        let answer = window.prompt(
            gpui::PromptLevel::Critical,
            &t!(
                "hub-delete-question",
                title = sessions::one_line(&row.title, 60)
            ),
            Some(&detail),
            &crate::ui::prompt::confirm_actions(t!("hub-delete-confirm")),
            cx,
        );
        cx.spawn(async move |this, cx| {
            let confirmed = answer.await.ok() == Some(0);
            this.update(cx, |this, cx| {
                this.confirming_delete = false;
                if confirmed {
                    this.delete_session(row, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn current_session_row(&self, row: &SessionRow, cx: &App) -> bool {
        let Some(file) = &row.file else {
            return false;
        };
        if self.opening_session.as_ref() == Some(file) || self.renaming_sessions.contains(file) {
            return false;
        }
        let Some(entry) = self
            .workspaces
            .iter()
            .find(|entry| entry.path == row.workspace)
        else {
            return false;
        };
        let current = entry
            .chats
            .iter()
            .map(|open| &open.view)
            .find(|view| view.read(cx).session_file() == Some(file.as_path()));
        current == row.open_chat.as_ref()
            && (current.is_some() || entry.sessions.iter().any(|summary| summary.path == *file))
    }

    fn can_delete_session(&self, row: &SessionRow, cx: &App) -> bool {
        self.current_session_row(row, cx)
            && row.open_chat.as_ref().is_none_or(|view| {
                let chat = view.read(cx);
                !chat.in_terminal() && chat.can_reload_after_update()
            })
    }

    fn delete_session(&mut self, row: SessionRow, cx: &mut Context<Self>) {
        // 等待用户确认期间，会话可能已重开、切换文件或开始执行。
        if !self.can_delete_session(&row, cx) {
            self.notice = Some((t!("hub-delete-changed"), Color::Warning));
            cx.notify();
            return;
        }
        if let Some(file) = &row.file
            && file.exists()
            && let Some(holder) = sessions::foreign_lease_holder(file)
        {
            self.notice = Some((
                t!("hub-delete-open-elsewhere", holder = holder),
                Color::Warning,
            ));
            cx.notify();
            return;
        }
        // Explicitly stop our pi process first so Windows releases any open
        // handle on the session file immediately before moving it to trash.
        if let Some(view) = &row.open_chat {
            let id = view.entity_id();
            view.update(cx, |chat, _| chat.disconnect());
            if self.active_chat.as_ref() == Some(view) {
                self.active_chat = None;
            }
            self.tab_order.retain(|tab| *tab != id);
            if let Some(entry) = self.entry_mut(&row.workspace) {
                entry.chats.retain(|chat| &chat.view != view);
            }
        }
        if let Some(file) = row.file {
            let trash_result = if file.exists() {
                platform::move_to_trash(&file)
            } else {
                Ok(())
            };
            match trash_result {
                Ok(()) => {
                    self.sidebar.forget(&file);
                    self.invalidate_search(cx);
                    self.save(cx);
                }
                Err(error) => {
                    self.notice = Some((t!("hub-could-not-delete", error = error), Color::Warning));
                }
            }
        }
        self.load_sessions(&row.workspace, cx);
        cx.notify();
    }

    fn session_display_title(&self, chat: &Entity<ChatView>, cx: &App) -> String {
        let title = chat.read(cx).title();
        if !title.trim().is_empty() {
            return title;
        }
        let ws = chat.read(cx).workspace();
        ws.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "iqpi".to_string())
    }

    pub fn show_about(&mut self, cx: &mut Context<Self>) {
        self.notice = Some((
            t!("hub-about-iqpi", version = env!("CARGO_PKG_VERSION")),
            Color::Default,
        ));
        cx.notify();
    }

    pub fn focus_notified_chat(&mut self, cx: &mut Context<Self>) {
        if let Some(chat) = self
            .last_notified_chat
            .take()
            .and_then(|weak| weak.upgrade())
        {
            let exists = self
                .workspaces
                .iter()
                .any(|entry| entry.chats.iter().any(|open| open.view == chat));
            if exists {
                self.activate(chat, cx);
            }
        }
    }

    pub fn new_chat_from_tray(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.last_notified_chat = None;
        self.close_settings(cx);
        self.new_chat(&NewChat, window, cx);
    }

    pub fn open_settings_from_tray(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.last_notified_chat = None;
        self.open_settings(&OpenSettings, window, cx);
    }

    fn open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings_at(self.settings_section, window, cx);
    }

    fn open_settings_at(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        self.close_switcher(window, cx);
        let settings = Settings::get(cx).clone();
        let text_field =
            |value: SharedString, placeholder: &'static str, cx: &mut Context<Self>| {
                cx.new(|cx| {
                    let mut input = TextInput::single_line(placeholder, cx);
                    input.set_text(value, cx);
                    input
                })
            };
        self.search_open = false;
        self.dismiss_menus(cx);
        if self.settings_page.is_none() {
            if let Some(chat) = &self.active_chat {
                // 延迟绘制的模型与用量浮层会盖住设置弹窗。
                chat.update(cx, |chat, cx| chat.close_popovers(cx));
            }
            let pi = pi_settings_page::PiSettingsState::new(self.current_pi_scope(cx), cx);
            let mcp = mcp_page::McpPageState::new(cx);
            let custom_models = models_editor::CustomModelsState::new(cx);
            let llama = llama_page::LlamaPageState::new(cx);
            self.settings_page = Some(SettingsPage {
                more_categories: false,
                wallpaper_detail: None,
                engine_advanced: false,
                pi_details: false,
                ui_font: text_field(settings.ui_font_family.clone(), ".SystemUIFont", cx),
                code_font: text_field(settings.buffer_font_family.clone(), "JetBrains Mono NL", cx),
                app_update_mirror: text_field(
                    settings
                        .app_update_mirror
                        .clone()
                        .unwrap_or_default()
                        .into(),
                    "https://ghfast.top",
                    cx,
                ),
                assistant_prompt: cx.new(|cx| {
                    let mut input = TextInput::single_line(t!("assistant-prompt-placeholder"), cx);
                    input.set_text(settings.assistant_prompt.clone(), cx);
                    input
                }),
                wake_hotkey_input: cx.new(|cx| {
                    let mut input = TextInput::single_line("F3 / Ctrl+X / Alt+Space", cx);
                    input.set_text(settings.wake_hotkey.clone().unwrap_or_default(), cx);
                    input
                }),
                recording_hotkey: false,
                hotkey_hint: None,
                plugin_fields: Default::default(),
                setup_fields: Default::default(),
                wallpaper_controls: wallpaper_controls::WallpaperControls::new(cx),
                pi,
                mcp,
                custom_models,
                llama,
                autostart_enabled: platform::autostart::is_enabled(),
                context_files_cache: RefCell::new(None),
                focus_handle: cx.focus_handle(),
                scroll: ScrollHandle::new(),
            });
        }
        self.select_settings_section(section, window, cx);
        self.refresh_weixin_bridge_now(cx);
    }

    /// A text field for every text or number plugin setting on the page.
    fn ensure_plugin_fields(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let settings = Settings::get(cx).clone();
        let missing: Vec<PluginSetting> = self
            .plugins
            .read(cx)
            .settings_sections()
            .into_iter()
            .flat_map(|(_, settings)| settings)
            .filter(|setting| {
                matches!(
                    setting.kind,
                    SettingKind::Text { .. } | SettingKind::Number { .. }
                ) && !page.plugin_fields.contains_key(&setting.full_key())
            })
            .collect();
        let mut fields = Vec::new();
        for setting in missing {
            let value = setting.text(&setting.value(&settings));
            let input = cx.new(|cx| {
                let placeholder = match &setting.kind {
                    SettingKind::Text { placeholder, .. } => placeholder.clone(),
                    _ => SharedString::default(),
                };
                let mut input = TextInput::single_line(placeholder, cx);
                input.set_text(value, cx);
                if matches!(setting.kind, SettingKind::Text { secret: true, .. }) {
                    input.set_masked(true, cx);
                }
                input
            });
            fields.push((setting.full_key(), input));
        }
        if let Some(page) = &mut self.settings_page {
            page.plugin_fields.extend(fields);
        }
    }

    /// Saves a plugin text or number field when it is confirmed or loses
    /// focus; a value that does not fit goes back to the saved one.
    fn commit_plugin_field(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(input) = self
            .settings_page
            .as_ref()
            .and_then(|page| page.plugin_fields.get(key))
            .cloned()
        else {
            return;
        };
        let Some(setting) = self.plugins.read(cx).setting(key).cloned() else {
            return;
        };
        let current = setting.value(Settings::get(cx));
        let text = input.read(cx).text().to_string();
        match setting.parse_text(&text) {
            Some(value) if value != current => settings::set(cx, key, value),
            Some(_) => {}
            None => {
                let saved = setting.text(&current);
                input.update(cx, |input, cx| input.set_text(saved, cx));
                self.notice = Some((
                    t!(
                        "settings-does-not-fit",
                        text = text,
                        setting = setting.title
                    ),
                    Color::Warning,
                ));
                cx.notify();
            }
        }
    }

    fn close_settings(&mut self, cx: &mut Context<Self>) {
        if self.settings_page.take().is_some() {
            crate::wallpaper::WallpaperStore::global(cx)
                .update(cx, |store, cx| store.set_gallery_open(false, cx));
            self.focus_active_chat = !self.search_open;
            if !self.search_open
                && let Some(view) = self.active_chat.clone()
            {
                self.mark_viewed(&view, cx);
            }
            cx.notify();
        }
    }

    /// Saves a font field when it is confirmed or loses focus.
    fn commit_font_field(&mut self, key: &'static str, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let input = if key == "ui_font_family" {
            &page.ui_font
        } else {
            &page.code_font
        };
        let text = input.read(cx).text().trim().to_string();
        let current = match key {
            "ui_font_family" => Settings::get(cx).ui_font_family.to_string(),
            _ => Settings::get(cx).buffer_font_family.to_string(),
        };
        if !text.is_empty() && text != current {
            settings::set(cx, key, json!(text));
        }
    }

    pub(super) fn commit_mirror_field(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let input = page.app_update_mirror.clone();
        let text = input.read(cx).text().trim().to_string();
        let saved = Settings::get(cx).app_update_mirror.clone();
        if text.is_empty() {
            if saved.is_some() {
                settings::set(cx, "app_update_mirror", json!(null));
            }
            return;
        }
        let normalized = text.trim_end_matches('/').to_string();
        if normalized.starts_with("https://") && normalized.len() > "https://".len() {
            if normalized != text {
                let value = normalized.clone();
                input.update(cx, |field, cx| field.set_text(value, cx));
            }
            if saved.as_deref() != Some(normalized.as_str()) {
                settings::set(cx, "app_update_mirror", json!(normalized));
            }
            return;
        }
        let fallback = saved.unwrap_or_default();
        input.update(cx, |field, cx| field.set_text(fallback, cx));
        self.notice = Some((t!("update-mirror-https-only"), Color::Warning));
        cx.notify();
    }

    /// The control of one plugin setting: a switch, choices, or a field.
    fn render_plugin_setting(
        &self,
        page: &SettingsPage,
        setting: &PluginSetting,
        current: &Settings,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let key = setting.full_key();
        let value = setting.value(current);
        match &setting.kind {
            SettingKind::Boolean => {
                let on = value.as_bool().unwrap_or(false);
                div()
                    .id(ElementId::Name(format!("plugin-setting:{key}").into()))
                    .w(px(34.))
                    .h(px(20.))
                    .p(px(2.))
                    .flex()
                    .items_center()
                    .when(on, |this| this.justify_end())
                    .rounded_full()
                    .border_1()
                    .cursor_pointer()
                    .map(|this| {
                        if on {
                            this.bg(colors.text_accent).border_color(colors.text_accent)
                        } else {
                            this.bg(colors.element_background)
                                .border_color(colors.border)
                        }
                    })
                    .child(div().size(px(14.)).rounded_full().bg(if on {
                        colors.editor_background
                    } else {
                        colors.icon_muted
                    }))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        settings::set(cx, &key, json!(!on));
                    }))
                    .into_any_element()
            }
            SettingKind::Select(options) => h_flex()
                .p(px(2.))
                .gap(px(2.))
                .rounded(px(7.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .children(options.iter().enumerate().map(|(index, (option, label))| {
                    let selected = *option == value;
                    let key = key.clone();
                    let option = option.clone();
                    div()
                        .id(ElementId::Name(
                            format!("plugin-setting:{key}:{index}").into(),
                        ))
                        .h(px(24.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .rounded(px(5.))
                        .border_1()
                        .cursor_pointer()
                        .when(selected, |this| {
                            this.bg(colors.elevated_surface_background)
                                .border_color(colors.border)
                        })
                        .when(!selected, |this| {
                            this.border_color(gpui::transparent_black())
                                .hover(|style| style.bg(colors.ghost_element_hover))
                        })
                        .on_click(cx.listener(move |_, _, _, cx| {
                            settings::set(cx, &key, option.clone());
                        }))
                        .child(Label::new(label.clone()).size(LabelSize::Small).color(
                            if selected {
                                Color::Default
                            } else {
                                Color::Muted
                            },
                        ))
                }))
                .into_any_element(),
            SettingKind::Text { .. } | SettingKind::Number { .. } => {
                let Some(input) = page.plugin_fields.get(&key) else {
                    return div().into_any_element();
                };
                let width = if matches!(setting.kind, SettingKind::Number { .. }) {
                    px(100.)
                } else {
                    px(220.)
                };
                let submit_key = key.clone();
                div()
                    .w(width)
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.editor_background)
                    .key_context(SETTINGS_FIELD_CONTEXT)
                    .on_action(cx.listener(move |this, _: &crate::chat::Submit, _, cx| {
                        this.commit_plugin_field(&submit_key, cx)
                    }))
                    .on_mouse_down_out(
                        cx.listener(move |this, _, _, cx| this.commit_plugin_field(&key, cx)),
                    )
                    .child(input.clone())
                    .into_any_element()
            }
        }
    }
}

impl Focusable for HubView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for HubView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let corners = crate::window_frame::content_corners(window);
        if let Some(provider) = self.pending_login.take() {
            self.show_providers(provider, window, cx);
        }
        if std::mem::take(&mut self.focus_active_chat)
            && !self.showing_settings()
            && !self.search_open
            && self.renaming.is_none()
            && self.switcher.is_none()
        {
            match &self.active_chat {
                Some(chat) => window.focus(&chat.read(cx).composer_focus_handle(cx)),
                // Keep hub shortcuts (⌘N, ⌘1…) working without a chat.
                None => window.focus(&self.focus_handle),
            }
        }

        // Panels follow the active session, wherever it was switched.
        let active_id = self.active_chat.as_ref().map(|chat| chat.entity_id());
        let panels_changed = self
            .docks
            .set_viewport(f32::from(window.viewport_size().width));
        if let Some(chat) = &self.active_chat {
            ChatView::fit_composer(chat, self.docks.chat_width(), cx);
        }
        if self.panels_follow != active_id || panels_changed {
            self.panels_follow = active_id;
            cx.defer_in(window, |this, _, cx| this.refresh_visible_panels(cx));
        }
        let colors = cx.theme().colors.clone();
        self.animation.set_active(self.sidebar_is_animating(cx), cx);

        let mut notice =
            self.notice
                .clone()
                .or_else(|| self.version_notice(cx))
                .map(|(message, color)| {
                    let (icon, background, border) = match color {
                        Color::Error => (IconName::Warning, colors.error_background, colors.error),
                        Color::Warning => {
                            (IconName::Warning, colors.warning_background, colors.warning)
                        }
                        _ => (IconName::Info, colors.info_background, colors.info),
                    };
                    h_flex()
                        .flex_none()
                        .gap(px(8.))
                        .px(px(12.))
                        .py(px(6.))
                        .bg(background)
                        .when(colors.is_wallpaper_mode(), |banner| {
                            banner.mx(px(10.)).my(px(6.)).rounded(px(10.)).border_1()
                        })
                        .when(!colors.is_wallpaper_mode(), |banner| banner.border_b_1())
                        .border_color(border.opacity(0.3))
                        .child(Icon::new(icon).size(IconSize::XSmall).color(color))
                        .child(
                            div()
                                .flex_1()
                                .child(Label::new(message).size(LabelSize::Small)),
                        )
                        .child(
                            IconButton::new("dismiss-notice", IconName::Close)
                                .icon_size(IconSize::XSmall)
                                .tooltip(Tooltip::text(t!("titlebar-dismiss")))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.dismiss_notice(cx);
                                    cx.notify();
                                })),
                        )
                });

        let search_page = if self.search_open {
            self.render_search_page(cx)
        } else {
            None
        };
        let main = if let Some(search_page) = search_page {
            search_page
        } else {
            match &self.active_chat {
                Some(chat) => div()
                    .flex_1()
                    .min_h(px(0.))
                    .child({
                        let view = AnyView::from(chat.clone());
                        // Windows 输入法会取走上一帧的输入处理器。此时复用 GPUI 0.2.2
                        // 缓存的处理器区间会越界。只保留行级缓存和虚拟列表。
                        if cfg!(target_os = "windows") {
                            view
                        } else {
                            view.cached(StyleRefinement::default().size_full())
                        }
                    })
                    .into_any_element(),
                None if self.confirming_delete => div().flex_1().into_any_element(),
                None => match self.installation(cx) {
                    InstallationState::Failed(error) => self.render_pi_setup(&error.clone(), cx),
                    _ => self.render_placeholder(cx).into_any_element(),
                },
            }
        };
        let settings_modal = self.settings_page.as_ref().map(|page| {
            self.render_settings_page(
                page,
                notice.take().map(IntoElement::into_any_element),
                window,
                cx,
            )
        });

        let wallpaper_layer = crate::wallpaper::WallpaperStore::try_global(cx).and_then(|store| {
            let wp = store.read(cx);
            let image = wp.current_image()?;
            let fit = wp.fit().object_fit();
            let dim = f32::from(wp.current_dim()) / 100.0;
            Some(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .bg(gpui::black())
                    .child(crate::ui::glass::wallpaper(image, fit))
                    .child(div().absolute().inset_0().bg(gpui::black().opacity(dim))),
            )
        });
        let root_bg = if wallpaper_layer.is_some() {
            gpui::black()
        } else {
            colors.editor_background
        };

        let wallpaper_settings = wallpaper_layer.is_some() && settings_modal.is_some();
        let content = v_flex()
            .relative()
            .overflow_hidden()
            .key_context(KEY_CONTEXT)
            .when(self.app_menu.is_some(), |view| {
                view.capture_key_down(cx.listener(|this, key: &gpui::KeyDownEvent, window, cx| {
                    if key.keystroke.key != "escape"
                        && !crate::ui::prompt::is_active(&window.context_stack())
                    {
                        this.app_menu = None;
                        cx.notify();
                    }
                }))
            })
            .on_action(cx.listener(Self::prompt_add_workspace))
            .on_action(cx.listener(Self::new_chat))
            .on_action(cx.listener(Self::close_active_chat))
            .on_action(cx.listener(Self::run_plugin_command))
            .on_action(cx.listener(Self::toggle_details))
            .on_action(cx.listener(Self::select_session))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(|this, _: &OpenPiSettings, window, cx| {
                this.open_settings_at(Section::Engine, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenMcpSettings, window, cx| {
                this.open_settings_at(Section::Mcp, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenLlamaManager, window, cx| {
                this.open_llama_manager(window, cx);
            }))
            .on_action(cx.listener(Self::open_pi_updates))
            .on_action(cx.listener(|this, _: &CloseSettings, _, cx| this.close_settings(cx)))
            .on_action(cx.listener(Self::open_session_search))
            .on_action(cx.listener(Self::open_switcher))
            .on_action(cx.listener(Self::toggle_left_dock))
            .on_action(cx.listener(Self::toggle_right_dock))
            .on_action(cx.listener(Self::toggle_files))
            .on_action(cx.listener(Self::toggle_changes))
            .on_action(cx.listener(Self::reload_sessions))
            .on_action(cx.listener(Self::reload_all_sessions))
            .on_action(
                cx.listener(|this, _: &crate::chat::ToggleTree, window, cx| {
                    if !this.showing_settings()
                        && !this.search_open
                        && let Some(chat) = this.active_chat.clone()
                    {
                        chat.update(cx, |chat, cx| chat.toggle_tree(window, cx));
                    }
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::chat::ToggleModelPicker, window, cx| {
                    if !this.showing_settings()
                        && !this.search_open
                        && let Some(chat) = this.active_chat.clone()
                    {
                        chat.update(cx, |chat, cx| chat.toggle_model_picker_from_hub(window, cx));
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let Some(drag) = &mut this.resizing_dock else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    this.resizing_dock = None;
                    this.save(cx);
                    cx.notify();
                    return;
                }
                let x = f32::from(event.position.x);
                let side = drag.side;
                let width = match side {
                    DockSide::Left => x,
                    DockSide::Right => f32::from(window.viewport_size().width) - x,
                };
                if this.docks.drag_resize(drag, width) {
                    if !this.docks.dock(side).open {
                        this.selection.clear();
                        this.resizing_dock = None;
                        this.refresh_visible_panels(cx);
                        this.focus_active_chat = true;
                        this.save(cx);
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.resizing_dock.take().is_some() {
                        this.save(cx);
                        cx.notify();
                    }
                }),
            )
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .on_action(|_: &Zoom, window, _| window.zoom_window())
            .on_action(|_: &ToggleFullScreen, window, _| window.toggle_fullscreen())
            .on_modifiers_changed(cx.listener(|this, event: &ModifiersChangedEvent, _, cx| {
                // ⌘ on macOS, Ctrl elsewhere, and nothing else held.
                let modifiers = &event.modifiers;
                let other = if cfg!(target_os = "macos") {
                    modifiers.control
                } else {
                    modifiers.platform
                };
                let held = modifiers.secondary() && !modifiers.shift && !modifiers.alt && !other;
                if held != this.command_held {
                    this.command_held = held;
                    cx.notify();
                }
            }))
            .size_full()
            .font_family(crate::settings::Settings::get(cx).ui_font_family.clone())
            .bg(root_bg)
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .text_color(colors.text)
            .text_size(px(14.))
            .line_height(px(21.))
            .children(wallpaper_layer)
            .child(self.render_title_bar(window, cx))
            .when(!wallpaper_settings, |root| {
                root.child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h(px(0.))
                        .track_focus(&self.focus_handle)
                        .children(self.render_dock(DockSide::Left, corners, cx))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .h_full()
                                .children(self.render_tab_bar(cx))
                                .children(notice)
                                .child(main),
                        )
                        .children(self.render_dock(DockSide::Right, corners, cx))
                        .children(self.render_closed_edge(cx)),
                )
            })
            .children(settings_modal)
            .children(self.render_switcher(cx))
            .children(
                self.session_menu
                    .as_ref()
                    .map(|menu| self.render_session_menu(menu, cx)),
            )
            .children(
                self.project_menu
                    .as_ref()
                    .map(|menu| self.render_project_menu(menu, cx)),
            )
            .children(
                self.panel_menu
                    .as_ref()
                    .map(|menu| self.render_panel_menu(menu, cx)),
            )
            .children(
                self.app_menu
                    .and_then(|menu| self.render_title_menu(menu, cx)),
            )
            .children(crate::ui::lightbox::render(window, cx))
            .children(crate::ui::toast::render(cx));
        crate::window_frame::decorate(content, window, cx)
    }
}

struct PanelMenu {
    kind: PanelKind,
    position: Point<Pixels>,
}

fn load_docks(path: &Path) -> Docks {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .map(|state| Docks::from_json(&state["docks"]))
        .unwrap_or_default()
}

/// `state.json` in the app data directory. App data lives apart from pi's own
/// files, as the principles require.
fn state_file_path() -> Option<PathBuf> {
    Some(sessions::app_data_directory()?.join("state.json"))
}

fn load_state(path: &Path) -> Vec<(PathBuf, bool)> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    let state: Value = match serde_json::from_slice(&bytes) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("iqpi: ignoring unreadable {}: {error}", path.display());
            return Vec::new();
        }
    };
    state["workspaces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|workspace| {
            // Versions up to 0.2.21 saved Windows paths as `\\?\C:\…`, which
            // never matched the folder pi keeps the project's sessions in.
            let path = platform::without_verbatim_prefix(Path::new(workspace["path"].as_str()?));
            Some((path, workspace["expanded"].as_bool().unwrap_or(true)))
        })
        .collect()
}

/// Step details start collapsed unless the user expanded them last time.
fn load_expand_details(path: &Path) -> bool {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|state| state["expandDetails"].as_bool())
        .unwrap_or(false)
}

/// The height the preview in the session tree was dragged to, if it was.
fn load_tree_preview_height(path: &Path) -> Option<f32> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|state| state["treePreviewHeight"].as_f64())
        .filter(|height| height.is_finite() && *height > 0.)
        .map(|height| height as f32)
}

pub(crate) use crate::platform::open_in_editor;
