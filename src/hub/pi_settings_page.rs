//! [INPUT]: PiScope、pi_config 与设置弹窗状态。
//! [OUTPUT]: 按项目校验并保存字段，同步同目录会话的显示偏好和即时指令。
//! [POS]: 默认配置即终端 Pi。仅显式另选目录时才提供跨目录同步。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::HashMap;
use std::path::PathBuf;

use gpui::{AnyElement, Context, Entity, SharedString, Task, px};
use serde_json::{Value, json};

use super::{HubView, ReloadAllSessions, SettingsPage};
use crate::pi_config::{self, PiScope, RegistryPackage};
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
        id: "thinkingBudgets.minimal",
        path: &["thinkingBudgets", "minimal"],
        integer: true,
        placeholder: "auto",
    },
    FieldSpec {
        id: "thinkingBudgets.low",
        path: &["thinkingBudgets", "low"],
        integer: true,
        placeholder: "auto",
    },
    FieldSpec {
        id: "thinkingBudgets.medium",
        path: &["thinkingBudgets", "medium"],
        integer: true,
        placeholder: "auto",
    },
    FieldSpec {
        id: "thinkingBudgets.high",
        path: &["thinkingBudgets", "high"],
        integer: true,
        placeholder: "auto",
    },
    FieldSpec {
        id: "enabledModels",
        path: &["enabledModels"],
        integer: false,
        placeholder: "provider/*, provider/model",
    },
    FieldSpec {
        id: "theme",
        path: &["theme"],
        integer: false,
        placeholder: "system",
    },
    FieldSpec {
        id: "terminal.imageWidthCells",
        path: &["terminal", "imageWidthCells"],
        integer: true,
        placeholder: "60",
    },
    FieldSpec {
        id: "fullscreenWheelScrollLines",
        path: &["fullscreenWheelScrollLines"],
        integer: true,
        placeholder: "auto",
    },
    FieldSpec {
        id: "retry.provider.timeoutMs",
        path: &["retry", "provider", "timeoutMs"],
        integer: true,
        placeholder: "auto",
    },
    FieldSpec {
        id: "retry.provider.maxRetries",
        path: &["retry", "provider", "maxRetries"],
        integer: true,
        placeholder: "0",
    },
    FieldSpec {
        id: "retry.provider.maxRetryDelayMs",
        path: &["retry", "provider", "maxRetryDelayMs"],
        integer: true,
        placeholder: "60000",
    },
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
    pub(super) project_scope: PiScope,
    pub path: Option<PathBuf>,
    pub json: Value,
    pub load_error: Option<String>,
    pub active_subgroup: &'static str,
    pub fields: HashMap<&'static str, Entity<TextInput>>,
    pub install_input: Entity<TextInput>,
    pub search_input: Entity<TextInput>,
    pub registry_results: Vec<RegistryPackage>,
    pub registry_loading: bool,
    pub registry_error: Option<String>,
    distinct_scopes: bool,
    pub pkg_message: Option<(String, bool)>,
    pub _search_task: Task<()>,
    pub resources_open: bool,
    pub resources_loading: bool,
    pub resources_error: Option<String>,
    pub resources_catalog: Option<crate::pi::sdk::ResourceCatalog>,
    pub resources_filter: Entity<TextInput>,
    pub resources_project_scope: bool,
    pub _resources_task: Task<()>,
    _resources_filter_sub: gpui::Subscription,
}

