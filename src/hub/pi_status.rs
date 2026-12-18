//! [INPUT]: Pi 安装清单、检查时间、会话所用版本和更新偏好。
//! [OUTPUT]: 显示检查记录、能力差异及已连接会话。按需刷新模型目录。跳过微信专用标签。
//! [POS]: 引擎页默认只显示状态行。用户展开后才构造详细操作。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::{HubView, InstallationState};
use crate::pi::Installation;
use crate::pi_updates::{self, CoreUpdate, Target};
use crate::settings::{self, Settings};
use crate::setups::SetupKey;
use crate::ui::prelude::*;
use gpui::{AnyElement, Context, div, px};
use serde_json::json;

fn note(text: String, color: Color) -> impl IntoElement {
    Label::new(text).size(LabelSize::Small).color(color)
}

impl HubView {
    pub(super) fn render_pi_sync(
        &self,
        key: &SetupKey,
        pi: &Installation,
        disabled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(setup) = self.setups.get(key) else {
            return div().into_any_element();
        };
        let enabled = Settings::get(cx).pi_update_reminders;
        let allowed = pi_updates::automatic_check(pi);
        let auto = enabled && allowed;
        let ready = matches!(setup.installation, InstallationState::Ready(_));
        let pending = self.pending_pi_count(key, pi, cx);
        let open = self
            .settings_page
            .as_ref()
            .is_some_and(|page| page.pi_details);
        let capabilities = &pi.capabilities;
        let added = &capabilities.added;
        let missing = &capabilities.missing;
        let summary = if !missing.is_empty() && !open {
            (t!("piup-compat-check"), Color::Warning)
        } else if pi.is_untested() && open {
            (
                t!(
                    "piup-not-tested",
                    major = crate::pi::TESTED_PI.major,
                    minor = crate::pi::TESTED_PI.minor
                ),
                Color::Warning,
            )
        } else if !added.is_empty() {
            (t!("piup-new-count", count = added.len()), Color::Accent)
        } else if pending > 0 {
            (t!("piup-pending", count = pending), Color::Warning)
        } else if pi.is_untested() {
            (
                t!("piup-not-tested-chip", version = pi.version),
                Color::Warning,
            )
        } else if !allowed {
            (t!("piup-local-only"), Color::Muted)
        } else if !enabled {
            (t!("piup-manual"), Color::Muted)
        } else if matches!(setup.updates.pi, CoreUpdate::Failed(_)) {
            (t!("piup-retry-later"), Color::Muted)
        } else if let Some(minutes) = setup.monitor.elapsed() {
            (
                if minutes == 0 {
                    t!("piup-now")
                } else {
                    t!("piup-minutes", minutes = minutes)
                },
                Color::Muted,
            )
        } else {
            (t!("piup-frequency"), Color::Muted)
        };
        let mut rows = v_flex().flex_none().w_full().gap(px(8.)).child(
            h_flex()
                .w_full()
                .gap(px(8.))
                .flex_wrap()
                .child(note(summary.0, summary.1))
                .child(div().flex_1())
                .child(
                    Button::new(
                        "pi-status",
                        if open {
                            t!("piup-fold")
                        } else {
                            t!("piup-details")
                        },
                    )
                    .size(ButtonSize::Compact)
                    .icon(if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(page) = &mut this.settings_page {
                            page.pi_details = !page.pi_details;
                            cx.notify();
                        }
                    })),
                ),
        );
        if !open {
            return rows.into_any_element();
        }
        if setup.updates.source == Some("npm") {
            rows = rows.child(note(t!("piup-fallback"), Color::Muted));
        }
        let details = if !allowed {
            t!("piup-environment")
        } else if auto {
            t!("piup-frequency")
        } else {
            t!("piup-local-only")
        };
        rows = rows.child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap(px(8.))
                .child(note(details, Color::Muted))
                .child(div().flex_1())
                .when(allowed, |row| {
                    row.child(
                        Button::new(
                            "pi-reminders",
                            if enabled {
                                t!("piup-remind-on")
                            } else {
                                t!("piup-remind-off")
                            },
                        )
                        .size(ButtonSize::Compact)
                        .toggle_state(enabled)
                        .on_click(cx.listener(move |_, _, _, cx| {
                            settings::set(cx, "pi_update_reminders", json!(!enabled))
                        })),
                    )
                }),
        );
        if let Some(chat) = self
            .active_chat
            .as_ref()
            .map(|c| c.read(cx))
            .filter(|c| !c.is_weixin_bridge_tab())
        {
            let (version, commands) = chat.pi_status();
            let text = match commands {
                Some(count) => t!("piup-runtime", version = version, count = count),
                None => t!("piup-runtime-unknown", version = version),
            };
            rows = rows.child(note(
                text,
                if version == pi.version && !pi.is_untested() {
                    Color::Default
                } else {
                    Color::Warning
                },
            ));
        }
        if !capabilities.rpc.is_empty()
            && !capabilities.ui.is_empty()
            && !capabilities.terminal.is_empty()
            && !capabilities.settings.is_empty()
        {
            rows = rows.child(note(
                t!(
                    "piup-local-docs",
                    rpc = capabilities.rpc.len(),
                    ui = capabilities.ui.len(),
                    terminal = capabilities.terminal.len(),
                    fields = capabilities.settings.len()
                ),
                Color::Muted,
            ));
        } else {
            rows = rows.child(note(t!("piup-no-docs"), Color::Muted));
        }
        if !added.is_empty() {
            rows = rows.child(note(
                t!("piup-new", names = added.join(" · ")),
                Color::Default,
            ));
        }
        if !missing.is_empty() {
            rows = rows.child(note(
                t!("piup-missing", names = missing.join(" · ")),
                Color::Warning,
            ));
        }
        if pending > 0 {
            rows = rows.child(note(t!("piup-pending-help"), Color::Warning));
        }
        rows.child(note(t!("piup-sync-help"), Color::Muted))
            .child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .gap(px(8.))
                    .when(!capabilities.display.is_empty() && ready, |row| {
                        row.child(
                            Button::new(
                                "pi-discovered",
                                t!("piup-show-new", count = capabilities.display.len()),
                            )
                            .size(ButtonSize::Compact)
                            .disabled(disabled)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(page) = &mut this.settings_page {
                                    page.pi.switch_scope(page.pi.project_scope.clone(), cx);
                                    page.pi_details = false;
                                    page.engine_advanced = true;
                                    page.pi.active_subgroup = "extras";
                                    page.scroll.set_offset(gpui::point(px(0.), px(0.)));
                                    cx.notify();
                                }
                            })),
                        )
                    })
                    .when_some(capabilities.changelog.clone(), |row, path| {
                        row.child(
                            Button::new("pi-changes", t!("piup-changelog"))
                                .size(ButtonSize::Compact)
                                .on_click(move |_, _, _| crate::platform::open_in_editor(&path)),
                        )
                    })
                    .child(
                        Button::new("pi-refresh-models", t!("piup-model-refresh"))
                            .size(ButtonSize::Compact)
                            .disabled(disabled || !ready || pi_updates::offline(pi))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.run_pi_update(t!("piup-model-refreshing"), Target::Models, cx)
                            })),
                    )
                    .when_some(self.active_chat.clone(), |row, chat| {
                        row.child(
                            Button::new("pi-terminal", t!("piup-terminal"))
                                .size(ButtonSize::Compact)
                                .icon(IconName::Terminal)
                                .disabled(disabled || !ready || !chat.read(cx).can_use_terminal())
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if this.active_chat.as_ref() == Some(&chat) {
                                        this.close_settings(cx);
                                        chat.update(cx, |v, cx| v.open_terminal(None, window, cx));
                                    }
                                })),
                        )
                    }),
            )
            .into_any_element()
    }
}
