//! [INPUT]: 输入框命令、窗口内确认结果、终端命令目录和当前模型。
//! [OUTPUT]: 分流壳内操作面板、Pi RPC（含 HTML/JSONL 导出与日志查看）与模型消息。微信专用标签拦截 `/new`、`/fork`、`/clone`、`/tree` 与带参数的 `/name`。
//! [POS]: 只有真实的动态资源交给 Pi 展开。手动执行命令和指定导出路径需确认。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

impl ChatView {
    pub(super) fn run_builtin(
        &mut self,
        name: &str,
        arguments: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.open_action_panel(name, arguments, window, cx) {
            return true;
        }
        if slash::terminal_only(&self.slash_commands, name) {
            self.open_terminal(Some(name), window, cx);
            return true;
        }
        let previous_len = self.rows.len();
        if self.is_weixin_bridge_tab()
            && (matches!(name, "new" | "fork" | "clone" | "tree")
                || (name == "name" && !arguments.trim().is_empty()))
        {
            self.push_notice(Tone::Warning, t!("weixin-locked-session"));
            self.sync_list(previous_len, Vec::new());
            return true;
        }
        match name {
            "compact" => self.start_compaction(arguments),
            "tree" | "fork" => self.open_tree(window, cx),
            "clone" => {
                if self.can_fork() {
                    self.forking = Some(Forking::Switching { edit: false });
                    if let Err(error) = self.send(json!({"type":"clone"})) {
                        self.forking = None;
                        self.push_notice(Tone::Error, error);
                    }
                } else {
                    self.push_notice(Tone::Info, t!("chat-wait-to-clone"));
                }
            }
            "model" => self.choose_model(arguments, window, cx),
            "thinking" => {
                if let Some(level) = self
                    .thinking_levels
                    .iter()
                    .find(|level| level.as_ref() == arguments)
                    .cloned()
                {
                    self.select_thinking_level(level, cx);
                } else {
                    if !arguments.is_empty() {
                        self.push_notice(
                            Tone::Warning,
                            t!("thinking-unavailable", level = arguments),
                        );
                    }
                    self.open_picker_for("", true, window, cx);
                }
            }
            "next-model" => self.change_model(json!({"type":"cycle_model"})),
            "next-thinking" => self.send_all([json!({"type":"cycle_thinking_level"})]),
            "login" => cx.emit(ChatEvent::Login {
                provider: (!arguments.is_empty()).then(|| arguments.to_owned()),
            }),
            "logout" => cx.emit(ChatEvent::Login { provider: None }),
            "new" => cx.emit(ChatEvent::NewSession),
            "name" if arguments.is_empty() => self.push_notice(Tone::Info, self.title()),
            "name" => self.send_all([json!({"type":"set_session_name","name":arguments})]),
            "session" => {
                self.stats_notice = true;
                self.send_all([json!({"type":"get_session_stats"})]);
            }
            "copy" => self.send_all([json!({"type":"get_last_assistant_text"})]),
            "export" if arguments.is_empty() => self.send_all([json!({"type":"export_html"})]),
            "export" if arguments.trim().eq_ignore_ascii_case("jsonl") => {
                self.pick_jsonl_export(cx);
            }
            "export" => {
                if let Some(path) = html_target(&self.workspace, arguments) {
                    self.confirm_command(
                        t!("chat-export-confirm"),
                        sessions::display_path(&path),
                        json!({"type":"export_html","outputPath":path}),
                        window,
                        cx,
                    );
                } else if let Some(path) = jsonl_target(&self.workspace, arguments) {
                    self.confirm_jsonl_export(path, window, cx);
                } else {
                    self.push_notice(Tone::Warning, t!("chat-export-formats"));
                }
            }
            "settings" => window.dispatch_action(Box::new(crate::hub::OpenPiSettings), cx),
            "mcp" => window.dispatch_action(Box::new(crate::hub::OpenMcpSettings), cx),
            "llama" => window.dispatch_action(Box::new(crate::hub::OpenLlamaManager), cx),
            "resume" => window.dispatch_action(Box::new(crate::hub::SearchSessions), cx),
            "reload" => window.dispatch_action(Box::new(crate::hub::ReloadSessions), cx),
            "quit" => window.dispatch_action(Box::new(crate::hub::CloseChat), cx),
            "terminal" => {
                self.open_terminal(None, window, cx);
                return true;
            }
            "clear-queue" => self.clear_queued(),
            _ => return false,
        }
        self.sync_list(previous_len, Vec::new());
        true
    }