impl PiSettingsState {
    pub fn new(scope: PiScope, cx: &mut Context<HubView>) -> Self {
        let (path, json, load_error) = match pi_config::load_settings(&scope) {
            Ok((p, v)) => (Some(p), v, None),
            Err(e) => (
                scope.settings_path(),
                Value::Object(Default::default()),
                Some(e),
            ),
        };

        let mut fields = HashMap::new();
        for spec in PI_TEXT_FIELDS {
            let current = value_to_field_text(pi_config::get_nested(&json, spec.path));
            let placeholder = SharedString::new_static(spec.placeholder);
            let input = cx.new(|cx| {
                let mut ti = TextInput::single_line(placeholder, cx);
                ti.set_text(current, cx);
                if spec.id == "httpProxy" {
                    ti.set_masked(true, cx);
                }
                ti
            });
            fields.insert(spec.id, input);
        }

        let install_input =
            cx.new(|cx| TextInput::single_line(t!("pi-pkg-install-placeholder"), cx));
        let search_input = cx.new(|cx| TextInput::single_line(t!("pi-pkg-search-placeholder"), cx));
        let resources_filter =
            cx.new(|cx| TextInput::single_line(t!("pi-res-search-placeholder"), cx));
        let resources_filter_sub = cx.observe(&resources_filter, |_, _, cx| cx.notify());

        Self {
            project_scope: scope.clone(),
            distinct_scopes: scope.has_distinct_scopes(),
            scope,
            path,
            json,
            load_error,
            active_subgroup: "model",
            fields,
            install_input,
            search_input,
            registry_results: Vec::new(),
            registry_loading: false,
            registry_error: None,
            pkg_message: None,
            _search_task: Task::ready(()),
            resources_open: false,
            resources_loading: false,
            resources_error: None,
            resources_catalog: None,
            resources_filter,
            resources_project_scope: false,
            _resources_task: Task::ready(()),
            _resources_filter_sub: resources_filter_sub,
        }
    }

