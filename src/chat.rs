//! [INPUT]: 单个 Pi RPC 进程、编辑器、壁纸主题、wechat_guard 守卫、插件事件与原生微信桥接只读镜像。
//! [OUTPUT]: 同步会话、模型、命令、草稿、工具回执、用量提醒及微信渠道保活/静默指令与意外退出上报；镜像模式零子进程显示实时微信会话并能通过 127.0.0.1 直连收发，阻止分叉、克隆、编辑、重命名与自动重载。
//! [POS]: 会话限制渲染缓存并阻止活跃外部渠道被空闲休眠回收。内核更新后只重启空闲会话。镜像连接不占 Pi 进程，微信专用标签不休眠、不自动重载。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! One pi session: transcript, composer and its own `pi --mode rpc` process.

mod action_panel;
mod commands;
mod composer;
mod dialog;
mod edit;
mod find;
mod history;
mod log_viewer;
mod markdown_cache;
mod mentions;
mod message_actions;
mod milestone;
mod model_catalog;
mod model_picker;
mod model_sync;
mod notices;
mod overlays;
mod plugin_form;
mod plugin_prompt;
mod plugin_view;
mod remote;
mod runtime;
mod selection_menu;
mod slash;
mod snippets;
mod stream;
mod submission;
mod terminal;
mod terminal_art;
mod timeline;
mod tool_card;
mod tool_trace;
mod transcript;
mod tree;
mod usage;
mod usage_popup;
mod weixin_mirror;
mod weixin_mirror_render;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{
    AnyElement, App, AsyncApp, Context, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, Global, KeyBinding, ListAlignment, ListState, MouseButton, ScrollHandle,
    SharedString, Subscription, Task, UniformListScrollHandle, WeakEntity, Window, actions, div,
    list, px,
};
use serde_json::{Value, json};

pub(crate) use action_panel::Kind as AssistantAction;
#[cfg(test)]
use history::history_rows;
use markdown_cache::MarkdownCache;
use model_catalog::{Catalog, ModelInfo};
use model_picker::ModelPicker;
pub use runtime::{BadgeTone, RuntimeBadge};

use crate::attachments::{self, Picture};
use crate::jsonl::{JsonlMessage, JsonlProcess};
use crate::markdown;
use crate::pi::{self, Installation};
use crate::plugins::{self, CommandContext, PluginEvent, PluginRegistry};
use crate::selectable::{SelectableText, TextSelection};
use crate::session_links::{self, KnownProjects, LinkSpec, LinkState};
use crate::sessions;
use crate::text_input::{self, TextInput};
use crate::ui::prelude::*;
use crate::ui::{AnimationMode, AnimationTicker};

actions!(
    chat,
    [
        Submit,
        FollowUp,
        CancelRun,
        ToggleModelPicker,
        DismissModelPicker,
        CopySelection,
        SelectAllBlock,
        ToggleTree,
        Compact,
        TreeUp,
        TreeDown,
        TreeFirst,
        TreeLast,
        TreePreviousBranch,
        TreeNextBranch,
        TreeGo,
        TreeGoWithSummary,
        TreeFork,
        TreeClose,
        LogClose,
        SlashUp,
        SlashDown,
        SlashComplete,
        SlashDismiss,
        DialogUp,
        DialogDown,
        DialogConfirm,
        DialogCancel,
        ReleasePluginView,
        PromptCancel,
        OpenFind,
        FindNext,
        FindPrev,
        CloseFind,
    ]
);

