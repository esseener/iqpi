//! [INPUT]: 队列、命令输出、扩展状态、追加条目、原生微信镜像探测和本配置的显示偏好。
//! [OUTPUT]: 配对队列与草稿。拼接命令增量。分发公开消息、压缩摘要、用量、活跃扩展渠道在线判定与微信专用标签状态徽章（处理中优先），并复位凭证过期状态。
//! [POS]: 状态只属于本次连接（包含渠道活跃/已连判定），临时组件不进入历史，不改写用户命名。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeTone {
    Active,
    Pending,
    Paused,
    Error,
    Brand,
}

impl BadgeTone {
    pub fn dot_color(self) -> Color {
        match self {
            Self::Active => Color::Success,
            Self::Pending | Self::Brand => Color::Brand,
            Self::Paused => Color::Muted,
            Self::Error => Color::Warning,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeBadge {
    pub key: String,
    pub label: String,
    pub raw: String,
    pub tone: BadgeTone,
}

pub(super) fn parse_badge(key: &str, raw: &str) -> RuntimeBadge {
    let trimmed = raw.trim();
    let unwrapped = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .or_else(|| {
            trimmed
                .strip_prefix('【')
                .and_then(|s| s.strip_suffix('】'))
        })
        .unwrap_or(trimmed)
        .trim();
    let lower = unwrapped.to_ascii_lowercase();
    let tone = if unwrapped.contains(['🟢', '✅', '✓', '▶'])
        || unwrapped.contains("已连接")
        || unwrapped.contains("在线")
        || unwrapped.contains("已启动")
        || unwrapped.contains("运行中")
        || lower.contains("connected")
        || lower.contains("online")
        || lower.contains("running")
        || lower.contains("active")
    {
        BadgeTone::Active
    } else if unwrapped.contains(['🔴', '❌', '⚠'])
        || unwrapped.contains("断开")
        || unwrapped.contains("失败")
        || unwrapped.contains("错误")
        || unwrapped.contains("异常")
        || unwrapped.contains("离线")
        || lower.contains("error")
        || lower.contains("failed")
        || lower.contains("disconnected")
        || lower.contains("offline")
    {
        BadgeTone::Error
    } else if unwrapped.contains(['⏸', '⏹'])
        || unwrapped.contains("暂停")
        || unwrapped.contains("已停止")
        || unwrapped.contains("停止")
        || unwrapped.contains("未连接")
        || lower.contains("paused")
        || lower.contains("stopped")
        || lower.contains("idle")
    {
        BadgeTone::Paused
    } else if unwrapped.contains(['🟡', '⏳'])
        || unwrapped.contains("连接中")
        || unwrapped.contains("启动中")
        || unwrapped.contains("等待")
        || unwrapped.contains("扫码")
        || lower.contains("connecting")
        || lower.contains("pending")
        || lower.contains("starting")
        || lower.contains("waiting")
    {
        BadgeTone::Pending
    } else {
        BadgeTone::Brand
    };

    let stripped: String = unwrapped
        .chars()
        .filter(|c| {
            !matches!(
                c,
                '🟢' | '🔴'
                    | '🟡'
                    | '⚪'
                    | '⚫'
                    | '▶'
                    | '⇄'
                    | '⏸'
                    | '⏹'
                    | '⏳'
                    | '✅'
                    | '❌'
                    | '⚠'
                    | '\u{FE0F}'
            )
        })
        .collect();
    let compact = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
    let base = if compact.is_empty() {
        if unwrapped.is_empty() { key } else { unwrapped }
    } else {
        compact.as_str()
    };
    RuntimeBadge {
        key: key.to_string(),
        label: truncate_chars(base, 18),
        raw: trimmed.to_string(),
        tone,
    }
}

#[derive(Clone)]
struct QueuedDraft {
    id: String,
    row: usize,
    original: text_input::Draft,
}

type DraftQueues = [std::collections::VecDeque<QueuedDraft>; 2];

#[derive(Default)]
pub(super) struct Runtime {
    pub epoch: u64,
    pub retrying: bool,
    retry_row: Option<usize>,
    pub stopping_retry: bool,
    pub summary_retry: bool,
    pub bash: Option<(String, usize)>,
    pub follow_up: bool,
    pub hide_thinking: Option<bool>,
    pub notices: notices::Notices,
    pub usage_history: notices::UsageHistory,
    pub stream: stream::Blocks,
    pub direct: Option<String>,
    queue: [usize; 2],
    drafts: DraftQueues,
    // 队列缩短先于 message_start。撤回队列时不将消息当成已发送。
    delivered: std::collections::VecDeque<usize>,
    clearing: Option<(String, DraftQueues)>,
    title: Option<String>,
    statuses: BTreeMap<String, String>,
    widgets: BTreeMap<String, (bool, String)>,
    ui_overflow: bool,
    unknown: std::collections::HashSet<String>,
}

const MAX_ITEMS: usize = 24;
const MAX_EXTENSION_CHARS: usize = 256 * 1024;

pub(super) fn clean(text: &str, limit: usize) -> String {
    clean_lines(std::iter::once(text), limit)
}

fn clean_lines<'a>(lines: impl Iterator<Item = &'a str>, limit: usize) -> String {
    static ESC: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\))").unwrap()
    });
    let mut text = String::new();
    let mut remaining = limit;
    for (i, line) in lines.enumerate() {
        let plain = ESC.replace_all(line, "");
        let newline = (i > 0).then_some('\n');
        for c in newline
            .into_iter()
            .chain(plain.chars())
            .filter(|c| matches!(c, '\n' | '\t') || !c.is_control())
        {
            if remaining == 0 {
                text.push('…');
                return text;
            }
            text.push(c);
            remaining -= 1;
        }
    }
    text
}

