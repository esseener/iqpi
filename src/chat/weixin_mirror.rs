//! [INPUT]: `pi-weixin-bridge` 探测结果与 `local-api.json` 端点、解析后的活跃镜像会话、实时状态、输入栏与窗口主题。
//! [OUTPUT]: 保存直连状态/Markdown 流式与实时阶段小结缓存/发送态/完整 `Draft` 草稿/指令回执/待确认图文/同步时间/错误，绘制直连磨砂输入栏，并处理收发收尾、状态同步与占位符刷新（实况气泡、回执条、只读底栏与空状态由 `weixin_mirror_render` 协同绘制）。
//! [POS]: 微信专用标签始终不启动 Pi 子进程；守护进程可用本地 IPC 时由同一输入栏直接经 127.0.0.1 收发，后台生命周期由 HubView 协调。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use crate::weixin_bridge::local_api::LocalApiStatus;
use crate::weixin_bridge::{BridgeAction, BridgeProbe, ParsedMirrorSession, SessionFingerprint};

pub(super) struct WeixinMirrorState {
    pub(super) probe: BridgeProbe,
    pub(super) action_busy: bool,
    pub(super) error: Option<String>,
    pub(super) command_notice: Option<String>,
    pub(super) synced_at: Option<i64>,
    pub(super) session_id: Option<String>,
    pub(super) session_name: Option<String>,
    pub(super) model_label: Option<String>,
    /// Fingerprint of the session currently loaded (or being parsed).
    pub(super) parsed_fingerprint: SessionFingerprint,
    /// Session file of the last replay; a change rebuilds expanded disclosures.
    pub(super) replayed_session_file: Option<PathBuf>,
    /// True when the active session file exceeded the 64 MiB read limit.
    pub(super) truncated: bool,
    pub(super) live_status: Option<LocalApiStatus>,
    pub(super) sending: bool,
    pub(super) send_started_at: Option<i64>,
    pub(super) pending_user_draft: Option<text_input::Draft>,
    pub(super) pending_user_text: Option<String>,
    pub(super) pending_user_images: Vec<Picture>,
    pub(super) pending_row_baseline: usize,
    pub(super) cached_streaming_text: String,
    pub(super) cached_streaming_nodes: std::rc::Rc<[markdown::Node]>,
    pub(super) cached_live_milestones: Vec<(String, std::rc::Rc<[markdown::Node]>)>,
    pub(super) live_details_open: bool,
    pub(super) live_milestone_expanded: HashSet<usize>,
}

impl WeixinMirrorState {
    pub(super) fn new(probe: BridgeProbe) -> Self {
        let model_label = probe.model.clone();
        Self {
            probe,
            action_busy: false,
            error: None,
            command_notice: None,
            synced_at: None,
            session_id: None,
            session_name: None,
            model_label,
            parsed_fingerprint: SessionFingerprint::default(),
            replayed_session_file: None,
            truncated: false,
            live_status: None,
            sending: false,
            send_started_at: None,
            pending_user_draft: None,
            pending_user_text: None,
            pending_user_images: Vec::new(),
            pending_row_baseline: 0,
            cached_streaming_text: String::new(),
            cached_streaming_nodes: std::rc::Rc::from([]),
            cached_live_milestones: Vec::new(),
            live_details_open: false,
            live_milestone_expanded: HashSet::new(),
        }
    }
}

pub(super) fn format_synced_time(ms: i64) -> String {
    let time = crate::platform::local_time(ms);
    format!("{:02}:{:02}", time.hour, time.minute)
}

fn format_diagnostic_time(ms: i64) -> String {
    let time = crate::platform::local_time(ms);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        time.year, time.month, time.day, time.hour, time.minute, time.second
    )
}

fn resolve_model_ref(raw: &str, catalog: &[ModelInfo]) -> Option<ModelInfo> {
    let trimmed = raw.trim();
    let (provider, id) = trimmed.split_once('/')?;
    if provider.is_empty() || id.is_empty() {
        return None;
    }
    if let Some(found) = catalog
        .iter()
        .find(|entry| entry.provider.as_ref() == provider && entry.id.as_ref() == id)
    {
        return Some(found.clone());
    }
    ModelInfo::from_value(&json!({
        "provider": provider,
        "id": id,
        "name": id,
    }))
}

impl ChatView {
    pub fn is_weixin_bridge_tab(&self) -> bool {
        self.weixin_mirror.is_some()
    }

    pub fn weixin_can_send(&self) -> bool {
        self.weixin_mirror
            .as_ref()
            .is_some_and(|mirror| mirror.probe.local_api.is_some())
    }

