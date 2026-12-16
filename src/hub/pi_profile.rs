//! [INPUT]: 当前启动配置、项目目录、窗口激活与本地文件元数据。
//! [OUTPUT]: 进入首页即读取模型概览。会话打开后，交给该会话查询自己的 Pi。
//! [POS]: 只轮询当前视图的文件元数据。无变化时不启动进程，也不请求重绘。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::PathBuf;
use std::time::Duration;

use gpui::{AnyElement, Context, Task, div, px};

use super::{HubView, InstallationState, SetupKey};
use crate::pi::profile::{self, Stamp, Summary, Watch};
use crate::ui::prelude::*;

#[derive(Default)]
pub(super) struct Home {
    directory: Option<PathBuf>,
    watch: Watch,
    checking: Option<Task<()>>,
    loading: Option<Task<()>>,
    result: Option<Summary>,
}

impl Home {
    pub(super) fn loading(&self) -> bool {
        self.loading.is_some()
    }
}

impl HubView {
    pub(super) fn start_profile_monitor(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                if this
                    .update(cx, |this, cx| this.poll_visible_profile(cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn poll_visible_profile(&mut self, cx: &mut Context<Self>) {
        if !crate::platform::main_window_visible() {
            return;
        }
        if self.pi_updating.is_some() || self.package_job.is_some() || self.providers_busy() {
            return;
        }
        if let Some(chat) = &self.active_chat {
            chat.update(cx, |chat, cx| chat.poll_model_profile(cx));
            return;
        }
        let key = self.viewed_setup(cx);
        let Some(directory) = self.profile_directory(&key, cx) else {
            return;
        };
        let Some(setup) = self.setups.get_mut(&key) else {
            return;
        };
        let home = &mut setup.profile;
        if home.directory.as_ref() != Some(&directory) {
            *home = Home::default();
            self.refresh_home_profile(cx);
            return;
        }
        if home.checking.is_some() || home.loading.is_some() {
            return;
        }
        let read = cx.background_spawn(async move { Stamp::read(&directory, None) });
        home.checking = Some(cx.spawn(async move |this, cx| {
            let stamp = read.await;
            this.update(cx, |this, cx| {
                let visible = this.active_chat.is_none() && this.viewed_setup(cx) == key;
                let Some(setup) = this.setups.get_mut(&key) else {
                    return;
                };
                let home = &mut setup.profile;
                home.checking = None;
                if visible && home.loading.is_none() && home.watch.changed(stamp) {
                    this.refresh_home_profile(cx);
                }
            })
            .ok();
        }));
    }

    fn profile_directory(&self, key: &SetupKey, cx: &gpui::App) -> Option<PathBuf> {
        let InstallationState::Ready(pi) = self.installation_of(key) else {
            return None;
        };
        let dir = pi.launch.agent_directory()?;
        if dir.is_absolute() {
            Some(dir)
        } else {
            Some(
                self.viewed_project(cx)
                    .or_else(|| std::env::current_dir().ok())?
                    .join(dir),
            )
        }
    }

    pub(super) fn refresh_home_profile(&mut self, cx: &mut Context<Self>) {
        let key = self.viewed_setup(cx);
        let Some(directory) = self.profile_directory(&key, cx) else {
            return;
        };
        let Some(setup) = self.setups.get_mut(&key) else {
            return;
        };
        let InstallationState::Ready(pi) = &setup.installation else {
            return;
        };
        let home = &mut setup.profile;
        if home.loading.is_some() {
            return;
        }
        let pi = pi.clone();
        home.directory = Some(directory.clone());
        let lookup = cx.background_spawn(async move {
            let before = Stamp::read(&directory, None);
            (profile::probe(&pi, &directory), before)
        });
        home.loading = Some(cx.spawn(async move |this, cx| {
            let (result, before) = lookup.await;
            this.update(cx, |this, cx| {
                let Some(setup) = this.setups.get_mut(&key) else {
                    return;
                };
                let home = &mut setup.profile;
                home.loading = None;
                home.watch = Watch::default();
                home.watch.changed(before);
                home.result = result;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    pub(super) fn render_home_profile(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let key = self.viewed_setup(cx);
        let home = &self.setups.get(&key)?.profile;
        let dir = home.directory.as_deref()?;
        let loading = home.loading.is_some();
        let text = match &home.result {
            Some(Summary { available: 0, .. }) => t!("home-model-none"),
            Some(Summary {
                model: Some(name),
                available,
                ..
            }) => t!("home-model-active", model = name, count = *available),
            Some(info) => t!("home-model-count", count = info.available),
            None if loading => t!("chat-loading-models"),
            None => t!("chat-model-list-failed"),
        };
        let path = crate::sessions::display_path(dir);
        let tip = match &home.result {
            Some(Summary {
                thinking_levels: Some(levels),
                commands: Some(commands),
                ..
            }) => t!(
                "home-pi-details",
                path = path,
                levels = *levels,
                commands = *commands
            ),
            _ => t!("pi-model-directory", path = path),
        };
        Some(
            h_flex()
                .id("home-profile")
                .max_w_full()
                .gap(px(4.))
                .tooltip(Tooltip::text(tip))
                .child(
                    div().min_w(px(0.)).max_w(px(288.)).child(
                        Label::new(text)
                            .size(LabelSize::Small)
                            .color(Color::Muted)
                            .truncate(),
                    ),
                )
                .child(
                    IconButton::new("home-profile-refresh", IconName::Refresh)
                        .size(ButtonSize::Compact)
                        .loading(loading)
                        .tooltip(Tooltip::text(t!("chat-refresh-models")))
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_home_profile(cx))),
                )
                .into_any_element(),
        )
    }
}
