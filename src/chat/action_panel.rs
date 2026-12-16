//! [INPUT]: 当前会话、顶部助理菜单或斜杠命令、实时模型目录和用户选择。
//! [OUTPUT]: 处理快捷键、轮换、导入、信任、分享和反馈，按会话隔离异步回执。
//! [POS]: 仅由本机用户分派。外发与信任修改必须经过独立复核页。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

#[path = "action_delivery.rs"]
pub(super) mod delivery;
#[path = "action_view.rs"]
mod view;

use super::*;
use crate::pi::{
    sdk::{self, Attachment, Delivery, Receipt, Snapshot, Target},
    session_import::Preview,
    settings_file,
    trust::{Choice, Trust},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Keys,
    Scope,
    Import,
    Trust,
    Share,
    Report,
    Changelog,
}

impl Kind {
    pub(crate) const ALL: [Self; 6] = [
        Self::Import,
        Self::Share,
        Self::Scope,
        Self::Trust,
        Self::Keys,
        Self::Report,
    ];

    pub(super) fn parse(name: &str) -> Option<Self> {
        match name {
            "changelog" => Some(Self::Changelog),
            _ => Self::ALL.into_iter().find(|kind| kind.name() == name),
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Keys => "hotkeys",
            Self::Scope => "scoped-models",
            Self::Import => "import",
            Self::Trust => "trust",
            Self::Share => "share",
            Self::Report => "bug",
            Self::Changelog => "changelog",
        }
    }

    pub(crate) fn title(self) -> String {
        match self {
            Self::Keys => t!("cmd-keys"),
            Self::Scope => t!("cmd-scope"),
            Self::Import => t!("cmd-import"),
            Self::Trust => t!("cmd-trust"),
            Self::Share => t!("cmd-share"),
            Self::Report => t!("cmd-bug"),
            Self::Changelog => t!("cmd-changelog"),
        }
    }
}

pub(super) struct Panel {
    kind: Kind,
    page: Page,
    input: Entity<TextInput>,
    _observer: Subscription,
    scroll: ScrollHandle,
    rows: gpui::UniformListScrollHandle,
    confirm: Option<Confirm>,
    branch: Option<delivery::Pending>,
    error: Option<String>,
    busy: bool,
    epoch: u64,
    file: Option<PathBuf>,
    needs_focus: bool,
}

impl Panel {
    pub(super) fn focus_handle(&self, fallback: &FocusHandle, cx: &App) -> FocusHandle {
        if !self.busy
            && self.confirm.is_none()
            && matches!(
                self.page,
                Page::Report(_) | Page::Keys { .. } | Page::Scope(_)
            )
        {
            self.input.read(cx).focus_handle(cx)
        } else {
            fallback.clone()
        }
    }
}

struct Shortcut {
    title: SharedString,
    keys: SharedString,
    context: Option<SharedString>,
    terms: String,
}

enum Page {
    Waiting,
    Keys {
        terminal: bool,
        rows: Result<Arc<[Shortcut]>, String>,
    },
    Scope(Selection),
    Project(Trust, bool),
    Import(Option<Arc<Preview>>),
    Share(Target),
    Report(Attachment),
    Done(Receipt),
    Prepared(Box<(Snapshot, Delivery)>),
    Imported(PathBuf, PathBuf),
    Saved(Vec<String>, bool),
    Changelog {
        text: String,
        path: Option<PathBuf>,
    },
}

#[derive(Clone)]
enum Confirm {
    Trust(Trust, Choice),
    Send(Snapshot, Delivery),
}

struct Selection {
    original: Option<Value>,
    ids: Vec<String>,
    selected: Vec<String>,
    explicit: bool,
}

fn base_id(key: &str) -> &str {
    match key.rsplit_once(':') {
        Some((id, "off" | "minimal" | "low" | "medium" | "high" | "xhigh" | "max")) => id,
        _ => key,
    }
}