    pub fn weixin_is_busy(&self) -> bool {
        self.weixin_mirror.as_ref().is_some_and(|mirror| {
            mirror.sending
                || mirror
                    .live_status
                    .as_ref()
                    .is_some_and(|status| status.busy)
        })
    }

    pub fn weixin_live_busy(&self) -> bool {
        self.weixin_mirror
            .as_ref()
            .and_then(|mirror| mirror.live_status.as_ref())
            .is_some_and(|status| status.busy)
    }

    pub(crate) fn sync_weixin_live_status(
        &mut self,
        status: Option<LocalApiStatus>,
        cx: &mut Context<Self>,
    ) {
        let Some(mirror) = &mut self.weixin_mirror else {
            return;
        };
        let busy = status.as_ref().is_some_and(|status| status.busy);
        if busy {
            let next_text = status
                .as_ref()
                .map(|status| status.streaming_text.as_str())
                .unwrap_or_default();
            if next_text != mirror.cached_streaming_text {
                mirror.cached_streaming_text = next_text.to_string();
                mirror.cached_streaming_nodes = if next_text.trim().is_empty() {
                    std::rc::Rc::from([])
                } else {
                    markdown::parse(next_text).into()
                };
            }
            if let Some(status) = &status {
                let matches_cache = mirror.cached_live_milestones.len() == status.milestones.len()
                    && mirror
                        .cached_live_milestones
                        .iter()
                        .zip(&status.milestones)
                        .all(|((cached_text, _), next)| cached_text == &next.text);
                if !matches_cache {
                    let previous = std::mem::take(&mut mirror.cached_live_milestones);
                    mirror.cached_live_milestones = status
                        .milestones
                        .iter()
                        .enumerate()
                        .map(|(i, m)| {
                            if let Some((old_text, old_nodes)) = previous.get(i)
                                && old_text == &m.text
                            {
                                (m.text.clone(), old_nodes.clone())
                            } else {
                                (m.text.clone(), markdown::parse(&m.text).into())
                            }
                        })
                        .collect();
                }
            }
        } else {
            mirror.cached_streaming_text.clear();
            mirror.cached_streaming_nodes = std::rc::Rc::from([]);
            mirror.cached_live_milestones.clear();
        }
        mirror.live_status = status;
        if !mirror.sending && !busy {
            mirror.pending_user_text = None;
            mirror.pending_user_images.clear();
            mirror.send_started_at = None;
            mirror.live_details_open = false;
            mirror.live_milestone_expanded.clear();
        }
        self.sync_weixin_model_state();
        cx.notify();
    }

    pub(super) fn sync_weixin_model_state(&mut self) {
        let Some(mirror) = &self.weixin_mirror else {
            return;
        };
        let active_ref = mirror
            .live_status
            .as_ref()
            .and_then(|status| status.model.as_deref())
            .or(mirror.model_label.as_deref())
            .or(mirror.probe.model.as_deref())
            .map(str::to_string);
        if let Some(raw) = active_ref
            && !self.switching_model
            && let Some(resolved) = resolve_model_ref(&raw, self.available_models.entries())
        {
            self.model = Some(resolved);
        }
        if let Some(status) = &mirror.live_status {
            if status.thinking_level.is_some() {
                self.thinking_level = status.thinking_level.clone();
            }
            if !status.thinking_levels.is_empty() {
                self.thinking_levels = status
                    .thinking_levels
                    .iter()
                    .cloned()
                    .map(SharedString::from)
                    .collect();
            }
        }
    }

    pub(crate) fn invalidate_weixin_models(&mut self, cx: &mut Context<Self>) {
        if !self.available_models.loading() {
            self.available_models = Catalog::Idle;
            cx.notify();
        }
    }