const KEY_CONTEXT: &str = "Chat";
const MODEL_PICKER_CONTEXT: &str = "ModelPicker";
const TREE_CONTEXT: &str = "SessionTree";
const SLASH_CONTEXT: &str = "SlashMenu";
/// What the message field says while it is empty.
fn composer_placeholder() -> String {
    t!("chat-message-placeholder")
}
/// Ignore the chip click that arrives right after a click outside closed the picker.
const PICKER_REOPEN_GUARD: Duration = Duration::from_millis(250);
/// Upper bound of pi records applied per UI update, so a burst cannot hold
/// the foreground thread long enough to delay input.
const MAX_RECORDS_PER_UPDATE: usize = 256;
const LIST_OVERDRAW: f32 = 600.;
/// Horizontal row padding; the fork button sits in the left one.
const ROW_GUTTER: f32 = 28.;
const ROW_GROUP: &str = "chat-row";
const TOOL_OUTPUT_PREVIEW_LINES: usize = 12;
const TOOL_OUTPUT_PREVIEW_CHARS: usize = 2_000;

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("enter", Submit, Some(text_input::KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-enter"),
            FollowUp,
            Some(text_input::KEY_CONTEXT),
        ),
        KeyBinding::new("escape", CancelRun, Some(KEY_CONTEXT)),
        KeyBinding::new(&crate::keys::binding("cmd-f"), OpenFind, Some(KEY_CONTEXT)),
        KeyBinding::new("escape", CloseFind, Some(find::FIND_CONTEXT)),
        KeyBinding::new("shift-enter", FindPrev, Some(find::FIND_CONTEXT)),
        KeyBinding::new(
            "shift-enter",
            FindPrev,
            Some(&format!(
                "{} && {}",
                find::FIND_CONTEXT,
                text_input::KEY_CONTEXT
            )),
        ),
        KeyBinding::new("f3", FindNext, Some(find::FIND_CONTEXT)),
        KeyBinding::new("shift-f3", FindPrev, Some(find::FIND_CONTEXT)),
        KeyBinding::new("f3", FindNext, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-f3", FindPrev, Some(KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-m"),
            ToggleModelPicker,
            Some(KEY_CONTEXT),
        ),
        // Text selected in the transcript; the composer has its own cmd-c / cmd-a.
        KeyBinding::new(
            &crate::keys::binding("cmd-c"),
            CopySelection,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-a"),
            SelectAllBlock,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("escape", DismissModelPicker, Some(MODEL_PICKER_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-t"),
            ToggleTree,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-c"),
            Compact,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("up", TreeUp, Some(TREE_CONTEXT)),
        KeyBinding::new("k", TreeUp, Some(TREE_CONTEXT)),
        KeyBinding::new("down", TreeDown, Some(TREE_CONTEXT)),
        KeyBinding::new("j", TreeDown, Some(TREE_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-up"),
            TreeFirst,
            Some(TREE_CONTEXT),
        ),
        KeyBinding::new("home", TreeFirst, Some(TREE_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-down"),
            TreeLast,
            Some(TREE_CONTEXT),
        ),
        KeyBinding::new("end", TreeLast, Some(TREE_CONTEXT)),
        KeyBinding::new("left", TreePreviousBranch, Some(TREE_CONTEXT)),
        KeyBinding::new("right", TreeNextBranch, Some(TREE_CONTEXT)),
        KeyBinding::new("enter", TreeGo, Some(TREE_CONTEXT)),
        KeyBinding::new("alt-enter", TreeGoWithSummary, Some(TREE_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-enter"),
            TreeFork,
            Some(TREE_CONTEXT),
        ),
        KeyBinding::new("escape", TreeClose, Some(TREE_CONTEXT)),
        KeyBinding::new("escape", LogClose, Some(log_viewer::LOG_CONTEXT)),
        KeyBinding::new("up", SlashUp, Some(SLASH_CONTEXT)),
        KeyBinding::new("down", SlashDown, Some(SLASH_CONTEXT)),
        KeyBinding::new("tab", SlashComplete, Some(SLASH_CONTEXT)),
        KeyBinding::new("escape", SlashDismiss, Some(SLASH_CONTEXT)),
        KeyBinding::new("up", DialogUp, Some(dialog::DIALOG_CONTEXT)),
        KeyBinding::new("down", DialogDown, Some(dialog::DIALOG_CONTEXT)),
        KeyBinding::new("enter", DialogConfirm, Some(dialog::DIALOG_CONTEXT)),
        KeyBinding::new("escape", DialogCancel, Some(dialog::DIALOG_CONTEXT)),
        KeyBinding::new(
            "escape",
            ReleasePluginView,
            Some(plugin_view::PLUGIN_VIEW_CONTEXT),
        ),
        KeyBinding::new("escape", PromptCancel, Some(plugin_prompt::PROMPT_CONTEXT)),
    ]);
    // The terminal's copy shortcut on Linux; compact is Ctrl+Alt+C there (keys.rs).
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([KeyBinding::new(
        "ctrl-shift-c",
        CopySelection,
        Some(KEY_CONTEXT),
    )]);
}

/// Whether step details (thought text, tool output) start expanded, for all
/// chats. Steps themselves are always shown. Toggled from the title bar and
/// remembered by the hub; toggling also resets per-item choices.
pub struct DetailsExpanded {
    pub expanded: bool,
}

impl Global for DetailsExpanded {}

/// The height the user dragged the preview in the session tree to, for all
/// chats; `None` until then (the preview is as tall as its text, up to a
/// third of the tree). Remembered by the hub.
pub struct TreePreviewHeight(pub Option<f32>);

impl Global for TreePreviewHeight {}

/// Smallest preview, and the least the list above it keeps.
const TREE_PREVIEW_MIN: f32 = 60.;
const TREE_LIST_MIN: f32 = 90.;

fn details_expanded(cx: &App) -> bool {
    cx.try_global::<DetailsExpanded>()
        .is_some_and(|details| details.expanded)
}

enum Connection {
    Ready(JsonlProcess),
    Hibernated,
    Restarting,
    Terminal,
    Failed(String),
    Exited(String),
    ExternalMirror,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChatStatus {
    Ready,
    Busy,
    Stopped,
}

/// 与连接状态分开。后台运行不等于正在等用户回答。
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum SessionActivity {
    #[default]
    Idle,
    Working,
    Waiting,
    Failed,
    Terminal,
}

/// Semantic changes the sidebar cares about. Streaming text does not emit.
pub enum ChatEvent {
    /// Title, session file or running state changed.
    Changed,
    /// 新提问或排队消息已写入 Pi。唤醒会话，普通流式更新不唤醒。
    Submitted,
    /// pi finished all automatic work; the session file is up to date.
    Settled,
    /// 原生终端退出时发现 Pi 安装发生了变化。
    InstallationChanged,
    /// `/new`: start a new session in the same project.
    NewSession,
    /// Pi 已确认分叉后的文件。仅用于当前项目的分组继承。
    Branched { parent: PathBuf, file: PathBuf },
    /// A session link in a tool call was clicked; `workspace` is a project
    /// in the sidebar.
    OpenSession { workspace: PathBuf, file: PathBuf },
    /// 导入已核对的本地会话。添加项目后在新标签中打开。
    Imported { workspace: PathBuf, file: PathBuf },
    /// 设置已应用。仅当原会话仍在前台时恢复输入焦点。
    AssistantApplied,
    /// `/login [provider]` or `/logout`: the app's provider settings.
    Login { provider: Option<String> },
    /// 当前会话发出的 `/wechat start|login`，由主窗口协同清理僵死锁与平滑接管旧会话。
    WechatCommand { command: String },
    /// 当前会话显式发出了 `/wechat stop|logout`，解除主窗口自动重连宿主绑定。
    WechatStopped,
    /// Pi 子进程非主动关闭地意外退出，供主窗口判定是否自动恢复微信常驻会话。
    ProcessExited,
    /// 微信专用标签中请求启动/停止/重启本地桥接守护进程。
    WeixinAction(crate::weixin_bridge::BridgeAction),
    /// 微信专用标签通过 127.0.0.1 直连发送文本与图片。
    WeixinSend {
        text: String,
        images: Vec<(String, String)>,
        sync_to_weixin: bool,
    },
    /// 微信专用标签请求中止当前微信桥接后台运行。
    WeixinAbort,
    /// 微信专用标签请求加载 `pi-weixin-bridge` 可用模型列表。
    WeixinRequestModels { refresh: bool },
    /// 微信专用标签请求切换后台会话模型。
    WeixinSetModel { provider: String, model_id: String },
    /// 微信专用标签请求切换后台思考档位。
    WeixinSetThinkingLevel { level: String },
    /// 微信专用标签请求重置会话并开启新对话。
    WeixinNewSession,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SummaryKind {
    Compaction,
    Branch,
}

#[derive(Clone, PartialEq)]
enum SummaryState {
    Running,
    Done,
    Failed(String),
    Aborted,
}

use tool_trace::ToolLog;

/// The session tree overlay (`/tree`, ⌘⇧T).
struct TreeView {
    /// `None` until `get_entries` answers.
    lines: Option<Vec<tree::TreeLine>>,
    selected: usize,
    scroll: ScrollHandle,
    scroll_to_selected: bool,
    focus: FocusHandle,
    /// Tracks the preview under the list, for its size when a drag starts.
    preview_scroll: ScrollHandle,
    /// Height of the preview, once dragged (see `TreePreviewHeight`).
    preview_height: Option<f32>,
    /// A drag of the preview's top edge: the pointer's y and the preview's
    /// height when it started, and the height the list and the preview share.
    preview_drag: Option<(f32, f32, f32)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToolStatus {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Info,
    Process,
    Stopped,
    Warning,
    Error,
}

/// 实时行按顺序追加。拒收时原位替换，队列出队和插入历史时统一校正索引。
enum Row {
    User {
        text: SharedString,
        /// 首次展示时还原附件标签，后续重绘不再访问临时目录。
        display: std::cell::OnceCell<SharedString>,
        steering: bool,
        follow_up: bool,
        /// 共享本次实际发送的图片，也兼容旧会话的本地路径。
        images: Vec<Picture>,
        /// When it was sent, Unix ms.
        at: Option<i64>,
    },
    Assistant {
        /// When pi started answering, Unix ms.
        at: Option<i64>,
        text: String,
        /// Thinking content blocks, in order.
        thinking: Vec<String>,
        streaming: bool,
        /// 含工具调用的助手消息属于中间过程，不能成为最终答复。
        calls_tools: bool,
        error: Option<String>,
        /// Thoughts the user opened or closed (index into `split_thoughts`),
        /// overriding the global default. Kept in the row so they survive
        /// scrolling the virtualized list.
        thought_overrides: BTreeMap<usize, bool>,
        /// Measured while the answer was being written.
        speed: Option<Speed>,
    },
    Tool {
        /// 用户主动运行的命令单独显示，不能随模型过程折叠。
        manual: bool,
        name: String,
        detail: String,
        status: ToolStatus,
        output: String,
        /// Images the tool returned (e.g. `read` on a picture).
        images: Vec<Picture>,
        /// The user's choice; `None` follows the global default.
        expanded: Option<bool>,
        /// The tool call id when a plugin draws a live view in this row.
        view: Option<SharedString>,
        /// Everything the tool printed, for the log viewer.
        // 仅工具分配完整日志，普通气泡和状态行不为其保留空间。
        log: Box<ToolLog>,
        /// Other pi sessions this call points to (see `session_links`).
        links: Vec<LinkSpec>,
    },
    Unsent {
        draft: text_input::Draft,
        reason: String,
    },
    Extension {
        during_run: bool,
        name: SharedString,
        text: SharedString,
        images: Vec<Picture>,
    },
    Notice {
        tone: Tone,
        text: String,
    },
    /// A compaction (manual or automatic) or a branch summary.
    Summary {
        during_run: bool,
        kind: SummaryKind,
        state: SummaryState,
        summary: String,
        tokens_before: Option<u64>,
        tokens_after: Option<u64>,
        expanded: bool,
    },
    /// A question from an extension (see `dialog`).
    Dialog(dialog::DialogRow),
}

/// How fast an answer came: the tokens the model wrote and how long that
/// took. Known only for answers written while the session is open; pi does
/// not record when the first token arrived.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Speed {
    tokens: u64,
    seconds: f32,
}

impl Speed {
    /// Shorter than this a measurement says more about how the events were
    /// batched than about the model.
    const SHORTEST: Duration = Duration::from_millis(500);

    /// From the first piece of output to the end of the message. A model
    /// that reasons without showing it has been writing since the message
    /// started, and its hidden tokens are in `output`, so then the clock
    /// starts there.
    fn measure(
        output: u64,
        hidden_reasoning: bool,
        started: Instant,
        first_output: Option<Instant>,
        ended: Instant,
    ) -> Option<Self> {
        let from = if hidden_reasoning {
            started
        } else {
            first_output?
        };
        let elapsed = ended.checked_duration_since(from)?;
        (output > 0 && elapsed >= Self::SHORTEST).then_some(Self {
            tokens: output,
            seconds: elapsed.as_secs_f32(),
        })
    }

    /// `48 tok/s`, or `7.4 tok/s` for a slow one.
    fn label(&self) -> String {
        let rate = self.tokens as f32 / self.seconds;
        let rate = if rate < 10. {
            format!("{rate:.1}")
        } else {
            format!("{rate:.0}")
        };
        t!("chat-speed-rate", rate = rate)
    }

    /// `1.2k tokens in 25.7 s`.
    fn detail(&self) -> String {
        t!(
            "chat-speed-detail",
            tokens = format_tokens(self.tokens),
            seconds = format!("{:.1}", self.seconds)
        )
    }
}

/// A fork in progress: pi forks only from a user message, so a fork from
/// any other item continues after its turn (or clones the whole branch when
/// it is in the last turn).
enum Forking {
    /// Waiting for `get_fork_messages` to find the entry id of a user message.
    Resolving {
        /// Position among user messages, counted from the last one.
        from_end: usize,
        text: String,
        /// Put the message back in the composer (a fork from that message).
        edit: bool,
    },
    /// `fork` or `clone` was sent.
    Switching { edit: bool },
}

/// A move to a transcript message (the row's "go back here" button), waiting
/// for `get_entries` to find the message's entry.
struct Jumping {
    kind: tree::NodeKind,
    /// Position among the transcript's messages of this kind, counted from
    /// the last one.
    from_end: usize,
    text: String,
}

pub struct ChatView {
    /// How plugins name this open session (`sessions.*`).
    handle: String,
    /// pi commands sent for plugins, by request id.
    plugin_calls: HashMap<String, remote::PluginCall>,
    workspace: PathBuf,
    session_file: Option<PathBuf>,
    session_id: Option<String>,
    action_panel: Option<action_panel::Panel>,
    session_models: Option<Vec<String>>,
    session_name: Option<String>,
    first_user_title: Option<String>,
    installation: Installation,
    connection: Connection,
    received_state: bool,
    loading_history: bool,
    /// A prompt was sent and pi has not started (or rejected) it yet.
    pending_prompt: bool,
    pending_draft: Option<submission::PendingDraft>,
    /// Set when rows were replaced wholesale; the list must be reset, not spliced.
    needs_list_reset: bool,
    /// The history from `get_messages` is in `rows`.
    history_loaded: bool,
    /// A line from session search to scroll to once the history is shown.
    reveal: Option<String>,
    /// After scrolling to the message: move this far into it (share of its
    /// height) once it has been laid out, so the line itself is in view.
    reveal_within: Option<(usize, f32)>,
    model: Option<ModelInfo>,
    thinking_level: Option<String>,
    thinking_levels: Vec<SharedString>,
    available_models: Catalog,
    model_sync: model_sync::ModelSync,
    model_picker: Option<ModelPicker>,
    /// `set_model` was sent and not answered yet.
    switching_model: bool,
    forking: Option<Forking>,
    jumping: Option<Jumping>,
    /// The session switched to a fork; the sidebar should reload its list.
    forked: bool,
    branch_state: Option<(String, PathBuf)>,
    pending_jsonl_export: Option<(String, crate::pi::sdk::Snapshot, PathBuf)>,
    /// Built-in commands plus pi's (`get_commands`).
    slash_commands: Vec<slash::SlashCommand>,
    dynamic_commands: Option<usize>,
    runtime: runtime::Runtime,
    slash_highlight: usize,
    /// Composer text at which the user closed the menu with Esc.
    slash_dismissed: Option<SharedString>,
    slash_scroll: UniformListScrollHandle,
    mentions: mentions::MentionState,
    snippets_popover: Option<snippets::SnippetsPopover>,
    snippets_closed_at: Option<Instant>,
    find_bar: Option<find::FindBar>,
    compacting: bool,
    tree: Option<TreeView>,
    /// The full output of one tool call (the row's log button).
    log_viewer: Option<log_viewer::LogViewer>,
    /// The tool call the log viewer shows just ended: load its full log.
    log_finished: Option<usize>,
    /// A tree navigation prompt in flight: request id and the text to put
    /// back into the composer (when moving to a user message).
    navigating: Option<(String, Option<String>)>,
    /// For the answer being written: when its message started and when its
    /// first output arrived (see `Speed`).
    answer_clock: Option<(Instant, Option<Instant>)>,
    /// The speed of the last answer measured in this session.
    last_speed: Option<Speed>,
    usage_stats: Option<usage::Stats>,
    usage_extra: Option<usage::Extra>,
    /// Free tokens below which pi compacts, `None` when auto-compaction is off.
    compaction_reserve: Option<u64>,
    usage_open: bool,
    usage_closed_at: Option<Instant>,
    /// `/session` asked for the stats; show them as a notice too.
    stats_notice: bool,
    /// Re-renders the open popover every second for the cache countdown.
    _usage_tick: Task<()>,
    picker_closed_at: Option<Instant>,
    running: bool,
    turn_started: Option<Instant>,
    milestone_expanded: HashSet<usize>,
    rows: Vec<Row>,
    timeline: timeline::Timeline,
    copied: Option<message_actions::Copied>,
    editing: Option<edit::Revision>,
    list_state: ListState,
    active_assistant: Option<usize>,
    tool_rows: HashMap<String, usize>,
    next_request_id: u64,
    composer: Entity<TextInput>,
    attaching: bool,
    queued_attachments: std::collections::VecDeque<attachments::AttachmentBatch>,
    narrow_composer: bool,
    transcript_width: f32,
    focus_handle: FocusHandle,
    _events_task: Task<()>,
    wechat_auto_start: bool,
    wechat_session_expired: bool,
    _wechat_start_task: Task<()>,
    _composer_subscription: Subscription,
    _attachment_subscription: Subscription,
    plugins: Entity<PluginRegistry>,
    _plugins_subscription: Subscription,
    /// What each linked session file turned out to be (see `session_links`).
    link_states: HashMap<PathBuf, LinkState>,
    /// Links can open once their project is added to the sidebar.
    _projects_subscription: Subscription,
    _details_subscription: Subscription,
    /// Fonts and the theme change row heights and colors: re-measure.
    _appearance_subscriptions: [Subscription; 3],
    markdown_cache: MarkdownCache,
    selection: Entity<TextSelection>,
    _selection_subscription: Subscription,
    _media_subscription: Subscription,
    animation: AnimationTicker,
    /// The extension dialog pi is waiting on.
    dialog: Option<dialog::PendingDialog>,
    /// Move focus to the new dialog on the next render.
    focus_dialog: bool,
    /// Free text typed for a select; answers the input it leads to.
    queued_dialog_answer: Option<String>,
    /// Keyboard focus of the plugin view the user clicked into.
    view_focus: FocusHandle,
    /// The call whose view has the keyboard, and the modifiers it last saw.
    focused_view: Option<(SharedString, gpui::Modifiers)>,
    _frames_subscription: Subscription,
    /// Fields of plugin prompts open in this chat's tool calls.
    prompt_fields: Vec<plugin_prompt::PromptField>,
    /// Move focus to the newest prompt on the next render.
    focus_prompt: bool,
    /// Read-only/loopback-backed mirror of the native pi-weixin-bridge session.
    weixin_mirror: Option<weixin_mirror::WeixinMirrorState>,
}

impl EventEmitter<ChatEvent> for ChatView {}

impl ChatView {
    /// Starts pi right away: a new session, or `session_file` resumed with its history.
    pub fn new(
        workspace: PathBuf,
        session_file: Option<PathBuf>,
        installation: Installation,
        plugins: Entity<PluginRegistry>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut this = Self::create(
            workspace,
            session_file,
            installation,
            plugins,
            Connection::Failed(String::new()),
            false,
            false,
            None,
            cx,
        );
        this.start_process(cx);
        this.refresh_placeholder(cx);
        this.reset_timeline(true);
        this
    }

    /// Opens a read-only/loopback-backed mirror of the native
    /// `pi-weixin-bridge` session. It never starts a Pi RPC process.
    pub fn new_weixin_mirror(
        workspace: PathBuf,
        probe: crate::weixin_bridge::BridgeProbe,
        plugins: Entity<PluginRegistry>,
        cx: &mut Context<Self>,
    ) -> Self {
        let session_file = probe.session.path.clone();
        let mirror = weixin_mirror::WeixinMirrorState::new(probe);
        let mut this = Self::create(
            workspace,
            session_file,
            Installation::mirror_placeholder(),
            plugins,
            Connection::ExternalMirror,
            true,
            true,
            Some(mirror),
            cx,
        );
        this.sync_weixin_model_state();
        this.refresh_placeholder(cx);
        this.reset_timeline(true);
        this
    }

    #[allow(clippy::too_many_arguments)]
    fn create(
        workspace: PathBuf,
        session_file: Option<PathBuf>,
        installation: Installation,
        plugins: Entity<PluginRegistry>,
        connection: Connection,
        received_state: bool,
        history_loaded: bool,
        weixin_mirror: Option<weixin_mirror::WeixinMirrorState>,
        cx: &mut Context<Self>,
    ) -> Self {
        let composer = cx.new(|cx| TextInput::new(composer_placeholder(), cx).with_attachments());
        // The send button's state depends on composer text, cursor, and attachment count.
        let mut prev_composer: Option<(SharedString, Option<usize>, usize)> = None;
        let composer_subscription = cx.observe(&composer, move |this, composer, cx| {
            let (text, cursor, images) = {
                let comp = composer.read(cx);
                (comp.text(), comp.cursor(), comp.images().count())
            };
            let next = (text.clone(), cursor, images);
            if prev_composer.as_ref() == Some(&next) {
                return;
            }
            let text_changed = prev_composer
                .as_ref()
                .is_none_or(|(prev, _, _)| prev != &text);
            prev_composer = Some(next);
            if text_changed {
                if this.slash_dismissed.as_ref().is_some_and(|d| d != &text) {
                    this.slash_dismissed = None;
                }
                if this
                    .mentions
                    .dismissed
                    .as_deref()
                    .is_some_and(|d| d != text.as_ref())
                {
                    this.mentions.dismissed = None;
                }
                this.slash_highlight = 0;
                this.mentions.highlight = 0;
            }
            this.maybe_refresh_mentions(cx);
            this.sync_composer_menu_passthrough(cx);
            cx.notify();
        });
        let attachment_subscription = cx.subscribe(
            &composer,
            |this, _, batch: &attachments::AttachmentBatch, cx| {
                this.enqueue_attachments(batch.clone(), cx);
            },
        );
        // Plugin buttons in the composer reflect plugin state (e.g. recording),
        // and plugin prompts open and close in tool calls.
        let plugins_subscription = cx.observe(&plugins, |this, _, cx| {
            this.sync_plugin_prompts(cx);
            cx.notify();
        });
        // Plugin views repaint with every frame.
        let frames = plugins.read(cx).frames().clone();
        let frames_subscription = cx.observe(&frames, |_, _, cx| cx.notify());
        // The global default wins again: forget per-item choices. Heights change.
        let details_subscription = cx.observe_global::<DetailsExpanded>(|this, cx| {
            for row in &mut this.rows {
                match row {
                    Row::Assistant {
                        thought_overrides, ..
                    } => thought_overrides.clear(),
                    Row::Tool { expanded, .. } => *expanded = None,
                    _ => {}
                }
            }
            this.timeline = timeline::Timeline::new(details_expanded(cx));
            this.reset_timeline(false);
            if this.find_bar.is_some() {
                this.refresh_find_matches(cx);
            }
            cx.notify();
        });
        let appearance_subscriptions = [
            cx.observe_global::<crate::settings::Settings>(|this, cx| {
                this.list_state.reset(this.timeline.len());
                cx.notify();
            }),
            cx.observe_global::<crate::ui::Theme>(|this, cx| {
                this.list_state.reset(this.timeline.len());
                cx.notify();
            }),
            // Another language: the texts that were made once are made again.
            cx.observe_global::<crate::i18n::UserLanguages>(|this, cx| {
                this.refresh_placeholder(cx);
                let builtin = slash::builtin();
                for command in &mut this.slash_commands {
                    if command.source == slash::Source::Terminal {
                        command.set_description(t!("slash-terminal-guide"));
                        continue;
                    }
                    let fresh = builtin.iter().find(|fresh| {
                        matches!(command.source, slash::Source::App) && fresh.name == command.name
                    });
                    if let Some(fresh) = fresh {
                        command.set_description(fresh.description.clone());
                        command.arguments = fresh.arguments.clone();
                    }
                }
                this.list_state.reset(this.timeline.len());
                cx.notify();
            }),
        ];
        let focus_handle = cx.focus_handle();
        // Relative file links in answers point into the project.
        let link_base = workspace.clone();
        let selection =
            cx.new(|_| TextSelection::new(focus_handle.clone()).with_link_base(link_base));
        let selection_subscription = cx.observe(&selection, |_, _, cx| cx.notify());
        let media = crate::ui::media::init(cx);
        let mut seen_media_seq = media.read(cx).change_seq();
        let media_subscription = cx.observe(&media, move |this, media, cx| {
            let top = this.list_state.logical_scroll_top();
            let count = this.timeline.len();
            let (sources, fallback_all) = {
                let store = media.read(cx);
                match store.updates_since(seen_media_seq) {
                    Some((seq, list)) => {
                        seen_media_seq = seq;
                        if list.is_empty() {
                            return;
                        }
                        (list, false)
                    }
                    None => {
                        seen_media_seq = store.change_seq();
                        (Vec::new(), true)
                    }
                }
            };
            let matches_row = |row: &Row| -> bool {
                let (text, has_images): (&str, bool) = match row {
                    Row::Assistant { text, .. } => (text.as_str(), false),
                    Row::User { text, images, .. } => (text.as_str(), !images.is_empty()),
                    Row::Extension { text, images, .. } => (text.as_ref(), !images.is_empty()),
                    _ => return false,
                };
                if fallback_all {
                    return has_images || crate::ui::media::may_contain_media(text);
                }
                sources.iter().any(|src| match src {
                    crate::ui::media::MediaSource::Remote(url) => {
                        has_images || text.contains(url.as_ref())
                    }
                    crate::ui::media::MediaSource::Local(path) => {
                        has_images || crate::ui::media::local_path_matches_text(path, text)
                    }
                    crate::ui::media::MediaSource::Inline { .. } => {
                        has_images || crate::ui::media::may_contain_media(text)
                    }
                })
            };
            let media_rows: Vec<usize> = this
                .rows
                .iter()
                .enumerate()
                .filter_map(|(row_idx, row)| matches_row(row).then_some(row_idx))
                .collect();
            if !media_rows.is_empty() {
                for row_idx in media_rows {
                    this.invalidate_row(row_idx);
                }
                if top.item_ix < count {
                    this.list_state.scroll_to(top);
                }
                cx.notify();
            }
        });
        Self {
            handle: remote::next_handle(),
            plugin_calls: HashMap::new(),
            workspace,
            session_file,
            session_name: None,
            first_user_title: None,
            installation,
            connection,
            received_state,
            session_id: None,
            action_panel: None,
            session_models: None,
            loading_history: false,
            forking: None,
            jumping: None,
            forked: false,
            branch_state: None,
            pending_jsonl_export: None,
            slash_commands: slash::builtin(),
            dynamic_commands: None,
            runtime: runtime::Runtime::default(),
            slash_highlight: 0,
            slash_dismissed: None,
            slash_scroll: UniformListScrollHandle::new(),
            mentions: mentions::MentionState::default(),
            snippets_popover: None,
            snippets_closed_at: None,
            find_bar: None,
            compacting: false,
            tree: None,
            log_viewer: None,
            log_finished: None,
            navigating: None,
            answer_clock: None,
            last_speed: None,
            usage_stats: None,
            usage_extra: None,
            compaction_reserve: None,
            usage_open: false,
            usage_closed_at: None,
            stats_notice: false,
            _usage_tick: Task::ready(()),
            pending_prompt: false,
            pending_draft: None,
            needs_list_reset: false,
            history_loaded,
            reveal: None,
            reveal_within: None,
            model: None,
            thinking_level: None,
            thinking_levels: Vec::new(),
            available_models: Catalog::Idle,
            model_sync: model_sync::ModelSync::default(),
            model_picker: None,
            switching_model: false,
            picker_closed_at: None,
            running: false,
            turn_started: None,
            milestone_expanded: HashSet::new(),
            rows: Vec::new(),
            timeline: timeline::Timeline::new(details_expanded(cx)),
            copied: None,
            editing: None,
            list_state: ListState::new(0, ListAlignment::Bottom, px(LIST_OVERDRAW)),
            active_assistant: None,
            tool_rows: HashMap::new(),
            next_request_id: 0,
            composer,
            attaching: false,
            queued_attachments: Default::default(),
            narrow_composer: false,
            transcript_width: crate::settings::DEFAULT_CONTENT_WIDTH,
            focus_handle,
            _events_task: Task::ready(()),
            wechat_auto_start: false,
            wechat_session_expired: false,
            _wechat_start_task: Task::ready(()),
            _composer_subscription: composer_subscription,
            _attachment_subscription: attachment_subscription,
            plugins,
            _plugins_subscription: plugins_subscription,
            link_states: HashMap::new(),
            _projects_subscription: cx.observe_global::<KnownProjects>(|_, cx| cx.notify()),
            _details_subscription: details_subscription,
            _appearance_subscriptions: appearance_subscriptions,
            markdown_cache: MarkdownCache::default(),
            selection,
            _selection_subscription: selection_subscription,
            _media_subscription: media_subscription,
            animation: AnimationTicker::default(),
            dialog: None,
            focus_dialog: false,
            queued_dialog_answer: None,
            view_focus: cx.focus_handle(),
            focused_view: None,
            _frames_subscription: frames_subscription,
            prompt_fields: Vec::new(),
            focus_prompt: false,
            weixin_mirror,
        }
    }

    pub fn composer_focus_handle(&self, cx: &App) -> FocusHandle {
        if self.dialog.is_none()
            && let Some(panel) = &self.action_panel
        {
            return panel.focus_handle(&self.focus_handle, cx);
        }
        self.composer.read(cx).focus_handle(cx)
    }

    /// Text a plugin sends to the composer of the active chat.
    pub fn apply_plugin_edit(&mut self, event: &PluginEvent, cx: &mut Context<Self>) {
        match event {
            PluginEvent::ComposerInsert {
                text,
                replace_last,
                space_before,
            } => self.composer.update(cx, |composer, cx| {
                composer.insert_text(text, *replace_last, *space_before, cx)
            }),
            PluginEvent::ComposerSetText(text) => {
                let text = text.clone();
                self.composer
                    .update(cx, |composer, cx| composer.set_text(text, cx));
            }
            PluginEvent::Notify { .. } | PluginEvent::Request(_) => {}
        }
    }

    fn run_plugin_command(&mut self, command: &str, cx: &mut Context<Self>) {
        let context = CommandContext {
            workspace: Some(self.workspace.clone()),
            session: self.session_file.clone(),
        };
        self.plugins.update(cx, |registry, cx| {
            registry.run_command(command, context, cx)
        });
    }

    /// Renames the session through pi (`set_session_name`). Returns false if not ready.
    pub fn rename(&mut self, name: &str) -> bool {
        if self.is_weixin_bridge_tab() || !matches!(self.connection, Connection::Ready(_)) {
            return false;
        }
        self.send(json!({ "type": "set_session_name", "name": name }))
            .is_ok()
    }

    pub fn set_session_name(&mut self, name: &str) {
        let trimmed = name.trim();
        self.session_name = (!trimmed.is_empty()).then(|| trimmed.to_owned());
    }

    pub fn toggle_model_picker_from_hub(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_model_picker(&ToggleModelPicker, window, cx);
    }

    pub fn workspace(&self) -> &Path {
        &self.workspace
    }

    /// Drops the underlying pi RPC process so any session file
    /// handles are released before deleting or closing on Windows.
    pub fn disconnect(&mut self) {
        if self.is_external_mirror() {
            return;
        }
        self._events_task = Task::ready(());
        self._wechat_start_task = Task::ready(());
        self.wechat_auto_start = false;
        self.connection = Connection::Exited(String::new());
    }

    /// 提取活跃的 pi RPC 进程句柄用于退出时并发优雅停机。
    pub fn take_process_for_shutdown(&mut self) -> Option<crate::jsonl::JsonlProcess> {
        if self.is_external_mirror() {
            return None;
        }
        self._events_task = Task::ready(());
        self._wechat_start_task = Task::ready(());
        self.wechat_auto_start = false;
        match std::mem::replace(&mut self.connection, Connection::Exited(String::new())) {
            Connection::Ready(process) => Some(process),
            other => {
                self.connection = other;
                None
            }
        }
    }

    pub fn has_active_channel(&self) -> bool {
        self.wechat_auto_start || self.runtime.has_active_channel()
    }

    pub fn has_wechat_active(&self) -> bool {
        self.runtime.has_wechat_active()
    }

    pub fn has_wechat_connected(&self) -> bool {
        self.runtime.has_wechat_connected()
    }

    pub fn has_slash_command(&self, name: &str) -> bool {
        self.slash_commands.iter().any(|cmd| cmd.name == name)
    }

    pub fn agent_directory(&self) -> Option<PathBuf> {
        self.installation
            .launch
            .agent_directory()
            .or_else(|| crate::sessions::home_directory().map(|h| h.join(".pi").join("agent")))
    }

    pub fn set_wechat_auto_start(&mut self, enabled: bool) {
        self.wechat_auto_start = enabled;
    }

    pub fn wechat_session_expired(&self) -> bool {
        self.wechat_session_expired
    }

    /// 静默向已加载扩展下发命令（不写用户消息行，不修改标题与草稿）。
    pub fn send_extension_command(&mut self, command: &str) -> Result<String, String> {
        let Some((name, _)) = slash::parse(command) else {
            return Err("extension command must start with '/'".to_string());
        };
        if !self.has_slash_command(name) {
            return Err(format!("extension command /{name} is not available"));
        }
        self.send(json!({ "type": "prompt", "message": command }))
    }

    /// Read-only/loopback-backed WeChat bridge mirror tab.
    pub fn is_external_mirror(&self) -> bool {
        matches!(self.connection, Connection::ExternalMirror)
    }

    pub fn can_hibernate(&self) -> bool {
        !self.is_external_mirror()
            && !self.is_weixin_bridge_tab()
            && matches!(self.connection, Connection::Ready(_))
            && self.received_state
            && self.can_modify_session()
            && self.action_panel.is_none()
            && self.session_file.is_some()
            && !self.handing_off()
            && !self.has_active_channel()
    }

    /// 释放空闲后台会话的 Pi 子进程，清理 Markdown 排版缓存，保留已渲染消息、滚动位置与输入草稿。
    pub fn hibernate(&mut self) -> bool {
        if !self.can_hibernate() {
            return false;
        }
        self._events_task = Task::ready(());
        self._wechat_start_task = Task::ready(());
        self.markdown_cache.clear();
        self.connection = Connection::Hibernated;
        true
    }

    /// 隐藏到托盘后清空后台会话 Markdown 解析与宽测缓存；切回时自动按可见行即时恢复，不影响会话状态与微信保活。
    pub fn trim_inactive_caches(&mut self) {
        self.markdown_cache.clear();
    }

    fn preload_highlight_for_rows(&self) {
        for row in &self.rows {
            let hit = match row {
                Row::Assistant { text, .. } => crate::highlight::maybe_preload_for_text(text),
                Row::User { text, .. } => crate::highlight::maybe_preload_for_text(text),
                _ => false,
            };
            if hit {
                break;
            }
        }
    }

    /// 切回休眠会话时透明重连 Pi 子进程，不清空已有对话行与输入草稿。
    pub fn wake(&mut self, cx: &mut Context<Self>) {
        if self.is_external_mirror() {
            return;
        }
        if matches!(self.connection, Connection::Hibernated) {
            self.start_process(cx);
            cx.notify();
        }
    }

    /// Scrolls to the newest message containing `line` (from session
    /// search), now or once the history has loaded. A line on another branch
    /// of the tree is not in the transcript; then nothing moves.
    pub fn reveal_line(&mut self, line: String, cx: &mut Context<Self>) {
        self.reveal = Some(line);
        if self.history_loaded || self.session_file.is_none() {
            self.apply_reveal();
        }
        cx.notify();
    }

    /// The session links of a tool row: a button per link, or the reason it
    /// can't open.
    fn render_session_links(
        &self,
        index: usize,
        links: &[LinkSpec],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if links.is_empty() {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let projects = cx.try_global::<KnownProjects>();
        let items = links.iter().enumerate().map(|(position, link)| {
            let state = self
                .link_states
                .get(&link.file)
                .cloned()
                .unwrap_or(LinkState::Checking);
            let shown = sessions::display_path(&link.file);
            // (label, sidebar project, short reason, tooltip)
            let (title, target, reason, tooltip_text) = match state {
                LinkState::Checking => (
                    link.label.clone().unwrap_or(shown.clone()),
                    None,
                    None,
                    t!("chat-link-checking", session = shown),
                ),
                LinkState::Unavailable { short, long } => (
                    link.label.clone().unwrap_or(shown.clone()),
                    None,
                    Some(short),
                    long,
                ),
                LinkState::Session { workspace, title } => {
                    let label = link.label.as_ref().map_or(title.clone(), |label| {
                        if title.is_empty() {
                            label.clone()
                        } else {
                            format!("{label}: {title}")
                        }
                    });
                    match projects.and_then(|projects| projects.find(&workspace)) {
                        Some(project) => (
                            label,
                            Some(project.clone()),
                            None,
                            t!("chat-link-open", session = shown),
                        ),
                        None => {
                            let name = workspace
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_else(|| sessions::display_path(&workspace));
                            (
                                label,
                                None,
                                Some(t!("chat-link-project-missing", project = name)),
                                t!(
                                    "chat-link-add-project",
                                    folder = sessions::display_path(&workspace)
                                ),
                            )
                        }
                    }
                }
            };
            let is_current = self.session_file.as_deref() == Some(link.file.as_path());
            let openable = target.is_some() && !is_current;
            let tooltip_text = if is_current {
                t!("chat-link-current")
            } else {
                tooltip_text
            };
            let file = link.file.clone();
            h_flex()
                .gap(px(8.))
                .min_w(px(0.))
                .child(
                    h_flex()
                        .id(ElementId::Name(
                            format!("session-link:{index}:{position}").into(),
                        ))
                        .flex_none()
                        .max_w(px(360.))
                        .gap(px(5.))
                        .h(px(22.))
                        .px(px(7.))
                        .rounded(px(5.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .when(openable, |this| {
                            this.cursor_pointer()
                                .bg(colors.element_background)
                                .hover(|style| style.bg(colors.element_hover))
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    if let Some(workspace) = target.clone() {
                                        cx.emit(ChatEvent::OpenSession {
                                            workspace,
                                            file: file.clone(),
                                        });
                                    }
                                }))
                        })
                        .when(!openable, |this| this.opacity(0.6))
                        .tooltip(Tooltip::text(tooltip_text))
                        .child(Icon::new(IconName::Message).size(IconSize::XSmall).color(
                            if openable {
                                Color::Accent
                            } else {
                                Color::Muted
                            },
                        ))
                        .child(
                            Label::new(title)
                                .size(LabelSize::XSmall)
                                .color(if openable {
                                    Color::Default
                                } else {
                                    Color::Muted
                                })
                                .truncate(),
                        ),
                )
                .when_some(reason, |this, reason| {
                    this.child(
                        div().flex_1().min_w(px(0.)).child(
                            Label::new(reason)
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder)
                                .truncate(),
                        ),
                    )
                })
        });
        Some(
            v_flex()
                .gap(px(4.))
                .px(px(8.))
                .py(px(6.))
                .border_t_1()
                .border_color(colors.border_variant)
                .children(items)
                .into_any_element(),
        )
    }

    fn apply_reveal(&mut self) {
        let Some(line) = self.reveal.take() else {
            return;
        };
        let found = self.rows.iter().enumerate().rev().find_map(|(index, row)| {
            let text: &str = match row {
                Row::User { text, .. } => text,
                Row::Assistant { text, .. } => text,
                Row::Extension { text, .. } => text,
                _ => return None,
            };
            let at = text.find(line.as_str())?;
            Some((index, at as f32 / text.len().max(1) as f32))
        });
        if let Some((row, share)) = found {
            if self.timeline.position(row).is_none() {
                self.set_turn_open(row, true);
            }
            let Some(item_ix) = self.timeline.position(row) else {
                return;
            };
            self.list_state.scroll_to(gpui::ListOffset {
                item_ix,
                offset_in_item: px(0.),
            });
            self.reveal_within = (share > 0.05).then_some((item_ix, share));
        }
    }

    pub fn session_file(&self) -> Option<&Path> {
        self.session_file.as_deref()
    }

    /// True from the moment a prompt is sent, so the sidebar reacts immediately.
    pub fn is_running(&self) -> bool {
        self.running
            || self.pending_prompt
            || self.revision_pending()
            || self.handing_off()
            || self.runtime.busy()
    }

    pub fn session_activity(&self) -> SessionActivity {
        if self.is_external_mirror() {
            return SessionActivity::Idle;
        }
        if self.dialog.is_some() || !self.prompt_fields.is_empty() {
            SessionActivity::Waiting
        } else if self.in_terminal() {
            SessionActivity::Terminal
        } else if self.is_running() || self.compacting {
            SessionActivity::Working
        } else if matches!(
            self.connection,
            Connection::Failed(_) | Connection::Exited(_)
        ) || matches!(
            self.rows.last(),
            Some(
                Row::Assistant { error: Some(_), .. }
                    | Row::Notice {
                        tone: Tone::Error,
                        ..
                    }
                    | Row::Unsent { .. }
                    | Row::Tool {
                        status: ToolStatus::Failed,
                        ..
                    }
            )
        ) {
            SessionActivity::Failed
        } else {
            SessionActivity::Idle
        }
    }

    pub fn has_unsent(&self, cx: &App) -> bool {
        if self.is_external_mirror() {
            let composer = self.composer.read(cx);
            return self.attaching
                || !composer.text().is_empty()
                || composer.images().next().is_some();
        }
        let composer = self.composer.read(cx);
        self.editing.is_some()
            || self.attaching
            || self.pending_draft.is_some()
            || self.runtime.pending() > 0
            || !composer.text().is_empty()
            || composer.images().next().is_some()
            || self
                .dialog
                .as_ref()
                .is_some_and(|d| !d.saved_draft.text().is_empty())
            || self.rows.iter().any(|r| matches!(r, Row::Unsent { .. }))
    }

    pub fn can_archive(&self, cx: &App) -> bool {
        self.can_reload_after_update() && !self.in_terminal() && !self.has_unsent(cx)
    }

    pub fn can_reload_after_update(&self) -> bool {
        self.action_panel.is_none() && self.can_modify_session()
    }

    fn can_modify_session(&self) -> bool {
        !self.is_external_mirror()
            && self.editing.is_none()
            && !self.is_running()
            && self.pending_draft.is_none()
            && self.runtime.pending() == 0
            && !self.runtime.clearing()
            && !self.attaching
            && !self.loading_history
            && !self.switching_model
            && !self.compacting
            && self.forking.is_none()
            && self.jumping.is_none()
            && self.navigating.is_none()
            && self.dialog.is_none()
            && self.plugin_calls.is_empty()
    }

    pub fn needs_pi(&self, installation: &Installation) -> bool {
        if self.is_weixin_bridge_tab() {
            return false;
        }
        self.installation.launch == installation.launch
            && (self.installation.version != installation.version
                || self.installation.executable != installation.executable)
    }

    /// 无落盘历史的临时对话和未发出的消息必须留在原进程中。
    pub fn allows_automatic_reload(&self) -> bool {
        !self.is_weixin_bridge_tab() && self.action_panel.is_none() && self.can_restart_session()
    }

    fn can_restart_session(&self) -> bool {
        self.can_modify_session()
            && (!matches!(self.connection, Connection::Ready(_)) || self.received_state)
            && (self.rows.is_empty() || self.session_file.is_some())
            && !self
                .rows
                .iter()
                .any(|row| matches!(row, Row::Unsent { .. }))
    }

    pub fn close_popovers(&mut self, cx: &mut Context<Self>) {
        self.close_usage(cx);
        if self.model_picker.take().is_some() {
            self.picker_closed_at = Some(Instant::now());
            self.sync_composer_menu_passthrough(cx);
            cx.notify();
        }
        self.close_snippets_popover(cx);
    }

    pub fn suspend_animation(&mut self, cx: &mut Context<Self>) {
        self.animation.set_active(false, cx);
        self.close_popovers(cx);
    }

    pub fn title(&self) -> String {
        if self.is_weixin_bridge_tab() {
            return self
                .session_name
                .clone()
                .unwrap_or_else(|| t!("weixin-mirror-title"));
        }
        self.session_name
            .as_ref()
            .or(self.first_user_title.as_ref())
            .cloned()
            .unwrap_or_else(|| t!("chat-new-session"))
    }

    /// Starts a fresh pi for the same session, so it picks up updated pi,
    /// extensions, skills and settings. The transcript is read again from
    /// the session file; the composer keeps its text.
    pub fn restart(&mut self, installation: Installation, cx: &mut Context<Self>) {
        if self.is_weixin_bridge_tab() {
            return;
        }
        match self.connection {
            Connection::Terminal | Connection::Restarting | Connection::ExternalMirror => {}
            Connection::Ready(_) => self.handoff(installation, None, cx),
            Connection::Hibernated | Connection::Failed(_) | Connection::Exited(_) => {
                self.resume_rpc(installation, cx)
            }
        }
    }

    fn resume_rpc(&mut self, installation: Installation, cx: &mut Context<Self>) {
        // 旧进程已退出才清理视图。原编辑器和会话路径始终保留。
        self._events_task = Task::ready(());
        self.connection = Connection::Failed(String::new());
        self.installation = installation;
        // 模型刷新没有切换会话。原消息、滚动位置、草稿与搜索框都留在原处。
        if matches!(self.available_models, Catalog::Reconnecting) {
            self.start_process(cx);
            return;
        }
        self.fail_plugin_calls(cx);
        // Restores the composer if a question was using it; the rows go anyway.
        self.close_dialog(dialog::DialogState::Closed, &mut Vec::new(), cx);
        self.queued_dialog_answer = None;
        self.focused_view = None;
        self.running = false;
        self.turn_started = None;
        self.milestone_expanded.clear();
        self.pending_prompt = false;
        self.pending_draft = None;
        self.switching_model = false;
        self.forking = None;
        self.jumping = None;
        self.forked = false;
        self.branch_state = None;
        self.pending_jsonl_export = None;
        self.compacting = false;
        self.navigating = None;
        self.answer_clock = None;
        self.last_speed = None;
        self.tree = None;
        self.log_viewer = None;
        self.model_picker = None;
        self.snippets_popover = None;
        self.history_loaded = false;
        self.close_usage(cx);
        self.rows.clear();
        self.first_user_title = None;
        self.tool_rows.clear();
        self.prompt_fields.clear();
        self.active_assistant = None;
        self.markdown_cache.clear();
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        self.sync_composer_menu_passthrough(cx);
        if self.find_bar.is_some() {
            self.refresh_find_matches(cx);
        }
        self.start_process(cx);
        self.reset_timeline(true);
    }

    fn start_process(&mut self, cx: &mut Context<Self>) {
        if self.is_external_mirror() {
            return;
        }
        self.action_panel = None;
        self.session_id = None;
        // Replacing the task drops the previous pump before a new process starts.
        self._events_task = Task::ready(());
        self.running = false;
        self.turn_started = None;
        self.refresh_placeholder(cx);
        // 登录或升级后，旧进程的模型、命令和思考等级已经失效。
        self.received_state = false;
        self.model = None;
        self.usage_stats = None;
        self.usage_extra = None;
        self.compaction_reserve = None;
        self.stats_notice = false;
        self.available_models = Catalog::Idle;
        self.model_sync = model_sync::ModelSync::default();
        self.thinking_level = None;
        self.thinking_levels.clear();
        (self.slash_commands, self.dynamic_commands) =
            slash::catalog(&Value::Null, &self.installation.capabilities);
        self.runtime = runtime::Runtime::default();
        self.runtime.epoch = self.next_request_id;
        self.load_display_preferences(cx);
        self.loading_history = false;
        let extensions = self.plugins.read(cx).pi_extensions().to_vec();
        let (voice_mode, voice_prompt) = {
            let settings = crate::settings::Settings::get(cx);
            (settings.assistant_voice, settings.assistant_prompt.clone())
        };
        let spawned = pi::spawn_pi(
            &self.installation,
            &self.workspace,
            self.session_file.as_deref(),
            &extensions,
            self.session_models.as_deref(),
            voice_mode,
            &voice_prompt,
        );
        match spawned {
            Ok((process, receiver)) => {
                eprintln!(
                    "iqpi: started pi in {} ({})",
                    self.workspace.display(),
                    self.session_file.as_deref().map_or_else(
                        || "new session".to_string(),
                        |file| file.display().to_string()
                    )
                );
                self.connection = Connection::Ready(process);
                self._events_task =
                    cx.spawn(async move |this, cx| pump_events(this, receiver, cx).await);
                let resume = self.rows.is_empty() && self.session_file.is_some();
                self.send_all([
                    json!({ "type": "get_state" }),
                    json!({ "type": "get_commands" }),
                    json!({ "type": "get_available_thinking_levels" }),
                ]);
                self.request_models(cx);
                if resume {
                    self.request_history();
                } else {
                    self.request_stats();
                }
            }
            Err(error) => {
                let message = t!(
                    "chat-could-not-start",
                    program = self.installation.executable.display(),
                    error = error
                );
                eprintln!("iqpi: {message}");
                self.connection = Connection::Failed(message);
                self.model_picker = None;
            }
        }
        cx.emit(ChatEvent::Changed);
        cx.notify();
    }

    /// Sends a command with a fresh request id and returns the id.
    fn send(&mut self, mut command: Value) -> Result<String, String> {
        let Connection::Ready(process) = &self.connection else {
            return Err(t!("chat-pi-is-not-connected"));
        };
        self.next_request_id += 1;
        let id = format!("ui-{}", self.next_request_id);
        if let Some(object) = command.as_object_mut() {
            object.insert("id".into(), json!(id));
        }
        let clear = command["type"] == "clear_queue";
        process.send(command)?;
        if clear {
            self.runtime.start_clear(&id);
        }
        Ok(id)
    }

    fn cancel_run(&mut self, _: &CancelRun, window: &mut Window, cx: &mut Context<Self>) {
        if self.selection.update(cx, |sel, cx| sel.close_menu(cx)) {
            return;
        }
        if self.snippets_popover.is_some() {
            self.close_snippets_in_window(window, cx);
            return;
        }
        if self.usage_open {
            self.close_usage(cx);
            window.focus(&self.composer_focus_handle(cx));
            return;
        }
        if self.model_picker.is_some() {
            self.close_model_picker(window, cx);
            return;
        }
        if self.find_bar.is_some() {
            self.close_find(&CloseFind, window, cx);
            return;
        }
        if self.log_viewer.is_some() {
            self.close_log(window, cx);
            return;
        }
        if self.tree.is_some() {
            self.close_tree(window, cx);
            return;
        }
        // Esc first dismisses the question pi waits on, then stops the run.
        if self.dialog.is_some() {
            self.cancel_dialog(cx);
            return;
        }
        if self.editing.is_some() {
            self.cancel_edit(window, cx);
            return;
        }
        if self.is_external_mirror() {
            if self.weixin_is_busy() {
                cx.emit(ChatEvent::WeixinAbort);
            }
            return;
        }
        self.request_abort(cx);
    }

    fn request_abort(&mut self, cx: &mut Context<Self>) {
        if !self.running && !self.pending_prompt && !self.compacting && !self.runtime.busy() {
            return;
        }
        if let Err(error) = self.send(json!({ "type": self.runtime.abort_command() })) {
            let previous_len = self.rows.len();
            self.push_notice(Tone::Error, error);
            self.sync_list(previous_len, Vec::new());
            cx.notify();
        } else if self.runtime.retrying {
            self.runtime.stopping_retry = true;
        }
    }

    fn apply_batch(&mut self, batch: Vec<JsonlMessage>, cx: &mut Context<Self>) {
        // 已折叠的增量仍写入原始行并交给插件。仅改变可见状态时才重绘。
        let quiet = self.folded_updates(&batch);
        let previous_len = self.rows.len();
        let was_running = self.running;
        let summary_before = (
            self.session_activity(),
            self.title(),
            self.session_file.clone(),
        );
        let blocked = !self.can_reload_after_update();
        let mut changed = Vec::new();
        let mut settled = false;
        self.forward_to_plugins(&batch, cx);
        for message in batch {
            match message {
                JsonlMessage::Record(record) => {
                    settled |= record["type"] == "agent_settled";
                    self.apply_record(&record, &mut changed, cx);
                }
                JsonlMessage::Malformed(line) => self.push_notice(
                    Tone::Warning,
                    t!(
                        "chat-unrecognized-line-from-pi",
                        line = truncate_chars(&line, 300)
                    ),
                ),
                JsonlMessage::Exited {
                    status,
                    stderr_tail,
                } => self.on_process_exited(status, stderr_tail, &mut changed, cx),
            }
        }
        self.inspect_new_links(previous_len, &changed, cx);
        if quiet && !self.needs_list_reset {
            return;
        }
        if self.running != was_running {
            self.refresh_placeholder(cx);
        }
        if std::mem::take(&mut self.needs_list_reset) {
            self.reset_timeline(true);
            self.apply_reveal();
            if self.find_bar.is_some() {
                self.refresh_find_matches(cx);
            }
        } else {
            let rows_changed = !changed.is_empty() || self.rows.len() != previous_len;
            self.sync_list(previous_len, changed);
            if rows_changed && self.find_bar.is_some() {
                self.refresh_find_matches(cx);
            }
        }
        if summary_before
            != (
                self.session_activity(),
                self.title(),
                self.session_file.clone(),
            )
            || (blocked && self.can_reload_after_update())
        {
            cx.emit(ChatEvent::Changed);
        }
        if settled || std::mem::take(&mut self.forked) {
            cx.emit(ChatEvent::Settled);
        }
        cx.notify();
    }

    fn apply_record(&mut self, record: &Value, changed: &mut Vec<usize>, cx: &mut Context<Self>) {
        let record_type = record["type"].as_str().unwrap_or_default();
        match record_type {
            "response" => self.apply_response(record, changed, cx),
            "agent_start" => {
                self.running = true;
                self.turn_started.get_or_insert_with(Instant::now);
                self.pending_prompt = false;
                // 兼容先报告开始、再返回 prompt 回执的内核。
                if self.pending_draft.take().is_some() {
                    self.restore_revision_draft(cx);
                }
            }
            "agent_settled" => {
                self.running = false;
                self.turn_started = None;
                self.runtime.retrying = false;
                self.runtime.summary_retry = false;
                self.runtime.follow_up = false;
                self.pending_prompt = false;
                self.pending_draft = None;
                self.close_dialog(dialog::DialogState::Closed, changed, cx);
                self.queued_dialog_answer = None;
                self.finish_streaming(changed);
                self.finish_tools(changed);
                self.runtime.finish_delivery();
                self.request_stats();
                if record["aborted"] == true
                    && !self
                        .rows
                        .iter()
                        .rev()
                        .take_while(|r| {
                            !matches!(
                                r,
                                Row::User {
                                    steering: false,
                                    ..
                                }
                            )
                        })
                        .any(|row| matches!(row, Row::Assistant { error: Some(_), .. }))
                {
                    self.push_notice(Tone::Stopped, t!("chat-run-stopped"));
                }
            }
            "message_start" if record["message"]["role"] == "user" => {
                self.place_delivered(&record["message"], changed, cx);
            }
            "message_start" if record["message"]["role"] == "assistant" => {
                self.begin_assistant(&record["message"], changed);
            }
            "message_update" => {
                self.apply_message_update(&record["assistantMessageEvent"], changed)
            }
            "message_end" if record["message"]["role"] == "assistant" => {
                if self.active_assistant.is_none() {
                    self.begin_assistant(&record["message"], changed);
                }
                self.apply_assistant_end(&record["message"], changed);
                self.request_stats();
                self.runtime.notices.assistant(
                    &record["message"],
                    self.model.as_ref(),
                    &mut self.rows,
                );
            }
            "message_end" if record["message"]["role"] == "toolResult" => {
                self.receive_tool_message(&record["message"], changed, cx);
            }
            "tool_execution_start" => {
                let before = self.rows.len();
                if self.tool_for_event(record, cx) != before {
                    return;
                }
                if let Some(call_id) = record["toolCallId"].as_str() {
                    self.open_plugin_view(record, call_id, cx);
                    let context = CommandContext {
                        workspace: Some(self.workspace.clone()),
                        session: self.session_file.clone(),
                    };
                    let tool = record["toolName"].as_str().unwrap_or_default();
                    self.plugins.update(cx, |registry, cx| {
                        registry.tool_started(tool, call_id, &record["args"], &context, cx)
                    });
                }
            }
            "tool_execution_update" | "tool_execution_end" => {
                let finished = record_type == "tool_execution_end";
                let result = if finished {
                    &record["result"]
                } else {
                    &record["partialResult"]
                };
                let index = self.tool_for_event(record, cx);
                let rules = self.plugins.read(cx).session_link_rules();
                if let Some(Row::Tool {
                    name,
                    status,
                    output,
                    images,
                    log,
                    links,
                    ..
                }) = self.rows.get_mut(index)
                {
                    for link in
                        session_links::collect(rules, name, &record["args"], &result["details"])
                    {
                        if !links.contains(&link) {
                            links.push(link);
                        }
                    }
                    if !finished && *status != ToolStatus::Running {
                        return;
                    }
                    let revised = !finished || log.accept_result(result);
                    if revised {
                        *output = log.record(result, !finished || is_shell(name));
                    }
                    if finished {
                        log.duration_ms = record["durationMs"].as_u64().or_else(|| {
                            log.started
                                .map(|started| started.elapsed().as_millis() as u64)
                        });
                        if self
                            .log_viewer
                            .as_ref()
                            .is_some_and(|viewer| viewer.row == Some(index))
                        {
                            self.log_finished = Some(index);
                        }
                    }
                    // Partial results may carry images too (a live preview, frames).
                    if revised {
                        let pictures = Picture::from_content(&result["content"]);
                        if finished || !pictures.is_empty() {
                            *images = pictures;
                        }
                    }
                    if finished {
                        *status = if record["isError"].as_bool() == Some(true) {
                            ToolStatus::Failed
                        } else {
                            ToolStatus::Done
                        };
                    }
                    changed.push(index);
                }
                if finished && let Some(call_id) = record["toolCallId"].as_str() {
                    self.close_call_prompts(call_id, cx);
                }
            }
            "auto_retry_start" => self.retry_started(record, changed),
            "auto_retry_end" => self.retry_finished(record, changed),
            "compaction_start" => {
                self.compacting = true;
                if self.running_summary().is_none() {
                    self.rows.push(Row::Summary {
                        during_run: self.running && record["reason"] != "manual",
                        kind: SummaryKind::Compaction,
                        state: SummaryState::Running,
                        summary: String::new(),
                        tokens_before: None,
                        tokens_after: None,
                        expanded: false,
                    });
                }
            }
            "compaction_end" => {
                self.compacting = false;
                self.request_stats();
                let state = if record["result"].is_object() {
                    SummaryState::Done
                } else if record["aborted"].as_bool() == Some(true) {
                    SummaryState::Aborted
                } else {
                    SummaryState::Failed(
                        record["errorMessage"]
                            .as_str()
                            .map_or_else(|| t!("chat-compaction-failed"), str::to_string),
                    )
                };
                if let Some(index) = self.finish_summary(state, &record["result"]) {
                    changed.push(index);
                }
            }
            "extension_error" => self.push_notice(
                Tone::Error,
                t!(
                    "chat-extension-error",
                    extension = record["extensionPath"].as_str().unwrap_or("?"),
                    error = record["error"].as_str().unwrap_or("?")
                ),
            ),
            "extension_ui_request" => self.apply_extension_request(record, changed, cx),
            _ => self.apply_runtime_event(record, changed),
        }
    }

    fn apply_response(&mut self, record: &Value, changed: &mut Vec<usize>, cx: &mut Context<Self>) {
        if self.finish_plugin_call(record, cx) || self.receive_revision(record, cx) {
            return;
        }
        let command = record["command"].as_str().unwrap_or("?");
        if command == "get_entries"
            && (self.receive_review_branch(record, cx) || self.receive_jsonl_export(record, cx))
        {
            return;
        }
        if command == "clear_queue" {
            self.cleared_queue(record, changed);
        }
        if command == "prompt" {
            self.runtime.resolve_prompt(record);
        }
        if command == "prompt" && self.receive_submission(record, changed, cx) {
            return;
        }
        if command == "bash" {
            self.finish_bash(record, changed);
            self.request_stats();
            cx.emit(ChatEvent::Settled);
            return;
        }
        if command == "get_available_models" {
            self.receive_models(record, cx);
            self.fill_scope(cx);
            return;
        }
        if matches!(command, "set_model" | "cycle_model") {
            self.switching_model = false;
        }
        let is_navigation = self
            .navigating
            .as_ref()
            .is_some_and(|(id, _)| record["id"].as_str() == Some(id.as_str()));
        let branch = self.branch_state.take_if(|(id, _)| {
            command == "get_state" && record["id"].as_str() == Some(id.as_str())
        });
        if record["success"].as_bool() == Some(false) {
            if command == "get_messages" {
                self.loading_history = false;
            }
            if matches!(command, "get_fork_messages" | "fork" | "clone") {
                self.forking = None;
            }
            if command == "get_entries" {
                self.jumping = None;
            }
            if is_navigation {
                self.navigating = None;
            }
            if command == "compact" {
                self.compacting = false;
                let error = record["error"]
                    .as_str()
                    .map_or_else(|| t!("chat-unknown-error"), str::to_string);
                self.finish_summary(SummaryState::Failed(error), &Value::Null);
                return;
            }
            let error = record["error"]
                .as_str()
                .map_or_else(|| t!("chat-unknown-error"), str::to_string);
            self.push_notice(Tone::Error, format!("{command}: {error}"));
            return;
        }
        let data = &record["data"];
        match command {
            "get_state" => {
                let first_state = !self.received_state;
                self.received_state = true;
                self.model = ModelInfo::from_value(&data["model"]);
                self.thinking_level = data["thinkingLevel"].as_str().map(str::to_string);
                let streaming_now = data["isStreaming"].as_bool().unwrap_or(false);
                self.running = streaming_now;
                if streaming_now {
                    self.turn_started.get_or_insert_with(Instant::now);
                } else {
                    self.turn_started = None;
                }
                self.session_name = data["sessionName"].as_str().map(str::to_string);
                self.session_file = data["sessionFile"].as_str().map(PathBuf::from);
                self.session_id = data["sessionId"].as_str().map(str::to_owned);
                if let Some((_, parent)) = branch
                    && let Some(file) = &self.session_file
                    && file != &parent
                {
                    cx.emit(ChatEvent::Branched {
                        parent,
                        file: file.clone(),
                    });
                }
                if first_state {
                    self.poll_model_profile(cx);
                }
            }
            "get_messages" if self.loading_history => {
                self.loading_history = false;
                let messages = data["messages"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                self.restore_messages(messages, cx);
                self.preload_highlight_for_rows();
                self.request_stats();
            }
            "set_model" | "cycle_model" => {
                if let Some(model) = ModelInfo::from_value(if command == "cycle_model" {
                    &data["model"]
                } else {
                    data
                }) {
                    eprintln!("iqpi: switched model to {}/{}", model.provider, model.id);
                    self.model = Some(model);
                }
                // The new model may support other thinking levels.
                self.send_all([
                    json!({ "type": "get_available_thinking_levels" }),
                    json!({ "type": "get_state" }),
                    json!({ "type": "get_session_stats" }),
                ]);
            }
            "get_available_thinking_levels" => {
                self.thinking_levels = data["levels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|level| level.as_str())
                    .map(|level| SharedString::from(level.to_string()))
                    .collect();
            }
            "set_thinking_level"
            | "cycle_thinking_level"
            | "set_steering_mode"
            | "set_follow_up_mode"
            | "set_auto_compaction"
            | "set_auto_retry" => self.send_all([json!({ "type": "get_state" })]),
            "get_fork_messages" => self.continue_fork(data),
            "fork" | "clone" => self.finish_fork(data, cx),
            "prompt" if is_navigation => {
                if let Some((_, text)) = self.navigating.take() {
                    if let Some(text) = text {
                        let text = sessions::typed_text(&text);
                        self.composer
                            .update(cx, |composer, cx| composer.set_text(text, cx));
                    }
                    self.reload_transcript(None, cx);
                }
            }
            "get_commands" => {
                (self.slash_commands, self.dynamic_commands) =
                    slash::catalog(data, &self.installation.capabilities);
                self.slash_highlight = 0;
                if self.wechat_auto_start {
                    if !self.has_slash_command("wechat") {
                        self.wechat_auto_start = false;
                    } else {
                        let agent_dir = self.agent_directory();
                        self._wechat_start_task = cx.spawn(async move |this, cx| {
                            // 给扩展自身的 session_start 自动启动留出缓冲；期间保留 wechat_auto_start 防休眠。
                            cx.background_executor()
                                .timer(Duration::from_millis(1500))
                                .await;
                            let should_start = this
                                .update(cx, |this, _| {
                                    let keep = !this.has_wechat_active()
                                        && !this.wechat_session_expired
                                        && this.has_slash_command("wechat")
                                        && matches!(this.connection, Connection::Ready(_));
                                    if !keep {
                                        this.wechat_auto_start = false;
                                    }
                                    keep
                                })
                                .unwrap_or(false);
                            if !should_start {
                                return;
                            }
                            if let Some(dir) = agent_dir {
                                cx.background_spawn(async move {
                                    let _ = crate::wechat_guard::heal_stale_locks(&dir);
                                })
                                .await;
                            }
                            let _ = this.update(cx, |this, cx| {
                                this.wechat_auto_start = false;
                                if !this.has_wechat_active()
                                    && !this.wechat_session_expired
                                    && this.has_slash_command("wechat")
                                    && matches!(this.connection, Connection::Ready(_))
                                {
                                    let _ = this.send_extension_command("/wechat start");
                                    cx.notify();
                                }
                            });
                        });
                    }
                }
            }
            "get_entries" => {
                if let Some(jump) = self.jumping.take() {
                    let previous_len = self.rows.len();
                    match tree::jump_target(data, jump.kind, jump.from_end, &jump.text) {
                        Some(line) => self.navigate_to(&line, false),
                        None => self
                            .push_notice(Tone::Error, t!("chat-go-back-not-in-tree").to_string()),
                    }
                    self.sync_list(previous_len, Vec::new());
                }
                if let Some(view) = &mut self.tree {
                    let (lines, current) = tree::flatten(data);
                    view.selected = current.unwrap_or(lines.len().saturating_sub(1));
                    view.lines = Some(lines);
                    view.scroll_to_selected = true;
                }
            }
            "compact" => {
                self.compacting = false;
                self.finish_summary(SummaryState::Done, data);
            }
            "set_session_name" => self.send_all([json!({ "type": "get_state" })]),
            "get_session_stats" => {
                self.usage_stats = Some(usage::Stats::from_session_stats(data));
                if let Some(model) = &self.model {
                    self.compaction_reserve = usage::compaction_reserve(
                        &self.workspace,
                        &self.installation.launch,
                        &model.provider,
                        &model.id,
                    );
                }
                if !std::mem::take(&mut self.stats_notice) {
                    return;
                }
                let context = match (
                    data["contextUsage"]["tokens"].as_u64(),
                    data["contextUsage"]["contextWindow"].as_u64(),
                ) {
                    (Some(tokens), Some(window)) => t!(
                        "chat-info-context",
                        tokens = format_tokens(tokens),
                        window = format_tokens(window),
                        percent = data["contextUsage"]["percent"]
                            .as_f64()
                            .unwrap_or_default()
                            .round()
                    ),
                    _ => t!("chat-info-context-unknown"),
                };
                self.push_notice(
                    Tone::Info,
                    t!(
                        "chat-info",
                        file = data["sessionFile"]
                            .as_str()
                            .map_or_else(|| t!("chat-info-not-saved"), str::to_string),
                        from_you = data["userMessages"],
                        answers = data["assistantMessages"],
                        tool_calls = data["toolCalls"],
                        input = format_tokens(data["tokens"]["input"].as_u64().unwrap_or_default()),
                        output =
                            format_tokens(data["tokens"]["output"].as_u64().unwrap_or_default()),
                        cache_read =
                            format_tokens(data["tokens"]["cacheRead"].as_u64().unwrap_or_default()),
                        cost = format!("{:.2}", data["cost"].as_f64().unwrap_or_default()),
                        context = context
                    ),
                );
            }
            "get_last_assistant_text" => match data["text"].as_str() {
                Some(text) if !text.is_empty() => {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_string()));
                    self.push_notice(Tone::Info, t!("chat-copied-the-last-answer"));
                }
                _ => self.push_notice(Tone::Info, t!("chat-nothing-to-copy")),
            },
            "export_html" => {
                if let Some(path) = data["path"].as_str() {
                    self.push_notice(Tone::Info, t!("chat-exported-to", path = path));
                    cx.open_with_system(Path::new(path));
                }
            }
            _ => {}
        }
    }

    fn send_all(&mut self, commands: impl IntoIterator<Item = Value>) {
        for command in commands {
            if let Err(error) = self.send(command) {
                self.push_notice(Tone::Error, error);
                return;
            }
        }
    }

    /// Refreshes the numbers behind the context ring (silently).
    fn request_stats(&mut self) {
        if matches!(self.connection, Connection::Ready(_)) {
            let _ = self.send(json!({ "type": "get_session_stats" }));
        }
    }

    /// 统计当前会话已执行/运行中的非手动工具调用，供输入框底部状态栏显示。
    pub(super) fn composer_tool_summary(&self) -> (u64, Option<String>) {
        let mut live = 0u64;
        let mut running = None;
        for row in self.rows.iter().rev() {
            if let Row::Tool {
                manual: false,
                status,
                name,
                ..
            } = row
            {
                live += 1;
                if running.is_none() && *status == ToolStatus::Running {
                    running = Some(truncate_chars(name, 14));
                }
            }
        }
        let recorded = self.usage_stats.as_ref().map_or(0, |s| s.tool_calls);
        (recorded.max(live), running)
    }

    fn toggle_usage(&mut self, cx: &mut Context<Self>) {
        if self.usage_open {
            self.close_usage(cx);
            return;
        }
        // The click that closed it via "mouse down outside" must not reopen it.
        if self
            .usage_closed_at
            .is_some_and(|closed| closed.elapsed() < PICKER_REOPEN_GUARD)
        {
            return;
        }
        self.close_popovers(cx);
        self.usage_open = true;
        self.sync_composer_menu_passthrough(cx);
        self.request_stats();
        self._usage_tick = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        });
        cx.notify();
    }

    fn close_usage(&mut self, cx: &mut Context<Self>) {
        if self.usage_open {
            self.usage_open = false;
            self.usage_closed_at = Some(Instant::now());
            self._usage_tick = Task::ready(());
            self.sync_composer_menu_passthrough(cx);
            cx.notify();
        }
    }

    pub(super) fn sync_composer_menu_passthrough(&mut self, cx: &mut Context<Self>) {
        let menu_open = !self.slash_matches(cx).is_empty() || !self.mention_matches(cx).is_empty();
        self.composer.update(cx, |composer, _| {
            composer.set_vertical_passthrough(menu_open)
        });
    }

    /// Matching commands while a `/name` is being typed in the composer.
    fn slash_matches(&self, cx: &App) -> Vec<usize> {
        self.slash_typed(cx)
            .map(|(_, matches)| matches)
            .unwrap_or_default()
    }

    /// The `/name` being typed at the cursor, as its range in the composer's
    /// text, and the commands it matches: any command at the start of the
    /// message, skills anywhere after.
    fn slash_typed(&self, cx: &App) -> Option<(std::ops::Range<usize>, Vec<usize>)> {
        if self.is_external_mirror()
            || self.tree.is_some()
            || self.model_picker.is_some()
            || self.dialog.is_some()
            || self.editing.is_some()
            || self.snippets_popover.is_some()
            || self.usage_open
            || self.find_bar.is_some()
            || self.log_viewer.is_some()
        {
            return None;
        }
        let composer = self.composer.read(cx);
        let text = composer.text();
        if self.slash_dismissed.as_ref() == Some(&text) {
            return None;
        }
        let cursor = composer.cursor()?;
        let (start, query) = slash::typed_token(&text, cursor)?;
        Some((
            start..cursor,
            slash::matching_at(&self.slash_commands, start, query),
        ))
    }

    fn move_slash_highlight(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.slash_matches(cx).len();
        if count > 0 {
            self.slash_highlight =
                (self.slash_highlight as isize + delta).rem_euclid(count as isize) as usize;
            self.slash_scroll
                .scroll_to_item(self.slash_highlight, gpui::ScrollStrategy::Center);
            cx.notify();
            return;
        }
        let mention_count = self.mention_matches(cx).len();
        if mention_count > 0 {
            self.mentions.highlight = (self.mentions.highlight as isize + delta)
                .rem_euclid(mention_count as isize) as usize;
            self.mentions.scroll.scroll_to_item(self.mentions.highlight);
            cx.notify();
            return;
        }
        cx.propagate();
    }

    fn slash_up(&mut self, _: &SlashUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_slash_highlight(-1, cx);
    }

    fn slash_down(&mut self, _: &SlashDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_slash_highlight(1, cx);
    }

    fn slash_complete(&mut self, _: &SlashComplete, window: &mut Window, cx: &mut Context<Self>) {
        let matches = self.slash_matches(cx);
        if !matches.is_empty() {
            let index = matches[self.slash_highlight.min(matches.len() - 1)];
            self.accept_slash(index, false, window, cx);
        } else {
            let mention_matches = self.mention_matches(cx);
            if !mention_matches.is_empty() {
                let file_idx =
                    mention_matches[self.mentions.highlight.min(mention_matches.len() - 1)];
                self.accept_mention(file_idx, cx);
            } else {
                cx.propagate();
            }
        }
    }

    fn slash_dismiss(&mut self, _: &SlashDismiss, _: &mut Window, cx: &mut Context<Self>) {
        if !self.slash_matches(cx).is_empty() {
            self.slash_dismissed = Some(self.composer.read(cx).text());
            self.composer
                .update(cx, |composer, _| composer.set_vertical_passthrough(false));
            cx.notify();
            return;
        }
        if self.mention_typed(cx).is_some() {
            self.mentions.dismissed = Some(self.composer.read(cx).text().to_string());
            self.composer
                .update(cx, |composer, _| composer.set_vertical_passthrough(false));
            cx.notify();
            return;
        }
        cx.propagate();
    }

    /// Enter on a menu entry runs app commands whose arguments are optional;
    /// Tab, and every other command, completes the name so arguments can follow.
    fn accept_slash(
        &mut self,
        index: usize,
        run: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(command) = self.slash_commands.get(index).cloned() else {
            return;
        };
        let runs_now = run
            && matches!(command.source, slash::Source::App | slash::Source::Terminal)
            && command.arguments.is_none_or(|arguments| arguments.optional)
            && self
                .composer
                .read(cx)
                .text()
                .split_whitespace()
                .nth(1)
                .is_none();
        if runs_now {
            if !self.can_submit(cx) {
                return;
            }
            if !self.outgoing_images(cx).is_empty()
                && submission::command_ignores_images(
                    &format!("/{}", command.name),
                    &self.slash_commands,
                )
            {
                let before = self.rows.len();
                self.push_notice(Tone::Warning, t!("chat-images-command"));
                self.sync_list(before, Vec::new());
                cx.notify();
                return;
            }
            if AssistantAction::parse(&command.name).is_none_or(|kind| self.can_open_action(kind)) {
                self.composer.update(cx, |composer, cx| composer.clear(cx));
            }
            self.run_builtin(&command.name, "", window, cx);
        } else {
            // Only the name being typed is replaced: the rest of the message
            // stays, wherever in it the name is.
            let text = format!("/{} ", command.name);
            let typed = self.slash_typed(cx).map(|(range, _)| range);
            self.composer.update(cx, |composer, cx| match typed {
                Some(range) => composer.replace_range(range, &text, cx),
                None => composer.set_text(text, cx),
            });
            window.focus(&self.composer.read(cx).focus_handle(cx));
        }
        cx.notify();
    }

    /// ⌘⇧C and the composer button: `/compact` without instructions.
    fn compact(&mut self, _: &Compact, _: &mut Window, cx: &mut Context<Self>) {
        if !self.can_compact() {
            return;
        }
        let previous_len = self.rows.len();
        self.start_compaction("");
        self.sync_list(previous_len, Vec::new());
        cx.notify();
    }

    fn can_compact(&self) -> bool {
        self.editing.is_none()
            && matches!(self.connection, Connection::Ready(_))
            && !self.compacting
            && !self.is_running()
            && !self.loading_history
            && !self.rows.is_empty()
    }

    fn start_compaction(&mut self, instructions: &str) {
        if self.compacting {
            return;
        }
        if self.is_running() || self.loading_history {
            self.push_notice(Tone::Info, t!("chat-wait-to-compact"));
            return;
        }
        let mut command = json!({ "type": "compact" });
        if !instructions.is_empty() {
            command["customInstructions"] = json!(instructions);
        }
        match self.send(command) {
            Ok(_) => {
                self.compacting = true;
                self.rows.push(Row::Summary {
                    during_run: false,
                    kind: SummaryKind::Compaction,
                    state: SummaryState::Running,
                    summary: String::new(),
                    tokens_before: None,
                    tokens_after: None,
                    expanded: false,
                });
            }
            Err(error) => self.push_notice(Tone::Error, error),
        }
    }

    fn running_summary(&self) -> Option<usize> {
        self.rows.iter().rposition(|row| {
            matches!(
                row,
                Row::Summary {
                    state: SummaryState::Running,
                    ..
                }
            )
        })
    }

    /// Completes the running compaction row from a `compaction_end` result
    /// or the `compact` response, whichever comes first.
    fn finish_summary(&mut self, new_state: SummaryState, result: &Value) -> Option<usize> {
        let index = self.running_summary()?;
        if let Some(Row::Summary {
            state,
            summary,
            tokens_before,
            tokens_after,
            ..
        }) = self.rows.get_mut(index)
        {
            *state = new_state;
            *summary = result["summary"].as_str().unwrap_or_default().to_string();
            *tokens_before = result["tokensBefore"].as_u64();
            *tokens_after = result["estimatedTokensAfter"].as_u64();
        }
        if result["summary"].is_string() {
            self.runtime.notices.summary(result, &mut self.rows);
        }
        self.invalidate_row(index);
        Some(index)
    }

    fn toggle_summary(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(Row::Summary { expanded, .. }) = self.rows.get_mut(row) {
            *expanded = !*expanded;
            self.invalidate_row(row);
            if self.find_bar.is_some() {
                self.refresh_find_matches(cx);
            }
            cx.notify();
        }
    }

    fn request_history(&mut self) -> Option<String> {
        // 请求进入管道后再显示等待状态，发送失败时保持可操作。
        let id = match self.send(json!({"type":"get_messages"})) {
            Ok(id) => Some(id),
            Err(error) => {
                self.push_notice(Tone::Error, error);
                None
            }
        };
        self.loading_history = id.is_some();
        id
    }

    /// Reloads the transcript after pi moved to another point or session.
    fn reload_transcript(
        &mut self,
        parent: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        self.log_viewer = None;
        self.first_user_title = None;
        self.history_loaded = false;
        self.rows.clear();
        self.tool_rows.clear();
        self.prompt_fields.clear();
        self.active_assistant = None;
        self.markdown_cache.clear();
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        self.sync_composer_menu_passthrough(cx);
        if self.find_bar.is_some() {
            self.refresh_find_matches(cx);
        }
        self.needs_list_reset = true;
        self.forked = true;
        // 仅分叉或复制携带父会话。树跳转、配置刷新和其他状态回执不能触发分组继承。
        self.branch_state = match self.send(json!({ "type": "get_state" })) {
            Ok(id) => parent.map(|file| (id, file)),
            Err(error) => {
                self.push_notice(Tone::Error, error);
                None
            }
        };
        self.request_history()
    }

    /// Opens or closes the session tree (also from the title bar).
    pub fn toggle_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tree.is_some() {
            self.close_tree(window, cx);
        } else {
            self.open_tree(window, cx);
        }
    }

    fn toggle_tree_action(&mut self, _: &ToggleTree, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_tree(window, cx);
    }

    fn open_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_weixin_bridge_tab() {
            let previous_len = self.rows.len();
            self.push_notice(Tone::Warning, t!("weixin-locked-session"));
            self.sync_list(previous_len, Vec::new());
            cx.notify();
            return;
        }
        if self.editing.is_some()
            || !matches!(self.connection, Connection::Ready(_))
            || self.tree.is_some()
        {
            return;
        }
        self.close_popovers(cx);
        if self.find_bar.is_some() {
            self.close_find(&CloseFind, window, cx);
        }
        if self.log_viewer.is_some() {
            self.close_log(window, cx);
        }
        let focus = cx.focus_handle();
        window.focus(&focus);
        self.tree = Some(TreeView {
            lines: None,
            selected: 0,
            scroll: ScrollHandle::new(),
            scroll_to_selected: false,
            focus,
            preview_scroll: ScrollHandle::new(),
            preview_height: cx
                .try_global::<TreePreviewHeight>()
                .and_then(|height| height.0),
            preview_drag: None,
        });
        self.send_all([json!({ "type": "get_entries" })]);
        self.sync_composer_menu_passthrough(cx);
        cx.notify();
    }

    /// The preview's top edge was pressed: remember where, and how much room
    /// the list and the preview have between them.
    fn start_tree_preview_drag(&mut self, y: gpui::Pixels, cx: &mut Context<Self>) {
        let Some(view) = &mut self.tree else {
            return;
        };
        let preview = f32::from(view.preview_scroll.bounds().size.height);
        let list = f32::from(view.scroll.bounds().size.height);
        view.preview_drag = Some((f32::from(y), preview, list + preview));
        cx.notify();
    }

    /// Follows the pointer while the button is down. The hub saves the
    /// height when the drag ends.
    fn drag_tree_preview(&mut self, y: gpui::Pixels, pressed: bool, cx: &mut Context<Self>) {
        let Some(view) = &mut self.tree else {
            return;
        };
        let Some((start_y, start_height, shared)) = view.preview_drag else {
            return;
        };
        if !pressed {
            view.preview_drag = None;
            cx.set_global(TreePreviewHeight(view.preview_height));
            cx.notify();
            return;
        }
        let largest = (shared - TREE_LIST_MIN).max(TREE_PREVIEW_MIN);
        let height = start_height + start_y - f32::from(y);
        view.preview_height = Some(height.clamp(TREE_PREVIEW_MIN, largest));
        cx.notify();
    }

    fn close_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(view) = self.tree.take() {
            // A drag whose release happened outside the chat never ended.
            if view.preview_drag.is_some() {
                cx.set_global(TreePreviewHeight(view.preview_height));
            }
            window.focus(&self.composer.read(cx).focus_handle(cx));
            self.sync_composer_menu_passthrough(cx);
            cx.notify();
        }
    }

    fn tree_close(&mut self, _: &TreeClose, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tree(window, cx);
    }

    fn select_tree_line(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(view) = &mut self.tree
            && let Some(lines) = &view.lines
            && index < lines.len()
        {
            view.selected = index;
            view.scroll_to_selected = true;
            cx.notify();
        }
    }

    fn tree_target(
        &self,
        step: impl Fn(&[tree::TreeLine], usize) -> Option<usize>,
    ) -> Option<usize> {
        let view = self.tree.as_ref()?;
        step(view.lines.as_deref()?, view.selected)
    }

    fn tree_up(&mut self, _: &TreeUp, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(|_, selected| selected.checked_sub(1)) {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_down(&mut self, _: &TreeDown, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(|_, selected| Some(selected + 1)) {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_first(&mut self, _: &TreeFirst, _: &mut Window, cx: &mut Context<Self>) {
        self.select_tree_line(0, cx);
    }

    fn tree_last(&mut self, _: &TreeLast, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(|lines, _| lines.len().checked_sub(1)) {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_previous_branch(
        &mut self,
        _: &TreePreviousBranch,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) =
            self.tree_target(|lines, selected| Some(tree::branch_start(lines, selected)))
        {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_next_branch(&mut self, _: &TreeNextBranch, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(tree::next_branch) {
            self.select_tree_line(index, cx);
        }
    }

    fn selected_tree_line(&self) -> Option<tree::TreeLine> {
        let view = self.tree.as_ref()?;
        view.lines.as_ref()?.get(view.selected).cloned()
    }

    fn tree_go(&mut self, _: &TreeGo, window: &mut Window, cx: &mut Context<Self>) {
        self.navigate_to_selected(false, window, cx);
    }

    fn tree_go_with_summary(
        &mut self,
        _: &TreeGoWithSummary,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.navigate_to_selected(true, window, cx);
    }

    /// Moves the session to the selected entry, as pi's `/tree` does: on a
    /// user message the session continues from before it and the message
    /// returns to the composer; on anything else it continues after it.
    fn navigate_to_selected(
        &mut self,
        summarize: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(line) = self.selected_tree_line() else {
            return;
        };
        let previous_len = self.rows.len();
        self.navigate_to(&line, summarize);
        self.sync_list(previous_len, Vec::new());
        self.close_tree(window, cx);
    }

    /// Sends the move to `line`; the caller syncs the list for the notices.
    fn navigate_to(&mut self, line: &tree::TreeLine, summarize: bool) {
        // Already there. A user message still moves: to before it.
        if line.current && line.kind != tree::NodeKind::User {
            return;
        }
        if !self.can_fork() {
            self.push_notice(Tone::Info, t!("chat-wait-to-move"));
        } else if pi::bridge_extension().is_none() {
            self.push_notice(Tone::Error, t!("chat-move-needs-extension"));
        } else {
            let mut message = format!("/{} {}", pi::NAVIGATE_COMMAND, line.id);
            if summarize {
                message.push_str(" summarize");
            }
            match self.send(json!({ "type": "prompt", "message": message })) {
                Ok(id) => {
                    let text = (line.kind == tree::NodeKind::User).then(|| line.text.clone());
                    self.navigating = Some((id, text));
                }
                Err(error) => self.push_notice(Tone::Error, error),
            }
        }
    }

    /// What the "go back here" button of `row` moves to: your messages and
    /// pi's answers with text, the entries the tree shows. The last answer
    /// is where the session already is.
    fn jump_kind(&self, row: usize) -> Option<tree::NodeKind> {
        match self.rows.get(row)? {
            Row::User { .. } => Some(tree::NodeKind::User),
            Row::Assistant { text, .. } if !text.trim().is_empty() => self.rows[row + 1..]
                .iter()
                .any(|later| {
                    matches!(
                        later,
                        Row::User { .. } | Row::Assistant { .. } | Row::Tool { .. }
                    )
                })
                .then_some(tree::NodeKind::Assistant),
            _ => None,
        }
    }

    /// Moves the session to the message in `row`, as picking it in the tree
    /// does: a user message returns to the composer and the session
    /// continues from before it; after an answer it continues from there.
    /// The branch that is left stays in the tree.
    fn jump_to_row(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(kind) = self.jump_kind(row) else {
            return;
        };
        if !self.can_fork() {
            return;
        }
        let same_kind = |row: &Row| match (kind, row) {
            (tree::NodeKind::User, Row::User { .. }) => true,
            (tree::NodeKind::Assistant, Row::Assistant { text, .. }) => !text.trim().is_empty(),
            _ => false,
        };
        let text = match &self.rows[row] {
            Row::User { text, .. } => text.to_string(),
            Row::Assistant { text, .. } => text.clone(),
            _ => return,
        };
        self.jumping = Some(Jumping {
            kind,
            from_end: self.rows[row + 1..]
                .iter()
                .filter(|row| same_kind(row))
                .count(),
            text,
        });
        if let Err(error) = self.send(json!({ "type": "get_entries" })) {
            self.jumping = None;
            let previous_len = self.rows.len();
            self.push_notice(Tone::Error, error);
            self.sync_list(previous_len, Vec::new());
        }
        cx.notify();
    }

    /// Forks a new session from the selected user message.
    fn tree_fork(&mut self, _: &TreeFork, window: &mut Window, cx: &mut Context<Self>) {
        let Some(line) = self.selected_tree_line() else {
            return;
        };
        if line.kind != tree::NodeKind::User || !self.can_fork() {
            return;
        }
        self.forking = Some(Forking::Switching { edit: true });
        if let Err(error) = self.send(json!({ "type": "fork", "entryId": line.id })) {
            self.forking = None;
            let previous_len = self.rows.len();
            self.push_notice(Tone::Error, error);
            self.sync_list(previous_len, Vec::new());
        }
        self.close_tree(window, cx);
    }

    /// Forks are possible only while pi is idle and the transcript is final.
    fn can_fork(&self) -> bool {
        !self.is_weixin_bridge_tab()
            && self.editing.is_none()
            && matches!(self.connection, Connection::Ready(_))
            && !self.is_running()
            && !self.loading_history
            && self.forking.is_none()
            && self.jumping.is_none()
            && !self.compacting
            && self.navigating.is_none()
    }

    /// Starts a fork at `row`: from a user message, the new session ends just
    /// before it and the message returns to the composer, like pi's `/fork`.
    /// From any other item, the new session keeps everything up to the end of
    /// that item's turn.
    fn fork_from_row(&mut self, row: usize, cx: &mut Context<Self>) {
        if !self.can_fork() {
            return;
        }
        let user_rows: Vec<usize> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| matches!(row, Row::User { .. }))
            .map(|(index, _)| index)
            .collect();
        let (target, edit) = if matches!(self.rows.get(row), Some(Row::User { .. })) {
            (Some(row), true)
        } else {
            (user_rows.iter().copied().find(|index| *index > row), false)
        };
        let command = match target {
            Some(target) => {
                let Some(Row::User { text, .. }) = self.rows.get(target) else {
                    return;
                };
                let position = user_rows.iter().position(|index| *index == target);
                self.forking = Some(Forking::Resolving {
                    from_end: user_rows.len() - 1 - position.unwrap_or_default(),
                    text: text.to_string(),
                    edit,
                });
                json!({ "type": "get_fork_messages" })
            }
            // The last turn: the fork is a copy of the whole branch.
            None => {
                self.forking = Some(Forking::Switching { edit: false });
                json!({ "type": "clone" })
            }
        };
        if let Err(error) = self.send(command) {
            self.forking = None;
            let previous_len = self.rows.len();
            self.push_notice(Tone::Error, error);
            self.sync_list(previous_len, Vec::new());
        }
        cx.notify();
    }

    /// Maps the chosen user row to pi's entry id and sends `fork`. Rows are
    /// matched from the end (history before a compaction is not in the
    /// transcript) and checked by text.
    fn continue_fork(&mut self, data: &Value) {
        let Some(Forking::Resolving {
            from_end,
            text,
            edit,
        }) = self.forking.take()
        else {
            return;
        };
        let messages: Vec<(&str, &str)> = data["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|message| {
                Some((
                    message["entryId"].as_str()?,
                    message["text"].as_str().unwrap_or_default(),
                ))
            })
            .collect();
        let same = |candidate: &str| candidate.trim() == text.trim();
        let expected = messages
            .len()
            .checked_sub(from_end + 1)
            .and_then(|index| messages.get(index))
            .filter(|(_, candidate)| same(candidate));
        let entry = expected
            .or_else(|| messages.iter().rev().find(|(_, candidate)| same(candidate)))
            .map(|(entry, _)| entry.to_string());
        let Some(entry) = entry else {
            self.push_notice(Tone::Error, t!("chat-fork-not-a-point"));
            return;
        };
        self.forking = Some(Forking::Switching { edit });
        if let Err(error) = self.send(json!({ "type": "fork", "entryId": entry })) {
            self.forking = None;
            self.push_notice(Tone::Error, error);
        }
    }

    /// pi now runs the new session: reload its transcript and state.
    fn finish_fork(&mut self, data: &Value, cx: &mut Context<Self>) {
        let Some(Forking::Switching { edit }) = self.forking.take() else {
            return;
        };
        if data["cancelled"].as_bool() == Some(true) {
            self.push_notice(Tone::Warning, t!("chat-fork-cancelled"));
            return;
        }
        let text = sessions::typed_text(data["text"].as_str().unwrap_or_default());
        self.composer.update(cx, |composer, cx| {
            if edit && !text.is_empty() {
                composer.set_text(text, cx);
            } else {
                composer.clear(cx);
            }
        });
        self.reload_transcript(self.session_file.clone(), cx);
    }

    fn toggle_thought(&mut self, row: usize, thought: usize, cx: &mut Context<Self>) {
        let default = self.details_open(row, cx);
        if let Some(Row::Assistant {
            thought_overrides, ..
        }) = self.rows.get_mut(row)
        {
            let open = thought_overrides.get(&thought).copied().unwrap_or(default);
            thought_overrides.insert(thought, !open);
            self.invalidate_row(row);
            if self.find_bar.is_some() {
                self.refresh_find_matches(cx);
            }
            cx.notify();
        }
    }

    fn toggle_tool(&mut self, row: usize, cx: &mut Context<Self>) {
        let default = self.details_open(row, cx);
        if let Some(Row::Tool { expanded, .. }) = self.rows.get_mut(row) {
            *expanded = Some(!expanded.unwrap_or(default));
            self.invalidate_row(row);
            if self.find_bar.is_some() {
                self.refresh_find_matches(cx);
            }
            cx.notify();
        }
    }

    fn copy_selection(&mut self, _: &CopySelection, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.selection.read(cx).selected_text() {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        }
    }

    fn apply_message_update(&mut self, event: &Value, changed: &mut Vec<usize>) {
        let Some(index) = self.active_assistant else {
            return;
        };
        // "start" only opens the stream; anything after it is output.
        if let Some((_, first_output @ None)) = &mut self.answer_clock
            && event["type"] != "start"
        {
            *first_output = Some(Instant::now());
        }
        let Some(Row::Assistant { text, thinking, .. }) = self.rows.get_mut(index) else {
            return;
        };
        if self.runtime.stream.apply(event, text, thinking) {
            if event["delta"]
                .as_str()
                .is_some_and(|delta| delta.contains(['`', '~']))
            {
                let _ = crate::highlight::maybe_preload_for_text(text);
            }
            changed.push(index);
        }
    }

    /// `message_end` carries the authoritative message; it replaces whatever
    /// was reconstructed from deltas.
    fn apply_assistant_end(&mut self, message: &Value, changed: &mut Vec<usize>) {
        let Some(index) = self.active_assistant.take() else {
            return;
        };
        let clock = self.answer_clock.take();
        let Some(Row::Assistant {
            text,
            thinking,
            streaming,
            calls_tools,
            error,
            speed,
            ..
        }) = self.rows.get_mut(index)
        else {
            return;
        };
        let (final_text, final_thinking) = assistant_blocks(message);
        let _ = crate::highlight::maybe_preload_for_text(&final_text);
        if let Some((started, first_output)) = clock {
            let usage = &message["usage"];
            *speed = Speed::measure(
                usage["output"].as_u64().unwrap_or_default(),
                usage["reasoning"].as_u64().unwrap_or_default() > 0 && final_thinking.is_empty(),
                started,
                first_output,
                Instant::now(),
            );
            if speed.is_some() {
                self.last_speed = *speed;
            }
        }
        *calls_tools = has_tool_call(message);
        // 部分提供方在不同轮次复用调用编号。新声明独占后续回执。
        for call in message["content"].as_array().into_iter().flatten() {
            if call["type"] == "toolCall"
                && let Some(id) = call["id"].as_str()
            {
                self.tool_rows.remove(id);
            }
        }
        self.runtime.stream.complete(message);
        *error = finish_reply_text(text, final_text, message);
        if !final_thinking.is_empty() {
            *thinking = final_thinking;
        }
        *streaming = false;
        changed.push(index);
    }

    // 中止或进程退出时，Pi 可能没有发出最后一个工具结束事件。
    fn finish_tools(&mut self, changed: &mut Vec<usize>) {
        self.append_interrupted_calls();
        let start = self.timeline.current().map_or(0, |turn| turn.start);
        for (index, row) in self.rows.iter_mut().enumerate().skip(start) {
            if let Row::Tool {
                manual: false,
                status: status @ ToolStatus::Running,
                ..
            } = row
            {
                *status = ToolStatus::Failed;
                changed.push(index);
            }
        }
        self.prompt_fields.retain(|field| {
            self.tool_rows
                .get(field.call_id.as_ref())
                .and_then(|&row_idx| self.rows.get(row_idx))
                .is_some_and(|row| {
                    matches!(
                        row,
                        Row::Tool {
                            status: ToolStatus::Running,
                            ..
                        }
                    )
                })
        });
    }

    fn finish_streaming(&mut self, changed: &mut Vec<usize>) {
        self.runtime.stream.reset_blocks();
        self.answer_clock = None;
        if let Some(index) = self.active_assistant.take()
            && let Some(Row::Assistant { streaming, .. }) = self.rows.get_mut(index)
        {
            *streaming = false;
            changed.push(index);
        }
    }

    fn apply_extension_request(
        &mut self,
        record: &Value,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if self.open_dialog(record, changed, cx) {
            return;
        }
        let method = record["method"].as_str().unwrap_or_default();
        match method {
            "notify" => {
                let tone = match record["notifyType"].as_str() {
                    Some("error") => Tone::Error,
                    Some("warning") => Tone::Warning,
                    _ => Tone::Info,
                };
                let text = record["message"].as_str().unwrap_or_default().to_string();
                if text.contains("微信凭证失效") || text.contains("SESSION_EXPIRED") {
                    self.wechat_session_expired = true;
                }
                self.push_notice(tone, text);
            }
            "set_editor_text" => {
                if let Some(text) = record["text"].as_str() {
                    let text = text.to_string();
                    self.composer
                        .update(cx, |composer, cx| composer.set_text(text, cx));
                }
            }
            "setStatus" if record["statusKey"] == usage::STATUS_KEY => {
                self.usage_extra = record["statusText"].as_str().and_then(usage::Extra::parse);
            }
            "setStatus" if record["statusKey"] == notices::HISTORY_KEY => {
                self.runtime.usage_history.receive(&record["statusText"]);
            }
            _ => self.receive_runtime_ui(record, cx),
        }
    }

    fn on_process_exited(
        &mut self,
        status: Option<std::process::ExitStatus>,
        stderr_tail: String,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if let Some((_, row)) = self.runtime.bash.take()
            && let Some(Row::Tool { status, .. }) = self.rows.get_mut(row)
        {
            *status = ToolStatus::Failed;
            changed.push(row);
        }
        self.append_interrupted_calls();
        let hide_thinking = self.runtime.hide_thinking;
        self.runtime = runtime::Runtime::default();
        self.runtime.hide_thinking = hide_thinking;
        self.running = false;
        self.turn_started = None;
        self.pending_prompt = false;
        self.loading_history = false;
        self.switching_model = false;
        self.compacting = false;
        self.forking = None;
        self.jumping = None;
        self.navigating = None;
        self.tree = None;
        self.model_picker = None;
        self.snippets_popover = None;
        self.available_models = Catalog::Idle;
        self.close_usage(cx);
        self.finish_streaming(changed);
        self.finish_tools(changed);
        self.prompt_fields.clear();
        self.close_dialog(dialog::DialogState::Closed, changed, cx);
        self.end_revision_on_exit(cx);
        self.queued_dialog_answer = None;
        if self.pending_draft.is_some() {
            self.return_draft(t!("chat-no-receipt"), changed, cx);
        }
        self.fail_plugin_calls(cx);
        self.sync_composer_menu_passthrough(cx);
        self._wechat_start_task = Task::ready(());
        self.wechat_auto_start = false;
        let status = status.map_or_else(|| t!("chat-unknown-status"), |status| status.to_string());
        let mut text = t!("chat-pi-exited", status = status);
        let stderr_tail = stderr_tail.trim();
        if !stderr_tail.is_empty() {
            text.push('\n');
            text.push_str(stderr_tail);
        }
        // 连接横幅已提供原因和重试，避免将子进程日志再次写入会话和 stderr。
        self.connection = Connection::Exited(text);
        cx.emit(ChatEvent::ProcessExited);
    }

    fn push_notice(&mut self, tone: Tone, text: String) {
        // Pi 的报错可能含用户输入，只在当前会话显示。
        if !text.trim().is_empty() {
            self.rows.push(Row::Notice { tone, text });
        }
    }

    /// 活动条和输入栏共用当前任务状态。工具名转为面向用户的中文短词，细节留在可展开的记录里。
    pub(super) fn activity_state(&self) -> Option<(ActivityPhase, String)> {
        if self.runtime.bash.is_some() {
            return Some((ActivityPhase::Preparing, t!("chat-bash-running")));
        }
        if self.runtime.retrying || self.runtime.summary_retry {
            return Some((ActivityPhase::Retrying, t!("chat-wait-retry")));
        }
        if self.forking.is_some() {
            return Some((ActivityPhase::Preparing, t!("chat-status-forking")));
        }
        if self.navigating.is_some() || self.jumping.is_some() {
            return Some((ActivityPhase::Preparing, t!("chat-status-moving")));
        }
        if self.compacting {
            return Some((ActivityPhase::Preparing, t!("chat-status-compacting")));
        }
        if self.loading_history {
            return Some((ActivityPhase::Preparing, t!("chat-status-loading")));
        }
        if !self.running {
            return self
                .pending_prompt
                .then(|| (ActivityPhase::Preparing, t!("chat-status-sending")));
        }
        if self.dialog.is_some() {
            return Some((ActivityPhase::Preparing, t!("chat-status-waiting")));
        }
        if let Some(Row::Tool {
            name, log, links, ..
        }) = self
            .timeline
            .current()
            .and_then(|turn| turn.running_tool)
            .and_then(|index| self.rows.get(index))
        {
            let subagent = tool_card::is_subagent_tool(name, log, links);
            return Some((ActivityPhase::Tool, humanize_tool_stage(name, subagent)));
        }
        let streaming = self.active_assistant.and_then(|index| self.rows.get(index));
        if let Some(name) = &self.runtime.stream.preparing {
            return Some((ActivityPhase::Tool, humanize_tool_stage(name, false)));
        }
        Some(match streaming {
            Some(Row::Assistant { text, .. }) if !text.is_empty() => {
                (ActivityPhase::Writing, t!("chat-status-writing"))
            }
            Some(Row::Assistant { thinking, .. })
                if thinking.iter().any(|block| !block.is_empty()) =>
            {
                (ActivityPhase::Thinking, t!("chat-status-thinking"))
            }
            _ => (ActivityPhase::Preparing, t!("chat-status-working")),
        })
    }

    fn activity(&self) -> Option<String> {
        self.activity_state().map(|(_, label)| label)
    }

    /// Coarse state for the window title bar.
    pub fn status(&self) -> ChatStatus {
        match &self.connection {
            Connection::Failed(_) | Connection::Exited(_) => ChatStatus::Stopped,
            Connection::ExternalMirror => {
                match self.weixin_mirror.as_ref().map(|m| m.probe.state) {
                    Some(
                        crate::weixin_bridge::BridgeState::Stopped
                        | crate::weixin_bridge::BridgeState::NotInstalled,
                    )
                    | None => ChatStatus::Stopped,
                    _ => ChatStatus::Ready,
                }
            }
            Connection::Terminal | Connection::Restarting => ChatStatus::Busy,
            Connection::Ready(_) if self.is_running() || self.loading_history => ChatStatus::Busy,
            Connection::Ready(_) | Connection::Hibernated => ChatStatus::Ready,
        }
    }

    fn render_connection_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let message = match &self.connection {
            Connection::ExternalMirror => return None,
            Connection::Terminal | Connection::Restarting => return Some(self.handoff_banner(cx)),
            Connection::Failed(message) | Connection::Exited(message) => message.clone(),
            Connection::Ready(_) | Connection::Hibernated => return None,
        };
        let colors = cx.theme().colors.clone();
        Some(
            h_flex()
                .items_start()
                .gap(px(8.))
                .mx(px(16.))
                .mt(px(12.))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.error.opacity(0.4))
                .bg(colors.error_background)
                .child(
                    div()
                        .pt(px(2.))
                        .child(Icon::new(IconName::Warning).color(Color::Error)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .gap(px(8.))
                        .child(Label::new(message).size(LabelSize::Small))
                        .child(
                            h_flex().child(
                                Button::new("restart-pi", t!("chat-restart-pi"))
                                    .icon(IconName::Refresh)
                                    .style(ButtonStyle::Filled)
                                    .on_click(cx.listener(|this, _, _, cx| this.start_process(cx))),
                            ),
                        ),
                )
                .into_any_element(),
        )
    }
}

impl Focusable for ChatView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for ChatView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.action_panel.is_some() && self.dialog.is_none() {
            return self.render_action_panel(window, cx);
        }
        if let Some((item_ix, share)) = self.reveal_within.take() {
            let list = self.list_state.clone();
            window.on_next_frame(move |window, _| {
                if let Some(bounds) = list.bounds_for_item(item_ix) {
                    let offset = (bounds.size.height * share - px(80.)).max(px(0.));
                    list.scroll_to(gpui::ListOffset {
                        item_ix,
                        offset_in_item: offset,
                    });
                    window.refresh();
                }
            });
            window.request_animation_frame();
        }
        self.focus_pending_dialog(window, cx);
        self.focus_new_prompt(window, cx);
        self.sync_plugin_view_focus(window, cx);
        let colors = cx.theme().colors.clone();
        let show_greeting = self.rows.is_empty()
            && self.received_state
            && self.model.is_some()
            && matches!(self.connection, Connection::Ready(_))
            && self.model_picker.is_none()
            && !self.is_running()
            && !self.loading_history;
        let body = if show_greeting {
            self.render_greeting(cx)
        } else if self.is_external_mirror() && self.rows.is_empty() {
            self.render_weixin_empty_state(cx)
        } else if self.rows.is_empty() {
            let content = match &self.connection {
                Connection::Ready(_) if self.loading_history => v_flex()
                    .items_center()
                    .gap(px(10.))
                    .when(colors.is_wallpaper_mode(), |loading| {
                        colors.wallpaper_block(loading).p(px(16.))
                    })
                    .child(Spinner::new().size(IconSize::Large).color(Color::Muted))
                    .child(LoadingLabel::new(t!("chat-loading-session-history"))),
                Connection::Ready(_)
                    if self.received_state
                        && self.model.is_none()
                        && self.model_picker.is_none() =>
                {
                    v_flex()
                        .items_center()
                        .max_w_full()
                        .p(px(16.))
                        .gap(px(10.))
                        .map(|view| colors.wallpaper_block(view))
                        .child(
                            Label::new(t!("chat-choose-model-hint"))
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        )
                        .child(
                            h_flex()
                                .gap(px(8.))
                                .flex_wrap()
                                .justify_center()
                                .child(
                                    Button::new("empty-change-model", t!("chat-change-model"))
                                        .style(ButtonStyle::Filled)
                                        .icon(IconName::ChevronDown)
                                        .tooltip(Tooltip::with_keys(t!("chat-change-model"), "⌘⇧M"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_model_picker(&ToggleModelPicker, window, cx)
                                        })),
                                )
                                .child(
                                    Button::new("empty-model-accounts", t!("settings-sec-models"))
                                        .icon(IconName::Settings)
                                        .style(ButtonStyle::Subtle)
                                        .on_click(cx.listener(|_, _, _, cx| {
                                            cx.emit(ChatEvent::Login { provider: None })
                                        })),
                                ),
                        )
                }
                Connection::Ready(_)
                | Connection::Hibernated
                | Connection::Failed(_)
                | Connection::Exited(_)
                | Connection::ExternalMirror
                | Connection::Restarting
                | Connection::Terminal => v_flex(),
            };
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(content)
                .into_any_element()
        } else {
            let max_scroll = self.list_state.max_offset_for_scrollbar().height;
            let cur_scroll = -self.list_state.scroll_px_offset_for_scrollbar().y;
            let scrolled_up =
                !self.rows.is_empty() && max_scroll > px(2.) && (max_scroll - cur_scroll) > px(16.);
            div()
                .relative()
                .flex_1()
                .min_h(px(0.))
                .child(
                    list(
                        self.list_state.clone(),
                        cx.processor(|this, index, window, cx| this.render_row(index, window, cx)),
                    )
                    .size_full(),
                )
                .children(self.render_find_bar(cx))
                .when(scrolled_up, |container| {
                    let jump_bg = colors.elevated_surface_background.opacity(0.92);
                    container.child(
                        h_flex()
                            .id("jump-to-bottom")
                            .absolute()
                            .bottom(px(12.))
                            .right(px(18.))
                            .gap(px(5.))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded(px(999.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(jump_bg)
                            .occlude()
                            .cursor_pointer()
                            .hover(|s| s.bg(colors.element_hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.list_state.scroll_to(gpui::ListOffset {
                                    item_ix: this.list_state.item_count(),
                                    offset_in_item: px(0.),
                                });
                                cx.notify();
                            }))
                            .child(if self.running {
                                Spinner::new()
                                    .size(IconSize::XSmall)
                                    .color(Color::Brand)
                                    .into_any_element()
                            } else {
                                Icon::new(IconName::ChevronDown)
                                    .size(IconSize::XSmall)
                                    .color(Color::Muted)
                                    .into_any_element()
                            })
                            .child(Label::new(t!("chat-jump-bottom")).size(LabelSize::XSmall)),
                    )
                })
                .into_any_element()
        };

        let smooth = self.show_progress() || self.weixin_is_busy();
        let animating = smooth
            || self.attaching
            || self.runtime.busy()
            || self.pending_prompt
            || self.loading_history
            || self.switching_model
            || (self.model_picker.is_some() && self.available_models.loading())
            || self.compacting
            || self.navigating.is_some()
            || self.forking.is_some()
            || self.tree.as_ref().is_some_and(|view| view.lines.is_none());
        let mode = if smooth {
            AnimationMode::Smooth60
        } else if animating {
            AnimationMode::LowPower
        } else {
            AnimationMode::Idle
        };
        self.animation.set_mode(mode, window, cx);

        if let Some(view) = &mut self.tree
            && view.scroll_to_selected
        {
            view.scroll.scroll_to_item(view.selected);
            view.scroll_to_selected = false;
        }
        let tree_overlay = self.tree.as_ref().map(|view| self.render_tree(view, cx));
        let log_overlay = self.render_log_viewer(cx);

        let key_context = if self.dialog_takes_keys() && self.focus_handle.is_focused(window) {
            format!("{KEY_CONTEXT} {}", dialog::DIALOG_CONTEXT)
        } else {
            KEY_CONTEXT.to_string()
        };
        v_flex()
            .relative()
            .key_context(key_context.as_str())
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::dialog_up))
            .on_action(cx.listener(Self::dialog_down))
            .on_action(cx.listener(Self::dialog_confirm))
            .on_action(cx.listener(Self::dialog_cancel))
            .on_action(cx.listener(Self::release_plugin_view))
            .on_key_down(cx.listener(|this, event, window, cx| {
                // Only while the card has the keys, not while typing in the composer.
                if this.focus_handle.is_focused(window) {
                    this.dialog_key_down(event, cx);
                }
            }))
            .on_action(cx.listener(Self::toggle_tree_action))
            .on_action(cx.listener(Self::compact))
            .on_action(cx.listener(Self::tree_up))
            .on_action(cx.listener(Self::tree_down))
            .on_action(cx.listener(Self::tree_first))
            .on_action(cx.listener(Self::tree_last))
            .on_action(cx.listener(Self::tree_previous_branch))
            .on_action(cx.listener(Self::tree_next_branch))
            .on_action(cx.listener(Self::tree_go))
            .on_action(cx.listener(Self::tree_go_with_summary))
            .on_action(cx.listener(Self::tree_fork))
            .on_action(cx.listener(Self::tree_close))
            .on_action(cx.listener(Self::log_close))
            .on_action(cx.listener(Self::slash_up))
            .on_action(cx.listener(Self::slash_down))
            .on_action(cx.listener(Self::slash_complete))
            .on_action(cx.listener(Self::slash_dismiss))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::submit_follow_up))
            .on_action(cx.listener(Self::cancel_run))
            .on_action(cx.listener(Self::toggle_model_picker))
            .on_action(cx.listener(Self::copy_selection))
            .on_action(cx.listener(Self::select_all_block))
            .on_action(cx.listener(Self::open_find))
            .on_action(cx.listener(Self::find_next))
            .on_action(cx.listener(Self::find_prev))
            .size_full()
            .bg(colors.editor_background)
            .text_color(colors.text)
            .text_size(px(crate::settings::Settings::get(cx).agent_font_size))
            .line_height(px(crate::settings::Settings::get(cx).agent_line_height()))
            .children(self.render_connection_banner(cx))
            .child(body)
            .children(self.render_progress(cx))
            .children(self.render_weixin_live_turn(window, cx))
            .children(self.render_runtime_strip(false, cx))
            .child(self.render_composer(window, cx))
            .children(self.render_runtime_strip(true, cx))
            .children(self.render_selection_menu(cx))
            .children(tree_overlay)
            .children(log_overlay)
            .into_any_element()
    }
}