    pub fn reload_from_disk(&mut self, cx: &mut Context<HubView>) {
        match pi_config::load_settings(&self.scope) {
            Ok((p, v)) => {
                self.path = Some(p);
                self.json = v;
                self.load_error = None;
            }
            Err(e) => {
                self.path = self.scope.settings_path();
                self.json = json!({});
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
        self.resources_catalog = None;
        self.resources_error = None;
        self.resources_loading = false;
        self._resources_task = Task::ready(());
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

/// 只把 Pi 明确提供的四个运行中设置送到 RPC。其它设置保留在磁盘等待重载。
fn live_setting(path: &[&str], value: Option<Value>) -> Option<Value> {
    let value = value?;
    match path {
        ["steeringMode"] | ["followUpMode"]
            if matches!(value.as_str(), Some("all" | "one-at-a-time")) =>
        {
            Some(
                json!({"type":if path[0]=="steeringMode" {"set_steering_mode"}else{"set_follow_up_mode"},"mode":value}),
            )
        }
        ["compaction", "enabled"] | ["retry", "enabled"] if value.is_boolean() => Some(
            json!({"type":if path[0]=="retry" {"set_auto_retry"}else{"set_auto_compaction"},"enabled":value}),
        ),
        _ => None,
    }
}

#[test]
fn live_options_use_the_documented_rpc_types_only() {
    for (key, cmd) in [
        ("steeringMode", "set_steering_mode"),
        ("followUpMode", "set_follow_up_mode"),
    ] {
        assert_eq!(
            live_setting(&[key], Some(json!("all"))),
            Some(json!({"type":cmd,"mode":"all"}))
        );
        assert!(live_setting(&[key], Some(json!("bad"))).is_none());
    }
    for (key, cmd) in [
        ("compaction", "set_auto_compaction"),
        ("retry", "set_auto_retry"),
    ] {
        assert_eq!(
            live_setting(&[key, "enabled"], Some(json!(false))),
            Some(json!({"type":cmd,"enabled":false}))
        );
        assert!(live_setting(&[key, "enabled"], Some(json!("true"))).is_none());
    }
    assert!(live_setting(&["defaultProjectTrust"], Some(json!("always"))).is_none());
    assert!(live_setting(&["shellPath"], Some(json!("path"))).is_none());
}

fn parse_integer(id: &str, text: &str) -> Option<u64> {
    let number = text.parse::<u64>().ok()?;
    let range = match id {
        "editorPaddingX" => 0..=3,
        "autocompleteMaxVisible" => 3..=20,
        "fullscreenWheelScrollLines" => 1..=100,
        "terminal.imageWidthCells" => 1..=u32::MAX as u64,
        _ => 0..=u32::MAX as u64,
    };
    range.contains(&number).then_some(number)
}

#[test]
fn numeric_limits_match_the_pi_editor() {
    for level in ["minimal", "low", "medium", "high"] {
        let spec = PI_TEXT_FIELDS
            .iter()
            .find(|f| f.path == ["thinkingBudgets", level])
            .unwrap();
        assert!(spec.integer);
        assert_eq!(parse_integer(spec.id, "4096"), Some(4096));
        assert_eq!(parse_integer(spec.id, "-1"), None);
    }
    assert_eq!(parse_integer("editorPaddingX", "3"), Some(3));
    assert_eq!(parse_integer("editorPaddingX", "4"), None);
    assert_eq!(parse_integer("autocompleteMaxVisible", "2"), None);
    assert_eq!(parse_integer("autocompleteMaxVisible", "20"), Some(20));
    assert_eq!(parse_integer("autocompleteMaxVisible", "21"), None);
    assert_eq!(parse_integer("retry.baseDelayMs", "-1"), None);
    assert_eq!(parse_integer("fullscreenWheelScrollLines", "101"), None);
    assert_eq!(parse_integer("fullscreenWheelScrollLines", "1"), Some(1));
    assert_eq!(parse_integer("terminal.imageWidthCells", "0"), None);
}

fn value_to_field_text(val: Option<&Value>) -> String {
    match val {
        Some(Value::Array(entries)) => entries
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", "),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

impl HubView {
    pub(super) fn current_pi_scope(&self, cx: &gpui::App) -> PiScope {
        let key = self.viewed_setup(cx);
        let launch = crate::settings::Settings::get(cx).launch(&key);
        PiScope::for_project(
            key.as_ref().map(|s| s.as_ref()),
            &launch,
            self.viewed_project(cx).as_deref(),
        )
    }

    pub(super) fn follow_pi_scope(&mut self, cx: &mut Context<Self>) {
        let selected = self.current_pi_scope(cx);
        if let Some(page) = &mut self.settings_page
            && page.pi.project_scope != selected
        {
            page.pi.project_scope = selected.clone();
            page.pi.distinct_scopes = selected.has_distinct_scopes();
            page.pi.switch_scope(selected, cx);
        }
    }

    pub(super) fn set_pi_setting(
        &mut self,
        path: &[&str],
        value: Option<Value>,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let scope = page.pi.scope.clone();
        if pi_config::get_nested(&page.pi.json, path) == value.as_ref() {
            return;
        }
        match pi_config::update_setting(&scope, path, value.clone()) {
            Ok(updated) => {
                page.pi.json = updated;
                page.pi.load_error = None;
                page.pi.sync_field_inputs(cx);
                if (path == ["hideThinkingBlock"] || path.first() == Some(&"notices"))
                    && let Some(directory) = scope.agent_dir()
                {
                    let hidden = page.pi.json["hideThinkingBlock"] == true;
                    let notices = page.pi.json["notices"].clone();
                    for chat in self.open_chats() {
                        chat.update(cx, |view, cx| {
                            view.set_display_preferences(&directory, hidden, &notices, cx)
                        });
                    }
                } else if let Some(command) = live_setting(path, value.clone())
                    && let Some(directory) = scope.agent_dir()
                {
                    // Pi 收到指令还会写盘。跳过同一轮已被撤销或替换的值。
                    let key = path.join(".");
                    let hub = cx.weak_entity();
                    cx.defer(move |app| {
                        let _ = hub.update(app, |this, cx| {
                            if let Some(page) = &this.settings_page
                                && page.pi.scope == scope
                                && pi_config::get_nested(
                                    &page.pi.json,
                                    &key.split('.').collect::<Vec<_>>(),
                                ) != value.as_ref()
                            {
                                return;
                            }
                            for chat in this.open_chats() {
                                chat.update(cx, |view, cx| {
                                    view.apply_live_setting(&directory, &command, cx)
                                });
                            }
                        });
                    });
                }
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
        // GPUI 会向每个框分发外部按下事件。只提交真正发生变化的字段。
        let raw = input.read(cx).text();
        let stored = value_to_field_text(pi_config::get_nested(&page.pi.json, spec.path));
        if raw.as_ref() == stored {
            return;
        }
        let raw = raw.trim();
        if raw.is_empty() || (id == "fullscreenWheelScrollLines" && raw == "auto") {
            self.set_pi_setting(spec.path, None, cx);
            return;
        }
        if id == "enabledModels" {
            let entries = raw
                .split([',', '，'])
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .collect::<Vec<_>>();
            self.set_pi_setting(spec.path, (!entries.is_empty()).then(|| json!(entries)), cx);
        } else if spec.integer {
            match parse_integer(id, raw) {
                Some(n) => self.set_pi_setting(spec.path, Some(json!(n)), cx),
                None => {
                    input.update(cx, |ti, cx| ti.set_text(stored, cx));
                    self.notice = Some((t!("pi-cfg-invalid-number", field = id), Color::Warning));
                    cx.notify();
                }
            }
        } else {
            self.set_pi_setting(spec.path, Some(Value::String(raw.to_owned())), cx);
        }
    }

    pub(super) fn toggle_pi_tool(&mut self, tool: &'static str, cx: &mut Context<Self>) {
        self.edit_pi_selection(|root| pi_config::toggle_tool(root, tool), cx);
    }

    pub(super) fn toggle_pi_builtin_ext(&mut self, builtin: &'static str, cx: &mut Context<Self>) {
        self.edit_pi_selection(
            |root| pi_config::toggle_builtin_extension(root, builtin),
            cx,
        );
    }

    fn edit_pi_selection(
        &mut self,
        change: impl FnOnce(&mut Value) -> Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        match pi_config::edit_settings(&page.pi.scope, |root| {
            change(root)?;
            Ok(true)
        }) {
            Ok(updated) => {
                page.pi.json = updated;
                page.pi.load_error = None;
            }
            Err(err) => page.pi.load_error = Some(err),
        }
        cx.notify();
    }

    pub(super) fn sync_pi_settings_to_other_scope(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let from = &page.pi.scope;
        let to = match from {
            PiScope::Setup { .. } => &PiScope::TerminalGlobal,
            PiScope::TerminalGlobal => &page.pi.project_scope,
        };
        match pi_config::sync_preferences(from, to) {
            Ok(()) => {
                let target_label = to.label();
                self.notice = Some((t!("pi-cfg-synced", target = target_label), Color::Success));
            }
            Err(err) => {
                self.notice = Some((err, Color::Error));
            }
        }
        cx.notify();
    }

    pub(super) fn render_scope_bar(
        &self,
        page: &SettingsPage,
        id_prefix: &'static str,
        show_sync: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let scope = &page.pi.scope;
        let path_text = page
            .pi
            .path
            .as_deref()
            .map(sessions::display_path)
            .unwrap_or_default();
        let distinct = page.pi.distinct_scopes;

        let scope_btn = |suffix: &'static str, label: String, target: PiScope| {
            let active = scope == &target;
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
            .disabled(self.package_job.is_some())
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.pi.switch_scope(target.clone(), cx);
                    cx.notify();
                }
            }))
        };

        let other_label = match scope {
            PiScope::Setup { .. } => t!("pi-cfg-sync-to-terminal"),
            PiScope::TerminalGlobal => {
                t!("pi-cfg-sync-profile", name = page.pi.project_scope.label())
            }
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
                            .child(scope_btn(
                                "iqpi",
                                page.pi.project_scope.label(),
                                page.pi.project_scope.clone(),
                            ))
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
                                    .on_click(
                                        move |_, _, _| {
                                            if !path.exists() {
                                                if let Some(parent) = path.parent() {
                                                    let _ = std::fs::create_dir_all(parent);
                                                }
                                                let _ = std::fs::write(&path, "{}\n");
                                            }
                                            super::open_in_editor(&path);
                                        },
                                    ),
                                )
                            })
                            .when(show_sync && distinct, |this| {
                                this.child(
                                    Button::new(
                                        gpui::ElementId::Name(format!("{id_prefix}-sync").into()),
                                        other_label,
                                    )
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Subtle)
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.sync_pi_settings_to_other_scope(cx);
                                        },
                                    )),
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
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        if let Some(page) = &mut this.settings_page {
                                            page.pi.reload_from_disk(cx);
                                        }
                                        this.reload_all_sessions(&ReloadAllSessions, window, cx);
                                    },
                                )),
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
}
