//! [INPUT]: HubView 的窗口可见性、工作区列表、设置页状态、聊天镜像标签与用户输入/选模/思考/新对话/停止事件。
//! [OUTPUT]: 自适应后台探测与实时状态轮询、活跃 JSONL 增量解析、微信专用标签打开/聚焦、守护进程启停、127.0.0.1 直连收发、选模/切思考档/重置新对话与中止。
//! [POS]: 微信专用标签由 HubView 协调生命周期；聊天与控制始终直连本地 IPC，不停止守护进程也不启动本地 Pi 子进程。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::time::Duration;

use super::*;
use crate::settings::WechatBridgeMode;
use crate::weixin_bridge::local_api::{self, LocalApiStatus};
use crate::weixin_bridge::{
    BridgeAction, BridgeProbe, BridgeState, ParsedMirrorSession, SessionFingerprint,
};

const POLL_HIDDEN: Duration = Duration::from_secs(5);
const POLL_ACTIVE_MIRROR_BUSY: Duration = Duration::from_millis(450);
const POLL_ACTIVE_MIRROR: Duration = Duration::from_millis(1500);
const POLL_MIRROR_OR_SETTINGS: Duration = Duration::from_secs(4);
const POLL_IDLE: Duration = Duration::from_secs(8);
const ACTION_TIMEOUT: Duration = Duration::from_secs(15);

fn same_workspace(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    if cfg!(target_os = "windows")
        && left
            .to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .eq_ignore_ascii_case(
                right
                    .to_string_lossy()
                    .replace('/', "\\")
                    .trim_end_matches('\\'),
            )
    {
        return true;
    }
    matches!(
        (
            crate::platform::canonical(left),
            crate::platform::canonical(right)
        ),
        (Ok(left), Ok(right)) if left == right
    )
}

fn fetch_probe_and_status(
    visible: bool,
    mirror_open: bool,
) -> (BridgeProbe, Option<LocalApiStatus>) {
    let probe = crate::weixin_bridge::probe();
    let status = if visible && mirror_open {
        probe
            .local_api
            .as_ref()
            .and_then(|endpoint| local_api::fetch_status(endpoint).ok())
    } else {
        None
    };
    (probe, status)
}

impl HubView {
    pub(super) fn start_weixin_bridge_monitor(&mut self, cx: &mut Context<Self>) {
        self._weixin_bridge_poll_task = cx.spawn(async move |this, cx| {
            let mut initial = true;
            loop {
                if !initial && !platform::main_window_visible() {
                    cx.background_executor().timer(POLL_HIDDEN).await;
                    continue;
                }
                let visible = platform::main_window_visible();
                let (active_mirror, open_mirror) = this
                    .update(cx, |this, cx| {
                        let active = this
                            .active_chat
                            .as_ref()
                            .is_some_and(|chat| chat.read(cx).is_weixin_bridge_tab());
                        let open = this
                            .open_chats()
                            .iter()
                            .any(|chat| chat.read(cx).is_weixin_bridge_tab());
                        (active, open)
                    })
                    .unwrap_or((false, false));
                let (probe, status) = cx
                    .background_spawn(async move {
                        fetch_probe_and_status(visible, active_mirror || open_mirror)
                    })
                    .await;
                let ok = this
                    .update(cx, |this, cx| {
                        this.apply_weixin_bridge_probe(probe, initial, cx);
                        if visible && (active_mirror || open_mirror) {
                            this.apply_weixin_live_status(status, true, cx);
                        }
                    })
                    .is_ok();
                initial = false;
                if !ok {
                    break;
                }
                let delay = this
                    .update(cx, |this, cx| {
                        if let Some(active) = this
                            .active_chat
                            .as_ref()
                            .filter(|chat| chat.read(cx).is_weixin_bridge_tab())
                        {
                            if active.read(cx).weixin_is_busy() {
                                POLL_ACTIVE_MIRROR_BUSY
                            } else {
                                POLL_ACTIVE_MIRROR
                            }
                        } else if this
                            .open_chats()
                            .iter()
                            .any(|chat| chat.read(cx).is_weixin_bridge_tab())
                            || this.showing_settings()
                        {
                            POLL_MIRROR_OR_SETTINGS
                        } else {
                            POLL_IDLE
                        }
                    })
                    .unwrap_or(POLL_IDLE);
                cx.background_executor().timer(delay).await;
            }
        });
    }