async fn pump_events(
    this: WeakEntity<ChatView>,
    mut receiver: mpsc::Receiver<JsonlMessage>,
    cx: &mut AsyncApp,
) {
    while let Some(first) = receiver.next().await {
        let mut batch = vec![first];
        while batch.len() < MAX_RECORDS_PER_UPDATE {
            match receiver.try_next() {
                Ok(Some(message)) => batch.push(message),
                _ => break,
            }
        }
        if this
            .update(cx, |this, cx| this.apply_batch(batch, cx))
            .is_err()
        {
            return;
        }
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|age| age.as_millis() as i64)
        .unwrap_or_default()
}

/// Local time of a Unix ms timestamp: "14:05" today, "12 Nov 14:05" on other
/// days (with the year when it is not this one); `full` always gives the
/// date with seconds.
fn format_time(at: i64, full: bool) -> String {
    let at = crate::platform::local_time(at);
    let today = crate::platform::local_time(now_ms());
    let time = format!("{:02}:{:02}", at.hour, at.minute);
    let (day, month, year) = (at.day, at.month.clamp(1, 12), at.year.to_string());
    if full {
        let time = format!("{time}:{:02}", at.second);
        return t!(
            "time-full",
            day = day,
            month = month,
            year = year,
            time = time
        );
    }
    if (at.year, at.month, at.day) == (today.year, today.month, today.day) {
        time
    } else if at.year == today.year {
        t!("time-this-year", day = day, month = month, time = time)
    } else {
        t!(
            "time-other-year",
            day = day,
            month = month,
            year = year,
            time = time
        )
    }
}

