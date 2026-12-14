//! Full Pi Engine Settings + Pi Package/Plugin Manager inside iqpi Settings.
//!
//! Lets the user configure every Pi CLI setting (for either iqpi's isolated
//! `D:\iqpi\agent` or the terminal's global `~/.pi/agent`) and install/remove
//! official or community Pi packages without ever opening a terminal.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::{AnyElement, Context, Entity, FontWeight, SharedString, Task, div, px};
use serde_json::{Value, json};

use super::wallpaper_page::borderless_row;
use super::{HubView, InstallationState, ReloadAllSessions, SETTINGS_FIELD_CONTEXT, SettingsPage};
use crate::pi_config::{
    self, BUILTIN_EXTENSIONS, BUILTIN_TOOLS, InstalledPackage, PiScope, RegistryPackage,
};
use crate::sessions;
use crate::text_input::TextInput;
use crate::ui::prelude::*;

/// Spec for a text or integer Pi setting backed by a `TextInput`.
struct FieldSpec {
    id: &'static str,
    path: &'static [&'static str],
    integer: bool,
    placeholder: &'static str,
}

const PI_TEXT_FIELDS: &[FieldSpec] = &[
    FieldSpec {
        id: "defaultProvider",
        path: &["defaultProvider"],
        integer: false,
        placeholder: "auto",
    },
    FieldSpec {
        id: "defaultModel",
        path: &["defaultModel"],
        integer: false,
        placeholder: "auto",
    },
    FieldSpec {
        id: "codemode.inlineBudget",
        path: &["codemode", "inlineBudget"],
        integer: true,
        placeholder: "0",
    },
    FieldSpec {
        id: "compaction.reserveTokens",
        path: &["compaction", "reserveTokens"],
        integer: true,
        placeholder: "16384",
    },
    FieldSpec {
        id: "compaction.keepRecentTokens",
        path: &["compaction", "keepRecentTokens"],
        integer: true,
        placeholder: "20000",
    },
    FieldSpec {
        id: "branchSummary.reserveTokens",
        path: &["branchSummary", "reserveTokens"],
        integer: true,
        placeholder: "16384",
    },
    FieldSpec {
        id: "sessionDir",
        path: &["sessionDir"],
        integer: false,
        placeholder: "default",
    },
    FieldSpec {
        id: "externalEditor",
        path: &["externalEditor"],
        integer: false,
        placeholder: "$EDITOR",
    },
    FieldSpec {
        id: "autocompleteMaxVisible",
        path: &["autocompleteMaxVisible"],
        integer: true,
        placeholder: "5",
    },
    FieldSpec {
        id: "editorPaddingX",
        path: &["editorPaddingX"],
        integer: true,
        placeholder: "0",
    },
    FieldSpec {
        id: "httpProxy",
        path: &["httpProxy"],
        integer: false,
        placeholder: "http://127.0.0.1:7897",
    },
    FieldSpec {
        id: "httpIdleTimeoutMs",
        path: &["httpIdleTimeoutMs"],
        integer: true,
        placeholder: "300000",
    },
    FieldSpec {
        id: "websocketConnectTimeoutMs",
        path: &["websocketConnectTimeoutMs"],
        integer: true,
        placeholder: "15000",
    },
    FieldSpec {
        id: "retry.maxRetries",
        path: &["retry", "maxRetries"],
        integer: true,
        placeholder: "3",
    },
    FieldSpec {
        id: "retry.baseDelayMs",
        path: &["retry", "baseDelayMs"],
        integer: true,
        placeholder: "2000",
    },
    FieldSpec {
        id: "retry.maxAgentDelayMs",
        path: &["retry", "maxAgentDelayMs"],
        integer: true,
        placeholder: "60000",
    },
    FieldSpec {
        id: "shellPath",
        path: &["shellPath"],
        integer: false,
        placeholder: "default",
    },
    FieldSpec {
        id: "shellCommandPrefix",
        path: &["shellCommandPrefix"],
        integer: false,
        placeholder: "",
    },
];

pub(super) struct PiSettingsState {
    pub scope: PiScope,
    pub path: Option<PathBuf>,
    pub json: Value,
    pub load_error: Option<String>,
    pub open_subgroups: HashSet<&'static str>,
    pub fields: HashMap<&'static str, Entity<TextInput>>,
    pub install_input: Entity<TextInput>,
    pub search_input: Entity<TextInput>,
    pub registry_results: Vec<RegistryPackage>,
    pub registry_loading: bool,
    pub registry_error: Option<String>,
    pub registry_loaded_once: bool,
    pub pkg_busy: Option<String>,
    pub pkg_message: Option<(String, bool)>,
    pub _pkg_task: Task<()>,
    pub _search_task: Task<()>,
}