impl Selection {
    fn selected_index(&self, key: &str) -> Option<usize> {
        self.selected
            .iter()
            .position(|v| v == key || base_id(v) == key)
    }

    fn toggle(&mut self, key: &str) {
        if let Some(index) = self.selected_index(key) {
            self.selected.remove(index);
        } else if self.ids.iter().any(|v| v == key) {
            self.selected.push(key.to_owned());
        }
    }

    fn valid(&self) -> bool {
        self.selected
            .iter()
            .any(|key| self.ids.iter().any(|id| id == base_id(key)))
            && !self
                .selected
                .iter()
                .any(|v| v.is_empty() || v.contains(',') || v.chars().any(char::is_control))
    }

    fn patterns(&self) -> Option<Vec<String>> {
        if !self.valid() {
            return None;
        }
        if self.selected == self.ids {
            Some(Vec::new())
        } else {
            Some(self.selected.clone())
        }
    }
}

fn configured_scope(
    pi: &Installation,
    workspace: &Path,
    temporary: Option<Vec<String>>,
    models: Vec<ModelInfo>,
) -> Result<Selection, String> {
    let file = settings_path(pi, workspace)?;
    let mut stored = settings_file::read(&file)?;
    let original = stored
        .as_object_mut()
        .and_then(|o| o.remove("enabledModels"));
    let cli = pi
        .launch
        .args
        .windows(2)
        .take_while(|w| w[0] != "--")
        .filter(|w| w[0] == "--models")
        .last()
        .map(|w| {
            w[1].split(',')
                .map(|s| s.trim().to_string())
                .filter(|v| !v.is_empty())
                .collect::<Vec<_>>()
        });
    let explicit = cli.is_some();
    let patterns = match temporary.or(cli) {
        Some(overrides) => overrides,
        None => match &original {
            Some(v) => serde_json::from_value::<Vec<String>>(v.clone())
                .map_err(|_| t!("pi-cfg-conflict", field = "enabledModels"))?,
            None => Vec::new(),
        },
    };
    let ids = models
        .iter()
        .map(|m| format!("{}/{}", m.provider, m.id))
        .collect::<Vec<_>>();
    let catalog: std::collections::HashSet<_> = ids.iter().map(String::as_str).collect();
    let selected = if patterns.is_empty() {
        ids.clone()
    } else if patterns.iter().all(|v| catalog.contains(base_id(v))) {
        patterns
    } else {
        let values = models.iter().map(|m| {
            json!({"id":m.id.as_ref(), "provider":m.provider.as_ref(), "name":m.name.as_ref()})
        }).collect();
        sdk::expand_scope(pi, workspace, &patterns, Value::Array(values))?
    };
    Ok(Selection {
        original,
        ids,
        selected,
        explicit,
    })
}

fn settings_path(pi: &Installation, workspace: &Path) -> Result<PathBuf, String> {
    let agent = pi
        .launch
        .agent_directory()
        .ok_or_else(|| t!("pi-cfg-no-path"))?;
    Ok(workspace.join(agent).join("settings.json"))
}

fn save_scope(file: &Path, before: Option<Value>, selected: &[String]) -> Result<(), String> {
    settings_file::edit(file, |root| {
        if root.get("enabledModels") != before.as_ref() {
            return Err(t!("chat-command-changed"));
        }
        let value = (!selected.is_empty()).then(|| json!(selected));
        let changed = value != before;
        crate::pi_config::set_nested(root, &["enabledModels"], value);
        Ok(changed)
    })
    .map(|_| ())
}

fn import_path(workspace: &Path, raw: &str) -> PathBuf {
    let raw = raw.trim();
    let name = raw
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
        .unwrap_or(raw);
    workspace.join(crate::setups::expand(name))
}

impl ChatView {
    pub(crate) fn can_open_action(&self, kind: Kind) -> bool {
        self.action_panel.is_none()
            && self.dialog.is_none()
            && (matches!(kind, Kind::Keys | Kind::Changelog)
                || (self.received_state
                    && self.can_modify_session()
                    && matches!(self.connection, Connection::Ready(_))))
    }

