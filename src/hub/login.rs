//! [INPUT]: pi_auth 的提供方列表、登录进程和窗口内确认结果。
//! [OUTPUT]: 搜索与展开账户，完成登录并在退出前确认提供商。
//! [POS]: 聊天登录命令直接定位模型设置。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! Model providers on the Settings page: which ones pi can use, logging in
//! (pi's `pi auth login`, run in a pseudo-terminal and shown here) and out.
//! `/login` and `/logout` in a chat open this section.

use futures::StreamExt as _;
use gpui::{
    AnyElement, Context, ElementId, Entity, Focusable, FontWeight, SharedString, Subscription,
    Task, Window, div, px,
};

use super::{HubView, InstallationState};
use crate::pi_auth::{self, AuthState, LoginEvent, LoginProcess, ProviderStatus, Transcript};
use crate::text_input::TextInput;
use crate::ui::prelude::*;

pub(super) const LOGIN_CONTEXT: &str = "ProviderLogin";
/// Providers shown before the filter narrows them down.
const SHOWN_PROVIDERS: usize = 6;

pub(super) struct Providers {
    /// `None` while pi lists them.
    list: Option<Result<Vec<ProviderStatus>, String>>,
    pub(super) filter: Entity<TextInput>,
    show_all: bool,
    login: Option<Login>,
    /// A logout in flight.
    logging_out: Option<String>,
    /// The last logout or login result, shown under the list.
    message: Option<(String, Color)>,
    _list_task: Task<()>,
    _logout_task: Task<()>,
    _filter_subscription: Subscription,
}

struct Login {
    provider: String,
    api_key: bool,
    /// `None` once pi exited.
    process: Option<LoginProcess>,
    transcript: Transcript,
    input: Entity<TextInput>,
    /// The question the field answers; the field is focused when it changes.
    question: Option<String>,
    secret: bool,
    exit: Option<Option<i32>>,
    cancelled: bool,
    _task: Task<()>,
}

impl HubView {
    pub(super) fn providers_busy(&self) -> bool {
        self.providers.as_ref().is_some_and(|p| {
            p.list.is_none()
                || p.logging_out.is_some()
                || p.login.as_ref().is_some_and(|l| l.process.is_some())
        })
    }

    pub(super) fn ensure_providers(&mut self, cx: &mut Context<Self>) {
        if self.providers.is_some() {
            return;
        }
        let filter = cx.new(|cx| TextInput::single_line(t!("login-filter-placeholder"), cx));
        let subscription = cx.observe(&filter, |_, _, cx| cx.notify());
        self.providers = Some(Providers {
            list: None,
            filter,
            show_all: false,
            login: None,
            logging_out: None,
            message: None,
            _list_task: Task::ready(()),
            _logout_task: Task::ready(()),
            _filter_subscription: subscription,
        });
        self.refresh_providers(cx);
    }