impl PiSettingsState {
    pub fn new(cx: &mut Context<HubView>) -> Self {
        let scope = PiScope::IqpiAgent;
        let (path, json, load_error) = match pi_config::load_settings(scope) {
            Ok((p, v)) => (Some(p), v, None),
            Err(e) => (scope.settings_path(), Value::Object(Default::default()), Some(e)),
        };

        let mut fields = HashMap::new();
        for spec in PI_TEXT_FIELDS {
            let current = value_to_field_text(pi_config::get_nested(&json, spec.path));
            let placeholder = SharedString::new_static(spec.placeholder);
            let input = cx.new(|cx| {
                let mut ti = TextInput::single_line(placeholder, cx);
                ti.set_text(current, cx);
                ti
            });
            fields.insert(spec.id, input);
        }

        let install_input = cx.new(|cx| {
            TextInput::single_line(t!("pi-pkg-install-placeholder"), cx)
        });
        let search_input = cx.new(|cx| {
            TextInput::single_line(t!("pi-pkg-search-placeholder"), cx)
        });

        let mut open_subgroups = HashSet::new();
        open_subgroups.insert("model");

        Self {
            scope,
            path,
            json,
            load_error,
            open_subgroups,
            fields,
            install_input,
            search_input,
            registry_results: Vec::new(),
            registry_loading: false,
            registry_error: None,
            registry_loaded_once: false,
            pkg_busy: None,
            pkg_message: None,
            _pkg_task: Task::ready(()),
            _search_task: Task::ready(()),
        }
    }

    pub fn reload_from_disk(&mut self, cx: &mut Context<HubView>) {
        match pi_config::load_settings(self.scope) {
            Ok((p, v)) => {
                self.path = Some(p);
                self.json = v;
                self.load_error = None;
            }
            Err(e) => {
                self.path = self.scope.settings_path();
                self.load_error = Some(e);
            }
        }
        self.sync_field_inputs(cx);
    }

    pub fn switch_scope(&mut self, scope: PiScope, cx: &mut Context<HubView>) {
        if self.scope == scope {
            return;
        }
        self.scope = scope;
        self.pkg_message = None;
        self.reload_from_disk(cx);
    }

    fn sync_field_inputs(&self, cx: &mut Context<HubView>) {
        for spec in PI_TEXT_FIELDS {
            if let Some(input) = self.fields.get(spec.id) {
                let text = value_to_field_text(pi_config::get_nested(&self.json, spec.path));
                if input.read(cx).text() != text {
                    input.update(cx, |ti, cx| ti.set_text(text, cx));
                }
            }
        }
    }
}