    pub(crate) fn open_action_panel(
        &mut self,
        name: &str,
        args: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(kind) = Kind::parse(name) else {
            return false;
        };
        if !self.can_open_action(kind) {
            let prev = self.rows.len();
            self.push_notice(Tone::Warning, t!("cmd-wait"));
            self.sync_list(prev, Vec::new());
            cx.notify();
            return true;
        }
        self.close_popovers(cx);
        self.slash_dismissed = Some(self.composer.read(cx).text());
        let input = cx.new(|cx| {
            let mut input = if kind == Kind::Report {
                TextInput::new(t!("cmd-bug-hint"), cx)
            } else {
                TextInput::single_line(
                    if kind == Kind::Scope {
                        t!("chat-search-models")
                    } else {
                        t!("keys-search")
                    },
                    cx,
                )
            };
            if kind == Kind::Report && !args.is_empty() {
                input.set_text(args.to_string(), cx);
            }
            input
        });
        let mut last = input.read(cx).text();
        let observer = cx.observe(&input, move |this, input, cx| {
            let text = input.read(cx).text();
            if last != text {
                last = text;
                if let Some(panel) = this.action_panel.as_ref() {
                    panel.scroll.set_offset(Default::default());
                    panel.rows.scroll_to_item(0, gpui::ScrollStrategy::Top);
                }
                cx.notify();
            }
        });
        let page = match kind {
            Kind::Import => Page::Import(None),
            Kind::Report => Page::Report(Attachment::None),
            Kind::Keys => Page::app_keys(),
            _ => Page::Waiting,
        };
        self.action_panel = Some(Panel {
            kind,
            page,
            input,
            _observer: observer,
            scroll: ScrollHandle::new(),
            rows: gpui::UniformListScrollHandle::new(),
            confirm: None,
            branch: None,
            error: None,
            busy: false,
            epoch: self.runtime.epoch,
            file: self.session_file.clone(),
            needs_focus: true,
        });
        let pi = self.installation.clone();
        let workspace = self.workspace.clone();
        match kind {
            Kind::Keys | Kind::Report => {}
            Kind::Scope => {
                self.request_models(cx);
                self.fill_scope(cx);
            }
            Kind::Import if args.is_empty() => self.pick_import(cx),
            Kind::Import => self.inspect_import(import_path(&workspace, args), cx),
            Kind::Trust => self.panel_job(
                move || {
                    let agent = workspace.join(
                        pi.launch
                            .agent_directory()
                            .ok_or_else(|| t!("pi-cfg-no-path"))?,
                    );
                    Trust::load(&agent, &workspace).map(|v| Page::Project(v, false))
                },
                cx,
            ),
            Kind::Share => self.panel_job(
                move || {
                    let prefs = settings_file::read(&settings_path(&pi, &workspace)?)?;
                    let choice = if prefs["sessionShareDestination"] == "gist" {
                        Target::Gist
                    } else {
                        Target::Radius
                    };
                    Ok(Page::Share(choice))
                },
                cx,
            ),
            Kind::Changelog => {
                let changelog = pi.capabilities.changelog.clone();
                self.panel_job(move || read_changelog_page(changelog), cx);
            }
        }
        window.focus(&self.focus_handle);
        cx.emit(ChatEvent::Changed);
        cx.notify();
        true
    }

    fn terminal_keys(&mut self, cx: &mut Context<Self>) {
        let pi = self.installation.clone();
        let workspace = self.workspace.clone();
        self.panel_job(
            move || {
                Ok(Page::Keys {
                    terminal: true,
                    rows: sdk::shortcuts(&pi, &workspace).map(Shortcut::terminal),
                })
            },
            cx,
        );
    }