    pub(super) fn refresh_weixin_bridge_now(&mut self, cx: &mut Context<Self>) {
        let visible = platform::main_window_visible();
        let mirror_open = self
            .open_chats()
            .iter()
            .any(|chat| chat.read(cx).is_weixin_bridge_tab());
        let job = cx.background_spawn(async move { fetch_probe_and_status(visible, mirror_open) });
        cx.spawn(async move |this, cx| {
            let (probe, status) = job.await;
            this.update(cx, |this, cx| {
                this.apply_weixin_bridge_probe(probe, false, cx);
                if visible && mirror_open {
                    this.apply_weixin_live_status(status, false, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn apply_weixin_bridge_probe(
        &mut self,
        probe: BridgeProbe,
        initial: bool,
        cx: &mut Context<Self>,
    ) {
        self.weixin_bridge_probe = probe.clone();
        for chat in self.open_chats() {
            if chat.read(cx).is_weixin_bridge_tab() {
                chat.update(cx, |chat, cx| chat.sync_weixin_probe(probe.clone(), cx));
            }
        }
        if initial && probe.installed {
            if Settings::get(cx).wechat_bridge_mode == WechatBridgeMode::FollowIqpi
                && probe.state == BridgeState::Stopped
                && !self.weixin_bridge_boot_started
            {
                self.weixin_bridge_boot_started = true;
                self.run_weixin_bridge_action(BridgeAction::Start, cx);
            }
            let activate =
                self.active_chat.is_none() && !self.showing_settings() && !self.search_open;
            self.open_or_focus_weixin_mirror(activate, cx);
        }
        self.ensure_mirror_session_parse(cx);
        cx.notify();
    }

    fn apply_weixin_live_status(
        &mut self,
        status: Option<LocalApiStatus>,
        allow_refresh: bool,
        cx: &mut Context<Self>,
    ) {
        let now_busy = status.as_ref().is_some_and(|status| status.busy);
        let mut finished = false;
        for chat in self.open_chats() {
            if chat.read(cx).is_weixin_bridge_tab() {
                finished |= chat.read(cx).weixin_live_busy() && !now_busy;
                chat.update(cx, |chat, cx| {
                    chat.sync_weixin_live_status(status.clone(), cx);
                });
            }
        }
        if allow_refresh && finished {
            self.refresh_weixin_bridge_now(cx);
        }
    }

    pub(super) fn send_weixin_direct_message(
        &mut self,
        chat: Entity<ChatView>,
        text: String,
        images: Vec<(String, String)>,
        sync_to_weixin: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(endpoint) = self.weixin_bridge_probe.local_api.clone() else {
            let message = t!("weixin-toast-not-ready");
            chat.update(cx, |view, cx| {
                view.finish_weixin_send(Some(message.clone()), None, cx);
            });
            crate::ui::toast::error(message, cx);
            return;
        };
        let is_reload = text.trim().eq_ignore_ascii_case("/reload");
        let job = cx.background_spawn(async move {
            local_api::send_chat(&endpoint, &text, &images, sync_to_weixin)
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(reply) => {
                        chat.update(cx, |view, cx| {
                            view.finish_weixin_send(None, reply, cx);
                            if is_reload {
                                view.invalidate_weixin_models(cx);
                            }
                        });
                    }
                    Err(error) => {
                        chat.update(cx, |view, cx| {
                            view.finish_weixin_send(Some(error.clone()), None, cx);
                        });
                        crate::ui::toast::error(t!("weixin-toast-sent-failed", error = error), cx);
                    }
                }
                this.refresh_weixin_bridge_now(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn abort_weixin_direct(&mut self, _chat: Entity<ChatView>, cx: &mut Context<Self>) {
        let Some(endpoint) = self.weixin_bridge_probe.local_api.clone() else {
            crate::ui::toast::error(t!("weixin-toast-not-ready"), cx);
            return;
        };
        let job = cx.background_spawn(async move { local_api::abort_chat(&endpoint) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(true) => crate::ui::toast::success(t!("weixin-toast-aborted"), cx),
                    Ok(false) => {}
                    Err(error) => {
                        crate::ui::toast::error(t!("weixin-toast-sent-failed", error = error), cx)
                    }
                }
                this.refresh_weixin_bridge_now(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn ensure_mirror_session_parse(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.weixin_bridge_probe.session.path.clone() else {
            return;
        };
        let Some(mirror) = self
            .open_chats()
            .into_iter()
            .find(|chat| chat.read(cx).is_weixin_bridge_tab())
        else {
            return;
        };
        if !mirror.read(cx).is_external_mirror() {
            return;
        }
        let fingerprint = self.weixin_bridge_probe.session.clone();
        if mirror
            .read(cx)
            .weixin_parsed_fingerprint()
            .is_some_and(|parsed| parsed == fingerprint)
        {
            return;
        }
        mirror.update(cx, |chat, cx| {
            chat.begin_weixin_parse(fingerprint.clone(), cx);
        });
        let parse =
            cx.background_spawn(async move { crate::weixin_bridge::parse_session_file(&path) });
        cx.spawn(async move |this, cx| {
            let result = parse.await;
            this.update(cx, |this, cx| {
                this.apply_weixin_parsed_session(fingerprint, result, cx);
            })
            .ok();
        })
        .detach();
    }

    fn apply_weixin_parsed_session(
        &mut self,
        fingerprint: SessionFingerprint,
        result: Result<ParsedMirrorSession, String>,
        cx: &mut Context<Self>,
    ) {
        if self.weixin_bridge_probe.session != fingerprint {
            return;
        }
        let Some(mirror) = self.open_chats().into_iter().find(|chat| {
            let view = chat.read(cx);
            view.is_weixin_bridge_tab() && view.is_external_mirror()
        }) else {
            return;
        };
        mirror.update(cx, |chat, cx| {
            chat.apply_weixin_session(fingerprint.clone(), result, cx);
        });
        cx.notify();
    }

    pub(super) fn open_or_focus_weixin_mirror(&mut self, activate: bool, cx: &mut Context<Self>) {
        if let Some(existing) = self
            .open_chats()
            .into_iter()
            .find(|chat| chat.read(cx).is_weixin_bridge_tab())
        {
            let probe = self.weixin_bridge_probe.clone();
            let busy = self.weixin_bridge_busy;
            let error = self.weixin_bridge_error.clone();
            existing.update(cx, |chat, cx| {
                chat.sync_weixin_probe(probe, cx);
                chat.set_weixin_action_state(busy, error, cx);
            });
            if activate {
                self.activate(existing, cx);
            } else {
                cx.notify();
            }
            self.ensure_mirror_session_parse(cx);
            return;
        }

        let Some(workspace) = self.weixin_mirror_workspace(cx) else {
            return;
        };
        let probe = self.weixin_bridge_probe.clone();
        let busy = self.weixin_bridge_busy;
        let error = self.weixin_bridge_error.clone();
        let plugins = self.plugins.clone();
        let view = cx.new(|cx| ChatView::new_weixin_mirror(workspace.clone(), probe, plugins, cx));
        view.update(cx, |chat, cx| {
            chat.set_weixin_action_state(busy, error, cx);
        });
        let subscription = cx.subscribe(&view, Self::on_chat_event);
        let Some(entry) = self.entry_mut(&workspace) else {
            return;
        };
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
            self.activate(view, cx);
        } else {
            cx.notify();
        }
        self.ensure_mirror_session_parse(cx);
    }

    fn weixin_mirror_workspace(&mut self, cx: &mut Context<Self>) -> Option<PathBuf> {
        let probe_workspace = self.weixin_bridge_probe.workspace.clone();
        if let Some(workspace) = &probe_workspace
            && let Some(entry) = self
                .workspaces
                .iter()
                .find(|entry| same_workspace(&entry.path, workspace))
        {
            return Some(entry.path.clone());
        }
        if self.workspaces.is_empty()
            && let Some(workspace) = probe_workspace.as_ref().filter(|path| path.is_dir())
        {
            let workspace = workspace.clone();
            self.add_workspace(workspace.clone(), cx);
            self.save(cx);
            return Some(workspace);
        }
        if let Some(first) = self.workspaces.first() {
            return Some(first.path.clone());
        }
        if let Some(workspace) = probe_workspace.as_ref().filter(|path| path.is_dir()) {
            let workspace = workspace.clone();
            self.add_workspace(workspace.clone(), cx);
            self.save(cx);
            return Some(workspace);
        }
        None
    }

    pub(super) fn run_weixin_bridge_action(
        &mut self,
        action: BridgeAction,
        cx: &mut Context<Self>,
    ) {
        if self.weixin_bridge_busy {
            return;
        }
        self.weixin_bridge_busy = true;
        self.weixin_bridge_error = None;
        self.sync_weixin_action_state(cx);
        cx.notify();
        let job =
            cx.background_spawn(
                async move { crate::weixin_bridge::run_action(action, ACTION_TIMEOUT) },
            );
        self._weixin_bridge_action_task = cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                this.weixin_bridge_busy = false;
                match &result {
                    Ok(_) => {
                        let message = match action {
                            BridgeAction::Start => t!("weixin-toast-started"),
                            BridgeAction::Stop => t!("weixin-toast-stopped"),
                            BridgeAction::Restart => t!("weixin-toast-restarted"),
                        };
                        if matches!(action, BridgeAction::Start | BridgeAction::Restart) {
                            for chat in this.open_chats() {
                                if chat.read(cx).is_weixin_bridge_tab() {
                                    chat.update(cx, |chat, cx| chat.invalidate_weixin_models(cx));
                                }
                            }
                        }
                        crate::ui::toast::success(message, cx);
                    }
                    Err(error) => {
                        this.weixin_bridge_error = Some(error.clone());
                        crate::ui::toast::error(t!("weixin-toast-failed", error = error), cx);
                    }
                }
                this.sync_weixin_action_state(cx);
                this.refresh_weixin_bridge_now(cx);
                cx.notify();
            })
            .ok();
        });
    }

    fn sync_weixin_action_state(&mut self, cx: &mut Context<Self>) {
        let busy = self.weixin_bridge_busy;
        let error = self.weixin_bridge_error.clone();
        for chat in self.open_chats() {
            if chat.read(cx).is_weixin_bridge_tab() {
                chat.update(cx, |chat, cx| {
                    chat.set_weixin_action_state(busy, error.clone(), cx);
                });
            }
        }
    }

    pub(super) fn on_wechat_bridge_mode_changed(
        &mut self,
        mode: WechatBridgeMode,
        cx: &mut Context<Self>,
    ) {
        self.known_wechat_bridge_mode = mode;
        if mode == WechatBridgeMode::FollowIqpi
            && self.weixin_bridge_probe.installed
            && self.weixin_bridge_probe.state == BridgeState::Stopped
        {
            self.weixin_bridge_boot_started = true;
            self.run_weixin_bridge_action(BridgeAction::Start, cx);
        }
        cx.notify();
    }

    pub(super) fn fetch_weixin_models(
        &mut self,
        chat: Entity<ChatView>,
        refresh: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(endpoint) = self.weixin_bridge_probe.local_api.clone() else {
            chat.update(cx, |view, cx| {
                view.apply_weixin_models(Err(t!("weixin-toast-not-ready")), cx);
            });
            return;
        };
        let job = cx.background_spawn(async move { local_api::fetch_models(&endpoint, refresh) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |_, cx| {
                chat.update(cx, |view, cx| view.apply_weixin_models(result, cx));
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn set_weixin_model(
        &mut self,
        chat: Entity<ChatView>,
        provider: String,
        model_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(endpoint) = self.weixin_bridge_probe.local_api.clone() else {
            let message = t!("weixin-toast-not-ready");
            chat.update(cx, |view, cx| {
                view.finish_weixin_model_switch(Err(message.clone()), cx);
            });
            crate::ui::toast::error(message, cx);
            return;
        };
        let job = cx
            .background_spawn(async move { local_api::set_model(&endpoint, &provider, &model_id) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                match &result {
                    Ok((model, _, _)) => crate::ui::toast::success(
                        t!("weixin-toast-model-switched", model = model.clone()),
                        cx,
                    ),
                    Err(error) => crate::ui::toast::error(
                        t!("weixin-toast-failed", error = error.clone()),
                        cx,
                    ),
                }
                chat.update(cx, |view, cx| view.finish_weixin_model_switch(result, cx));
                this.refresh_weixin_bridge_now(cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn set_weixin_thinking_level(
        &mut self,
        chat: Entity<ChatView>,
        level: String,
        cx: &mut Context<Self>,
    ) {
        let Some(endpoint) = self.weixin_bridge_probe.local_api.clone() else {
            let message = t!("weixin-toast-not-ready");
            chat.update(cx, |view, cx| {
                view.finish_weixin_thinking_switch(Err(message.clone()), cx);
            });
            crate::ui::toast::error(message, cx);
            return;
        };
        let job =
            cx.background_spawn(async move { local_api::set_thinking_level(&endpoint, &level) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                match &result {
                    Ok((next, _)) => {
                        let name = next
                            .as_deref()
                            .map(crate::pi::thinking_level_name)
                            .unwrap_or_default();
                        if !name.is_empty() {
                            crate::ui::toast::success(
                                t!("weixin-toast-thinking-switched", level = name),
                                cx,
                            );
                        }
                    }
                    Err(error) => crate::ui::toast::error(
                        t!("weixin-toast-failed", error = error.clone()),
                        cx,
                    ),
                }
                chat.update(cx, |view, cx| {
                    view.finish_weixin_thinking_switch(result, cx)
                });
                this.refresh_weixin_bridge_now(cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn reset_weixin_new_session(
        &mut self,
        chat: Entity<ChatView>,
        cx: &mut Context<Self>,
    ) {
        let Some(endpoint) = self.weixin_bridge_probe.local_api.clone() else {
            crate::ui::toast::error(t!("weixin-toast-not-ready"), cx);
            return;
        };
        self.weixin_bridge_busy = true;
        chat.update(cx, |view, cx| view.set_weixin_action_state(true, None, cx));
        let job = cx.background_spawn(async move { local_api::reset_new_session(&endpoint) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                this.weixin_bridge_busy = false;
                match &result {
                    Ok(()) => crate::ui::toast::success(t!("weixin-toast-new-session"), cx),
                    Err(error) => crate::ui::toast::error(
                        t!("weixin-toast-failed", error = error.clone()),
                        cx,
                    ),
                }
                chat.update(cx, |view, cx| view.finish_weixin_new_session(result, cx));
                this.refresh_weixin_bridge_now(cx);
            })
            .ok();
        })
        .detach();
    }
}