/// 中止或报错时 Pi 可能只发空的结束记录。已显示的增量仍属于该回复。
fn finish_reply_text(text: &mut String, final_text: String, message: &Value) -> Option<String> {
    let error = stop_error(message);
    if !final_text.is_empty() || (error.is_none() && message["content"].is_array()) {
        *text = final_text;
    }
    error
}

fn stop_error(message: &Value) -> Option<String> {
    match message["stopReason"].as_str() {
        Some("error") => Some(
            message["errorMessage"]
                .as_str()
                .map_or_else(|| t!("chat-provider-error"), str::to_string),
        ),
        Some("aborted") => Some(t!("chat-response-interrupted")),
        Some("length") => Some(t!("chat-response-limit")),
        _ => None,
    }
}

fn has_tool_call(message: &Value) -> bool {
    message["stopReason"] == "toolUse"
        || message["content"]
            .as_array()
            .is_some_and(|blocks| blocks.iter().any(|block| block["type"] == "toolCall"))
}

/// Text and thinking blocks of an assistant message.
fn assistant_blocks(message: &Value) -> (String, Vec<String>) {
    if let Some(text) = message["content"].as_str() {
        return (text.to_string(), Vec::new());
    }
    let mut text = Vec::new();
    let mut thinking = Vec::new();
    for block in message["content"].as_array().into_iter().flatten() {
        match block["type"].as_str() {
            Some("text") => text.extend(block["text"].as_str()),
            Some("thinking") => thinking.extend(
                block["thinking"]
                    .as_str()
                    .filter(|thought| !thought.trim().is_empty())
                    .map(str::to_string),
            ),
            _ => {}
        }
    }
    (text.join("\n\n"), thinking)
}