    fn change_model(&mut self, cmd: Value) {
        if self.switching_model {
            return;
        }
        match self.send(cmd) {
            Ok(_) => self.switching_model = true,
            Err(error) => self.push_notice(Tone::Error, error),
        }
    }

    fn choose_model(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((provider, id)) = query.split_once('/')
            && !provider.is_empty()
            && !id.is_empty()
            && !query.chars().any(char::is_whitespace)
        {
            self.change_model(json!({"type":"set_model","provider":provider,"modelId":id}));
        } else {
            self.open_picker_for(query, false, window, cx);
        }
    }

    pub(super) fn ask_bash(
        &mut self,
        command: &str,
        private: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if command.is_empty() || !self.can_reload_after_update() {
            self.push_notice(Tone::Warning, t!("chat-bash-wait"));
            return;
        }
        let title = if private {
            t!("chat-bash-local")
        } else {
            t!("chat-bash-context")
        };
        let description = format!("{}\n\n{command}", sessions::display_path(&self.workspace));
        self.confirm_command(
            title,
            description,
            json!({"type":"bash","command":command,"excludeFromContext":private}),
            window,
            cx,
        );
    }

    /// 仅 UI 的发送动作能进入这里。确认期间重验项目、会话和忙闲，参数经 RPC 传给 Pi。
    fn confirm_command(
        &mut self,
        title: String,
        description: String,
        command: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &title,
            Some(&description),
            &[
                gpui::PromptButton::cancel(t!("hub-cancel")),
                gpui::PromptButton::ok(t!("chat-command-confirm")),
            ],
            cx,
        );
        let file = self.session_file.clone();
        let epoch = self.runtime.epoch;
        let draft = self.composer.read(cx).draft();
        cx.spawn(async move |this, cx| {
            let approved = answer.await.ok() == Some(1);
            this.update(cx, |this, cx| {
                if this.runtime.epoch != epoch || this.session_file != file {
                    return;
                }
                let before = this.rows.len();
                if approved && this.can_reload_after_update() {
                    if command["type"] == "bash" {
                        this.start_bash(command);
                    } else {
                        this.send_all([command]);
                    }
                } else {
                    if approved {
                        this.push_notice(Tone::Warning, t!("chat-command-changed"));
                    }
                    let empty_now = this.composer.read(cx).draft().is_empty();
                    if empty_now && this.dialog.is_none() {
                        this.composer
                            .update(cx, |input, cx| input.restore_draft(draft, cx));
                    }
                }
                this.sync_list(before, Vec::new());
                cx.emit(ChatEvent::Changed);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn clear_queued(&mut self) {
        if self.runtime.pending() > 0 {
            self.send_all([json!({"type":"clear_queue"})]);
        } else {
            self.push_notice(Tone::Info, t!("queue-empty"));
        }
    }

    fn pick_jsonl_export(&mut self, cx: &mut Context<Self>) {
        if !self.can_reload_after_update() || self.session_file.is_none() {
            self.push_notice(Tone::Warning, t!("cmd-empty"));
            return;
        }
        let suggested = self
            .session_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("session.jsonl");
        let picker = cx.prompt_for_new_path(&self.workspace, Some(suggested));
        let file = self.session_file.clone();
        let epoch = self.runtime.epoch;
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = picker.await {
                this.update(cx, |this, cx| {
                    if this.runtime.epoch == epoch && this.session_file == file {
                        let before = this.rows.len();
                        this.start_jsonl_export(path, cx);
                        this.sync_list(before, Vec::new());
                        cx.notify();
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    fn confirm_jsonl_export(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let description = sessions::display_path(&path);
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &t!("chat-export-confirm"),
            Some(&description),
            &[
                gpui::PromptButton::cancel(t!("hub-cancel")),
                gpui::PromptButton::ok(t!("chat-command-confirm")),
            ],
            cx,
        );
        let file = self.session_file.clone();
        let epoch = self.runtime.epoch;
        cx.spawn(async move |this, cx| {
            if answer.await.ok() == Some(1) {
                this.update(cx, |this, cx| {
                    if this.runtime.epoch == epoch && this.session_file == file {
                        let before = this.rows.len();
                        this.start_jsonl_export(path, cx);
                        this.sync_list(before, Vec::new());
                        cx.notify();
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    fn start_jsonl_export(&mut self, output: PathBuf, cx: &mut Context<Self>) {
        if self.pending_jsonl_export.is_some() || !self.can_reload_after_update() {
            self.push_notice(Tone::Warning, t!("cmd-wait"));
            return;
        }
        let Ok(Some(revision)) = crate::pi::sdk::Revision::read(self.session_file.as_deref())
        else {
            self.push_notice(Tone::Warning, t!("cmd-empty"));
            return;
        };
        let mut query = json!({"type":"get_entries"});
        if let Some(last) = &revision.last {
            query["since"] = json!(last);
        }
        let Ok(id) = self.send(query) else {
            self.push_notice(Tone::Warning, t!("chat-pi-is-not-connected"));
            return;
        };
        let snapshot = crate::pi::sdk::Snapshot {
            workspace: self.workspace.clone(),
            file: self.session_file.clone(),
            id: self.session_id.clone(),
            revision: Some(revision),
            leaf: None,
            model: None,
            thinking: None,
        };
        self.pending_jsonl_export = Some((id.clone(), snapshot, output));
        let epoch = self.runtime.epoch;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(20))
                .await;
            this.update(cx, |this, cx| {
                if this.runtime.epoch == epoch {
                    let before = this.rows.len();
                    if this.receive_jsonl_export(&json!({"id": id, "success": false}), cx) {
                        this.sync_list(before, Vec::new());
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn receive_jsonl_export(
        &mut self,
        response: &Value,
        cx: &mut Context<Self>,
    ) -> bool {
        if self
            .pending_jsonl_export
            .as_ref()
            .is_none_or(|(id, _, _)| response["id"].as_str() != Some(id.as_str()))
        {
            return false;
        }
        let (_, mut snapshot, output) = self.pending_jsonl_export.take().unwrap();
        let since = snapshot.revision.as_ref().and_then(|s| s.last.as_deref());
        let leaf = if response["success"] == true {
            action_panel::delivery::active_branch(&response["data"], since)
        } else {
            Err(t!("chat-command-changed"))
        };
        match leaf {
            Ok(Some(leaf)) => {
                snapshot.leaf = Some(leaf);
                let pi = self.installation.clone();
                let task = cx.background_spawn(async move { snapshot.export_jsonl(&pi, &output) });
                cx.spawn(async move |this, cx| {
                    let outcome = task.await;
                    this.update(cx, |this, cx| {
                        let before = this.rows.len();
                        match outcome {
                            Ok(path) => this.push_notice(
                                Tone::Info,
                                t!("chat-exported", path = sessions::display_path(&path)),
                            ),
                            Err(err) => this.push_notice(Tone::Error, err),
                        }
                        this.sync_list(before, Vec::new());
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Ok(None) => self.push_notice(Tone::Warning, t!("cmd-empty")),
            Err(error) => self.push_notice(Tone::Error, error),
        }
        true
    }
}

pub(super) fn html_target(dir: &Path, args: &str) -> Option<PathBuf> {
    let path = dir.join(args);
    let ext = path.extension()?.to_str()?;
    (ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm")).then_some(path)
}

pub(super) fn jsonl_target(dir: &Path, args: &str) -> Option<PathBuf> {
    let path = dir.join(args.trim());
    let ext = path.extension()?.to_str()?;
    ext.eq_ignore_ascii_case("jsonl").then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_exports_resolve_in_the_project_and_other_formats_stay_native() {
        let base = Path::new("project");
        assert_eq!(
            html_target(base, "我的 笔记.html"),
            Some(base.join("我的 笔记.html"))
        );
        assert_eq!(
            jsonl_target(base, "branch.jsonl"),
            Some(base.join("branch.jsonl"))
        );
        for name in ["notes", "text.jsonl", "notes.html.txt"] {
            assert_eq!(html_target(base, name), None);
        }
        for name in ["notes", "notes.html", "branch.jsonl.txt"] {
            assert_eq!(jsonl_target(base, name), None);
        }
    }
}
