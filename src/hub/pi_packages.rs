//! [INPUT]: 当前项目选择的 Pi 程序、配置目录和用户输入的包来源。
//! [OUTPUT]: 显示已有包、包内资源开关矩阵与官方包检索安装，零终端调整扩展/技能/提示/主题。
//! [POS]: 包与资源操作由窗口持有。关闭设置不丢失运行状态。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, FontWeight, div, px};

use super::{HubView, InstallationState, SETTINGS_FIELD_CONTEXT, SettingsPage, open_in_editor};
use crate::pi::context_files::{self, ContextScope};
use crate::pi::sdk::{ResourceItem, ResourceToggleRequest};
use crate::pi_config::{self, BUILTIN_EXTENSIONS, InstalledPackage};
use crate::sessions;
use crate::ui::prelude::*;

#[derive(Clone)]
enum PackageAction {
    Install(String),
    Remove(String),
    Update,
}

impl HubView {
    fn package_installation(&self, cx: &gpui::App) -> Option<crate::pi::Installation> {
        let key = if self
            .settings_page
            .as_ref()
            .is_some_and(|p| p.pi.scope == pi_config::PiScope::TerminalGlobal)
        {
            None
        } else {
            self.viewed_setup(cx)
        };
        match self.setups.get(&key).map(|s| &s.installation) {
            Some(InstallationState::Ready(install)) => Some(install.clone()),
            _ => None,
        }
    }

    pub(super) fn run_pi_package_install(&mut self, source: String, cx: &mut Context<Self>) {
        let source = source.trim();
        if !source.is_empty() {
            self.start_package_job(PackageAction::Install(source.to_owned()), cx);
        }
    }

    pub(super) fn run_pi_package_remove(&mut self, source: String, cx: &mut Context<Self>) {
        self.start_package_job(PackageAction::Remove(source), cx);
    }

    pub(super) fn run_pi_packages_update(&mut self, cx: &mut Context<Self>) {
        self.start_package_job(PackageAction::Update, cx);
    }