fn replace<T>(map: &mut BTreeMap<String, T>, key: &Value, value: Option<T>) -> bool {
    let Some(key) = key.as_str().filter(|v| !v.is_empty() && v.len() <= 256) else {
        return false;
    };
    if let Some(item) = value {
        if map.len() < MAX_ITEMS || map.contains_key(key) {
            map.insert(key.to_owned(), item);
        } else {
            return false;
        }
    } else {
        map.remove(key);
    }
    true
}

impl Runtime {
    pub(super) fn visible_thoughts(&self, thinking: &[String]) -> Vec<Thought> {
        if self.hide_thinking == Some(true) {
            Vec::new()
        } else {
            split_thoughts(thinking)
        }
    }

    pub fn busy(&self) -> bool {
        self.bash.is_some() || self.retrying || self.summary_retry
    }
    pub fn pending(&self) -> usize {
        self.queue.iter().sum()
    }

    fn update_queue(&mut self, record: &Value) {
        self.queue = ["steering", "followUp"].map(|key| record[key].as_array().map_or(0, Vec::len));
        for (entries, count) in self.drafts.iter_mut().zip(self.queue) {
            let sent = entries.drain(..entries.len().saturating_sub(count));
            if self.clearing.is_none() {
                self.delivered.extend(sent.map(|draft| draft.row));
            }
        }
    }

    pub fn track(&mut self, id: &str, row: usize, original: text_input::Draft, follow: bool) {
        self.drafts[usize::from(follow)].push_back(QueuedDraft {
            id: id.to_owned(),
            row,
            original,
        });
    }

    pub fn next_delivered(&mut self) -> Option<usize> {
        self.delivered.pop_front()
    }

    pub fn finish_delivery(&mut self) {
        self.direct = None;
        self.delivered.clear();
    }

    pub fn resolve_prompt(&mut self, record: &Value) {
        if self.direct.as_deref() == record["id"].as_str()
            && (record["success"] == false || record["data"]["disposition"] == "handled")
        {
            self.direct = None;
        }
        if record["data"]["disposition"] != "queued"
            && let Some(id) = record["id"].as_str()
        {
            for entries in &mut self.drafts {
                entries.retain(|entry| entry.id != id);
            }
        }
    }

    pub fn start_clear(&mut self, id: &str) {
        // Pi 先发空快照，再回传清空结果。原文只保留到对应的回执到达。
        if self.clearing.is_none() {
            self.clearing = Some((id.to_owned(), self.drafts.clone()));
        }
    }

