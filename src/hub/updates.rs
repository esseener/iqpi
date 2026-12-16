//! [INPUT]: 当前启动配置、pi_updates、AutoUpdater、会话、主题弹层和 GPUI 任务。
//! [OUTPUT]: 侧栏并列标明 Pi 版本和 iqpi 外壳。提供 Pi 内核、模型目录、iqpi 外壳更新与镜像配置入口。
//! [POS]: 所有入口共享同一更新任务，按启动配置隔离内核结果，外壳更新统一经 AutoUpdater 调度。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{
    AnyElement, Context, ElementId, FontWeight, MouseButton, Window, anchored, deferred, div, px,
};

use super::{HubView, InstallationState, Section, UpdatePopover};
use crate::pi::{self, Installation, Version};
use crate::pi_updates::{self, CoreUpdate, Target};
use crate::sessions;
use crate::ui::prelude::*;

impl InstallationState {
    pub(super) fn update_candidate(&self) -> Option<&Installation> {
        match self {
            Self::Ready(installation) => Some(installation),
            Self::Failed(pi::CheckError::Unsupported { installation })
                if installation.version.major == pi::MIN_PI.major
                    && installation.version < pi::MIN_PI =>
            {
                Some(installation)
            }
            _ => None,
        }
    }
}

fn compatibility_note(latest: Version) -> (String, Color, bool) {
    match pi_updates::compatibility(latest) {
        pi_updates::PiCompatibility::Supported => (t!("piup-works"), Color::Success, true),
        pi_updates::PiCompatibility::Untested => (
            t!(
                "piup-not-tested",
                major = pi::TESTED_PI.major,
                minor = pi::TESTED_PI.minor
            ),
            Color::Warning,
            true,
        ),
        pi_updates::PiCompatibility::NeedsAppUpdate => (
            t!(
                "piup-too-new",
                major = pi::MIN_PI.major,
                latest = latest.major
            ),
            Color::Error,
            false,
        ),
    }
}

impl HubView {
    pub(super) fn open_pi_updates(
        &mut self,
        _: &crate::CheckForUpdates,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_settings_at(Section::Engine, window, cx);
        self.request_pi_check(cx);
        crate::updater::AutoUpdater::global(cx).update(cx, |updater, cx| updater.check(true, cx));
    }

    fn request_pi_check(&mut self, cx: &mut Context<Self>) {
        if self.pi_updating.is_some() || self.package_job.is_some() {
            return;
        }
        let key = self.viewed_setup(cx);
        if self.installation_of(&key).update_candidate().is_some() {
            self.start_pi_check(&key, true, cx);
        } else if !matches!(self.installation_of(&key), InstallationState::Checking) {
            self.check_setup(key, cx);
        }
    }

    fn toggle_update_popover(&mut self, popover: UpdatePopover, cx: &mut Context<Self>) {
        if self.update_popover == Some(popover) {
            self.update_popover = None;
        } else if self
            .update_popover_closed_at
            .is_none_or(|closed| closed.elapsed() > std::time::Duration::from_millis(250))
        {
            self.update_popover = Some(popover);
        }
        cx.notify();
    }

    fn close_update_popover(&mut self, cx: &mut Context<Self>) {
        if self.update_popover.take().is_some() {
            self.update_popover_closed_at = Some(std::time::Instant::now());
            cx.notify();
        }
    }

