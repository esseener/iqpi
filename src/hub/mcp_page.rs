//! [INPUT]: 当前项目的 Pi 安装与配置目录、mcp.json 读写模块与用户输入表单。
//! [OUTPUT]: 在设置页提供 MCP 服务列表、实时探测、启停开关、暴露模式切换、OAuth 登录/登出及新增/删除管理。
//! [POS]: 零终端替代 /mcp 与 pi mcp CLI。操作异步执行在后台线程。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, Entity, FontWeight, Task, div, px};

use super::{HubView, InstallationState, SETTINGS_FIELD_CONTEXT, SettingsPage};
use crate::pi::mcp::{self, McpExposure, McpOverview, McpScope, McpServerConfig, McpTransport};
use crate::sessions;
use crate::text_input::TextInput;
use crate::ui::prelude::*;

pub(in crate::hub) struct McpPageState {
    pub overview: Option<McpOverview>,
    pub loading: bool,
    pub busy: Option<String>,
    pub message: Option<(String, bool)>,
    pub adding: bool,
    pub add_scope: McpScope,
    pub add_http: bool,
    pub add_exposure: McpExposure,
    pub name_input: Entity<TextInput>,
    pub command_input: Entity<TextInput>,
    pub args_input: Entity<TextInput>,
    pub url_input: Entity<TextInput>,
    pub bearer_input: Entity<TextInput>,
    pub desc_input: Entity<TextInput>,
    pub _task: Task<()>,
}

impl McpPageState {
    pub fn new(cx: &mut Context<HubView>) -> Self {
        Self {
            overview: None,
            loading: false,
            busy: None,
            message: None,
            adding: false,
            add_scope: McpScope::Global,
            add_http: false,
            add_exposure: McpExposure::Codemode,
            name_input: cx.new(|cx| TextInput::single_line("filesystem", cx)),
            command_input: cx.new(|cx| TextInput::single_line("npx", cx)),
            args_input: cx.new(|cx| {
                TextInput::single_line("-y @modelcontextprotocol/server-filesystem .", cx)
            }),
            url_input: cx.new(|cx| TextInput::single_line("https://example.com/mcp", cx)),
            bearer_input: cx.new(|cx| TextInput::single_line("API_TOKEN", cx)),
            desc_input: cx.new(|cx| TextInput::single_line(t!("mcp-desc-placeholder"), cx)),
            _task: Task::ready(()),
        }
    }
}

impl HubView {
    fn mcp_installation(&self, cx: &gpui::App) -> Option<crate::pi::Installation> {
        let key = self.viewed_setup(cx);
        match self.setups.get(&key).map(|s| &s.installation) {
            Some(InstallationState::Ready(install)) => Some(install.clone()),
            _ => None,
        }
    }