    pub fn clearing(&self) -> bool {
        self.clearing.is_some()
    }

    pub fn row_indices(&mut self) -> impl Iterator<Item = &mut usize> {
        self.drafts
            .iter_mut()
            .chain(self.clearing.iter_mut().flat_map(|(_, q)| q.iter_mut()))
            .flatten()
            .map(|entry| &mut entry.row)
            .chain(self.delivered.iter_mut())
            .chain(self.bash.iter_mut().map(|(_, row)| row))
            .chain(self.retry_row.iter_mut())
    }

    fn take_cleared(&mut self, record: &Value) -> Option<(usize, Vec<QueuedDraft>)> {
        let (id, _) = self.clearing.as_ref()?;
        if record["id"].as_str() != Some(id.as_str()) {
            return None;
        }
        let (_, queues) = self.clearing.take()?;
        if record["success"] != true {
            return None;
        }
        let mut removed = Vec::new();
        let mut count = 0;
        for (key, entries) in ["steering", "followUp"].into_iter().zip(queues) {
            let n = record["data"][key].as_array().map_or(0, Vec::len);
            count += n;
            removed.extend(entries.into_iter().rev().take(n));
        }
        Some((count, removed))
    }

    fn update_ui(&mut self, record: &Value) -> bool {
        match record["method"].as_str() {
            Some("setStatus") => {
                let text = record["statusText"]
                    .as_str()
                    .map(|s| clean(s, MAX_EXTENSION_CHARS))
                    .filter(|s| !s.trim().is_empty());
                self.ui_overflow |= !replace(&mut self.statuses, &record["statusKey"], text);
            }
            Some("setTitle") => {
                self.title = record["title"]
                    .as_str()
                    .map(|s| clean(s, MAX_EXTENSION_CHARS))
                    .filter(|s| !s.trim().is_empty())
            }
            Some("setWidget") => {
                let below = record["widgetPlacement"] == "belowEditor";
                let lines = record["widgetLines"]
                    .as_array()
                    .map(|lines| {
                        clean_lines(lines.iter().filter_map(Value::as_str), MAX_EXTENSION_CHARS)
                    })
                    .filter(|s| !s.trim().is_empty());
                self.ui_overflow |= !replace(
                    &mut self.widgets,
                    &record["widgetKey"],
                    lines.map(|s| (below, s)),
                );
            }
            _ => return false,
        }
        true
    }

    /// 仅在打开查看器或扩展更新时构造全文。日常输入只绘制两处短预览。
    pub(super) fn extension_text(&self) -> String {
        let mut parts: Vec<_> = self
            .title
            .iter()
            .chain(self.statuses.values())
            .map(String::as_str)
            .collect();
        for below in [false, true] {
            parts.extend(
                self.widgets
                    .values()
                    .filter(|(b, _)| *b == below)
                    .map(|(_, text)| text.as_str()),
            );
        }
        parts.join("\n\n")
    }

    pub fn abort_command(&self) -> &'static str {
        if self.bash.is_some() {
            "abort_bash"
        } else if self.retrying {
            "abort_retry"
        } else {
            "abort"
        }
    }

    /// 判断当前是否存在活跃或连接中的外部扩展渠道（如微信），供空闲休眠保护使用。
    pub(super) fn has_active_channel(&self) -> bool {
        self.statuses.iter().any(|(key, raw)| {
            matches!(
                parse_badge(key, raw).tone,
                BadgeTone::Active | BadgeTone::Pending
            )
        })
    }

    pub(super) fn has_wechat_active(&self) -> bool {
        self.statuses.get("wechat").is_some_and(|raw| {
            matches!(
                parse_badge("wechat", raw).tone,
                BadgeTone::Active | BadgeTone::Pending
            )
        })
    }

    /// 仅当微信明确处于 `Active`（已连接在线）时返回 true；扫码/连接中 `Pending` 返回 false。
    pub(super) fn has_wechat_connected(&self) -> bool {
        self.statuses
            .get("wechat")
            .is_some_and(|raw| parse_badge("wechat", raw).tone == BadgeTone::Active)
    }
}