    pub(super) fn run_pi_update(&mut self, label: String, target: Target, cx: &mut Context<Self>) {
        let key = self.viewed_setup(cx);
        let Some(setup) = self.setups.get_mut(&key) else {
            return;
        };
        let Some(installation) = setup.installation.update_candidate().cloned() else {
            return;
        };
        if self.pi_updating.is_some()
            || !self.reloading.is_empty()
            || self.package_job.is_some()
            || matches!(setup.updates.pi, CoreUpdate::Checking)
        {
            return;
        }
        if let Target::Core(latest) = &target
            && (setup.updates.pi.available() != Some(*latest) || !pi::supports(*latest))
        {
            return;
        }
        self.update_popover = None;
        self.pi_updating = Some((key.clone(), label.clone()));
        let label = match &target {
            Target::Core(version) => format!("Pi {version}"),
            Target::Models => t!("piup-models"),
            _ => label,
        };
        let original = installation.clone();
        let job = cx.background_spawn(async move {
            let result = pi_updates::run(&installation, &target);
            (target, result)
        });
        cx.spawn(async move |this, cx| {
            let (target, result) = job.await;
            this.update(cx, |this, cx| {
                this.pi_updating = None;
                cx.notify();
                if this.installation_of(&key).update_candidate() != Some(&original) {
                    this.notice = Some((t!("piup-release-changed"), Color::Warning));
                    return;
                }
                let updated = match result {
                    Ok(updated) => updated,
                    Err(error) => {
                        if matches!(target, Target::Core(_))
                            && let Some(setup) = this.setups.get_mut(&key)
                        {
                            setup.updates.pi = CoreUpdate::Failed(error.clone());
                            setup.updates.source = None;
                            setup.monitor.checked();
                            // 安装失败也可能已写入部分文件。重新核验本机，绝不自动重装。
                            this.poll_pi(cx);
                            if this.showing_settings()
                                && this.settings_section == Section::Engine
                                && this.viewed_setup(cx) == key
                            {
                                return;
                            }
                        }
                        this.notice = Some((
                            t!("piup-failed", label = label, error = error),
                            Color::Warning,
                        ));
                        return;
                    }
                };
                this.set_installation(&key, InstallationState::Ready(updated.clone()), cx);
                if let Some(setup) = this.setups.get_mut(&key) {
                    match &target {
                        Target::Core(_) => {
                            setup.updates.pi = CoreUpdate::Current;
                            setup.changed_from = None;
                            setup.monitor.checked();
                        }
                        Target::Models => {}
                        Target::Packages => setup.updates.packages.clear(),
                        Target::Package(source) => {
                            setup.updates.packages.retain(|p| p.source != *source)
                        }
                    }
                }
                if matches!(target, Target::Models)
                    && this.providers_setup == key
                    && this.providers.is_some()
                    && !this.providers_busy()
                {
                    this.refresh_providers(cx);
                }
                let outcome = if matches!(target, Target::Core(_)) {
                    let outcome = this.activate_updated_pi(&key, &updated, cx);
                    // 多份启动配置可能指向同一份 Pi 安装。
                    this.poll_pi(cx);
                    outcome
                } else {
                    this.reload_idle(&key, &updated, cx)
                };
                this.notice = Some(
                    if outcome.skipped > 0 && matches!(target, Target::Core(_)) {
                        (t!("piup-done-pending", label = label), Color::Default)
                    } else if outcome.skipped > 0 {
                        (t!("piup-done-reload", label = label), Color::Default)
                    } else if outcome.reloaded > 0 {
                        (t!("piup-done-reloaded", label = label), Color::Success)
                    } else {
                        (t!("piup-done", label = label), Color::Success)
                    },
                );
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn install_core(&mut self, latest: Version, cx: &mut Context<Self>) {
        self.run_pi_update(
            t!("piup-updating-pi-to", latest = latest),
            Target::Core(latest),
            cx,
        );
    }

    pub(super) fn render_pi_update_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = &cx.theme().colors;
        let setup = self.viewed_setup(cx);
        let status = self
            .setups
            .get(&setup)
            .map(|s| &s.updates.pi)
            .unwrap_or(&CoreUpdate::Idle);
        let state = self.installation_of(&setup);
        let installing = self.pi_updating.as_ref().filter(|(key, _)| *key == setup);
        let checking =
            matches!(status, CoreUpdate::Checking) || matches!(state, InstallationState::Checking);
        let disabled = checking
            || self.pi_updating.is_some()
            || !self.reloading.is_empty()
            || self.package_job.is_some();
        let current = state.update_candidate();
        let display_version = current
            .map(|pi| format!("Pi {}", pi.version))
            .unwrap_or_else(|| "Pi".to_owned());
        let path = current.map(|pi| sessions::display_path(&pi.executable));
        let (message, color) = if let Some((_, label)) = installing {
            (label.clone(), Color::Accent)
        } else if checking {
            (t!("setup-checking-pi"), Color::Muted)
        } else if let InstallationState::Failed(error) = state
            && current.is_none()
        {
            (error.to_string(), Color::Warning)
        } else {
            match status {
                CoreUpdate::Current => (t!("piup-current"), Color::Success),
                CoreUpdate::Ahead(version) => (t!("piup-ahead", version = version), Color::Warning),
                CoreUpdate::Idle if current.is_some_and(pi_updates::offline) => {
                    (t!("piup-offline-mode"), Color::Muted)
                }
                CoreUpdate::Available(latest) => {
                    let (note, color, _) = compatibility_note(*latest);
                    (note, color)
                }
                CoreUpdate::Failed(reason) => (reason.clone(), Color::Warning),
                _ => (t!("piup-manual-hint"), Color::Muted),
            }
        };
        let target = status.available().filter(|v| pi::supports(*v));
        v_flex()
            .flex_none()
            .w_full()
            .gap(px(8.))
            .when(colors.is_wallpaper_mode(), |row| row.py(px(6.)))
            .when(!colors.is_wallpaper_mode(), |row| {
                row.p(px(12.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(colors.border)
            })
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w(px(160.))
                            .gap(px(8.))
                            .child(
                                Icon::new(IconName::Terminal)
                                    .size(IconSize::Small)
                                    .color(Color::Muted),
                            )
                            .child(Label::new(display_version).weight(FontWeight::SEMIBOLD))
                            .when_some(status.available(), |row, latest| {
                                row.child(Label::new(format!("→ {latest}")).color(Color::Accent))
                            }),
                    )
                    .when(
                        !self
                            .settings_page
                            .as_ref()
                            .is_some_and(|page| page.engine_advanced)
                            && self.workspaces.iter().any(|entry| !entry.chats.is_empty()),
                        |row| {
                            row.child(
                                Button::new("pi-reload-now", t!("pi-cfg-reload-sessions"))
                                    .size(ButtonSize::Compact)
                                    .disabled(disabled)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reload_all_sessions(
                                            &super::ReloadAllSessions,
                                            window,
                                            cx,
                                        )
                                    })),
                            )
                        },
                    )
                    .child(
                        Button::new(
                            "pi-check-core",
                            if current.is_some_and(pi_updates::offline) {
                                t!("piup-local-check")
                            } else {
                                t!("hub-check-for-updates")
                            },
                        )
                        .icon(IconName::Refresh)
                        .size(ButtonSize::Compact)
                        .loading(checking)
                        .disabled(disabled)
                        .on_click(cx.listener(|this, _, _, cx| this.request_pi_check(cx))),
                    )
                    .when_some(target, |row, latest| {
                        row.child(
                            Button::new("pi-install-core", t!("piup-update-pi"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Tinted(TintColor::Accent))
                                .loading(installing.is_some())
                                .disabled(disabled)
                                .on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.install_core(latest, cx)
                                    }),
                                ),
                        )
                    }),
            )
            .when_some(
                path.filter(|_| {
                    self.settings_page
                        .as_ref()
                        .is_some_and(|p| p.engine_advanced)
                        || setup.is_some()
                }),
                |row, path| {
                    let label = setup
                        .as_ref()
                        .map_or_else(|| path.clone(), |name| format!("{name} · {path}"));
                    row.child(Label::new(label).size(LabelSize::Small).color(Color::Muted))
                },
            )
            .child(Label::new(message).size(LabelSize::Small).color(color))
            .when_some(current, |row, install| {
                row.child(self.render_pi_sync(&setup, install, disabled, cx))
            })
            .into_any_element()
    }

    pub(super) fn render_app_update_row(&self, cx: &mut Context<Self>) -> AnyElement {
        use crate::updater::{AutoUpdater, REPOSITORY, UpdateStatus};

        let colors = &cx.theme().colors;
        let updater = AutoUpdater::global(cx);
        let state = updater.read(cx);
        let current = state.current_version();
        let status = state.status().clone();
        let can_update = state.can_update();
        let pending = state.pending_version();

        let checking = matches!(status, UpdateStatus::Checking);
        let downloading = matches!(status, UpdateStatus::Downloading(_));
        let busy = checking || downloading;
        let next_version = match &status {
            UpdateStatus::Available(v) | UpdateStatus::Downloading(v) | UpdateStatus::Ready(v) => {
                Some(*v)
            }
            UpdateStatus::Failed(_) => pending,
            _ => None,
        };
        let can_download = can_update
            && !busy
            && matches!(
                status,
                UpdateStatus::Available(_) | UpdateStatus::Failed(_) if pending.is_some()
            );
        let is_ready = matches!(status, UpdateStatus::Ready(_));

        let (message, color) = match &status {
            UpdateStatus::Checking => (t!("update-checking"), Color::Muted),
            UpdateStatus::Available(version) => {
                (t!("update-available", version = version), Color::Accent)
            }
            UpdateStatus::Downloading(version) => {
                (t!("titlebar-downloading", version = version), Color::Accent)
            }
            UpdateStatus::Ready(version) => {
                (t!("hub-update-ready", version = version), Color::Success)
            }
            UpdateStatus::UpToDate => (t!("hub-up-to-date", version = current), Color::Success),
            UpdateStatus::Failed(reason) => (reason.clone(), Color::Warning),
            UpdateStatus::Idle if !can_update => (t!("update-not-in-dev-build"), Color::Muted),
            UpdateStatus::Idle => (t!("update-portable-hint"), Color::Muted),
        };

        v_flex()
            .flex_none()
            .w_full()
            .gap(px(8.))
            .when(colors.is_wallpaper_mode(), |row| row.py(px(6.)))
            .when(!colors.is_wallpaper_mode(), |row| {
                row.p(px(12.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(colors.border)
            })
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w(px(160.))
                            .gap(px(8.))
                            .child(assistant_avatar(16., cx))
                            .child(
                                Label::new(format!("iqpi {current}")).weight(FontWeight::SEMIBOLD),
                            )
                            .when_some(next_version, |row, latest| {
                                row.child(Label::new(format!("→ {latest}")).color(Color::Accent))
                            }),
                    )
                    .child(
                        Button::new("app-check-update", t!("update-check-app"))
                            .icon(IconName::Refresh)
                            .size(ButtonSize::Compact)
                            .loading(checking)
                            .disabled(busy)
                            .on_click(cx.listener(|_, _, _, cx| {
                                AutoUpdater::global(cx)
                                    .update(cx, |updater, cx| updater.check(true, cx));
                            })),
                    )
                    .when(can_download, |row| {
                        row.child(
                            Button::new("app-download-update", t!("update-download-now"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Tinted(TintColor::Accent))
                                .loading(downloading)
                                .disabled(busy)
                                .on_click(cx.listener(|_, _, _, cx| {
                                    AutoUpdater::global(cx)
                                        .update(cx, |updater, cx| updater.download_update(cx));
                                })),
                        )
                    })
                    .when(is_ready, |row| {
                        row.child(
                            Button::new("app-restart-update", t!("titlebar-restart-to-update"))
                                .icon(IconName::Refresh)
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Tinted(TintColor::Accent))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.restart_to_update(window, cx)
                                })),
                        )
                    }),
            )
            .child(Label::new(message).size(LabelSize::Small).color(color))
            .child(
                Label::new(t!("update-source-repo", repo = REPOSITORY))
                    .size(LabelSize::XSmall)
                    .color(Color::Placeholder),
            )
            .into_any_element()
    }

    pub(super) fn render_app_update_mirror_row(
        &self,
        page: &super::SettingsPage,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = &cx.theme().colors;
        let has_mirror = crate::settings::Settings::get(cx)
            .app_update_mirror
            .is_some();
        let input = page.app_update_mirror.clone();
        let field = div()
            .w(px(240.))
            .rounded(px(6.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.editor_background)
            .key_context(super::SETTINGS_FIELD_CONTEXT)
            .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                this.commit_mirror_field(cx);
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.commit_mirror_field(cx);
            }))
            .child(input.clone());
        let control = h_flex()
            .gap(px(6.))
            .child(field)
            .when(has_mirror, |row| {
                row.child(
                    Button::new("clear-update-mirror", t!("update-mirror-clear"))
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(move |_, _, _, cx| {
                            input.update(cx, |field, cx| field.set_text("", cx));
                            crate::settings::set(cx, "app_update_mirror", serde_json::json!(null));
                        })),
                )
            })
            .into_any_element();
        super::wallpaper_page::borderless_row(
            t!("update-mirror-title"),
            t!("update-mirror-about"),
            control,
        )
        .into_any_element()
    }

    pub(super) fn render_pi_version(
        &self,
        installation: &Installation,
        untested: bool,
    ) -> AnyElement {
        h_flex()
            .id("pi-version")
            .gap(px(4.))
            .child(Indicator::dot(if untested {
                Color::Warning
            } else {
                Color::Success
            }))
            .child(
                Label::new(if untested {
                    t!("setup-chip-untested", version = installation.version)
                } else {
                    t!("setup-chip-ready", version = installation.version)
                })
                .size(LabelSize::Small)
                .color(Color::Muted),
            )
            .when(untested, |this| {
                this.tooltip(Tooltip::text(t!(
                    "piup-not-tested-tooltip",
                    major = pi::TESTED_PI.major,
                    minor = pi::TESTED_PI.minor
                )))
            })
            .into_any_element()
    }

    /// Buttons next to the pi version: a pi update and package updates.
    pub(super) fn render_update_buttons(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut buttons = Vec::new();
        if let Some((key, label)) = &self.pi_updating
            && *key == self.viewed_setup(cx)
        {
            buttons.push(
                h_flex()
                    .gap(px(4.))
                    .child(Spinner::new().size(IconSize::XSmall))
                    .child(LoadingLabel::new(label.clone()).size(LabelSize::XSmall))
                    .into_any_element(),
            );
            return buttons;
        }
        let colors = cx.theme().colors.clone();
        let chip = |id: &'static str,
                    text: String,
                    accent: bool,
                    popover: UpdatePopover,
                    cx: &mut Context<Self>| {
            let open = self.update_popover == Some(popover);
            h_flex()
                .id(id)
                .h(px(20.))
                .px(px(6.))
                .gap(px(3.))
                .rounded(px(5.))
                .border_1()
                .border_color(if accent {
                    colors.text_accent.opacity(0.35)
                } else {
                    colors.border_variant
                })
                .when(open, |this| this.bg(colors.ghost_element_selected))
                .hover(|style| style.bg(colors.ghost_element_hover))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(
                    cx.listener(move |this, _, _, cx| this.toggle_update_popover(popover, cx)),
                )
                .child(
                    Icon::new(IconName::ArrowUp)
                        .size(IconSize::XSmall)
                        .color(if accent { Color::Accent } else { Color::Muted }),
                )
                .child(Label::new(text).size(LabelSize::XSmall).color(if accent {
                    Color::Accent
                } else {
                    Color::Muted
                }))
        };
        let updates = self.pi_updates(cx);
        if let Some(version) = updates.pi.available() {
            let accent =
                pi_updates::compatibility(version) != pi_updates::PiCompatibility::NeedsAppUpdate;
            let element = chip(
                "pi-update",
                format!("pi {version}"),
                accent,
                UpdatePopover::Pi,
                cx,
            );
            buttons.push(self.with_update_popover(element, UpdatePopover::Pi, cx));
        } else {
            buttons.push(
                IconButton::new("sidebar-check-pi", IconName::Refresh)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("hub-check-for-updates")))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_pi_updates(&crate::CheckForUpdates, window, cx)
                    }))
                    .into_any_element(),
            );
        }
        let count = updates.packages.len();
        if count > 0 {
            let text = t!("piup-extensions", count = count);
            let element = chip(
                "extension-updates",
                text,
                true,
                UpdatePopover::Extensions,
                cx,
            );
            buttons.push(self.with_update_popover(element, UpdatePopover::Extensions, cx));
        }
        buttons
    }

    fn with_update_popover(
        &self,
        button: gpui::Stateful<gpui::Div>,
        popover: UpdatePopover,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = (self.update_popover == Some(popover)).then(|| match popover {
            UpdatePopover::Pi => self.render_pi_update_popover(cx),
            UpdatePopover::Extensions => self.render_extension_popover(cx),
        });
        div()
            .relative()
            .flex_none()
            .child(button)
            .when_some(content, |this, content| {
                this.child(
                    div().absolute().top_0().left_0().child(
                        deferred(
                            anchored()
                                .anchor(gpui::Corner::BottomLeft)
                                .snap_to_window_with_margin(px(8.))
                                .child(div().pb(px(6.)).child(content)),
                        )
                        .with_priority(1),
                    ),
                )
            })
            .into_any_element()
    }

    fn update_popover_frame(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let colors = cx.theme().colors.clone();
        colors
            .popup_block(v_flex())
            .id("update-popover")
            .w(px(320.))
            .p(px(12.))
            .gap(px(10.))
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_update_popover(cx)))
    }

    fn render_pi_update_popover(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(latest) = self.pi_updates(cx).pi.available() else {
            return div().into_any_element();
        };
        let Some(current) = self
            .installation(cx)
            .update_candidate()
            .map(|pi| pi.version)
        else {
            return div().into_any_element();
        };
        let (note, color, allowed) = compatibility_note(latest);
        self.update_popover_frame(cx)
            .child(
                Label::new(t!("piup-title"))
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
            )
            .child(Label::new(format!("{current} → {latest}")).weight(FontWeight::MEDIUM))
            .child(Label::new(note).size(LabelSize::Small).color(color))
            .child(
                h_flex().gap(px(8.)).child(
                    Button::new("run-pi-update", t!("piup-update-pi"))
                        .style(ButtonStyle::Tinted(TintColor::Accent))
                        .disabled(
                            !allowed || self.pi_updating.is_some() || self.package_job.is_some(),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.install_core(latest, cx))),
                ),
            )
            .into_any_element()
    }

    fn render_extension_popover(&self, cx: &mut Context<Self>) -> AnyElement {
        let packages = &self.pi_updates(cx).packages;
        let rows: Vec<AnyElement> = packages
            .iter()
            .enumerate()
            .map(|(index, package)| {
                let source = package.source.clone();
                let label = t!("piup-updating-package", package = package.name);
                h_flex()
                    .gap(px(8.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Label::new(package.name.clone()).size(LabelSize::Small))
                            .child(
                                Label::new(format!("{} → {}", package.current, package.latest))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Muted),
                            ),
                    )
                    .child(
                        Button::new(
                            ElementId::Name(format!("update-extension-{index}").into()),
                            t!("piup-update"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.run_pi_update(label.clone(), Target::Package(source.clone()), cx)
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let count = packages.len();
        self.update_popover_frame(cx)
            .child(
                Label::new(t!("piup-extension-updates"))
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
            )
            .children(rows)
            .when(count > 1, |this| {
                this.child(
                    h_flex().child(
                        Button::new(
                            "update-all-extensions",
                            t!("piup-update-all", count = count),
                        )
                        .style(ButtonStyle::Tinted(TintColor::Accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.run_pi_update(
                                t!("piup-updating-extensions", count = count),
                                Target::Packages,
                                cx,
                            )
                        })),
                    ),
                )
            })
            .into_any_element()
    }
}