fn value_to_field_text(val: Option<&Value>) -> String {
    match val {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

impl HubView {
    pub(super) fn set_pi_setting(
        &mut self,
        path: &'static [&'static str],
        value: Option<Value>,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let scope = page.pi.scope;
        match pi_config::update_setting(scope, path, value) {
            Ok(updated) => {
                page.pi.json = updated;
                page.pi.load_error = None;
                page.pi.sync_field_inputs(cx);
            }
            Err(err) => {
                page.pi.load_error = Some(err);
            }
        }
        cx.notify();
    }

    pub(super) fn commit_pi_text_field(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let Some(spec) = PI_TEXT_FIELDS.iter().find(|s| s.id == id) else {
            return;
        };
        let Some(page) = &self.settings_page else {
            return;
        };
        let Some(input) = page.pi.fields.get(id) else {
            return;
        };
        let raw = input.read(cx).text().trim().to_string();
        if raw.is_empty() {
            self.set_pi_setting(spec.path, None, cx);
            return;
        }
        if spec.integer {
            match raw.parse::<u64>() {
                Ok(n) => self.set_pi_setting(spec.path, Some(json!(n)), cx),
                Err(_) => {
                    // Revert invalid integer input to stored value.
                    if let Some(page) = &self.settings_page {
                        let stored =
                            value_to_field_text(pi_config::get_nested(&page.pi.json, spec.path));
                        if let Some(input) = page.pi.fields.get(id) {
                            input.update(cx, |ti, cx| ti.set_text(stored, cx));
                        }
                    }
                    cx.notify();
                }
            }
        } else {
            self.set_pi_setting(spec.path, Some(Value::String(raw)), cx);
        }
    }

    pub(super) fn toggle_pi_tool(&mut self, tool: &'static str, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let scope = page.pi.scope;
        match pi_config::load_settings(scope) {
            Ok((path, mut root)) => {
                pi_config::toggle_tool(&mut root, tool);
                if let Err(err) = pi_config::save_settings(&path, &root) {
                    page.pi.load_error = Some(err);
                } else {
                    page.pi.json = root;
                    page.pi.load_error = None;
                }
            }
            Err(err) => page.pi.load_error = Some(err),
        }
        cx.notify();
    }

    pub(super) fn toggle_pi_builtin_ext(&mut self, builtin: &'static str, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let scope = page.pi.scope;
        match pi_config::load_settings(scope) {
            Ok((path, mut root)) => {
                pi_config::toggle_builtin_extension(&mut root, builtin);
                if let Err(err) = pi_config::save_settings(&path, &root) {
                    page.pi.load_error = Some(err);
                } else {
                    page.pi.json = root;
                    page.pi.load_error = None;
                }
            }
            Err(err) => page.pi.load_error = Some(err),
        }
        cx.notify();
    }

    pub(super) fn sync_pi_settings_to_other_scope(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let from = page.pi.scope;
        let to = match from {
            PiScope::IqpiAgent => PiScope::TerminalGlobal,
            PiScope::TerminalGlobal => PiScope::IqpiAgent,
        };
        match pi_config::sync_preferences(from, to) {
            Ok(()) => {
                let target_label = match to {
                    PiScope::IqpiAgent => t!("pi-scope-iqpi"),
                    PiScope::TerminalGlobal => t!("pi-scope-terminal"),
                };
                self.notice = Some((
                    t!("pi-cfg-synced", target = target_label),
                    Color::Success,
                ));
            }
            Err(err) => {
                self.notice = Some((err, Color::Error));
            }
        }
        cx.notify();
    }

    fn default_pi_installation(&self) -> Option<crate::pi::Installation> {
        match self.setups.get(&None).map(|s| &s.installation) {
            Some(InstallationState::Ready(install)) => Some(install.clone()),
            _ => None,
        }
    }

    pub(super) fn run_pi_package_install(&mut self, source: String, cx: &mut Context<Self>) {
        let source = source.trim().to_string();
        if source.is_empty() {
            return;
        }
        let Some(install) = self.default_pi_installation() else {
            if let Some(page) = &mut self.settings_page {
                page.pi.pkg_message = Some((t!("pi-not-found"), true));
            }
            cx.notify();
            return;
        };
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let scope = page.pi.scope;
        page.pi.pkg_busy = Some(t!("pi-pkg-installing", source = source.clone()));
        page.pi.pkg_message = None;
        let src_clone = source.clone();
        let work = cx.background_spawn(async move {
            pi_config::run_install_package(&install, scope, &src_clone)
        });
        page.pi._pkg_task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.pi.pkg_busy = None;
                    page.pi.reload_from_disk(cx);
                    match result {
                        Ok(out) => {
                            page.pi.install_input.update(cx, |ti, cx| ti.set_text("", cx));
                            let summary = if out.is_empty() {
                                t!("pi-pkg-installed", source = source)
                            } else {
                                format!("{} — {}", t!("pi-pkg-installed", source = source), sessions::one_line(&out, 110))
                            };
                            page.pi.pkg_message = Some((summary, false));
                        }
                        Err(err) => {
                            page.pi.pkg_message = Some((sessions::one_line(&err, 160), true));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn run_pi_package_remove(&mut self, source: String, cx: &mut Context<Self>) {
        let Some(install) = self.default_pi_installation() else {
            if let Some(page) = &mut self.settings_page {
                page.pi.pkg_message = Some((t!("pi-not-found"), true));
            }
            cx.notify();
            return;
        };
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let scope = page.pi.scope;
        page.pi.pkg_busy = Some(t!("pi-pkg-removing", source = source.clone()));
        page.pi.pkg_message = None;
        let src_clone = source.clone();
        let work = cx.background_spawn(async move {
            pi_config::run_remove_package(&install, scope, &src_clone)
        });
        page.pi._pkg_task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.pi.pkg_busy = None;
                    page.pi.reload_from_disk(cx);
                    match result {
                        Ok(_) => {
                            page.pi.pkg_message =
                                Some((t!("pi-pkg-removed", source = source), false));
                        }
                        Err(err) => {
                            page.pi.pkg_message = Some((sessions::one_line(&err, 160), true));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn run_pi_packages_update(&mut self, cx: &mut Context<Self>) {
        let Some(install) = self.default_pi_installation() else {
            return;
        };
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let scope = page.pi.scope;
        page.pi.pkg_busy = Some(t!("pi-pkg-updating"));
        page.pi.pkg_message = None;
        let work = cx.background_spawn(async move {
            pi_config::run_update_packages(&install, scope)
        });
        page.pi._pkg_task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.pi.pkg_busy = None;
                    page.pi.reload_from_disk(cx);
                    match result {
                        Ok(out) => {
                            let msg = if out.is_empty() {
                                t!("pi-pkg-updated")
                            } else {
                                sessions::one_line(&out, 140)
                            };
                            page.pi.pkg_message = Some((msg, false));
                        }
                        Err(err) => {
                            page.pi.pkg_message = Some((sessions::one_line(&err, 160), true));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        });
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

    pub(super) fn search_pi_registry(&mut self, query: Option<String>, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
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
        page.pi.registry_loaded_once = true;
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

    fn render_scope_bar(
        &self,
        page: &SettingsPage,
        id_prefix: &'static str,
        show_sync: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let scope = page.pi.scope;
        let path_text = page
            .pi
            .path
            .as_deref()
            .map(sessions::display_path)
            .unwrap_or_default();
        let distinct = PiScope::has_distinct_scopes();

        let scope_btn = |suffix: &'static str, label: String, target: PiScope| {
            let active = scope == target;
            Button::new(
                gpui::ElementId::Name(format!("{id_prefix}-scope-{suffix}").into()),
                label,
            )
            .size(ButtonSize::Compact)
            .style(if active {
                ButtonStyle::Filled
            } else {
                ButtonStyle::Subtle
            })
            .toggle_state(active)
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.pi.switch_scope(target, cx);
                    cx.notify();
                }
            }))
        };

        let other_label = match scope {
            PiScope::IqpiAgent => t!("pi-cfg-sync-to-terminal"),
            PiScope::TerminalGlobal => t!("pi-cfg-sync-to-iqpi"),
        };

        v_flex()
            .gap(px(6.))
            .p(px(10.))
            .rounded(px(8.))
            .bg(if colors.is_wallpaper_mode() {
                gpui::rgba(0xffffff0b).into()
            } else {
                colors.element_background
            })
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        h_flex()
                            .gap(px(4.))
                            .child(scope_btn("iqpi", t!("pi-scope-iqpi"), PiScope::IqpiAgent))
                            .when(distinct, |this| {
                                this.child(scope_btn(
                                    "term",
                                    t!("pi-scope-terminal"),
                                    PiScope::TerminalGlobal,
                                ))
                            }),
                    )
                    .child(
                        h_flex()
                            .gap(px(4.))
                            .when_some(page.pi.path.clone(), |this, path| {
                                this.child(
                                    Button::new(
                                        gpui::ElementId::Name(
                                            format!("{id_prefix}-open-file").into(),
                                        ),
                                        t!("pi-cfg-open-json"),
                                    )
                                    .icon(IconName::File)
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Subtle)
                                    .on_click(move |_, _, _| super::open_in_editor(&path)),
                                )
                            })
                            .when(show_sync && distinct, |this| {
                                this.child(
                                    Button::new(
                                        gpui::ElementId::Name(
                                            format!("{id_prefix}-sync").into(),
                                        ),
                                        other_label,
                                    )
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Subtle)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.sync_pi_settings_to_other_scope(cx);
                                    })),
                                )
                            })
                            .child(
                                Button::new(
                                    gpui::ElementId::Name(format!("{id_prefix}-reload").into()),
                                    t!("pi-cfg-reload-sessions"),
                                )
                                .icon(IconName::Refresh)
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if let Some(page) = &mut this.settings_page {
                                        page.pi.reload_from_disk(cx);
                                    }
                                    this.reload_all_sessions(&ReloadAllSessions, window, cx);
                                })),
                            ),
                    ),
            )
            .child(
                Label::new(t!("pi-cfg-target-path", path = path_text))
                    .size(LabelSize::XSmall)
                    .color(Color::Muted),
            )
            .into_any_element()
    }

    pub(super) fn render_pi_engine_section(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let json = &page.pi.json;
        let sub_bg = if colors.is_wallpaper_mode() {
            gpui::rgba(0xffffff09).into()
        } else {
            colors.element_background
        };

        let mut elements: Vec<AnyElement> = Vec::new();
        elements.push(self.render_scope_bar(page, "pi-cfg", true, cx));

        if let Some(err) = &page.pi.load_error {
            elements.push(
                h_flex()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .bg(colors.error_background)
                    .child(
                        Icon::new(IconName::Warning)
                            .size(IconSize::XSmall)
                            .color(Color::Error),
                    )
                    .child(Label::new(err.clone()).size(LabelSize::Small))
                    .into_any_element(),
            );
        }

        // Helpers for clean borderless controls.
        let toggle = |id: &'static str,
                      path: &'static [&'static str],
                      default_val: bool,
                      cx: &mut Context<Self>| {
            let current = pi_config::get_nested(json, path)
                .and_then(Value::as_bool)
                .unwrap_or(default_val);
            h_flex()
                .gap(px(4.))
                .child(
                    Button::new(
                        gpui::ElementId::Name(format!("pi-t-{id}-on").into()),
                        t!("wallpaper-on"),
                    )
                    .size(ButtonSize::Compact)
                    .style(if current {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(current)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(path, Some(Value::Bool(true)), cx);
                    })),
                )
                .child(
                    Button::new(
                        gpui::ElementId::Name(format!("pi-t-{id}-off").into()),
                        t!("wallpaper-off"),
                    )
                    .size(ButtonSize::Compact)
                    .style(if !current {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(!current)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(path, Some(Value::Bool(false)), cx);
                    })),
                )
                .into_any_element()
        };

        let choices = |id: &'static str,
                       path: &'static [&'static str],
                       default_key: &'static str,
                       options: &[(&'static str, String)],
                       cx: &mut Context<Self>| {
            let current = pi_config::get_nested(json, path)
                .and_then(Value::as_str)
                .unwrap_or(default_key);
            h_flex()
                .gap(px(4.))
                .flex_wrap()
                .children(options.iter().map(|(key, label)| {
                    let key = *key;
                    let active = current == key;
                    Button::new(
                        gpui::ElementId::Name(format!("pi-c-{id}-{key}").into()),
                        label.clone(),
                    )
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(path, Some(Value::String(key.to_string())), cx);
                    }))
                }))
                .into_any_element()
        };

        let text_box = |id: &'static str, width: f32, cx: &mut Context<Self>| {
            let input = page.pi.fields.get(id).cloned();
            div()
                .w(px(width))
                .rounded(px(6.))
                .bg(sub_bg)
                .key_context(SETTINGS_FIELD_CONTEXT)
                .on_action(cx.listener(move |this, _: &crate::chat::Submit, _, cx| {
                    this.commit_pi_text_field(id, cx);
                }))
                .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                    this.commit_pi_text_field(id, cx);
                }))
                .children(input)
                .into_any_element()
        };

        // Helper for nested collapsible Pi sub-groups.
        let subgroup = |key: &'static str,
                        title: String,
                        body: Vec<AnyElement>,
                        cx: &mut Context<Self>| {
            let open = page.pi.open_subgroups.contains(key);
            v_flex()
                .w_full()
                .rounded(px(8.))
                .bg(sub_bg)
                .child(
                    h_flex()
                        .id(gpui::ElementId::Name(format!("pi-sub-{key}").into()))
                        .w_full()
                        .px(px(10.))
                        .py(px(8.))
                        .justify_between()
                        .cursor_pointer()
                        .rounded(px(8.))
                        .hover(|style| style.bg(colors.ghost_element_hover))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(p) = &mut this.settings_page {
                                if !p.pi.open_subgroups.remove(key) {
                                    p.pi.open_subgroups.insert(key);
                                }
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(title),
                        )
                        .child(
                            Icon::new(if open {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                        ),
                )
                .when(open, |this| {
                    this.child(v_flex().px(px(8.)).pb(px(8.)).gap(px(2.)).children(body))
                })
                .into_any_element()
        };

        // 1. Model & Thinking
        let model_rows = vec![
            borderless_row(
                t!("pi-s-default-provider"),
                t!("pi-s-default-provider-desc"),
                text_box("defaultProvider", 220., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-default-model"),
                t!("pi-s-default-model-desc"),
                text_box("defaultModel", 220., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-thinking-level"),
                t!("pi-s-thinking-level-desc"),
                choices(
                    "thinking",
                    &["defaultThinkingLevel"],
                    "medium",
                    &[
                        ("off", "off".into()),
                        ("minimal", "minimal".into()),
                        ("low", "low".into()),
                        ("medium", "medium".into()),
                        ("high", "high".into()),
                        ("xhigh", "xhigh".into()),
                        ("max", "max".into()),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-hide-thinking"),
                t!("pi-s-hide-thinking-desc"),
                toggle("hide-thinking", &["hideThinkingBlock"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-cache-warming"),
                t!("pi-s-cache-warming-desc"),
                choices(
                    "cache-warming",
                    &["cacheWarming"],
                    "idle",
                    &[
                        ("off", t!("wallpaper-off")),
                        ("streaming", t!("pi-opt-streaming")),
                        ("idle", t!("pi-opt-idle")),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-notice-cache-misses"),
                t!("pi-s-notice-cache-misses-desc"),
                toggle("notice-cache-misses", &["notices", "cacheMisses"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-notice-compaction"),
                t!("pi-s-notice-compaction-desc"),
                toggle("notice-compaction", &["notices", "compactionCosts"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-notice-reasoning-drops"),
                t!("pi-s-notice-reasoning-drops-desc"),
                toggle("notice-reasoning", &["notices", "reasoningDrops"], false, cx),
            )
            .into_any_element(),
        ];
        elements.push(subgroup("model", t!("pi-sub-model"), model_rows, cx));

        // 2. Tools & Interaction
        let active_tools = pi_config::resolved_tools(json);
        let tools_grid = h_flex()
            .gap(px(4.))
            .flex_wrap()
            .max_w(px(340.))
            .justify_end()
            .children(BUILTIN_TOOLS.iter().map(|&tool| {
                let active = active_tools.iter().any(|t| t == tool);
                Button::new(gpui::ElementId::Name(format!("pi-tool-{tool}").into()), tool)
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_pi_tool(tool, cx);
                    }))
            }))
            .into_any_element();

        let tools_rows = vec![
            borderless_row(
                t!("pi-s-default-tools"),
                t!("pi-s-default-tools-desc"),
                tools_grid,
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-steering-mode"),
                t!("pi-s-steering-mode-desc"),
                choices(
                    "steering",
                    &["steeringMode"],
                    "one-at-a-time",
                    &[
                        ("one-at-a-time", t!("pi-opt-one-at-a-time")),
                        ("all", t!("pi-opt-all")),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-followup-mode"),
                t!("pi-s-followup-mode-desc"),
                choices(
                    "followup",
                    &["followUpMode"],
                    "one-at-a-time",
                    &[
                        ("one-at-a-time", t!("pi-opt-one-at-a-time")),
                        ("all", t!("pi-opt-all")),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-project-trust"),
                t!("pi-s-project-trust-desc"),
                choices(
                    "trust",
                    &["defaultProjectTrust"],
                    "ask",
                    &[
                        ("ask", t!("pi-opt-ask")),
                        ("always", t!("pi-opt-always")),
                        ("never", t!("pi-opt-never")),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-double-esc"),
                t!("pi-s-double-esc-desc"),
                choices(
                    "double-esc",
                    &["doubleEscapeAction"],
                    "tree",
                    &[
                        ("tree", "tree".into()),
                        ("fork", "fork".into()),
                        ("none", "none".into()),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-codemode-mode"),
                t!("pi-s-codemode-mode-desc"),
                choices(
                    "codemode",
                    &["codemode", "mode"],
                    "on",
                    &[("on", "on".into()), ("only", "only".into())],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-codemode-budget"),
                t!("pi-s-codemode-budget-desc"),
                text_box("codemode.inlineBudget", 110., cx),
            )
            .into_any_element(),
        ];
        elements.push(subgroup("tools", t!("pi-sub-tools"), tools_rows, cx));

        // 3. Sessions & Compaction
        let compaction_rows = vec![
            borderless_row(
                t!("pi-s-compaction-enabled"),
                t!("pi-s-compaction-enabled-desc"),
                toggle("compaction-on", &["compaction", "enabled"], true, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-compaction-reserve"),
                t!("pi-s-compaction-reserve-desc"),
                text_box("compaction.reserveTokens", 120., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-compaction-keep"),
                t!("pi-s-compaction-keep-desc"),
                text_box("compaction.keepRecentTokens", 120., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-branch-reserve"),
                t!("pi-s-branch-reserve-desc"),
                text_box("branchSummary.reserveTokens", 120., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-branch-skip"),
                t!("pi-s-branch-skip-desc"),
                toggle("branch-skip", &["branchSummary", "skipPrompt"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-share-dest"),
                t!("pi-s-share-dest-desc"),
                choices(
                    "share-dest",
                    &["sessionShareDestination"],
                    "auto",
                    &[
                        ("auto", "auto".into()),
                        ("gist", "gist".into()),
                        ("radius", "radius".into()),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-session-dir"),
                t!("pi-s-session-dir-desc"),
                text_box("sessionDir", 220., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-external-editor"),
                t!("pi-s-external-editor-desc"),
                text_box("externalEditor", 180., cx),
            )
            .into_any_element(),
        ];
        elements.push(subgroup("sessions", t!("pi-sub-sessions"), compaction_rows, cx));

        // 4. Terminal & Display (direct control of terminal Pi!)
        let quiet_current = match pi_config::get_nested(json, &["quietStartup"]) {
            Some(Value::Bool(true)) => "true",
            Some(Value::String(s)) if s == "header" => "header",
            _ => "false",
        };
        let quiet_control = h_flex()
            .gap(px(4.))
            .children([
                ("false", t!("wallpaper-off"), json!(false)),
                ("header", t!("pi-opt-header-only"), json!("header")),
                ("true", t!("wallpaper-on"), json!(true)),
            ].into_iter().map(|(key, label, val)| {
                let active = quiet_current == key;
                Button::new(gpui::ElementId::Name(format!("pi-quiet-{key}").into()), label)
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(&["quietStartup"], Some(val.clone()), cx);
                    }))
            }))
            .into_any_element();

        let output_pad = pi_config::get_nested(json, &["outputPad"])
            .and_then(Value::as_u64)
            .unwrap_or(1);
        let output_pad_control = h_flex()
            .gap(px(4.))
            .children([0u64, 1u64].into_iter().map(|n| {
                let active = output_pad == n;
                Button::new(gpui::ElementId::Name(format!("pi-outpad-{n}").into()), n.to_string())
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(&["outputPad"], Some(json!(n)), cx);
                    }))
            }))
            .into_any_element();

        let terminal_rows = vec![
            borderless_row(
                t!("pi-s-tui-mode"),
                t!("pi-s-tui-mode-desc"),
                choices(
                    "tui-mode",
                    &["tuiMode"],
                    "fullscreen",
                    &[
                        ("fullscreen", "fullscreen".into()),
                        ("regular", "regular".into()),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-quiet-startup"),
                t!("pi-s-quiet-startup-desc"),
                quiet_control,
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-hw-cursor"),
                t!("pi-s-hw-cursor-desc"),
                toggle("hw-cursor", &["showHardwareCursor"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-fs-copy"),
                t!("pi-s-fs-copy-desc"),
                toggle("fs-copy", &["fullscreenCopyOnSelect"], true, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-fs-scrollbar"),
                t!("pi-s-fs-scrollbar-desc"),
                choices(
                    "fs-scroll",
                    &["fullscreenScrollbar"],
                    "auto",
                    &[
                        ("auto", "auto".into()),
                        ("always", "always".into()),
                        ("hidden", "hidden".into()),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-fs-exit"),
                t!("pi-s-fs-exit-desc"),
                choices(
                    "fs-exit",
                    &["fullscreenExitOutput"],
                    "transcript",
                    &[
                        ("transcript", "transcript".into()),
                        ("resume-hint", "resume-hint".into()),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-autocomplete-max"),
                t!("pi-s-autocomplete-max-desc"),
                text_box("autocompleteMaxVisible", 90., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-editor-pad-x"),
                t!("pi-s-editor-pad-x-desc"),
                text_box("editorPaddingX", 90., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-output-pad"),
                t!("pi-s-output-pad-desc"),
                output_pad_control,
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-term-images"),
                t!("pi-s-term-images-desc"),
                toggle("term-images", &["terminal", "showImages"], true, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-term-progress"),
                t!("pi-s-term-progress-desc"),
                toggle("term-progress", &["terminal", "showTerminalProgress"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-img-autoresize"),
                t!("pi-s-img-autoresize-desc"),
                toggle("img-resize", &["images", "autoResize"], true, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-img-block"),
                t!("pi-s-img-block-desc"),
                toggle("img-block", &["images", "blockImages"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-mermaid"),
                t!("pi-s-mermaid-desc"),
                choices(
                    "mermaid",
                    &["markdown", "mermaid"],
                    "streaming",
                    &[
                        ("off", t!("wallpaper-off")),
                        ("final", "final".into()),
                        ("streaming", t!("pi-opt-streaming")),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
        ];
        elements.push(subgroup("terminal", t!("pi-sub-terminal"), terminal_rows, cx));

        // 5. Network & Retries
        let network_rows = vec![
            borderless_row(
                t!("pi-s-transport"),
                t!("pi-s-transport-desc"),
                choices(
                    "transport",
                    &["transport"],
                    "auto",
                    &[
                        ("auto", "auto".into()),
                        ("sse", "sse".into()),
                        ("websocket", "ws".into()),
                        ("websocket-cached", "ws-cached".into()),
                    ],
                    cx,
                ),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-http-proxy"),
                t!("pi-s-http-proxy-desc"),
                text_box("httpProxy", 230., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-http-timeout"),
                t!("pi-s-http-timeout-desc"),
                text_box("httpIdleTimeoutMs", 120., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-ws-timeout"),
                t!("pi-s-ws-timeout-desc"),
                text_box("websocketConnectTimeoutMs", 120., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-retry-enabled"),
                t!("pi-s-retry-enabled-desc"),
                toggle("retry-on", &["retry", "enabled"], true, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-retry-max"),
                t!("pi-s-retry-max-desc"),
                text_box("retry.maxRetries", 90., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-retry-base"),
                t!("pi-s-retry-base-desc"),
                text_box("retry.baseDelayMs", 110., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-retry-cap"),
                t!("pi-s-retry-cap-desc"),
                text_box("retry.maxAgentDelayMs", 110., cx),
            )
            .into_any_element(),
        ];
        elements.push(subgroup("network", t!("pi-sub-network"), network_rows, cx));

        // 6. Shell & Updates
        let shell_rows = vec![
            borderless_row(
                t!("pi-s-shell-path"),
                t!("pi-s-shell-path-desc"),
                text_box("shellPath", 220., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-shell-prefix"),
                t!("pi-s-shell-prefix-desc"),
                text_box("shellCommandPrefix", 220., cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-skill-commands"),
                t!("pi-s-skill-commands-desc"),
                toggle("skill-cmds", &["enableSkillCommands"], true, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-collapse-changelog"),
                t!("pi-s-collapse-changelog-desc"),
                toggle("collapse-cl", &["collapseChangelog"], false, cx),
            )
            .into_any_element(),
            borderless_row(
                t!("pi-s-warn-anthropic"),
                t!("pi-s-warn-anthropic-desc"),
                toggle("warn-anth", &["warnings", "anthropicExtraUsage"], true, cx),
            )
            .into_any_element(),
        ];
        elements.push(subgroup("shell", t!("pi-sub-shell"), shell_rows, cx));

        elements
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
        let busy = page.pi.pkg_busy.is_some();
        let installed: Vec<InstalledPackage> = pi_config::installed_packages(&page.pi.json);

        let mut elements: Vec<AnyElement> = Vec::new();
        elements.push(self.render_scope_bar(page, "pi-pkg", false, cx));

        // Status / busy feedback banner.
        if let Some(status) = &page.pi.pkg_busy {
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
        let gallery_header = v_flex()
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
            .child(
                h_flex()
                    .gap(px(4.))
                    .flex_wrap()
                    .children(presets.into_iter().enumerate().map(|(idx, (kw, label))| {
                        let kw = kw.to_string();
                        Button::new(("pi-pkg-preset", idx), label)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.search_pi_registry(Some(kw.clone()), cx);
                            }))
                    })),
            );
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
            let cards = v_flex().gap(px(5.)).children(
                page.pi
                    .registry_results
                    .iter()
                    .enumerate()
                    .map(|(idx, pkg)| {
                        let already = pi_config::is_npm_package_installed(&installed, &pkg.name);
                        let source_for_btn = if already {
                            installed
                                .iter()
                                .find(|i| {
                                    i.source
                                        .strip_prefix("npm:")
                                        .is_some_and(|s| s == pkg.name || s.starts_with(&format!("{}@", pkg.name)))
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
                                        Button::new(("pi-reg-rm", idx), t!("pi-pkg-uninstall"))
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
                                        Button::new(("pi-reg-add", idx), t!("pi-pkg-install"))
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
}