    pub(super) fn load_mcp_overview(&mut self, probe_live: bool, cx: &mut Context<Self>) {
        let install = self.mcp_installation(cx);
        let project = self.viewed_project(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let Some(agent_dir) = page.pi.scope.agent_dir() else {
            page.mcp.message = Some((t!("pi-cfg-no-path"), true));
            cx.notify();
            return;
        };
        if !probe_live {
            page.mcp.overview = Some(mcp::load_configs(&agent_dir, project.as_deref()));
            if install.is_none() {
                cx.notify();
                return;
            }
        }
        let Some(install) = install else {
            page.mcp.message = Some((t!("pi-not-found"), true));
            cx.notify();
            return;
        };
        page.mcp.loading = true;
        let task = cx.background_spawn(async move {
            mcp::probe_live_status(&install, project.as_deref(), &agent_dir)
        });
        page.mcp._task = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.mcp.loading = false;
                    match result {
                        Ok(overview) => {
                            page.mcp.overview = Some(overview);
                        }
                        Err(err) => {
                            page.mcp.message = Some((err, true));
                        }
                    }
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    fn save_new_mcp_server(&mut self, cx: &mut Context<Self>) {
        let project = self.viewed_project(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let Some(agent_dir) = page.pi.scope.agent_dir() else {
            page.mcp.message = Some((t!("pi-cfg-no-path"), true));
            cx.notify();
            return;
        };
        let name = page.mcp.name_input.read(cx).text().trim().to_string();
        let desc = page.mcp.desc_input.read(cx).text().trim().to_string();
        let scope = if page.mcp.add_scope == McpScope::Project && project.is_some() {
            McpScope::Project
        } else {
            McpScope::Global
        };
        let transport = if page.mcp.add_http {
            let url = page.mcp.url_input.read(cx).text().trim().to_string();
            let bearer = page.mcp.bearer_input.read(cx).text().trim().to_string();
            McpTransport::Http {
                url,
                headers: Default::default(),
                bearer_token_env_var: (!bearer.is_empty()).then_some(bearer),
            }
        } else {
            let command = page.mcp.command_input.read(cx).text().trim().to_string();
            let raw_args = page.mcp.args_input.read(cx).text();
            let args: Vec<String> = raw_args.split_whitespace().map(str::to_string).collect();
            McpTransport::Stdio {
                command,
                args,
                cwd: None,
                env: Default::default(),
            }
        };
        let target_path = match scope {
            McpScope::Global => mcp::global_config_path(&agent_dir),
            McpScope::Project => mcp::project_config_path(project.as_deref().unwrap()),
        };
        let cfg = McpServerConfig {
            name: name.clone(),
            scope,
            enabled: true,
            exposure: page.mcp.add_exposure,
            description: (!desc.is_empty()).then_some(desc),
            transport,
            is_project_override: false,
        };
        match mcp::upsert_server(&target_path, &name, &cfg) {
            Ok(()) => {
                page.mcp.adding = false;
                page.mcp.name_input.update(cx, |ti, cx| ti.set_text("", cx));
                page.mcp
                    .command_input
                    .update(cx, |ti, cx| ti.set_text("", cx));
                page.mcp.args_input.update(cx, |ti, cx| ti.set_text("", cx));
                page.mcp.url_input.update(cx, |ti, cx| ti.set_text("", cx));
                page.mcp
                    .bearer_input
                    .update(cx, |ti, cx| ti.set_text("", cx));
                page.mcp.desc_input.update(cx, |ti, cx| ti.set_text("", cx));
                page.mcp.message = Some((t!("mcp-saved", name = name), false));
                self.load_mcp_overview(true, cx);
            }
            Err(err) => {
                page.mcp.message = Some((err, true));
                cx.notify();
            }
        }
    }

    fn toggle_mcp_flags(
        &mut self,
        name: String,
        scope: McpScope,
        enabled: Option<bool>,
        exposure: Option<McpExposure>,
        cx: &mut Context<Self>,
    ) {
        let project = self.viewed_project(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let Some(agent_dir) = page.pi.scope.agent_dir() else {
            return;
        };
        let target_scope = if project.is_some() && scope == McpScope::Project {
            McpScope::Project
        } else {
            McpScope::Global
        };
        match mcp::update_server_flags(
            &agent_dir,
            project.as_deref(),
            target_scope,
            &name,
            enabled,
            exposure,
        ) {
            Ok(()) => {
                page.mcp.message = Some((t!("mcp-updated", name = name), false));
                self.load_mcp_overview(true, cx);
            }
            Err(err) => {
                page.mcp.message = Some((err, true));
                cx.notify();
            }
        }
    }

    fn remove_mcp_server(&mut self, name: String, scope: McpScope, cx: &mut Context<Self>) {
        let project = self.viewed_project(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let Some(agent_dir) = page.pi.scope.agent_dir() else {
            return;
        };
        let path = match scope {
            McpScope::Global => mcp::global_config_path(&agent_dir),
            McpScope::Project => match project.as_deref() {
                Some(proj) => mcp::project_config_path(proj),
                None => return,
            },
        };
        match mcp::remove_server(&path, &name) {
            Ok(()) => {
                page.mcp.message = Some((t!("mcp-removed", name = name), false));
                self.load_mcp_overview(true, cx);
            }
            Err(err) => {
                page.mcp.message = Some((err, true));
                cx.notify();
            }
        }
    }

    fn run_mcp_auth(&mut self, name: String, scope: McpScope, login: bool, cx: &mut Context<Self>) {
        let Some(install) = self.mcp_installation(cx) else {
            if let Some(page) = &mut self.settings_page {
                page.mcp.message = Some((t!("pi-not-found"), true));
                cx.notify();
            }
            return;
        };
        let project = self.viewed_project(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        if page.mcp.busy.is_some() {
            return;
        }
        let Some(agent_dir) = page.pi.scope.agent_dir() else {
            return;
        };
        page.mcp.busy = Some(name.clone());
        page.mcp.message = None;
        let server_name = name.clone();
        let (sender, work) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let res = mcp::run_auth_command(
                &install,
                project.as_deref(),
                &agent_dir,
                scope,
                &server_name,
                login,
            );
            let _ = sender.send(res);
        });
        cx.spawn(async move |this, cx| {
            let result = work.await.unwrap_or_else(|_| Err(t!("mcp-auth-failed")));
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.mcp.busy = None;
                    match result {
                        Ok(out) => {
                            let msg = if out.is_empty() {
                                if login {
                                    t!("mcp-logged-in", name = name)
                                } else {
                                    t!("mcp-logged-out", name = name)
                                }
                            } else {
                                sessions::one_line(&out, 160)
                            };
                            page.mcp.message = Some((msg, false));
                            this.load_mcp_overview(true, cx);
                        }
                        Err(err) => {
                            page.mcp.message = Some((sessions::one_line(&err, 160), true));
                            cx.notify();
                        }
                    }
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub(super) fn render_mcp_section(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let sub_bg = if colors.is_wallpaper_mode() {
            gpui::rgba(0xffffff0b).into()
        } else {
            colors.element_background
        };
        let has_project = self.viewed_project(cx).is_some();
        let busy = page.mcp.loading || page.mcp.busy.is_some();
        let mut elements = Vec::new();

        // Header toolbar
        let toolbar = h_flex()
            .w_full()
            .justify_between()
            .gap(px(8.))
            .flex_wrap()
            .child(
                Label::new(t!("mcp-about"))
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            )
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(
                        Button::new("mcp-refresh", t!("mcp-refresh"))
                            .icon(IconName::Refresh)
                            .size(ButtonSize::Compact)
                            .loading(page.mcp.loading)
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.load_mcp_overview(true, cx);
                            })),
                    )
                    .child(
                        Button::new("mcp-toggle-add", t!("mcp-add"))
                            .icon(IconName::Plus)
                            .size(ButtonSize::Compact)
                            .style(if page.mcp.adding {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .toggle_state(page.mcp.adding)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(page) = &mut this.settings_page {
                                    page.mcp.adding = !page.mcp.adding;
                                    cx.notify();
                                }
                            })),
                    ),
            );
        elements.push(toolbar.into_any_element());

        if let Some((msg, is_err)) = &page.mcp.message {
            elements.push(
                h_flex()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .bg(if *is_err {
                        colors.error_background
                    } else {
                        colors.success_background
                    })
                    .child(
                        Icon::new(if *is_err {
                            IconName::Warning
                        } else {
                            IconName::Check
                        })
                        .size(IconSize::XSmall)
                        .color(if *is_err {
                            Color::Error
                        } else {
                            Color::Success
                        }),
                    )
                    .child(Label::new(msg.clone()).size(LabelSize::Small))
                    .into_any_element(),
            );
        }

        if page.mcp.adding {
            elements.push(self.render_mcp_add_form(page, has_project, sub_bg, cx));
        }

        let Some(overview) = &page.mcp.overview else {
            return elements;
        };

        for err in &overview.errors {
            elements.push(
                h_flex()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(8.))
                    .bg(colors.warning_background)
                    .child(
                        Icon::new(IconName::Warning)
                            .size(IconSize::XSmall)
                            .color(Color::Warning),
                    )
                    .child(Label::new(err.clone()).size(LabelSize::Small))
                    .into_any_element(),
            );
        }

        if overview.servers.is_empty() {
            elements.push(
                v_flex()
                    .gap(px(4.))
                    .p(px(12.))
                    .rounded(px(8.))
                    .bg(sub_bg)
                    .child(
                        Label::new(t!("mcp-empty"))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                    .child(
                        Label::new(sessions::display_path(&overview.global_path))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .into_any_element(),
            );
            return elements;
        }

        for (idx, (cfg, status)) in overview.servers.iter().enumerate() {
            let name = cfg.name.clone();
            let scope = cfg.scope;
            let enabled = cfg.enabled;
            let is_http = matches!(cfg.transport, McpTransport::Http { .. });
            let scope_label = match (cfg.scope, cfg.is_project_override) {
                (McpScope::Project, _) => t!("mcp-scope-project"),
                (McpScope::Global, true) => t!("mcp-scope-override"),
                (McpScope::Global, false) => t!("mcp-scope-global"),
            };
            let transport_label = match &cfg.transport {
                McpTransport::Stdio { command, args, .. } => {
                    if args.is_empty() {
                        format!("stdio · {command}")
                    } else {
                        format!("stdio · {command} {}", args.join(" "))
                    }
                }
                McpTransport::Http { url, .. } => format!("HTTP · {url}"),
            };
            let (dot_color, status_text) = match status {
                Some(st) if st.state == "connected" => (
                    Color::Success,
                    t!("mcp-status-connected", count = st.tool_count),
                ),
                Some(st) if st.needs_auth => (Color::Warning, t!("mcp-status-auth")),
                Some(_) if !cfg.enabled => (Color::Muted, t!("wallpaper-off")),
                Some(st) => (Color::Error, st.state.clone()),
                None if !cfg.enabled => (Color::Muted, t!("wallpaper-off")),
                None => (Color::Muted, t!("mcp-status-unprobed")),
            };

            let card = v_flex()
                .id(("mcp-card", idx))
                .gap(px(8.))
                .p(px(12.))
                .rounded(px(8.))
                .bg(sub_bg)
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .gap(px(8.))
                        .flex_wrap()
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w(px(160.))
                                .gap(px(6.))
                                .child(Indicator::dot(dot_color))
                                .child(Label::new(cfg.name.clone()).weight(FontWeight::SEMIBOLD))
                                .child(
                                    Label::new(scope_label)
                                        .size(LabelSize::XSmall)
                                        .color(Color::Muted),
                                )
                                .child(
                                    Label::new(status_text)
                                        .size(LabelSize::XSmall)
                                        .color(dot_color),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap(px(4.))
                                .child(
                                    Button::new(
                                        ("mcp-enable", idx),
                                        if enabled {
                                            t!("wallpaper-on")
                                        } else {
                                            t!("wallpaper-off")
                                        },
                                    )
                                    .size(ButtonSize::Compact)
                                    .style(if enabled {
                                        ButtonStyle::Filled
                                    } else {
                                        ButtonStyle::Subtle
                                    })
                                    .toggle_state(enabled)
                                    .disabled(busy)
                                    .on_click(cx.listener({
                                        let name = name.clone();
                                        move |this, _, _, cx| {
                                            this.toggle_mcp_flags(
                                                name.clone(),
                                                scope,
                                                Some(!enabled),
                                                None,
                                                cx,
                                            );
                                        }
                                    })),
                                )
                                .when(is_http, |row| {
                                    let needs_auth =
                                        status.as_ref().is_some_and(|st| st.needs_auth);
                                    row.child(
                                        Button::new(("mcp-login", idx), t!("mcp-login"))
                                            .size(ButtonSize::Compact)
                                            .style(if needs_auth {
                                                ButtonStyle::Tinted(TintColor::Accent)
                                            } else {
                                                ButtonStyle::Subtle
                                            })
                                            .loading(
                                                page.mcp.busy.as_deref() == Some(name.as_str()),
                                            )
                                            .disabled(busy)
                                            .on_click(cx.listener({
                                                let name = name.clone();
                                                move |this, _, _, cx| {
                                                    this.run_mcp_auth(
                                                        name.clone(),
                                                        scope,
                                                        true,
                                                        cx,
                                                    );
                                                }
                                            })),
                                    )
                                    .child(
                                        Button::new(("mcp-logout", idx), t!("mcp-logout"))
                                            .size(ButtonSize::Compact)
                                            .style(ButtonStyle::Subtle)
                                            .disabled(busy)
                                            .on_click(cx.listener({
                                                let name = name.clone();
                                                move |this, _, _, cx| {
                                                    this.run_mcp_auth(
                                                        name.clone(),
                                                        scope,
                                                        false,
                                                        cx,
                                                    );
                                                }
                                            })),
                                    )
                                })
                                .when(!cfg.is_project_override, |row| {
                                    row.child(
                                        IconButton::new(("mcp-rm", idx), IconName::Trash)
                                            .size(ButtonSize::Compact)
                                            .disabled(busy)
                                            .tooltip(Tooltip::text(t!("mcp-remove")))
                                            .on_click(cx.listener({
                                                let name = name.clone();
                                                move |this, _, _, cx| {
                                                    this.remove_mcp_server(name.clone(), scope, cx);
                                                }
                                            })),
                                    )
                                }),
                        ),
                )
                .child(
                    Label::new(transport_label)
                        .size(LabelSize::XSmall)
                        .color(Color::Muted)
                        .truncate(),
                )
                .when_some(cfg.description.clone(), |card, desc| {
                    card.child(Label::new(desc).size(LabelSize::Small))
                })
                .when_some(
                    status.as_ref().and_then(|st| st.error.clone()),
                    |card, err| {
                        card.child(Label::new(err).size(LabelSize::XSmall).color(Color::Error))
                    },
                )
                .child(
                    h_flex()
                        .gap(px(4.))
                        .flex_wrap()
                        .child(
                            Label::new(t!("mcp-exposure"))
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        )
                        .children(
                            McpExposure::ALL
                                .into_iter()
                                .enumerate()
                                .map(|(e_idx, exp)| {
                                    let selected = cfg.exposure == exp;
                                    let name = name.clone();
                                    Button::new(("mcp-exp", idx * 10 + e_idx), exp.as_str())
                                        .size(ButtonSize::Compact)
                                        .style(if selected {
                                            ButtonStyle::Filled
                                        } else {
                                            ButtonStyle::Subtle
                                        })
                                        .toggle_state(selected)
                                        .disabled(busy)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if !selected {
                                                this.toggle_mcp_flags(
                                                    name.clone(),
                                                    scope,
                                                    None,
                                                    Some(exp),
                                                    cx,
                                                );
                                            }
                                        }))
                                }),
                        ),
                );
            elements.push(card.into_any_element());
        }