struct Thought {
    /// From a `**Heading**` line; untitled thoughts preview their first line.
    title: Option<String>,
    body: String,
}

impl Thought {
    fn preview(&self) -> String {
        self.title
            .clone()
            .unwrap_or_else(|| sessions::one_line(&self.body, 200))
    }

    /// Worth a disclosure button: there is more text than the one-line preview.
    fn is_expandable(&self) -> bool {
        if self.title.is_some() {
            !self.body.is_empty()
        } else {
            self.body
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count()
                > 1
                || self.body.chars().count() > 90
        }
    }
}

/// 回复中的图片与自己的图片共用固定槽位，异步解码不改变列表行高。
fn thumbnail_width(picture: &Picture) -> f32 {
    match picture {
        Picture::File(_) => 148.,
        Picture::Data(_) => 240.,
    }
}

fn thumbnail_strip_width(images: &[Picture]) -> gpui::Pixels {
    let width = images.iter().take(3).map(thumbnail_width).sum::<f32>();
    px(width + (images.len().min(3).saturating_sub(1) as f32 * 8.))
}

fn picture_lightbox_item(picture: &Picture, index: usize) -> crate::ui::lightbox::LightboxItem {
    let source = match picture {
        Picture::File(path) => crate::ui::media::MediaSource::Local(path.clone()),
        Picture::Data(image) => crate::ui::media::MediaSource::Inline {
            format: image.format,
            bytes: std::sync::Arc::from(image.bytes.as_slice()),
        },
    };
    let label = match picture {
        Picture::File(path) => path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| source.label()),
        Picture::Data(_) => format!("{} #{}", t!("attachment-image-label"), index + 1),
    };
    crate::ui::lightbox::LightboxItem {
        source,
        label: label.into(),
    }
}