    fn start_package_job(&mut self, action: PackageAction, cx: &mut Context<Self>) {
        if self.pi_updating.is_some() || self.package_job.is_some() || !self.reloading.is_empty() {
            return;
        }
        let installation = self.package_installation(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let Some(install) = installation else {
            page.pi.pkg_message = Some((t!("pi-not-found"), true));
            cx.notify();
            return;
        };
        let scope = page.pi.scope.clone();
        let requested = scope.clone();
        self.package_job = Some(match &action {
            PackageAction::Install(source) => t!("pi-pkg-installing", source = source.clone()),
            PackageAction::Remove(source) => t!("pi-pkg-removing", source = source.clone()),
            PackageAction::Update => t!("pi-pkg-updating"),
        });
        page.pi.pkg_message = None;
        let (sender, work) = futures::channel::oneshot::channel();
        let job = action.clone();
        std::thread::spawn(move || {
            let result = match &job {
                PackageAction::Install(source) => {
                    pi_config::run_install_package(&install, scope, source)
                }
                PackageAction::Remove(source) => {
                    pi_config::run_remove_package(&install, scope, source)
                }
                PackageAction::Update => pi_config::run_update_packages(&install, scope),
            };
            sender.send(result).ok();
        });
        cx.spawn(async move |this, cx| {
            let result = work
                .await
                .unwrap_or_else(|_| Err(t!("pi-pkg-command-failed")));
            this.update(cx, |this, cx| {
                this.package_job = None;
                let failed = result.is_err();
                let message = match result {
                    Ok(_) => match &action {
                        PackageAction::Install(source) => {
                            t!("pi-pkg-installed", source = source.clone())
                        }
                        PackageAction::Remove(source) => {
                            t!("pi-pkg-removed", source = source.clone())
                        }
                        PackageAction::Update => t!("pi-pkg-updated"),
                    },
                    Err(error) => sessions::one_line(&error, 160),
                };
                let mut refresh_resources = false;
                if let Some(page) = &mut this.settings_page
                    && page.pi.scope == requested
                {
                    page.pi.reload_from_disk(cx);
                    refresh_resources = !failed && page.pi.resources_open;
                    if let PackageAction::Install(source) = &action
                        && !failed
                        && page.pi.install_input.read(cx).text().trim() == source
                    {
                        page.pi
                            .install_input
                            .update(cx, |ti, cx| ti.set_text("", cx));
                    }
                    page.pi.pkg_message = Some((message, failed));
                } else {
                    this.notice =
                        Some((message, if failed { Color::Error } else { Color::Success }));
                }
                if refresh_resources {
                    this.load_pi_resources(cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub(super) fn prompt_local_pi_package(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t!("pi-pkg-pick-local").into()),
        });
        self._prompt_task = cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = paths.await
                && let Some(dir) = paths.into_iter().next()
            {
                this.update(cx, |this, cx| {
                    this.run_pi_package_install(dir.display().to_string(), cx);
                })
                .ok();
            }
        });
    }

    fn project_trust_for_resources(
        install: &crate::pi::Installation,
        agent: &std::path::Path,
        project: Option<&std::path::Path>,
    ) -> bool {
        let Some(project) = project else {
            return false;
        };
        match crate::pi::trust::Trust::override_flag(&install.launch.args) {
            Some("--approve" | "-a") => true,
            Some("--no-approve" | "-na") => false,
            _ => crate::pi::trust::Trust::load(agent, project)
                .is_ok_and(|trust| trust.saved.is_some_and(|(_, allowed)| allowed)),
        }
    }

    pub(super) fn load_pi_resources(&mut self, cx: &mut Context<Self>) {
        let Some(install) = self.package_installation(cx) else {
            if let Some(page) = &mut self.settings_page {
                page.pi.resources_error = Some(t!("pi-not-found"));
                cx.notify();
            }
            return;
        };
        let project = self.viewed_project(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let Some(agent) = page.pi.scope.agent_dir() else {
            page.pi.resources_error = Some(t!("pi-cfg-no-path"));
            cx.notify();
            return;
        };
        let requested = page.pi.scope.clone();
        page.pi.resources_loading = true;
        page.pi.resources_error = None;
        let work = cx.background_spawn(async move {
            let trusted = Self::project_trust_for_resources(&install, &agent, project.as_deref());
            crate::pi::sdk::list_resources(&install, project.as_deref(), &agent, trusted)
        });
        page.pi._resources_task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page
                    && page.pi.scope == requested
                {
                    page.pi.resources_loading = false;
                    match result {
                        Ok(catalog) => {
                            if !catalog.has_project {
                                page.pi.resources_project_scope = false;
                            }
                            page.pi.resources_catalog = Some(catalog);
                            page.pi.resources_error = None;
                        }
                        Err(err) => {
                            page.pi.resources_error = Some(err);
                        }
                    }
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn toggle_pi_resource(&mut self, item: ResourceItem, cx: &mut Context<Self>) {
        let Some(install) = self.package_installation(cx) else {
            return;
        };
        let project = self.viewed_project(cx);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        if page.pi.resources_loading {
            return;
        }
        let Some(agent) = page.pi.scope.agent_dir() else {
            page.pi.resources_error = Some(t!("pi-cfg-no-path"));
            cx.notify();
            return;
        };
        let requested = page.pi.scope.clone();
        let write_scope = if page.pi.resources_project_scope
            && page
                .pi
                .resources_catalog
                .as_ref()
                .is_some_and(|c| c.has_project)
        {
            "project"
        } else {
            "user"
        }
        .to_string();
        let req = ResourceToggleRequest {
            write_scope,
            enabled: !item.enabled,
            item,
        };
        page.pi.resources_loading = true;
        page.pi.resources_error = None;
        let work = cx.background_spawn(async move {
            let trusted = Self::project_trust_for_resources(&install, &agent, project.as_deref());
            crate::pi::sdk::toggle_resource(&install, project.as_deref(), &agent, trusted, &req)
        });
        page.pi._resources_task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page
                    && page.pi.scope == requested
                {
                    page.pi.resources_loading = false;
                    match result {
                        Ok(catalog) => {
                            page.pi.resources_catalog = Some(catalog);
                            page.pi.resources_error = None;
                            page.pi.reload_from_disk(cx);
                            page.pi.pkg_message = Some((t!("pi-pkg-configured"), false));
                        }
                        Err(err) => {
                            page.pi.resources_error = Some(err);
                        }
                    }
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn search_pi_registry(&mut self, query: Option<String>, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        if page.pi.registry_loading {
            return;
        }
        let q = match query {
            Some(q) => {
                page.pi
                    .search_input
                    .update(cx, |ti, cx| ti.set_text(q.clone(), cx));
                q
            }
            None => page.pi.search_input.read(cx).text().trim().to_string(),
        };
        page.pi.registry_loading = true;
        page.pi.registry_error = None;
        let work = cx.background_spawn(async move { pi_config::search_official_packages(&q) });
        page.pi._search_task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.pi.registry_loading = false;
                    match result {
                        Ok(list) => {
                            page.pi.registry_results = list;
                            page.pi.registry_error = None;
                        }
                        Err(err) => {
                            page.pi.registry_error = Some(err);
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn render_pi_plugins_section(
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
        let busy = self.package_job.is_some() || self.pi_updating.is_some();
        let installed: Vec<InstalledPackage> = pi_config::installed_packages(&page.pi.json);

        let mut elements: Vec<AnyElement> = Vec::new();
        elements.push(self.render_scope_bar(page, "pi-pkg", false, cx));

        // Status / busy feedback banner.
        if let Some(status) = &self.package_job {
            elements.push(
                h_flex()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .bg(colors.info_background)
                    .child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
                    .child(Label::new(status.clone()).size(LabelSize::Small))
                    .into_any_element(),
            );
        } else if let Some((msg, is_err)) = &page.pi.pkg_message {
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

        // Part A: 4 Official Pi built-in extensions.
        let builtin_block = v_flex()
            .gap(px(4.))
            .child(
                div()
                    .px(px(4.))
                    .pt(px(4.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.text_muted)
                    .child(t!("pi-ext-builtins-title")),
            )
            .children(BUILTIN_EXTENSIONS.iter().map(|&(name, desc_key)| {
                let enabled = pi_config::is_builtin_extension_enabled(&page.pi.json, name);
                let desc = match desc_key {
                    "pi-ext-mcp-desc" => t!("pi-ext-mcp-desc"),
                    "pi-ext-codemode-desc" => t!("pi-ext-codemode-desc"),
                    "pi-ext-tool-search-desc" => t!("pi-ext-tool-search-desc"),
                    _ => t!("pi-ext-llama-desc"),
                };
                h_flex()
                    .w_full()
                    .justify_between()
                    .gap(px(12.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .bg(sub_bg)
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(1.))
                            .child(Label::new(name).size(LabelSize::Small))
                            .child(Label::new(desc).size(LabelSize::XSmall).color(Color::Muted)),
                    )
                    .child(
                        Button::new(
                            gpui::ElementId::Name(format!("pi-builtin-{name}").into()),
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
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_pi_builtin_ext(name, cx);
                        })),
                    )
            }));
        elements.push(builtin_block.into_any_element());

        // Part B: Installed packages + clean uninstall + update all.
        let installed_header = h_flex()
            .w_full()
            .flex_wrap()
            .gap(px(6.))
            .justify_between()
            .px(px(4.))
            .pt(px(6.))
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.text_muted)
                    .child(t!("pi-pkg-installed-title", count = installed.len())),
            )
            .child(div().flex_1())
            .child(
                Button::new("pi-package-resources", t!("pi-pkg-config"))
                    .icon(IconName::ListTree)
                    .size(ButtonSize::Compact)
                    .style(if page.pi.resources_open {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(page.pi.resources_open)
                    .disabled(
                        busy || !self.reloading.is_empty()
                            || self.package_installation(cx).is_none(),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        let open = if let Some(page) = &mut this.settings_page {
                            page.pi.resources_open = !page.pi.resources_open;
                            page.pi.resources_open
                        } else {
                            false
                        };
                        if open {
                            this.load_pi_resources(cx);
                        } else {
                            cx.notify();
                        }
                    })),
            )
            .when(!installed.is_empty(), |this| {
                this.child(
                    Button::new("pi-pkg-update-all", t!("pi-pkg-update-all"))
                        .icon(IconName::Refresh)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.run_pi_packages_update(cx);
                        })),
                )
            });

        let installed_list = if installed.is_empty() {
            div()
                .px(px(10.))
                .py(px(10.))
                .rounded(px(8.))
                .bg(sub_bg)
                .child(
                    Label::new(t!("pi-pkg-none-installed"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .into_any_element()
        } else {
            v_flex()
                .gap(px(5.))
                .children(installed.iter().enumerate().map(|(idx, pkg)| {
                    let source = pkg.source.clone();
                    h_flex()
                        .id(("pi-installed-pkg", idx))
                        .w_full()
                        .justify_between()
                        .gap(px(8.))
                        .px(px(10.))
                        .py(px(7.))
                        .rounded(px(8.))
                        .bg(sub_bg)
                        .child(
                            v_flex()
                                .flex_1()
                                .w_full()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .w_full()
                                        .text_size(px(12.))
                                        .truncate()
                                        .child(pkg.source.clone()),
                                )
                                .when(pkg.filtered, |row| {
                                    row.child(
                                        Label::new(t!("pi-pkg-filtered-note"))
                                            .size(LabelSize::XSmall)
                                            .color(Color::Muted),
                                    )
                                }),
                        )
                        .child(
                            Button::new(("pi-pkg-remove", idx), t!("pi-pkg-uninstall"))
                                .icon(IconName::Trash)
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Tinted(TintColor::Error))
                                .disabled(busy)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.run_pi_package_remove(source.clone(), cx);
                                })),
                        )
                }))
                .into_any_element()
        };
        elements.push(installed_header.into_any_element());
        elements.push(installed_list);

        if page.pi.resources_open {
            elements.push(self.render_pi_resources_matrix(page, sub_bg, cx));
        }

        // Part C: Direct install from npm / git / URL / local folder.
        let manual_install = h_flex()
            .w_full()
            .gap(px(6.))
            .pt(px(4.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .rounded(px(6.))
                    .bg(sub_bg)
                    .key_context(SETTINGS_FIELD_CONTEXT)
                    .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                        let text = this
                            .settings_page
                            .as_ref()
                            .map(|p| p.pi.install_input.read(cx).text().to_string())
                            .unwrap_or_default();
                        this.run_pi_package_install(text, cx);
                    }))
                    .child(page.pi.install_input.clone()),
            )
            .child(
                Button::new("pi-pkg-install-btn", t!("pi-pkg-install"))
                    .icon(IconName::Plus)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Filled)
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let text = this
                            .settings_page
                            .as_ref()
                            .map(|p| p.pi.install_input.read(cx).text().to_string())
                            .unwrap_or_default();
                        this.run_pi_package_install(text, cx);
                    })),
            )
            .child(
                Button::new("pi-pkg-local-btn", t!("pi-pkg-pick-local"))
                    .icon(IconName::FolderOpen)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.prompt_local_pi_package(cx);
                    })),
            );
        elements.push(manual_install.into_any_element());

        // Part D: Official Pi Package Gallery (npm keywords:pi-package).
        let presets: [(&str, String); 5] = [
            ("", t!("pi-pkg-tag-popular")),
            ("web", t!("pi-pkg-tag-web")),
            ("mcp", "MCP".into()),
            ("subagent", t!("pi-pkg-tag-subagent")),
            ("memory", t!("pi-pkg-tag-memory")),
        ];
        let gallery_header =
            v_flex()
                .gap(px(6.))
                .pt(px(8.))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .px(px(4.))
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors.text_muted)
                                .child(t!("pi-pkg-gallery-title")),
                        )
                        .child(
                            Button::new("pi-pkg-open-gallery", "pi.dev/packages")
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(|_, _, cx| cx.open_url("https://pi.dev/packages")),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap(px(6.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .rounded(px(6.))
                                .bg(sub_bg)
                                .key_context(SETTINGS_FIELD_CONTEXT)
                                .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                                    this.search_pi_registry(None, cx);
                                }))
                                .child(page.pi.search_input.clone()),
                        )
                        .child(
                            Button::new("pi-pkg-search-btn", t!("pi-pkg-search"))
                                .icon(IconName::Search)
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Filled)
                                .loading(page.pi.registry_loading)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.search_pi_registry(None, cx);
                                })),
                        ),
                )
                .child(h_flex().gap(px(4.)).flex_wrap().children(
                    presets.into_iter().enumerate().map(|(idx, (kw, label))| {
                        let kw = kw.to_string();
                        Button::new(("pi-pkg-preset", idx), label)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.search_pi_registry(Some(kw.clone()), cx);
                            }))
                    }),
                ));
        elements.push(gallery_header.into_any_element());

        if let Some(err) = &page.pi.registry_error {
            elements.push(
                Label::new(err.clone())
                    .size(LabelSize::Small)
                    .color(Color::Error)
                    .into_any_element(),
            );
        } else if page.pi.registry_loading {
            elements.push(
                h_flex()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(10.))
                    .child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
                    .child(
                        Label::new(t!("pi-pkg-searching"))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                    .into_any_element(),
            );
        } else if !page.pi.registry_results.is_empty() {
            let cards =
                v_flex()
                    .gap(px(5.))
                    .children(
                        page.pi
                            .registry_results
                            .iter()
                            .enumerate()
                            .map(|(idx, pkg)| {
                                let already =
                                    pi_config::is_npm_package_installed(&installed, &pkg.name);
                                let source_for_btn = if already {
                                    installed
                                        .iter()
                                        .find(|i| {
                                            i.source.strip_prefix("npm:").is_some_and(|s| {
                                                s == pkg.name
                                                    || s.starts_with(&format!("{}@", pkg.name))
                                            })
                                        })
                                        .map(|i| i.source.clone())
                                        .unwrap_or_else(|| pkg.npm_source.clone())
                                } else {
                                    pkg.npm_source.clone()
                                };
                                let homepage = pkg.homepage.clone();
                                h_flex()
                                    .id(("pi-reg-pkg", idx))
                                    .w_full()
                                    .justify_between()
                                    .gap(px(10.))
                                    .px(px(10.))
                                    .py(px(8.))
                                    .rounded(px(8.))
                                    .bg(sub_bg)
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .w_full()
                                            .min_w(px(0.))
                                            .overflow_hidden()
                                            .gap(px(2.))
                                            .child(
                                                h_flex()
                                                    .gap(px(6.))
                                                    .child(
                                                        div()
                                                            .text_size(px(12.))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .truncate()
                                                            .child(pkg.name.clone()),
                                                    )
                                                    .when(!pkg.version.is_empty(), |row| {
                                                        row.child(
                                                            Label::new(format!("v{}", pkg.version))
                                                                .size(LabelSize::XSmall)
                                                                .color(Color::Muted),
                                                        )
                                                    }),
                                            )
                                            .when(!pkg.description.is_empty(), |col| {
                                                col.child(
                                                    div()
                                                        .w_full()
                                                        .text_size(px(11.))
                                                        .text_color(colors.text_muted)
                                                        .truncate()
                                                        .child(pkg.description.clone()),
                                                )
                                            }),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_none()
                                            .gap(px(4.))
                                            .when_some(homepage, |row, url| {
                                                row.child(
                                                    IconButton::new(
                                                        ("pi-reg-link", idx),
                                                        IconName::Info,
                                                    )
                                                    .size(ButtonSize::Compact)
                                                    .icon_size(IconSize::XSmall)
                                                    .tooltip(Tooltip::text(url.clone()))
                                                    .on_click(move |_, _, cx| cx.open_url(&url)),
                                                )
                                            })
                                            .child(if already {
                                                Button::new(
                                                    ("pi-reg-rm", idx),
                                                    t!("pi-pkg-uninstall"),
                                                )
                                                .size(ButtonSize::Compact)
                                                .style(ButtonStyle::Tinted(TintColor::Error))
                                                .disabled(busy)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.run_pi_package_remove(
                                                        source_for_btn.clone(),
                                                        cx,
                                                    );
                                                }))
                                            } else {
                                                Button::new(
                                                    ("pi-reg-add", idx),
                                                    t!("pi-pkg-install"),
                                                )
                                                .size(ButtonSize::Compact)
                                                .style(ButtonStyle::Filled)
                                                .disabled(busy)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.run_pi_package_install(
                                                        source_for_btn.clone(),
                                                        cx,
                                                    );
                                                }))
                                            }),
                                    )
                            }),
                    );
            elements.push(cards.into_any_element());
        } else {
            elements.push(
                div()
                    .px(px(10.))
                    .py(px(10.))
                    .rounded(px(8.))
                    .bg(sub_bg)
                    .child(
                        Label::new(t!("pi-pkg-gallery-hint"))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                    .into_any_element(),
            );
        }

        elements
    }

    fn render_pi_resources_matrix(
        &self,
        page: &SettingsPage,
        sub_bg: gpui::Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = &cx.theme().colors;
        let loading = page.pi.resources_loading;
        let query = page
            .pi
            .resources_filter
            .read(cx)
            .text()
            .trim()
            .to_ascii_lowercase();
        let has_project = page
            .pi
            .resources_catalog
            .as_ref()
            .is_some_and(|c| c.has_project);
        let project_scope = page.pi.resources_project_scope && has_project;

        let scope_btn = |id: &'static str, label: String, project: bool| {
            let active = project_scope == project;
            Button::new(id, label)
                .size(ButtonSize::Compact)
                .style(if active {
                    ButtonStyle::Filled
                } else {
                    ButtonStyle::Subtle
                })
                .toggle_state(active)
                .disabled(loading)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(page) = &mut this.settings_page {
                        page.pi.resources_project_scope = project;
                        cx.notify();
                    }
                }))
        };

        let mut panel = v_flex()
            .gap(px(8.))
            .p(px(10.))
            .rounded(px(8.))
            .bg(sub_bg)
            .child(
                h_flex()
                    .w_full()
                    .gap(px(6.))
                    .flex_wrap()
                    .when(has_project, |row| {
                        row.child(scope_btn("pi-res-user", t!("pi-res-scope-global"), false))
                            .child(scope_btn("pi-res-proj", t!("pi-res-scope-project"), true))
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(140.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.editor_background)
                            .child(page.pi.resources_filter.clone()),
                    )
                    .child(
                        IconButton::new("pi-res-refresh", IconName::Refresh)
                            .size(ButtonSize::Compact)
                            .loading(loading)
                            .disabled(loading)
                            .on_click(cx.listener(|this, _, _, cx| this.load_pi_resources(cx))),
                    ),
            );

        if let Some(err) = &page.pi.resources_error {
            panel = panel.child(
                Label::new(err.clone())
                    .size(LabelSize::Small)
                    .color(Color::Error),
            );
        }

        if loading && page.pi.resources_catalog.is_none() {
            panel = panel.child(
                h_flex()
                    .gap(px(8.))
                    .py(px(4.))
                    .child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
                    .child(
                        Label::new(t!("pi-res-loading"))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    ),
            );
            return panel.into_any_element();
        }

        let Some(catalog) = &page.pi.resources_catalog else {
            return panel.into_any_element();
        };

        let mut shown = 0usize;
        for (g_idx, group) in catalog.groups.iter().enumerate() {
            let matching: Vec<&ResourceItem> = group
                .items
                .iter()
                .filter(|item| {
                    query.is_empty()
                        || item.display_name.to_ascii_lowercase().contains(&query)
                        || item.resource_type.to_ascii_lowercase().contains(&query)
                        || group.label.to_ascii_lowercase().contains(&query)
                })
                .collect();
            if matching.is_empty() {
                continue;
            }
            shown += matching.len();
            let mut group_col = v_flex().gap(px(4.)).child(
                Label::new(group.label.clone())
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
                    .weight(FontWeight::MEDIUM),
            );
            for (i_idx, item) in matching.into_iter().enumerate() {
                let kind_label = match item.resource_type.as_str() {
                    "extensions" => t!("pi-res-ext"),
                    "skills" => t!("pi-res-skill"),
                    "prompts" => t!("pi-res-prompt"),
                    "themes" => t!("pi-res-theme"),
                    other => other.to_string(),
                };
                let editable = project_scope || item.scope == "user";
                let item_owned = item.clone();
                group_col = group_col.child(
                    h_flex()
                        .id(("pi-res-item", g_idx * 1000 + i_idx))
                        .w_full()
                        .justify_between()
                        .gap(px(8.))
                        .px(px(6.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(6.))
                                .child(
                                    Label::new(kind_label)
                                        .size(LabelSize::XSmall)
                                        .color(Color::Accent),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .text_size(px(12.))
                                        .truncate()
                                        .child(item.display_name.clone()),
                                ),
                        )
                        .child(
                            Button::new(
                                ("pi-res-toggle", g_idx * 1000 + i_idx),
                                if item.enabled {
                                    t!("wallpaper-on")
                                } else {
                                    t!("wallpaper-off")
                                },
                            )
                            .size(ButtonSize::Compact)
                            .style(if item.enabled {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .toggle_state(item.enabled)
                            .disabled(loading || !editable)
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.toggle_pi_resource(item_owned.clone(), cx);
                                },
                            )),
                        ),
                );
            }
            panel = panel.child(group_col);
        }

        if shown == 0 {
            panel = panel.child(
                Label::new(t!("pi-res-empty"))
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            );
        }

        let ctx_files = {
            let agent_dir = page.pi.scope.agent_dir();
            let project_dir = self.viewed_project(cx);
            let cache_key = (agent_dir.clone(), project_dir.clone());
            let mut cache = page.context_files_cache.borrow_mut();
            if let Some((cached_key, cached_list)) = cache.as_ref()
                && cached_key == &cache_key
            {
                cached_list.clone()
            } else {
                let fresh = context_files::discover(agent_dir.as_deref(), project_dir.as_deref());
                *cache = Some((cache_key, fresh.clone()));
                fresh
            }
        };
        if !ctx_files.is_empty() {
            let mut ctx_col = v_flex().gap(px(4.)).pt(px(4.)).child(
                Label::new(t!("pi-res-context-title"))
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
                    .weight(FontWeight::MEDIUM),
            );
            for (c_idx, item) in ctx_files.into_iter().enumerate() {
                let scope = match item.scope {
                    ContextScope::Global => t!("pi-res-context-global"),
                    ContextScope::Project => t!("pi-res-context-project"),
                };
                let open_path = item.path.clone();
                let label = sessions::display_path(&item.path);
                ctx_col = ctx_col.child(
                    h_flex()
                        .id(("pi-ctx-file", c_idx))
                        .w_full()
                        .gap(px(6.))
                        .px(px(6.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|s| s.bg(colors.element_hover))
                        .on_click(move |_, _, _| open_in_editor(&open_path))
                        .child(
                            Label::new(scope)
                                .size(LabelSize::XSmall)
                                .color(Color::Accent),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(12.))
                                .truncate()
                                .child(label),
                        ),
                );
            }
            panel = panel.child(ctx_col);
        }

        panel.into_any_element()
    }
}