        elements
    }

    fn render_mcp_add_form(
        &self,
        page: &SettingsPage,
        has_project: bool,
        sub_bg: gpui::Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = &cx.theme().colors;
        let box_style = |input: Entity<TextInput>| {
            div()
                .flex_1()
                .min_w(px(120.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.border)
                .bg(colors.editor_background)
                .key_context(SETTINGS_FIELD_CONTEXT)
                .child(input)
        };
        let pill = |id: &'static str, label: String, active: bool, apply: fn(&mut McpPageState)| {
            Button::new(id, label)
                .size(ButtonSize::Compact)
                .style(if active {
                    ButtonStyle::Filled
                } else {
                    ButtonStyle::Subtle
                })
                .toggle_state(active)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(p) = &mut this.settings_page {
                        apply(&mut p.mcp);
                    }
                    cx.notify();
                }))
        };
        v_flex()
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(colors.border)
            .bg(sub_bg)
            .child(
                h_flex()
                    .gap(px(6.))
                    .flex_wrap()
                    .child(pill(
                        "mcp-add-stdio",
                        "Stdio".into(),
                        !page.mcp.add_http,
                        |m| {
                            m.add_http = false;
                        },
                    ))
                    .child(pill(
                        "mcp-add-http",
                        "HTTP".into(),
                        page.mcp.add_http,
                        |m| {
                            m.add_http = true;
                        },
                    ))
                    .when(has_project, |row| {
                        row.child(pill(
                            "mcp-add-global",
                            t!("mcp-scope-global"),
                            page.mcp.add_scope == McpScope::Global,
                            |m| m.add_scope = McpScope::Global,
                        ))
                        .child(pill(
                            "mcp-add-project",
                            t!("mcp-scope-project"),
                            page.mcp.add_scope == McpScope::Project,
                            |m| m.add_scope = McpScope::Project,
                        ))
                    }),
            )
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(Label::new(t!("mcp-name")).size(LabelSize::Small))
                    .child(box_style(page.mcp.name_input.clone())),
            )
            .when(!page.mcp.add_http, |form| {
                form.child(
                    h_flex()
                        .gap(px(8.))
                        .child(Label::new(t!("mcp-command")).size(LabelSize::Small))
                        .child(box_style(page.mcp.command_input.clone())),
                )
                .child(
                    h_flex()
                        .gap(px(8.))
                        .child(Label::new(t!("mcp-args")).size(LabelSize::Small))
                        .child(box_style(page.mcp.args_input.clone())),
                )
            })
            .when(page.mcp.add_http, |form| {
                form.child(
                    h_flex()
                        .gap(px(8.))
                        .child(Label::new("URL").size(LabelSize::Small))
                        .child(box_style(page.mcp.url_input.clone())),
                )
                .child(
                    h_flex()
                        .gap(px(8.))
                        .child(Label::new(t!("mcp-bearer-env")).size(LabelSize::Small))
                        .child(box_style(page.mcp.bearer_input.clone())),
                )
            })
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(Label::new(t!("mcp-desc")).size(LabelSize::Small))
                    .child(box_style(page.mcp.desc_input.clone())),
            )
            .child(
                h_flex()
                    .gap(px(4.))
                    .flex_wrap()
                    .child(
                        Label::new(t!("mcp-exposure"))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                    .children(McpExposure::ALL.into_iter().enumerate().map(|(idx, exp)| {
                        let selected = page.mcp.add_exposure == exp;
                        Button::new(("mcp-add-exp", idx), exp.as_str())
                            .size(ButtonSize::Compact)
                            .style(if selected {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .toggle_state(selected)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(p) = &mut this.settings_page {
                                    p.mcp.add_exposure = exp;
                                    cx.notify();
                                }
                            }))
                    })),
            )
            .child(
                h_flex()
                    .justify_end()
                    .gap(px(6.))
                    .child(
                        Button::new("mcp-add-cancel", t!("hub-cancel"))
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(p) = &mut this.settings_page {
                                    p.mcp.adding = false;
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        Button::new("mcp-add-save", t!("mcp-save"))
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Filled)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_new_mcp_server(cx);
                            })),
                    ),
            )
            .into_any_element()
    }
}