fn thumbnails(row: usize, images: &[Picture], colors: &crate::ui::ThemeColors) -> AnyElement {
    let gallery: Vec<_> = images
        .iter()
        .enumerate()
        .map(|(i, pic)| picture_lightbox_item(pic, i))
        .collect();
    h_flex()
        .w_full()
        .min_w(px(0.))
        .flex_wrap()
        .gap(px(8.))
        .children(images.iter().enumerate().map(|(position, picture)| {
            let width = thumbnail_width(picture);
            let gallery = gallery.clone();
            div()
                .id(ElementId::Name(format!("thumb-{row}-{position}").into()))
                .w(px(width))
                .max_w_full()
                .h(px((width * 0.70).round()))
                .rounded(px(12.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .overflow_hidden()
                .cursor_pointer()
                .on_click(move |_, _, cx| {
                    crate::ui::lightbox::open(gallery.clone(), position, cx);
                    cx.stop_propagation();
                })
                .child(picture.preview())
        }))
        .into_any_element()
}

/// A small chevron button that opens or closes a detail section.
/// What a disclosure button opens.
#[derive(Clone, Copy)]
enum Disclosed {
    Output,
    Summary,
    Thought,
}

fn disclosure_button(
    id: impl Into<ElementId>,
    open: bool,
    what: Disclosed,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> IconButton {
    IconButton::new(
        id,
        if open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        },
    )
    .size(ButtonSize::Compact)
    .icon_size(IconSize::XSmall)
    .tooltip(Tooltip::text(match (what, open) {
        (Disclosed::Output, true) => t!("chat-hide-output"),
        (Disclosed::Output, false) => t!("chat-show-output"),
        (Disclosed::Summary, true) => t!("chat-hide-summary"),
        (Disclosed::Summary, false) => t!("chat-show-summary"),
        (Disclosed::Thought, true) => t!("chat-hide-thought"),
        (Disclosed::Thought, false) => t!("chat-show-thought"),
    }))
    .on_click(on_click)
}

/// Splits thinking into separate thoughts: every block is a thought, and
/// inside a block a line that is entirely `**Title**` starts a new one (the
/// format reasoning summaries use). Untitled thoughts take their first line.
fn split_thoughts(blocks: &[String]) -> Vec<Thought> {
    let mut thoughts = Vec::new();
    for block in blocks {
        let mut current: Option<Thought> = None;
        for line in block.lines() {
            let trimmed = line.trim();
            let heading = trimmed
                .strip_prefix("**")
                .and_then(|rest| rest.strip_suffix("**"))
                .filter(|title| !title.is_empty() && !title.contains("**"));
            if let Some(title) = heading {
                thoughts.extend(current.take());
                current = Some(Thought {
                    title: Some(title.trim().to_string()),
                    body: String::new(),
                });
            } else {
                let thought = current.get_or_insert_with(|| Thought {
                    title: None,
                    body: String::new(),
                });
                thought.body.push_str(line);
                thought.body.push('\n');
            }
        }
        thoughts.extend(current.take());
    }
    thoughts
        .into_iter()
        .filter_map(|mut thought| {
            thought.body = thought.body.trim().to_string();
            (thought.title.is_some() || !thought.body.is_empty()).then_some(thought)
        })
        .collect()
}

/// `200000` → `200K`, `1000000` → `1M`.
/// "850", "128k", "7.9M", "155M".
fn format_tokens(tokens: u64) -> String {
    match tokens {
        0..1_000 => tokens.to_string(),
        1_000..1_000_000 => format!("{}k", tokens / 1_000),
        1_000_000..10_000_000 => {
            let tenths = tokens / 100_000;
            if tenths.is_multiple_of(10) {
                format!("{}M", tenths / 10)
            } else {
                format!("{}.{}M", tenths / 10, tenths % 10)
            }
        }
        _ => format!("{}M", tokens / 1_000_000),
    }
}

fn content_text(result: &Value) -> String {
    if let Some(text) = result.as_str().or_else(|| result["content"].as_str()) {
        return text.to_string();
    }
    result["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn tool_detail(args: &Value) -> String {
    const PREFERRED_KEYS: [&str; 7] = [
        "command",
        "path",
        "file_path",
        "pattern",
        "query",
        "url",
        "task",
    ];
    let detail = PREFERRED_KEYS
        .iter()
        .find_map(|key| args[*key].as_str())
        .map(|value| value.lines().next().unwrap_or_default().to_string())
        .unwrap_or_else(|| {
            if args.is_null() || args.as_object().is_some_and(|a| a.is_empty()) {
                String::new()
            } else {
                args.to_string()
            }
        });
    truncate_chars(&detail, 160)
}

/// 预览最多保留指定行数与字符数。完整日志单独保存，不为每行分配索引。
fn preview_lines(text: &str) -> String {
    let mut chars = text
        .lines()
        .take(TOOL_OUTPUT_PREVIEW_LINES)
        .flat_map(|line| std::iter::once('\n').chain(line.chars()))
        .skip(1);
    let mut preview: String = chars.by_ref().take(TOOL_OUTPUT_PREVIEW_CHARS).collect();
    if chars.next().is_some() {
        preview.push('…');
    }
    let hidden = text
        .lines()
        .count()
        .saturating_sub(TOOL_OUTPUT_PREVIEW_LINES);
    if hidden > 0 {
        preview.push('\n');
        preview.push_str(&t!("chat-more-lines", count = hidden));
    }
    preview
}

/// 运行中的终端只展示末尾，单行超长时也只复制可见字符。
fn tail_lines(text: &str) -> String {
    tail_with_line_count(text, text.lines().count())
}

fn tail_with_line_count(text: &str, lines: usize) -> String {
    // 每个字符最多四字节。按窗口取末尾，长单行持续输出时不从头扫描全部日志。
    let mut start = text
        .len()
        .saturating_sub(4 * (TOOL_OUTPUT_PREVIEW_CHARS + 2));
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let mut chars = text[start..]
        .lines()
        .rev()
        .take(TOOL_OUTPUT_PREVIEW_LINES)
        .flat_map(|line| std::iter::once('\n').chain(line.chars().rev()))
        .skip(1);
    let reversed: String = chars.by_ref().take(TOOL_OUTPUT_PREVIEW_CHARS).collect();
    let hidden = lines.saturating_sub(TOOL_OUTPUT_PREVIEW_LINES);
    let mut tail = String::new();
    if hidden > 0 {
        tail.push_str(&t!("chat-earlier-lines", count = hidden));
        tail.push('\n');
    }
    if chars.next().is_some() {
        tail.push('…');
    }
    tail.extend(reversed.chars().rev());
    tail
}

fn is_shell(tool: &str) -> bool {
    tool == "bash" || tool == "bash (manual)" || tool == "powershell"
}

/// "850 ms", "4.2 s", "3 m 05 s".
fn format_duration(ms: u64) -> String {
    match ms {
        0..1_000 => t!("duration-ms", ms = ms),
        1_000..60_000 => t!("duration-s", seconds = format!("{:.1}", ms as f64 / 1000.)),
        _ => t!(
            "duration-m-s",
            minutes = ms / 60_000,
            seconds = format!("{:02}", ms / 1000 % 60)
        ),
    }
}

fn truncate_chars(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((index, _)) => format!("{}…", &text[..index]),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn tail_keeps_the_newest_lines() {
        let text: String = (1..=30).map(|line| format!("line {line}\n")).collect();
        let tail = tail_lines(&text);
        assert!(tail.starts_with("… 18 earlier lines\nline 19"));
        assert!(tail.ends_with("line 30"));
        assert_eq!(tail_lines("one\ntwo"), "one\ntwo");
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(format_duration(850), "850 ms");
        assert_eq!(format_duration(4_210), "4.2 s");
        assert_eq!(format_duration(185_000), "3 m 05 s");
    }

    use super::*;

    #[test]
    fn assistant_blocks_split_text_and_thinking() {
        let message = json!({
            "content": [
                { "type": "thinking", "thinking": "plan" },
                { "type": "text", "text": "one" },
                { "type": "toolCall", "id": "x", "name": "bash", "arguments": {} },
                { "type": "text", "text": "two" }
            ]
        });
        assert_eq!(
            assistant_blocks(&message),
            ("one\n\ntwo".to_string(), vec!["plan".to_string()])
        );
    }

    #[test]
    fn empty_interrupted_end_preserves_streamed_text_and_final_content_wins() {
        for reason in ["aborted", "error"] {
            let mut text = String::from("已经显示的文字");
            let message = json!({"stopReason": reason, "content": []});
            assert!(finish_reply_text(&mut text, String::new(), &message).is_some());
            assert_eq!(text, "已经显示的文字");
            finish_reply_text(&mut text, "完整内容".into(), &message);
            assert_eq!(text, "完整内容");
        }
        let mut text = String::from("临时输出");
        let empty = json!({"content": [], "stopReason": "stop"});
        assert!(finish_reply_text(&mut text, String::new(), &empty).is_none());
        assert!(text.is_empty());
    }

    #[test]
    fn speed_counts_from_the_first_output() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        // 2 s of latency, then 120 tokens in 4 s.
        let speed = Speed::measure(120, false, start, Some(at(2_000)), at(6_000)).unwrap();
        assert_eq!(speed.label(), "30 tok/s");
        assert_eq!(speed.detail(), "120 tokens in 4.0 s");
        // Reasoning that was not shown was being written since the start.
        let speed = Speed::measure(120, true, start, Some(at(5_000)), at(6_000)).unwrap();
        assert_eq!(speed.label(), "20 tok/s");
        assert_eq!(
            Speed::measure(30, false, start, Some(at(1_000)), at(5_000)).map(|speed| speed.label()),
            Some("7.5 tok/s".to_string())
        );
        // Nothing to say about an answer that came at once, or without output.
        assert_eq!(
            Speed::measure(40, false, start, Some(at(1_000)), at(1_200)),
            None
        );
        assert_eq!(
            Speed::measure(0, false, start, Some(at(1_000)), at(9_000)),
            None
        );
        assert_eq!(Speed::measure(40, false, start, None, at(9_000)), None);
    }

    #[test]
    fn previews_respect_char_boundaries() {
        assert_eq!(truncate_chars("größe", 3), "grö…");
        let long = (1..=20)
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(preview_lines(&long).ends_with("… 8 more lines"));
    }

    #[test]
    fn large_log_previews_keep_only_the_correct_unicode_edge() {
        let body = "甲".repeat(TOOL_OUTPUT_PREVIEW_CHARS);
        assert_eq!(preview_lines(&format!("{body}尾")), format!("{body}…"));
        assert_eq!(tail_lines(&format!("头{body}")), format!("…{body}"));
        let many = "一行\r\n".repeat(80_000);
        let preview = preview_lines(&many);
        let tail = tail_lines(&many);
        assert!(preview.starts_with("一行\n一行\n"));
        assert!(tail.ends_with("一行\n一行"));
        assert_eq!(preview.lines().count(), TOOL_OUTPUT_PREVIEW_LINES + 1);
        assert_eq!(tail.lines().count(), TOOL_OUTPUT_PREVIEW_LINES + 1);
        assert_eq!(tail_lines("1\r\n\r\n3\r\n"), "1\n\n3");
        assert_eq!(preview_lines(""), "");
    }

    #[test]
    fn history_pairs_tool_calls_with_results() {
        let messages = vec![
            json!({ "role": "system", "content": "" }),
            json!({ "role": "user", "content": "list files" }),
            json!({ "role": "assistant", "stopReason": "toolUse", "content": [
                { "type": "text", "text": "Checking" },
                { "type": "toolCall", "id": "a", "name": "bash", "arguments": { "command": "ls" } },
                { "type": "toolCall", "id": "b", "name": "read", "arguments": { "path": "x" } }
            ]}),
            json!({ "role": "toolResult", "toolCallId": "a", "isError": false,
                    "content": [{ "type": "text", "text": "src" }] }),
            json!({ "role": "assistant", "stopReason": "stop", "content": [{ "type": "text", "text": "done" }] }),
        ];
        let rows = history_rows(&messages, &[]);
        assert_eq!(rows.len(), 5);
        assert!(matches!(&rows[0], Row::User { text, .. } if text.as_ref() == "list files"));
        assert!(
            matches!(&rows[2], Row::Tool { status: ToolStatus::Done, output, .. } if output == "src")
        );
        // No result for "b": shown as interrupted, not running forever.
        assert!(matches!(
            &rows[3],
            Row::Tool {
                status: ToolStatus::Failed,
                ..
            }
        ));
        assert!(matches!(&rows[4], Row::Assistant { text, .. } if text == "done"));
    }

    #[test]
    fn thoughts_split_by_block_and_heading() {
        let blocks = vec![
            "**Inspecting the repo**\nLooking at src first.\n\n**Planning**\nThen tests."
                .to_string(),
            "Plain thought without a heading.\nSecond line.".to_string(),
        ];
        let thoughts = split_thoughts(&blocks);
        let previews: Vec<String> = thoughts.iter().map(Thought::preview).collect();
        assert_eq!(
            previews,
            [
                "Inspecting the repo",
                "Planning",
                "Plain thought without a heading."
            ]
        );
        assert_eq!(thoughts[0].body, "Looking at src first.");
        // The untitled thought keeps its full text and is not duplicated as a title.
        assert_eq!(thoughts[2].title, None);
        assert_eq!(
            thoughts[2].body,
            "Plain thought without a heading.\nSecond line."
        );
        assert!(thoughts[2].is_expandable());
        let short = split_thoughts(&["Short thought.".to_string()]);
        assert!(!short[0].is_expandable());
        assert!(split_thoughts(&["  ".to_string()]).is_empty());
    }

    #[test]
    fn token_counts_are_short() {
        assert_eq!(format_tokens(850), "850");
        assert_eq!(format_tokens(200_000), "200k");
        assert_eq!(format_tokens(1_000_000), "1M");
        assert_eq!(format_tokens(7_940_000), "7.9M");
        assert_eq!(format_tokens(155_300_000), "155M");
    }

    #[test]
    fn tool_detail_prefers_command() {
        assert_eq!(tool_detail(&json!({ "command": "ls -la\npwd" })), "ls -la");
        assert_eq!(
            tool_detail(&json!({ "path": "src/main.rs" })),
            "src/main.rs"
        );
    }
}