    pub(super) fn refresh_providers(&mut self, cx: &mut Context<Self>) {
        let InstallationState::Ready(installation) = self.installation_of(&self.providers_setup)
        else {
            if let Some(providers) = &mut self.providers {
                providers.list = Some(Err(t!("login-pi-is-not-ready-yet")));
            }
            return;
        };
        let installation = installation.clone();
        let Some(providers) = &mut self.providers else {
            return;
        };
        providers.list = None;
        let task = cx.background_spawn(async move { pi_auth::providers(&installation) });
        providers._list_task = cx.spawn(async move |this, cx| {
            let list = task.await;
            this.update(cx, |this, cx| {
                if let Some(providers) = &mut this.providers {
                    providers.list = Some(list);
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    /// `/login [provider]` and `/logout`: the Settings page at the providers.
    pub(super) fn show_providers(
        &mut self,
        provider: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_settings_at(super::Section::Models, window, cx);
        match provider {
            Some(provider) if !provider.trim().is_empty() => {
                self.start_login(provider.trim().to_string(), false, window, cx)
            }
            _ => {
                if let Some(providers) = &self.providers {
                    window.focus(&providers.filter.read(cx).focus_handle(cx));
                }
            }
        }
    }

    pub(super) fn start_login(
        &mut self,
        provider: String,
        api_key: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let InstallationState::Ready(installation) = self.installation_of(&self.providers_setup)
        else {
            return;
        };
        let installation = installation.clone();
        self.ensure_providers(cx);
        let Some(providers) = &mut self.providers else {
            return;
        };
        providers.message = None;
        let input = cx.new(|cx| TextInput::single_line(t!("login-your-answer"), cx));
        let mut login = Login {
            provider: provider.clone(),
            api_key,
            process: None,
            transcript: Transcript::default(),
            input,
            question: None,
            secret: false,
            exit: None,
            cancelled: false,
            _task: Task::ready(()),
        };
        match LoginProcess::start(&installation, &provider, api_key) {
            Ok((process, mut events)) => {
                login.process = Some(process);
                login._task = cx.spawn_in(window, async move |this, cx| {
                    while let Some(event) = events.next().await {
                        let alive = this
                            .update_in(cx, |this, window, cx| {
                                this.on_login_event(event, window, cx)
                            })
                            .is_ok();
                        if !alive {
                            return;
                        }
                    }
                });
            }
            Err(error) => {
                login
                    .transcript
                    .lines
                    .push(t!("login-could-not-start-pi", error = error));
                login.exit = Some(None);
            }
        }
        providers.login = Some(login);
        cx.notify();
    }

    fn on_login_event(&mut self, event: LoginEvent, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.showing_settings() && self.settings_section == super::Section::Models;
        let Some(login) = self
            .providers
            .as_mut()
            .and_then(|providers| providers.login.as_mut())
        else {
            return;
        };
        match event {
            LoginEvent::Output(bytes) => {
                login.transcript.feed(&bytes);
                let question = login.transcript.question().map(str::to_string);
                if question != login.question {
                    login.secret = question.as_deref().is_some_and(pi_auth::is_secret_question);
                    let secret = login.secret;
                    login.input.update(cx, |input, cx| {
                        input.clear(cx);
                        input.set_masked(secret, cx);
                    });
                    if visible && question.is_some() {
                        window.focus(&login.input.read(cx).focus_handle(cx));
                    }
                    login.question = question;
                }
            }
            LoginEvent::Exited(code) => {
                login.exit = Some(code);
                login.process = None;
                login.question = None;
                if !login.transcript.current.trim().is_empty() {
                    let line = std::mem::take(&mut login.transcript.current);
                    login.transcript.lines.push(line);
                }
                let provider = login.provider.clone();
                if code == Some(0) {
                    self.login_finished(&provider, cx);
                }
            }
        }
        cx.notify();
    }

    /// Credentials changed: list again, and restart idle sessions so their
    /// pi reads them (a running pi keeps the credentials it started with).
    fn login_finished(&mut self, provider: &str, cx: &mut Context<Self>) {
        let message = match self.installation_of(&self.providers_setup) {
            InstallationState::Ready(installation) => {
                let outcome = self.reload_idle(&self.providers_setup, installation, cx);
                if outcome.skipped > 0 {
                    t!("login-done-reload-later", provider = provider)
                } else if outcome.reloaded > 0 {
                    t!("login-done-reloaded", provider = provider)
                } else {
                    t!("login-done", provider = provider)
                }
            }
            _ => t!("login-done-reload-later", provider = provider),
        };
        if let Some(providers) = &mut self.providers {
            providers.message = Some((message, Color::Success));
        }
        self.refresh_providers(cx);
    }

    fn submit_login_answer(&mut self, cx: &mut Context<Self>) {
        let Some(login) = self
            .providers
            .as_mut()
            .and_then(|providers| providers.login.as_mut())
        else {
            return;
        };
        let Some(process) = &mut login.process else {
            return;
        };
        if login.question.is_none() {
            return;
        }
        let answer = login.input.read(cx).text().to_string();
        if let Err(error) = process.answer(&answer) {
            login
                .transcript
                .lines
                .push(t!("login-could-not-answer-pi", error = error));
        } else {
            login.transcript.answered(&answer, login.secret);
        }
        login.question = None;
        login.input.update(cx, |input, cx| input.clear(cx));
        cx.notify();
    }

    fn cancel_login(&mut self, cx: &mut Context<Self>) {
        let Some(providers) = &mut self.providers else {
            return;
        };
        match providers.login.as_mut() {
            Some(Login {
                process: Some(process),
                cancelled: false,
                ..
            }) => {
                process.cancel();
                if let Some(login) = providers.login.as_mut() {
                    login.cancelled = true;
                }
            }
            // 已请求取消后再次点击，或进程已退出，立即关掉登录面板解除锁定。
            _ => providers.login = None,
        }
        cx.notify();
    }

    fn confirm_logout(&self, provider: String, window: &mut Window, cx: &mut Context<Self>) {
        let setup = self.providers_setup.clone();
        let InstallationState::Ready(installation) = self.installation_of(&setup) else {
            return;
        };
        let installation = installation.clone();
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &t!("login-confirm-logout", provider = provider.clone()),
            None,
            &crate::ui::prompt::confirm_actions(t!("login-log-out")),
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await.ok() != Some(0) {
                return;
            }
            this.update(cx, |this, cx| {
                let InstallationState::Ready(current) = this.installation_of(&setup) else {
                    return;
                };
                if this.providers_setup != setup
                    || this.providers_busy()
                    || *current != installation
                {
                    return;
                }
                let list = this
                    .providers
                    .as_ref()
                    .and_then(|p| p.list.as_ref()?.as_ref().ok());
                if list.is_some_and(|list| {
                    list.iter().any(|p| {
                        p.id == provider && p.can_logout && matches!(p.state, AuthState::Ready(_))
                    })
                }) {
                    this.logout(provider, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn logout(&mut self, provider: String, cx: &mut Context<Self>) {
        let InstallationState::Ready(installation) = self.installation_of(&self.providers_setup)
        else {
            return;
        };
        let installation = installation.clone();
        let Some(providers) = &mut self.providers else {
            return;
        };
        if providers.logging_out.is_some() {
            return;
        }
        providers.logging_out = Some(provider.clone());
        providers.message = None;
        if providers
            .login
            .as_ref()
            .is_some_and(|login| login.process.is_none())
        {
            providers.login = None;
        }
        let task = cx.background_spawn({
            let provider = provider.clone();
            async move { pi_auth::logout(&installation, &provider) }
        });
        providers._logout_task = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                if let Some(providers) = &mut this.providers {
                    providers.logging_out = None;
                    providers.message = Some(match result {
                        Ok(()) => (t!("login-logged-out", provider = provider), Color::Muted),
                        Err(error) => (error, Color::Error),
                    });
                }
                this.refresh_providers(cx);
            })
            .ok();
        });
        cx.notify();
    }

    /// The "Model providers" part of the Settings page.
    pub(super) fn render_providers(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(providers) = &self.providers else {
            return Vec::new();
        };
        let colors = cx.theme().colors.clone();
        // Each setup's agent folder has its own credentials.
        let auth_file = crate::settings::Settings::get(cx)
            .launch(&self.providers_setup)
            .agent_directory()
            .map(|directory| crate::sessions::display_path(&directory.join("auth.json")))
            .unwrap_or_else(|| "auth.json".to_string());
        let mut rows = Vec::new();
        let account_title = match &providers.list {
            Some(Ok(list)) if list.iter().any(|p| matches!(p.state, AuthState::Invalid)) => {
                t!("login-models-unavailable")
            }
            Some(Ok(list)) if !list.iter().any(|p| matches!(p.state, AuthState::Ready(_))) => {
                t!("login-no-provider-yet")
            }
            Some(Ok(_)) => t!("login-ready"),
            _ => t!("settings-sec-models"),
        };
        let header = h_flex()
            .w_full()
            .gap(px(8.))
            .py(px(5.))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(account_title)
                        .weight(FontWeight::MEDIUM)
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                ),
            )
            .child(
                div()
                    .id("provider-credentials-info")
                    .tooltip(Tooltip::text(t!("login-about", file = auth_file)))
                    .child(
                        Icon::new(IconName::Info)
                            .size(IconSize::Small)
                            .color(Color::Muted),
                    ),
            )
            .child(
                Button::new("providers-refresh", t!("login-refresh"))
                    .size(ButtonSize::Compact)
                    .icon(IconName::Refresh)
                    .disabled(self.providers_busy())
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_providers(cx))),
            );

        if let Some(login) = &providers.login {
            rows.push(self.render_login(login, cx));
        }

        let list = match &providers.list {
            None => {
                rows.push(header.into_any_element());
                rows.push(
                    h_flex()
                        .gap(px(6.))
                        .py(px(8.))
                        .child(Spinner::new().size(IconSize::XSmall))
                        .child(
                            LoadingLabel::new(t!("login-asking-pi-about-providers"))
                                .size(LabelSize::Small),
                        )
                        .into_any_element(),
                );
                return rows;
            }
            Some(Err(error)) => {
                rows.push(header.into_any_element());
                rows.push(
                    Label::new(t!("login-could-not-list-providers", error = error))
                        .size(LabelSize::Small)
                        .color(Color::Error)
                        .into_any_element(),
                );
                return rows;
            }
            Some(Ok(list)) => list,
        };

        // Providers pi can use, with a way out for stored credentials.
        let ready: Vec<&ProviderStatus> = list
            .iter()
            .filter(|provider| matches!(provider.state, AuthState::Ready(_)))
            .collect();
        let busy = providers
            .login
            .as_ref()
            .is_some_and(|login| login.process.is_some());
        let ready_rows = ready.iter().map(|provider| {
            let how = match &provider.state {
                AuthState::Ready(kind) if kind == "oauth" => t!("login-how-account"),
                AuthState::Ready(kind) if kind == "api_key" => {
                    t!("login-how-api-key")
                }
                _ => t!("login-how-environment"),
            };
            let id = provider.id.clone();
            let logging_out = providers.logging_out.as_deref() == Some(provider.id.as_str());
            h_flex()
                .gap(px(10.))
                .py(px(6.))
                .border_b_1()
                .border_color(colors.border_variant)
                .child(Indicator::dot(Color::Success))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Label::new(provider.id.clone()).size(LabelSize::Small)),
                )
                .child(
                    Label::new(how)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .when(provider.can_logout, |this| {
                    this.child(if logging_out {
                        Spinner::new().size(IconSize::XSmall).into_any_element()
                    } else {
                        Button::new(
                            ElementId::Name(format!("logout:{id}").into()),
                            t!("login-log-out"),
                        )
                        .disabled(busy || providers.logging_out.is_some())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.confirm_logout(id.clone(), window, cx)
                        }))
                        .into_any_element()
                    })
                })
                .into_any_element()
        });
        rows.push(
            v_flex()
                .flex_none()
                .gap(px(4.))
                .child(header)
                .children(ready_rows)
                .into_any_element(),
        );

