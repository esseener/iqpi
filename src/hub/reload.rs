//! [INPUT]: 启动配置、窗口内重载确认和各会话的即时状态。
//! [OUTPUT]: 按启动配置探测一次 Pi。批量重载保留临时会话与终端独占会话，并跳过微信专用标签。
//! [POS]: 执行前复核会话与配置。只有明确授权才能打断任务。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::{App, Context, Entity, EntityId, Window};
use serde_json::Value;

use super::{HubView, InstallationState, ReloadAllSessions, ReloadSessions};
use crate::chat::ChatView;
use crate::pi::{self, Installation};
use crate::plugins::PluginReply;
use crate::settings::Settings;
use crate::setups::SetupKey;
use crate::ui::prelude::*;

#[derive(Default)]
struct Batch {
    projects: HashSet<PathBuf>,
    // 只有弹窗确认时已在忙的会话才能被强制重载。
    targets: HashMap<EntityId, bool>,
}

#[derive(Default)]
pub(super) struct Outcome {
    pub reloaded: usize,
    pub skipped: usize,
}

impl HubView {
    /// `sessions.reload`: a fresh pi for one session, like ⌘⇧R does for all.
    pub(super) fn reload_session_for_plugin(
        &mut self,
        chat: Entity<ChatView>,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let force = params["force"].as_bool() == Some(true);
        let project = chat.read(cx).workspace().to_path_buf();
        if chat.read(cx).is_weixin_bridge_tab() {
            reply.finish(
                &self.plugins,
                Err("cannot reload a read-only external WeChat bridge session".into()),
                cx,
            );
            return;
        }
        if self.pi_updating.is_some() || self.reloading.contains(&project) {
            reply.finish(
                &self.plugins,
                Err("pi is already updating or reloading".into()),
                cx,
            );
            return;
        }
        if chat.read(cx).handing_off() {
            reply.finish(
                &self.plugins,
                Err("session is reconnecting or active in a native terminal".into()),
                cx,
            );
            return;
        }
        if !force && !chat.read(cx).can_reload_after_update() {
            let error = "pi is working in this session; stop it first or pass force".to_string();
            reply.finish(&self.plugins, Err(error), cx);
            return;
        }
        let key = self.setup_key(&project, cx);
        let launch = Settings::get(cx).launch(&key);
        self.reloading.insert(project.clone());
        let check = cx.background_spawn(async move {
            let result = pi::check_installation(&launch);
            (launch, result)
        });
        cx.spawn(async move |this, cx| {
            let (launch, result) = check.await;
            this.update(cx, |this, cx| {
                this.reloading.remove(&project);
                cx.notify();
                let same_session = this.workspaces.iter().any(|entry| {
                    entry.path == project && entry.chats.iter().any(|open| open.view == chat)
                });
                if !same_session
                    || this.pi_updating.is_some()
                    || this.setup_key(&project, cx) != key
                    || Settings::get(cx).launch(&key) != launch
                    || chat.read(cx).handing_off()
                    || (!force && !chat.read(cx).can_reload_after_update())
                {
                    reply.finish(
                        &this.plugins,
                        Err("session changed or became busy during reload".into()),
                        cx,
                    );
                    return;
                }
                let installation = match result {
                    Ok(installation) => installation,
                    Err(error) => {
                        let message = error.to_string();
                        this.set_installation(&key, InstallationState::Failed(error), cx);
                        reply.finish(&this.plugins, Err(message), cx);
                        return;
                    }
                };
                this.set_installation(&key, InstallationState::Ready(installation.clone()), cx);
                chat.update(cx, |chat, cx| chat.restart(installation, cx));
                let info = this.session_info(&chat, cx);
                reply.finish(&this.plugins, Ok(info), cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn reload_sessions(
        &mut self,
        _: &ReloadSessions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(project) = self.viewed_project(cx) {
            self.reload_project_sessions(Some(project), window, cx);
        }
    }

    pub(super) fn reload_all_sessions(
        &mut self,
        _: &ReloadAllSessions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reload_project_sessions(None, window, cx);
    }

    pub(super) fn projects_on(&self, key: &SetupKey, cx: &App) -> Vec<PathBuf> {
        self.workspaces
            .iter()
            .filter(|entry| self.setup_key(&entry.path, cx) == *key)
            .map(|entry| entry.path.clone())
            .collect()
    }

    fn batches(&self, projects: &[PathBuf], manual: bool, cx: &App) -> HashMap<SetupKey, Batch> {
        let mut grouped: HashMap<SetupKey, Batch> = HashMap::new();
        for entry in &self.workspaces {
            if entry.chats.is_empty() || !projects.contains(&entry.path) {
                continue;
            }
            let mut targets = HashMap::new();
            for chat in &entry.chats {
                if chat.view.read(cx).is_weixin_bridge_tab() {
                    continue;
                }
                targets.insert(
                    chat.view.entity_id(),
                    manual && !chat.view.read(cx).can_reload_after_update(),
                );
            }
            if targets.is_empty() {
                continue;
            }
            let batch = grouped.entry(self.setup_key(&entry.path, cx)).or_default();
            batch.projects.insert(entry.path.clone());
            batch.targets.extend(targets);
        }
        grouped
    }

    pub(super) fn reload_project_sessions(
        &mut self,
        project: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let projects: Vec<_> = self
            .workspaces
            .iter()
            .filter(|entry| project.as_ref().is_none_or(|p| p == &entry.path))
            .map(|entry| entry.path.clone())
            .collect();
        if projects.iter().any(|path| self.reloading.contains(path)) || self.pi_updating.is_some() {
            return;
        }
        let batches = self.batches(&projects, true, cx);
        if batches.is_empty() {
            return;
        }
        let running = batches
            .values()
            .flat_map(|batch| batch.targets.values())
            .filter(|busy| **busy)
            .count();
        if running == 0 {
            self.check_and_reload(batches, true, cx);
            return;
        }
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &t!("hub-reload-question", count = running),
            Some(&t!("hub-restart-about")),
            &crate::ui::prompt::confirm_actions(t!("hub-reload")),
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await.ok() == Some(0) {
                this.update(cx, |this, cx| this.check_and_reload(batches, true, cx))
                    .ok();
            }
        })
        .detach();
    }

    pub(super) fn restart_projects(
        &mut self,
        projects: Vec<PathBuf>,
        announce: bool,
        cx: &mut Context<Self>,
    ) {
        self.check_and_reload(self.batches(&projects, false, cx), announce, cx);
    }

    fn check_and_reload(
        &mut self,
        batches: HashMap<SetupKey, Batch>,
        announce: bool,
        cx: &mut Context<Self>,
    ) {
        for (key, batch) in batches {
            self.reloading.extend(batch.projects.iter().cloned());
            let launch = Settings::get(cx).launch(&key);
            let check = cx.background_spawn(async move {
                let result = pi::check_installation(&launch);
                (launch, result)
            });
            cx.spawn(async move |this, cx| {
                let (launch, result) = check.await;
                this.update(cx, |this, cx| {
                    for project in &batch.projects {
                        this.reloading.remove(project);
                    }
                    cx.notify();
                    if !this.setups.contains_key(&key) || Settings::get(cx).launch(&key) != launch {
                        return;
                    }
                    match result {
                        Ok(installation) => {
                            this.set_installation(
                                &key,
                                InstallationState::Ready(installation.clone()),
                                cx,
                            );
                            let outcome =
                                this.reload_matching(&key, &installation, Some(&batch), cx);
                            if announce && outcome.skipped > 0 {
                                this.notice = Some((
                                    t!("hub-reload-skipped", count = outcome.skipped),
                                    Color::Warning,
                                ));
                            } else if announce && outcome.reloaded > 0 {
                                this.notice = Some((
                                    t!("hub-reloaded", count = outcome.reloaded),
                                    Color::Default,
                                ));
                            }
                            this.check_pi_updates(&key, cx);
                        }
                        Err(error) => {
                            this.notice = Some((error.to_string(), Color::Warning));
                            this.set_installation(&key, InstallationState::Failed(error), cx);
                        }
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    pub(super) fn reload_idle(
        &self,
        key: &SetupKey,
        installation: &Installation,
        cx: &mut Context<Self>,
    ) -> Outcome {
        self.reload_matching(key, installation, None, cx)
    }

    fn reload_matching(
        &self,
        key: &SetupKey,
        installation: &Installation,
        batch: Option<&Batch>,
        cx: &mut Context<Self>,
    ) -> Outcome {
        let mut result = Outcome::default();
        for entry in &self.workspaces {
            if self.setup_key(&entry.path, cx) != *key {
                continue;
            }
            for chat in &entry.chats {
                if chat.view.read(cx).is_weixin_bridge_tab() {
                    continue;
                }
                let confirmed = if let Some(batch) = batch {
                    let Some(confirmed) = batch.targets.get(&chat.view.entity_id()) else {
                        continue;
                    };
                    *confirmed
                } else {
                    false
                };
                if chat.view.read(cx).handing_off()
                    || (batch.is_none() && !chat.view.read(cx).allows_automatic_reload())
                    || (!confirmed && !chat.view.read(cx).can_reload_after_update())
                {
                    result.skipped += 1;
                    continue;
                }
                chat.view
                    .update(cx, |view, cx| view.restart(installation.clone(), cx));
                result.reloaded += 1;
            }
        }
        result
    }
}