    pub(crate) fn apply_weixin_models(
        &mut self,
        result: Result<Vec<Value>, String>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(entries) => {
                if !self.available_models.set_entries(&entries) {
                    cx.notify();
                    return;
                }
                self.sync_weixin_model_state();
                let index = self.current_model_index(cx).unwrap_or(0);
                if let Some(picker) = &mut self.model_picker {
                    picker.highlighted = index;
                    picker.scroll_to_highlight.set(true);
                }
            }
            Err(error) => {
                self.available_models = Catalog::Failed;
                if self.model_picker.is_some()
                    && let Some(mirror) = &mut self.weixin_mirror
                {
                    mirror.error = Some(error);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn finish_weixin_model_switch(
        &mut self,
        result: Result<(String, Option<String>, Vec<String>), String>,
        cx: &mut Context<Self>,
    ) {
        self.switching_model = false;
        match result {
            Ok((model_ref, level, levels)) => {
                if let Some(mirror) = &mut self.weixin_mirror {
                    mirror.model_label = Some(model_ref.clone());
                    mirror.error = None;
                }
                if let Some(resolved) =
                    resolve_model_ref(&model_ref, self.available_models.entries())
                {
                    self.model = Some(resolved);
                }
                if level.is_some() {
                    self.thinking_level = level;
                }
                if !levels.is_empty() {
                    self.thinking_levels = levels.into_iter().map(SharedString::from).collect();
                }
            }
            Err(error) => {
                if let Some(mirror) = &mut self.weixin_mirror {
                    mirror.error = Some(error);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn finish_weixin_thinking_switch(
        &mut self,
        result: Result<(Option<String>, Vec<String>), String>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok((level, levels)) => {
                if let Some(mirror) = &mut self.weixin_mirror {
                    mirror.error = None;
                }
                if level.is_some() {
                    self.thinking_level = level;
                }
                if !levels.is_empty() {
                    self.thinking_levels = levels.into_iter().map(SharedString::from).collect();
                }
            }
            Err(error) => {
                if let Some(mirror) = &mut self.weixin_mirror {
                    mirror.error = Some(error);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn finish_weixin_new_session(
        &mut self,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        let Some(mirror) = &mut self.weixin_mirror else {
            return;
        };
        mirror.action_busy = false;
        match result {
            Ok(()) => {
                mirror.error = None;
                mirror.command_notice = None;
                mirror.pending_user_text = None;
                mirror.pending_user_images.clear();
                mirror.pending_row_baseline = 0;
                mirror.send_started_at = None;
                mirror.parsed_fingerprint = SessionFingerprint::default();
                mirror.replayed_session_file = None;
                self.rows.clear();
                self.markdown_cache.clear();
                self.first_user_title = None;
                self.session_name = None;
                self.reset_timeline(true);
                cx.emit(ChatEvent::Changed);
            }
            Err(error) => {
                mirror.error = Some(error);
            }
        }
        cx.notify();
    }

    pub(crate) fn finish_weixin_send(
        &mut self,
        error: Option<String>,
        command_reply: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let (draft, restore_error) = {
            let Some(mirror) = &mut self.weixin_mirror else {
                return;
            };
            mirror.sending = false;
            let draft = mirror.pending_user_draft.take();
            let mut restore_error = false;
            if let Some(error) = error {
                mirror.pending_user_text = None;
                mirror.pending_user_images.clear();
                mirror.send_started_at = None;
                mirror.error = Some(error);
                restore_error = true;
            } else if let Some(reply) = command_reply {
                mirror.pending_user_text = None;
                mirror.pending_user_images.clear();
                mirror.send_started_at = None;
                mirror.error = None;
                mirror.command_notice = Some(reply);
            }
            (draft, restore_error)
        };
        if restore_error
            && self.composer.read(cx).draft().is_empty()
            && let Some(draft) = draft
        {
            self.composer
                .update(cx, |input, cx| input.restore_draft(draft, cx));
        }
        self.refresh_placeholder(cx);
        cx.notify();
    }

    /// Plain-text diagnostics shown when clicking the mirror's title-bar badge.
    pub(crate) fn weixin_mirror_diagnostic_text(&self) -> String {
        let Some(mirror) = &self.weixin_mirror else {
            return String::new();
        };
        let probe = &mirror.probe;
        let mut lines = vec![format!(
            "{}: {}",
            t!("weixin-mirror-title"),
            crate::weixin_bridge::status_label(probe)
        )];
        if let Some(endpoint) = &probe.local_api {
            lines.push(format!("local link: {}:{}", endpoint.host, endpoint.port));
        }
        if let Some(pid) = probe.pid {
            lines.push(format!("PID: {pid}"));
        }
        if let Some(workspace) = &probe.workspace {
            lines.push(format!("workspace: {}", workspace.display()));
        }
        if let Some(model) = mirror.model_label.clone().or_else(|| probe.model.clone()) {
            lines.push(format!("model: {model}"));
        }
        if let Some(path) = probe.session.path.as_ref().or(self.session_file.as_ref()) {
            lines.push(format!("session: {}", path.display()));
        }
        if let Some(log) = &probe.log_path {
            lines.push(format!("log: {}", log.display()));
        }
        if let Some(at) = mirror.synced_at {
            lines.push(t!(
                "weixin-mirror-synced-at",
                time = format_diagnostic_time(at)
            ));
        }
        if mirror.truncated {
            lines.push(t!("weixin-mirror-truncated"));
        }
        if let Some(error) = &mirror.error {
            lines.push(format!("error: {error}"));
        }
        lines.join("\n")
    }

    pub(crate) fn weixin_parsed_fingerprint(&self) -> Option<SessionFingerprint> {
        self.weixin_mirror
            .as_ref()
            .map(|mirror| mirror.parsed_fingerprint.clone())
    }

    pub(crate) fn begin_weixin_parse(
        &mut self,
        fingerprint: SessionFingerprint,
        cx: &mut Context<Self>,
    ) {
        if let Some(mirror) = &mut self.weixin_mirror {
            mirror.parsed_fingerprint = fingerprint;
            cx.notify();
        }
    }

    pub(crate) fn sync_weixin_probe(&mut self, probe: BridgeProbe, cx: &mut Context<Self>) {
        let external = self.is_external_mirror();
        if let Some(mirror) = &mut self.weixin_mirror
            && mirror.probe != probe
        {
            let local_ready_changed = mirror.probe.local_api.is_some() != probe.local_api.is_some();
            mirror.probe = probe;
            if mirror.probe.local_api.is_none() {
                mirror.live_status = None;
            }
            if external {
                self.session_file = mirror.probe.session.path.clone();
            }
            if local_ready_changed {
                self.refresh_placeholder(cx);
            }
            self.sync_weixin_model_state();
            if self.weixin_can_send() && matches!(self.available_models, Catalog::Idle) {
                self.request_weixin_models(false, cx);
            }
            cx.notify();
        }
    }

    pub(crate) fn set_weixin_action_state(
        &mut self,
        busy: bool,
        error: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if let Some(mirror) = &mut self.weixin_mirror
            && (mirror.action_busy != busy || mirror.error != error)
        {
            mirror.action_busy = busy;
            mirror.error = error;
            cx.notify();
        }
    }

    pub(crate) fn apply_weixin_session(
        &mut self,
        fingerprint: SessionFingerprint,
        result: Result<ParsedMirrorSession, String>,
        cx: &mut Context<Self>,
    ) {
        let Some(mirror) = &mut self.weixin_mirror else {
            return;
        };
        mirror.parsed_fingerprint = fingerprint;
        match result {
            Ok(parsed) => {
                mirror.truncated = parsed.truncated;
                self.session_id = parsed.session_id.clone();
                self.session_name = parsed.session_name.clone();
                mirror.session_id = parsed.session_id;
                mirror.session_name = parsed.session_name;
                mirror.model_label = parsed.model_label.or_else(|| mirror.probe.model.clone());
                mirror.synced_at = Some(now_ms());
                mirror.error = None;
                self.sync_weixin_model_state();
                self.replay_mirror_messages(&parsed.messages, cx);
                cx.emit(ChatEvent::Changed);
                cx.notify();
            }
            Err(error) => {
                mirror.error = Some(error);
                cx.notify();
            }
        }
    }

    pub(super) fn render_weixin_mirror_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(mirror) = &self.weixin_mirror else {
            return div().into_any_element();
        };
        if mirror.probe.local_api.is_some() {
            self.render_weixin_live_composer(window, cx)
        } else {
            self.render_weixin_readonly_bar(cx)
        }
    }

    fn render_weixin_live_composer(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let Some(mirror) = &self.weixin_mirror else {
            return div().into_any_element();
        };
        let probe = &mirror.probe;
        let can_send = self.weixin_can_send();
        let sending = mirror.sending;
        let busy = self.weixin_is_busy();
        let action_busy = mirror.action_busy;
        let synced = mirror
            .synced_at
            .map(|at| t!("weixin-mirror-synced-at", time = format_synced_time(at)));
        let error = mirror.error.clone();
        let truncated = mirror.truncated;
        let log_path = probe.log_path.clone();
        let sync = crate::settings::Settings::get(cx).wechat_sync_pc_to_phone;

        let composer_focus = self.composer.read(cx).focus_handle(cx);
        let attach = IconButton::new("weixin-attach-files", IconName::Plus)
            .circular()
            .icon_size(IconSize::Medium)
            .size(ButtonSize::Medium)
            .disabled(!can_send || sending || self.attaching)
            .loading(self.attaching)
            .tooltip(Tooltip::text(t!("chat-add-files")))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.composer.read(cx).focus_handle(cx));
                this.pick_files(cx);
            }));
        let send_or_stop: AnyElement = if busy {
            IconButton::new("weixin-stop", IconName::Stop)
                .circular()
                .style(ButtonStyle::Tinted(TintColor::Error))
                .icon_size(IconSize::Medium)
                .size(ButtonSize::Large)
                .tooltip(Tooltip::with_keys(t!("chat-stop"), "Esc"))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(ChatEvent::WeixinAbort)))
                .into_any_element()
        } else {
            IconButton::new("weixin-send", IconName::ArrowUp)
                .circular()
                .icon_size(IconSize::Medium)
                .style(ButtonStyle::Send)
                .size(ButtonSize::Large)
                .disabled(!self.can_submit(cx))
                .tooltip(Tooltip::with_keys(t!("chat-send"), "Enter"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.submit(&Submit, window, cx);
                }))
                .into_any_element()
        };

        let left = h_flex()
            .flex_1()
            .min_w(px(0.))
            .gap(px(8.))
            .child(Indicator::dot(Color::Success))
            .child(
                Label::new(t!("weixin-direct-connected"))
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
                    .truncate(),
            )
            .when_some(synced, |row, synced| {
                row.child(
                    Label::new(synced)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder)
                        .truncate(),
                )
            })
            .when_some(error, |row, error| {
                row.child(
                    Label::new(error)
                        .size(LabelSize::XSmall)
                        .color(Color::Error)
                        .truncate(),
                )
            })
            .when(truncated, |row| {
                row.child(
                    Label::new(t!("weixin-mirror-truncated"))
                        .size(LabelSize::XSmall)
                        .color(Color::Warning)
                        .truncate(),
                )
            });

        let toggle_label = if sync {
            t!("weixin-sync-phone-on")
        } else {
            t!("weixin-sync-phone-off")
        };
        let mut right = h_flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .child(
                Button::new("weixin-new-session", t!("weixin-action-new-session"))
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(busy || action_busy)
                    .tooltip(Tooltip::text(t!("weixin-action-new-session-tip")))
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.emit(ChatEvent::WeixinNewSession);
                    })),
            )
            .child(
                Button::new("weixin-sync-toggle", toggle_label)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .toggle_state(sync)
                    .tooltip(Tooltip::text(t!("weixin-sync-phone-tip")))
                    .on_click(cx.listener(|_, _, _, cx| {
                        let next = !crate::settings::Settings::get(cx).wechat_sync_pc_to_phone;
                        crate::settings::set(cx, "wechat_sync_pc_to_phone", json!(next));
                    })),
            )
            .child(
                Button::new("weixin-live-restart", t!("weixin-action-restart"))
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(action_busy)
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.emit(ChatEvent::WeixinAction(BridgeAction::Restart));
                    })),
            );
        if let Some(log) = log_path {
            right = right.child(
                Button::new("weixin-live-log", t!("weixin-action-log"))
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(action_busy)
                    .on_click(move |_, _, _| {
                        crate::platform::reveal_in_file_manager(&log);
                    }),
            );
        }
        let bottom = h_flex()
            .w_full()
            .min_w(px(0.))
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .pt(px(4.))
            .border_t_1()
            .border_color(colors.border_variant)
            .child(left)
            .child(right);

        let input_row = h_flex()
            .w_full()
            .gap(px(6.))
            .child(attach)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .min_h(px(28.))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.focus(&composer_focus);
                        cx.stop_propagation();
                    })
                    .child(self.composer.clone()),
            )
            .when(!self.narrow_composer, |row| {
                row.child(div().flex_none().w(px(1.)).h(px(16.)).bg(colors.border))
            })
            .child(self.render_model_chip(cx))
            .child(send_or_stop);

        let block = v_flex()
            .relative()
            .w_full()
            .min_w(px(0.))
            .gap(px(6.))
            .pl(px(12.))
            .pr(px(9.))
            .pt(px(8.))
            .pb(px(8.))
            .when_some(
                crate::settings::Settings::get(cx).content_max_width,
                |bar, width| bar.max_w(px(width)),
            )
            .map(|bar| colors.composer_block(bar, 22., true))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event, window, cx| {
                    this.composer
                        .update(cx, |editor, cx| editor.open_edit_menu(event, window, cx));
                }),
            )
            .on_drop(
                cx.listener(|this, paths: &gpui::ExternalPaths, window, cx| {
                    let paths = paths.paths().to_vec();
                    if this.attach_paths(paths, cx) {
                        window.focus(&this.composer.read(cx).focus_handle(cx));
                    }
                }),
            )
            .children(self.render_model_popover(window, cx))
            .children(self.render_weixin_command_notice(cx))
            .child(input_row)
            .child(bottom);

        div()
            .flex_none()
            .w_full()
            .flex()
            .justify_center()
            .px(px(if self.narrow_composer { 10. } else { 18. }))
            .pt(px(6.))
            .pb(px(12.))
            .child(block)
            .into_any_element()
    }
}