        // Logging in to another provider.
        let filter = providers.filter.read(cx).text().trim().to_lowercase();
        let others: Vec<&ProviderStatus> = list
            .iter()
            .filter(|provider| !matches!(provider.state, AuthState::Ready(_)))
            .filter(|provider| filter.is_empty() || provider.id.to_lowercase().contains(&filter))
            .collect();
        let shown = if filter.is_empty() && !providers.show_all {
            &others[..others.len().min(SHOWN_PROVIDERS)]
        } else {
            &others[..]
        };
        let chips = shown.iter().map(|provider| {
            let id = provider.id.clone();
            let issue = matches!(provider.state, AuthState::Invalid) || provider.reason.is_some();
            let reason_tip = provider
                .reason
                .as_ref()
                .map(|reason| t!("login-auth-reason", reason = reason));
            h_flex()
                .id(ElementId::Name(format!("login:{id}").into()))
                .h(px(24.))
                .px(px(9.))
                .gap(px(5.))
                .rounded(px(5.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .text_size(px(12.))
                .text_color(colors.text)
                .when_some(reason_tip, |this, tip| this.tooltip(Tooltip::text(tip)))
                .when(!busy, |this| {
                    this.cursor_pointer()
                        .hover(|style| style.bg(colors.element_hover))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.start_login(id.clone(), false, window, cx)
                        }))
                })
                .when(busy, |this| this.opacity(0.5))
                .when(issue, |this| this.child(Indicator::dot(Color::Warning)))
                .child(provider.id.clone())
        });
        let filter_row = h_flex()
            .gap(px(10.))
            .py(px(6.))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(t!("login-log-in-to"))
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .weight(FontWeight::MEDIUM),
                ),
            )
            .child(
                div()
                    .w(px(220.))
                    .rounded(px(7.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.editor_background)
                    .child(providers.filter.clone()),
            );
        let options = h_flex()
            .flex_wrap()
            .gap(px(6.))
            .children(chips)
            .when(
                filter.is_empty() && others.len() > SHOWN_PROVIDERS,
                |this| {
                    let show_all = providers.show_all;
                    let label = if show_all {
                        t!("login-fewer-providers")
                    } else {
                        t!(
                            "login-more-providers",
                            count = others.len() - SHOWN_PROVIDERS
                        )
                    };
                    this.child(
                        Button::new("providers-show-more", label)
                            .size(ButtonSize::Compact)
                            .icon(if show_all {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(providers) = &mut this.providers {
                                    providers.show_all = !show_all;
                                    cx.notify();
                                }
                            })),
                    )
                },
            )
            .when(others.is_empty() && !filter.is_empty(), |this| {
                this.child(
                    Label::new(t!("login-no-provider-matches"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
            });
        rows.push(
            v_flex()
                .gap(px(6.))
                .pb(px(8.))
                .flex_none()
                .child(filter_row)
                .child(options)
                .into_any_element(),
        );
        if let Some((message, color)) = &providers.message {
            rows.push(
                div()
                    .pt(px(10.))
                    .child(
                        Label::new(message.clone())
                            .size(LabelSize::Small)
                            .color(*color),
                    )
                    .into_any_element(),
            );
        }
        rows
    }

    fn render_login(&self, login: &Login, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let running = login.process.is_some();
        let (status, color): (SharedString, Color) = match login.exit {
            None => (
                t!("login-logging-in-to", provider = login.provider).into(),
                Color::Default,
            ),
            Some(Some(0)) => (
                t!("login-logged-in-to", provider = login.provider).into(),
                Color::Success,
            ),
            Some(_) if login.cancelled => (
                t!("login-cancelled", provider = login.provider).into(),
                Color::Muted,
            ),
            Some(_) => (
                t!("login-did-not-finish", provider = login.provider).into(),
                Color::Error,
            ),
        };
        let lines = login
            .transcript
            .lines
            .iter()
            .chain(
                (login.question.is_none() && !login.transcript.current.trim().is_empty())
                    .then_some(&login.transcript.current),
            )
            .filter(|line| !line.trim().is_empty())
            .enumerate()
            .map(|(index, line)| {
                let text = line.trim();
                if text.starts_with("https://") || text.starts_with("http://") {
                    let url = text.to_string();
                    div()
                        .id(ElementId::Name(format!("login-url:{index}").into()))
                        .cursor_pointer()
                        .text_color(colors.text_accent)
                        .tooltip(Tooltip::text(t!("login-open-in-the-browser")))
                        .on_click(move |_, _, cx| cx.open_url(&url))
                        .child(
                            Label::new(text.to_string())
                                .size(LabelSize::Small)
                                .truncate(),
                        )
                        .into_any_element()
                } else {
                    Label::new(text.to_string())
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .into_any_element()
                }
            })
            .collect::<Vec<_>>();
        let provider = login.provider.clone();
        let api_key = login.api_key;
        let field = login.question.as_ref().map(|question| {
            v_flex()
                .gap(px(6.))
                .pt(px(6.))
                .child(Label::new(question.clone()).size(LabelSize::Small))
                .child(
                    h_flex()
                        .gap(px(6.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .key_context(LOGIN_CONTEXT)
                                .rounded(px(6.))
                                .border_1()
                                .border_color(colors.border_focused)
                                .bg(colors.editor_background)
                                .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                                    this.submit_login_answer(cx)
                                }))
                                .child(login.input.clone()),
                        )
                        .child(
                            Button::new("login-answer", t!("login-send"))
                                .style(ButtonStyle::Filled)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.submit_login_answer(cx)),
                                ),
                        ),
                )
        });
        v_flex()
            .gap(px(4.))
            .mb(px(10.))
            .p(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .child(
                h_flex()
                    .gap(px(8.))
                    .pb(px(4.))
                    .when(running, |this| {
                        this.child(Spinner::new().size(IconSize::XSmall))
                    })
                    .child(
                        div().flex_1().child(
                            Label::new(status)
                                .size(LabelSize::Small)
                                .weight(FontWeight::MEDIUM)
                                .color(color),
                        ),
                    )
                    .when(running && !api_key && !login.secret, |this| {
                        this.child(
                            Button::new("login-api-key", t!("login-use-an-api-key-instead"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if let Some(process) = this
                                        .providers
                                        .as_mut()
                                        .and_then(|providers| providers.login.as_mut())
                                        .and_then(|login| login.process.as_mut())
                                    {
                                        process.cancel();
                                    }
                                    this.start_login(provider.clone(), true, window, cx)
                                })),
                        )
                    })
                    .child(
                        Button::new(
                            "login-close",
                            if running {
                                t!("login-cancel")
                            } else {
                                t!("login-close")
                            },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_login(cx))),
                    ),
            )
            .children(lines)
            .children(field)
            .into_any_element()
    }
}