impl ChatView {
    pub(super) fn retry_started(&mut self, record: &Value, changed: &mut Vec<usize>) {
        self.runtime.retrying = true;
        self.runtime.stopping_retry = false;
        let text = t!(
            "chat-retry",
            attempt = record["attempt"],
            attempts = record["maxAttempts"],
            error = record["errorMessage"]
                .as_str()
                .map_or_else(|| t!("chat-provider-error-short"), str::to_owned)
        );
        // 只合并无正文的失败行。模型已经输出的内容必须保留。
        let empty_failure = matches!(self.rows.last(),Some(Row::Assistant{text,thinking,error:Some(_),streaming:false,..})
            if text.is_empty() && thinking.is_empty());
        if empty_failure {
            let index = self.rows.len() - 1;
            self.rows[index] = Row::Notice {
                tone: Tone::Warning,
                text,
            };
            changed.push(index);
            self.runtime.retry_row = Some(index);
        } else {
            self.runtime.retry_row = Some(self.rows.len());
            self.push_notice(Tone::Warning, text);
        }
    }

    pub(super) fn retry_finished(&mut self, record: &Value, changed: &mut Vec<usize>) {
        self.runtime.retrying = false;
        let stopped = std::mem::take(&mut self.runtime.stopping_retry);
        let (tone, text) = if record["success"] == true {
            (Tone::Process, t!("chat-retry-restored"))
        } else if stopped {
            (Tone::Info, t!("chat-retry-stopped"))
        } else {
            (
                Tone::Error,
                record["finalError"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map_or_else(|| t!("chat-retries-did-not-help"), str::to_owned),
            )
        };
        if let Some(index) = self.runtime.retry_row.take()
            && let Some(row @ Row::Notice { .. }) = self.rows.get_mut(index)
        {
            *row = Row::Notice { tone, text };
            changed.push(index);
        } else if tone == Tone::Error {
            self.push_notice(tone, text);
        }
    }

    pub(super) fn load_display_preferences(&self, cx: &mut Context<Self>) {
        let Some(directory) = self.installation.launch.agent_directory() else {
            return;
        };
        let path = self.workspace.join(directory).join("settings.json");
        let epoch = self.runtime.epoch;
        let read = cx.background_spawn(async move {
            let settings = crate::pi_config::read_settings(&path).unwrap_or_default();
            (
                settings["hideThinkingBlock"] == true,
                settings["notices"].clone(),
            )
        });
        cx.spawn(async move |this, cx| {
            let (hidden, notices) = read.await;
            this.update(cx, |this, cx| {
                if this.runtime.epoch == epoch && this.runtime.hide_thinking.is_none() {
                    this.runtime.notices.configure(&notices);
                    this.set_thinking_visibility(hidden, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn set_thinking_visibility(&mut self, hidden: bool, cx: &mut Context<Self>) {
        if self.runtime.hide_thinking.replace(hidden).unwrap_or(false) != hidden {
            self.reset_timeline(false);
            cx.notify();
        }
    }

    fn uses_agent_directory(&self, directory: &Path) -> bool {
        self.installation
            .launch
            .agent_directory()
            .is_some_and(|dir| self.workspace.join(dir) == directory)
    }

    pub fn set_display_preferences(
        &mut self,
        directory: &Path,
        hidden: bool,
        notices: &Value,
        cx: &mut Context<Self>,
    ) {
        if self.uses_agent_directory(directory) {
            self.runtime.notices.configure(notices);
            self.set_thinking_visibility(hidden, cx);
        }
    }

    pub fn apply_live_setting(
        &mut self,
        directory: &Path,
        command: &Value,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.connection, Connection::Ready(_)) || !self.uses_agent_directory(directory)
        {
            return;
        }
        let prev = self.rows.len();
        self.send_all([command.clone()]);
        self.sync_list(prev, Vec::new());
        cx.notify();
    }

    pub(super) fn receive_runtime_ui(&mut self, record: &Value, cx: &mut Context<Self>) {
        if self.runtime.update_ui(record) {
            if let Some(viewer) = &mut self.log_viewer {
                viewer.invalidate_extension();
            }
            if record["method"].as_str() == Some("setStatus") && self.has_wechat_connected() {
                self.wechat_session_expired = false;
            }
            if matches!(record["method"].as_str(), Some("setStatus" | "setTitle")) {
                cx.emit(ChatEvent::Changed);
            }
        } else {
            let name = record["method"].as_str().unwrap_or("?");
            if self.runtime.unknown.len() < MAX_ITEMS
                && self.runtime.unknown.insert(clean(name, 80))
            {
                self.push_notice(Tone::Warning, t!("chat-unknown-ui", name = clean(name, 80)));
            }
            // 新的交互类型不能由薄壳臆造肯定答案。取消未知请求，避免 Pi 挂起。
            if let Some(id) = record["id"].as_str() {
                self.respond_dialog(id, json!({"cancelled":true}));
            }
        }
    }

    pub(super) fn start_bash(&mut self, command: Value) {
        let detail = tool_detail(&command);
        let private = command["excludeFromContext"] == true;
        let log = Box::new(ToolLog::start(&command["command"]));
        match self.send(command) {
            Ok(id) => {
                self.runtime.bash = Some((id, self.rows.len()));
                self.rows.push(Row::Tool {
                    manual: true,
                    name: if private {
                        t!("chat-bash-private")
                    } else {
                        "bash".into()
                    },
                    detail,
                    status: ToolStatus::Running,
                    output: String::new(),
                    images: Vec::new(),
                    expanded: Some(true),
                    view: None,
                    log,
                    links: Vec::new(),
                });
            }
            Err(error) => self.push_notice(Tone::Error, error),
        }
    }

    pub(super) fn finish_bash(&mut self, record: &Value, changed: &mut Vec<usize>) {
        let Some((id, index)) = self.runtime.bash.as_ref() else {
            return;
        };
        if record["id"].as_str() != Some(id) {
            return;
        }
        let index = *index;
        self.runtime.bash = None;
        if let Some(Row::Tool {
            status,
            output,
            log,
            ..
        }) = self.rows.get_mut(index)
        {
            let error =
                (record["success"] != true).then(|| record["error"].as_str().unwrap_or_default());
            (*status, *output) = log.finish_bash(&record["data"], error);
            if self
                .log_viewer
                .as_ref()
                .is_some_and(|view| view.row == Some(index))
            {
                self.log_finished = Some(index);
            }
            changed.push(index);
        }
    }

    pub(super) fn apply_runtime_event(&mut self, record: &Value, changed: &mut Vec<usize>) {
        match record["type"].as_str() {
            Some("queue_update") => self.runtime.update_queue(record),
            Some("session_info_changed") => {
                self.session_name = record["name"].as_str().map(str::to_owned)
            }
            Some("thinking_level_changed") => {
                self.thinking_level = record["level"].as_str().map(str::to_owned)
            }
            Some("summarization_retry_scheduled" | "summarization_retry_attempt_start") => {
                self.runtime.summary_retry = true
            }
            Some("summarization_retry_finished") => self.runtime.summary_retry = false,
            Some("bash_execution_update") => {
                if let Some((id, row)) = &self.runtime.bash
                    && (record["id"].is_null() || record["id"].as_str() == Some(id))
                    && let Some(delta) = record["delta"].as_str()
                    && let Some(Row::Tool { output, log, .. }) = self.rows.get_mut(*row)
                {
                    log.append(delta);
                    *output = log.live_preview();
                    changed.push(*row);
                }
            }
            Some("entry_appended") => {
                let entry = &record["entry"];
                if entry["type"] == "usage" {
                    self.runtime.notices.usage(entry, &mut self.rows);
                    // 后台预热也会改变统计。执行中统一等 agent_settled 再读取。
                    if !self.running {
                        self.request_stats();
                    }
                } else if let Some(row) = history::appended_row(entry) {
                    let compacted = matches!(&row, Row::Summary { .. });
                    self.rows.push(row);
                    if compacted {
                        self.runtime.notices.summary(entry, &mut self.rows);
                    }
                }
            }
            Some("message_end") if record["message"]["role"] == "custom" => {
                self.rows
                    .extend(history::extension_row(&record["message"], self.running));
            }
            _ => {}
        }
    }

    pub(super) fn cleared_queue(&mut self, record: &Value, changed: &mut Vec<usize>) {
        let Some((count, removed)) = self.runtime.take_cleared(record) else {
            return;
        };
        for entry in removed {
            if let Some(row @ Row::User { steering: true, .. }) = self.rows.get_mut(entry.row) {
                *row = Row::Unsent {
                    draft: entry.original,
                    reason: t!("queue-unsent"),
                };
                changed.push(entry.row);
            }
        }
        self.first_user_title = history::first_title(&self.rows);
        self.push_notice(Tone::Info, t!("queue-removed", count = count));
    }

    /// 仅返回当前会话中已启用/连接中的扩展渠道徽章；已停止或暂停的状态（如 `[微信 ⏸]`）不显示。
    pub fn runtime_badges(&self) -> Vec<RuntimeBadge> {
        if self.is_weixin_bridge_tab() {
            let Some(mirror) = self.weixin_mirror.as_ref() else {
                return Vec::new();
            };
            let (tone, label) = if self.weixin_is_busy() {
                (BadgeTone::Brand, t!("weixin-badge-busy"))
            } else {
                match mirror.probe.state {
                    crate::weixin_bridge::BridgeState::Running => {
                        (BadgeTone::Active, t!("weixin-badge-online"))
                    }
                    crate::weixin_bridge::BridgeState::WaitingLogin => {
                        (BadgeTone::Pending, t!("weixin-badge-login"))
                    }
                    crate::weixin_bridge::BridgeState::Starting => {
                        (BadgeTone::Pending, t!("weixin-badge-starting"))
                    }
                    crate::weixin_bridge::BridgeState::Stopped
                    | crate::weixin_bridge::BridgeState::NotInstalled => {
                        (BadgeTone::Paused, t!("weixin-badge-stopped"))
                    }
                }
            };
            return vec![RuntimeBadge {
                key: "weixin".to_string(),
                raw: label.clone(),
                label,
                tone,
            }];
        }
        if !matches!(self.connection, Connection::Ready(_)) {
            return Vec::new();
        }
        self.runtime
            .statuses
            .iter()
            .map(|(key, raw)| parse_badge(key, raw))
            .filter(|badge| badge.tone != BadgeTone::Paused)
            .collect()
    }

    pub(super) fn render_runtime_strip(
        &self,
        below: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !matches!(self.connection, Connection::Ready(_)) {
            return None;
        }
        let rt = &self.runtime;
        let show_queue = !below && rt.pending() > 0;
        let show_text = rt.widgets.values().any(|(b, _)| *b == below);
        if !show_queue && !show_text {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let mut body = v_flex()
            .w_full()
            .min_w(px(0.))
            .gap(px(4.))
            .px(px(12.))
            .py(px(6.));
        if show_queue {
            body = body.child(
                h_flex()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        Label::new(t!("queue-count", steer = rt.queue[0], follow = rt.queue[1]))
                            .size(LabelSize::Small),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("clear-pi-queue", t!("slash-clear-queue"))
                            .size(ButtonSize::Compact)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let before = this.rows.len();
                                this.clear_queued();
                                this.sync_list(before, Vec::new());
                                cx.notify();
                            })),
                    ),
            );
        }
        if show_text {
            let mut preview = v_flex().flex_1().min_w(px(0.)).gap(px(3.));
            for (_, text) in rt.widgets.values().filter(|(b, _)| *b == below) {
                let mut lines = text.lines();
                let mut sample = lines
                    .by_ref()
                    .take(3)
                    .map(|line| truncate_chars(line, 160))
                    .collect::<Vec<_>>()
                    .join("\n");
                if lines.next().is_some() {
                    sample.push('…');
                }
                preview = preview.child(
                    div()
                        .w_full()
                        .flex_none()
                        .overflow_hidden()
                        .text_size(LabelSize::Small.pixels())
                        .line_height(LabelSize::Small.line_height())
                        .child(clamped_text(sample, 3)),
                );
            }
            body = body.child(
                h_flex().items_start().gap(px(4.)).child(preview).child(
                    IconButton::new(
                        if below {
                            "inspect-pi-below"
                        } else {
                            "inspect-pi-above"
                        },
                        IconName::Maximize,
                    )
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("log-extension")))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.show_extension_text(window, cx)),
                    ),
                ),
            );
        }
        Some(
            h_flex()
                .w_full()
                .flex_none()
                .justify_center()
                .px(px(12.))
                .pb(px(6.))
                .child(
                    div()
                        .w(px(self.transcript_width.max(1.)))
                        .max_w_full()
                        .when(!colors.is_wallpaper_mode(), |row| {
                            row.bg(colors.element_background).rounded(px(10.))
                        })
                        .map(|row| colors.wallpaper_block(row))
                        .overflow_hidden()
                        .child(
                            div()
                                .id(if below { "pi-below" } else { "pi-above" })
                                .w_full()
                                .max_h(px(if self.narrow_composer { 64. } else { 96. }))
                                .overflow_y_scroll()
                                .child(body),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_badges_parse_wechat_and_generic_channel_statuses() {
        let paused = parse_badge("wechat", "[微信 ⏸️]");
        assert_eq!(paused.label, "微信");
        assert_eq!(paused.tone, BadgeTone::Paused);
        assert_eq!(paused.raw, "[微信 ⏸️]");

        let active = parse_badge("wechat", "[微信 ⇄ ▶]");
        assert_eq!(active.label, "微信");
        assert_eq!(active.tone, BadgeTone::Active);

        let active_plain = parse_badge("wechat", "[微信 ▶]");
        assert_eq!(active_plain.label, "微信");
        assert_eq!(active_plain.tone, BadgeTone::Active);

        let err = parse_badge("tg", "[Telegram 🔴 断开]");
        assert_eq!(err.label, "Telegram 断开");
        assert_eq!(err.tone, BadgeTone::Error);

        let pending = parse_badge("feishu", "飞书 ⏳");
        assert_eq!(pending.label, "飞书");
        assert_eq!(pending.tone, BadgeTone::Pending);
    }

    #[test]
    fn expanded_widgets_keep_long_status_indentation_and_lines_after_48() {
        let mut state = Runtime::default();
        let long = format!("{}结尾", "中".repeat(880));
        let mut lines = vec!["  标题".to_owned(); 70];
        lines.push(format!("\t\u{1b}[32m{long}\u{1b}[0m"));
        state.update_ui(&json!({"method":"setWidget","widgetKey":"large","widgetLines":lines}));
        state.update_ui(&json!({"method":"setStatus","statusKey":"a","statusText":long}));
        let all = state.extension_text();
        assert!(all.starts_with(&long));
        assert!(all.ends_with(&format!("\t{long}")));
        assert_eq!(all.matches("  标题").count(), 70);
        assert!(!all.contains('\u{1b}'));
        state.update_ui(&json!({"method":"setWidget","widgetKey":"large"}));
        assert_eq!(state.extension_text(), long);
        assert_eq!(clean_lines(["你好", "我"].into_iter(), 3), "你好\n…");
    }

    #[test]
    fn widgets_have_identity_placement_and_removal() {
        let mut state = Runtime::default();
        state.update_ui(&json!({"method":"setWidget","widgetKey":"test","widgetLines":["hi"]}));
        assert_eq!(state.widgets["test"], (false, "hi".into()));
        state.update_ui(&json!({"method":"setWidget","widgetKey":"test","widgetPlacement":"belowEditor","widgetLines":["a","b"]}));
        assert_eq!(state.widgets["test"], (true, "a\nb".into()));
        state.update_ui(&json!({"method":"setWidget","widgetKey":"test"}));
        assert!(state.widgets.is_empty());
        state.update_ui(
            &json!({"method":"setStatus","statusKey":"ok","statusText":"\u{1b}[32m正常\u{1b}[0m"}),
        );
        state.update_ui(&json!({"method":"setTitle","title":"进度"}));
        assert_eq!(state.statuses["ok"], "正常");
        assert_eq!(state.title.as_deref(), Some("进度"));
        state.update_ui(&json!({"method":"setStatus","statusKey":"ok"}));
        state.update_ui(&json!({"method":"setTitle","title":""}));
        assert!(state.statuses.is_empty() && state.title.is_none());
        assert!(!state.update_ui(&json!({"method":"other"})));
    }

    #[test]
    fn active_or_pending_wechat_status_protects_session_from_hibernation() {
        let mut state = Runtime::default();
        assert!(!state.has_active_channel());
        assert!(!state.has_wechat_active());
        assert!(!state.has_wechat_connected());

        state
            .update_ui(&json!({"method":"setStatus","statusKey":"wechat","statusText":"[微信 ▶]"}));
        assert!(state.has_active_channel());
        assert!(state.has_wechat_active());
        assert!(state.has_wechat_connected());

        state.update_ui(
            &json!({"method":"setStatus","statusKey":"wechat","statusText":"[微信 ⏳ 扫码]"}),
        );
        assert!(state.has_active_channel());
        assert!(state.has_wechat_active());
        assert!(!state.has_wechat_connected());

        state.update_ui(
            &json!({"method":"setStatus","statusKey":"wechat","statusText":"[微信 ⏸️]"}),
        );
        assert!(!state.has_active_channel());
        assert!(!state.has_wechat_active());
        assert!(!state.has_wechat_connected());
    }

    #[test]
    fn clearing_an_identical_message_only_restores_its_original_draft() {
        let mut state = Runtime::default();
        state.track("1", 1, "same".into(), false);
        state.update_queue(&json!({"steering":["same"]}));
        state.update_queue(&json!({"steering":[]}));
        state.track("2", 5, "same".into(), false);
        state.track("3", 6, "@附件".into(), true);
        state.track("4", 7, "handled".into(), true);
        state.resolve_prompt(&json!({"id":"4","data":{"disposition":"handled"}}));
        state.update_queue(&json!({"steering":["same"],"followUp":["expanded"]}));
        state.start_clear("req");
        for row in state.row_indices() {
            *row += 10;
        }
        state.update_queue(&json!({"steering":[],"followUp":[]}));
        assert!(state.take_cleared(&json!({"id":"other"})).is_none());
        let (count,removed)=state.take_cleared(&json!({"id":"req","success":true,"data":{"steering":["same"],"followUp":["expanded"]}})).unwrap();
        assert_eq!(count, 2);
        assert_eq!(removed[0].row, 15);
        assert_eq!(removed[1].row, 16);
        assert_eq!(removed[1].original.content.as_ref(), "@附件");
        assert!(!state.clearing());
    }

    #[test]
    fn steering_precedes_identical_follow_ups_and_clearing_does_not_deliver() {
        let mut state = Runtime::default();
        state.track("f1", 2, "same".into(), true);
        state.track("f2", 3, "same".into(), true);
        state.track("s", 4, "extra".into(), false);
        state.update_queue(&json!({"steering":["extra"],"followUp":["same","same"]}));
        assert_eq!(state.next_delivered(), None);
        state.update_queue(&json!({"steering":[],"followUp":["same","same"]}));
        assert_eq!(state.next_delivered(), Some(4));
        state.update_queue(&json!({"steering":[],"followUp":["same"]}));
        assert_eq!(state.next_delivered(), Some(2));
        state.start_clear("clear");
        state.update_queue(&json!({"steering":[],"followUp":[]}));
        assert_eq!(state.next_delivered(), None);
    }

    #[test]
    fn snapshots_replace_queue_and_cancel_targets_only_the_active_operation() {
        let mut state = Runtime::default();
        state.update_queue(&json!({"steering":["one"],"followUp":["two","three"]}));
        assert_eq!(state.pending(), 3);
        state.update_queue(&json!({"steering":[],"followUp":[]}));
        assert_eq!(state.pending(), 0);
        assert_eq!(state.abort_command(), "abort");
        state.retrying = true;
        assert_eq!(state.abort_command(), "abort_retry");
        state.bash = Some(("id".into(), 1));
        assert_eq!(state.abort_command(), "abort_bash");
    }
}