    fn pick_import(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.action_panel.as_mut() else {
            return;
        };
        if panel.busy {
            return;
        }
        let ticket = panel.input.clone();
        panel.busy = true;
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("import-choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let result = paths.await;
            this.update(cx, |this, cx| {
                let Some(panel) = this.action_panel.as_mut().filter(|p| p.input == ticket) else {
                    return;
                };
                panel.busy = false;
                match result {
                    Ok(Ok(Some(paths))) if !paths.is_empty() => {
                        this.inspect_import(paths[0].clone(), cx)
                    }
                    Ok(Err(_)) => panel.error = Some(t!("import-read-error")),
                    _ => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn inspect_import(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if let Some(panel) = self.action_panel.as_mut() {
            panel.page = Page::Import(None);
        }
        let workspace = self.workspace.clone();
        let session = self.session_file.clone();
        let agent = self.installation.launch.agent_directory();
        self.panel_job(
            move || {
                let agent = workspace.join(agent.ok_or_else(|| t!("pi-cfg-no-path"))?);
                Preview::read(&path, &workspace, session.as_deref(), &agent)
                    .map(|preview| Page::Import(Some(Arc::new(preview))))
            },
            cx,
        );
    }

    fn confirm_import(&mut self, cx: &mut Context<Self>) {
        if !self.panel_current() {
            return;
        }
        let Some(Panel {
            page: Page::Import(Some(item)),
            ..
        }) = &self.action_panel
        else {
            return;
        };
        let item = item.clone();
        self.panel_job(
            move || {
                item.store()
                    .map(|path| Page::Imported(item.workspace.clone(), path))
            },
            cx,
        );
    }

    pub(super) fn fill_scope(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self
            .action_panel
            .as_mut()
            .filter(|p| p.kind == Kind::Scope && !p.busy && matches!(p.page, Page::Waiting))
        else {
            return;
        };
        if self.available_models.loading() {
            return;
        }
        let models = self.available_models.entries().to_vec();
        if models.is_empty() {
            panel.error = Some(t!("scope-unavailable"));
            cx.notify();
            return;
        }
        let pi = self.installation.clone();
        let workspace = self.workspace.clone();
        let selection = self.session_models.clone();
        self.panel_job(
            move || configured_scope(&pi, &workspace, selection, models).map(Page::Scope),
            cx,
        );
    }

    fn commit_scope(&mut self, save: bool, cx: &mut Context<Self>) {
        if !self.panel_current() {
            return;
        }
        let Some(Panel {
            page: Page::Scope(scope),
            ..
        }) = &self.action_panel
        else {
            return;
        };
        let Some(patterns) = scope.patterns() else {
            return;
        };
        if !self.can_restart_session() {
            self.set_panel_error(t!("cmd-wait"), cx);
            return;
        }
        let original = scope.original.clone();
        let explicit = scope.explicit;
        let file = settings_path(&self.installation, &self.workspace);
        self.panel_job(
            move || {
                if save {
                    save_scope(&file?, original, &patterns)?;
                }
                Ok(Page::Saved(patterns, !save || explicit))
            },
            cx,
        );
    }

    fn panel_current(&self) -> bool {
        self.action_panel.as_ref().is_some_and(|p| {
            !p.busy && p.epoch == self.runtime.epoch && p.file == self.session_file
        }) && self.can_modify_session()
            && matches!(self.connection, Connection::Ready(_))
    }

    fn set_panel_error(&mut self, msg: String, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.action_panel {
            p.error = Some(msg);
        }
        cx.notify();
    }

    fn review(&mut self, confirm: Confirm, cx: &mut Context<Self>) {
        if !self.panel_current() {
            self.set_panel_error(t!("chat-command-changed"), cx);
            return;
        }
        if let Some(p) = &mut self.action_panel {
            p.confirm = Some(confirm);
            p.error = None;
            p.needs_focus = true;
            p.scroll.set_offset(Default::default());
        }
        cx.notify();
    }

    fn approve(&mut self, cx: &mut Context<Self>) {
        if !self.panel_current() {
            self.set_panel_error(t!("chat-command-changed"), cx);
            return;
        }
        let Some(review) = self.action_panel.as_mut().and_then(|p| p.confirm.take()) else {
            return;
        };
        match review {
            Confirm::Trust(state, choice) => self.panel_job(
                move || state.apply(choice).map(|new| Page::Project(new, true)),
                cx,
            ),
            Confirm::Send(snapshot, delivery) => {
                if snapshot.id != self.session_id
                    || snapshot.workspace != self.workspace
                    || snapshot.file != self.session_file
                {
                    self.set_panel_error(t!("chat-command-changed"), cx);
                    return;
                }
                let pi = self.installation.clone();
                self.panel_job(move || snapshot.deliver(&pi, delivery).map(Page::Done), cx);
            }
        }
    }

    fn panel_job(
        &mut self,
        job: impl FnOnce() -> Result<Page, String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = self.action_panel.as_mut().filter(|p| !p.busy) else {
            return;
        };
        let ticket = p.input.clone();
        p.busy = true;
        p.error = None;
        cx.notify();
        let task = cx.background_spawn(async move { job() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                let Some(panel) = this.action_panel.as_mut().filter(|p| p.input == ticket) else {
                    return;
                };
                panel.busy = false;
                panel.needs_focus = true;
                panel.scroll.set_offset(Default::default());
                panel.rows.scroll_to_item(0, gpui::ScrollStrategy::Top);
                match result {
                    Ok(Page::Prepared(prepared)) => this.request_review_branch(*prepared, cx),
                    Ok(Page::Imported(workspace, file)) => {
                        this.action_panel = None;
                        cx.emit(ChatEvent::Imported { workspace, file });
                    }
                    Ok(Page::Saved(models, temporary)) => {
                        this.action_panel = None;
                        this.session_models = temporary.then_some(models);
                        if this.allows_automatic_reload() {
                            this.restart(this.installation.clone(), cx);
                        }
                        cx.emit(ChatEvent::AssistantApplied);
                    }
                    Ok(content) => panel.page = content,
                    Err(error) => panel.error = Some(error),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn close_action_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.action_panel {
            if p.busy && !matches!(p.page, Page::Waiting | Page::Keys { .. }) {
                return;
            }
            if p.confirm.take().is_some() {
                p.needs_focus = true;
            } else {
                self.action_panel = None;
                window.focus(&self.composer_focus_handle(cx));
                cx.emit(ChatEvent::Changed);
            }
            cx.notify();
        }
    }
}

fn read_changelog_page(path: Option<PathBuf>) -> Result<Page, String> {
    use std::io::Read as _;
    const LIMIT: u64 = 512 * 1024;

    let Some(path) = path else {
        return Err(t!("changelog-unavailable"));
    };
    let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(LIMIT)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(Page::Changelog {
        text,
        path: Some(path),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_quotes_preserve_spaces_and_never_run_a_shell() {
        let dir = Path::new("parent");
        assert_eq!(
            import_path(dir, r#""my & file.jsonl""#),
            dir.join("my & file.jsonl")
        );
        assert_eq!(import_path(dir, "'a b.jsonl'"), dir.join("a b.jsonl"));
    }

    #[test]
    fn rotation_retains_thinking_levels_and_unavailable_models_until_deselected() {
        let mut scope = Selection {
            ids: vec!["p/a".into(), "p/b".into()],
            selected: vec!["p/b:high".into(), "other/kept".into()],
            explicit: false,
            original: None,
        };
        assert_eq!(scope.selected_index("p/b"), Some(0));
        scope.toggle("p/a");
        assert_eq!(scope.patterns().unwrap(), ["p/b:high", "other/kept", "p/a"]);
        scope.toggle("p/b");
        assert!(scope.selected_index("p/b").is_none());
        scope.toggle("none");
        assert_eq!(scope.selected.len(), 2);
        scope.selected.clear();
        assert!(scope.patterns().is_none());
    }
}
