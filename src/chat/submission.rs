//! [INPUT]: 输入栏草稿、问答、命令、Pi 请求编号和回执。
//! [OUTPUT]: 分流命令、编辑重发与普通提交。按请求编号恢复拒收草稿和原图。
//! [POS]: 同一入口服务按钮与回车。仅恢复空白编辑器，从不自动重发。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

pub(super) struct PendingDraft {
    id: String,
    pub(super) row: usize,
    text: SharedString,
}

impl PendingDraft {
    fn matches(&self, record: &Value) -> bool {
        record["id"].as_str() == Some(self.id.as_str())
    }

    fn mark_unsent(self, rows: &mut [Row], reason: String) -> Option<usize> {
        let row @ Row::User { .. } = rows.get_mut(self.row)? else {
            return None;
        };
        *row = Row::Unsent {
            text: self.text,
            reason,
        };
        Some(self.row)
    }
}

fn prompt_command(text: String, steering: bool, follow_up: bool) -> Value {
    let mut command = json!({ "type": "prompt" });
    command["message"] = Value::String(text);
    if steering {
        command["streamingBehavior"] = json!(if follow_up { "followUp" } else { "steer" });
    }
    command
}

impl ChatView {
    pub(super) fn submit_follow_up(
        &mut self,
        _: &FollowUp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.running && self.dialog.is_none() && self.can_submit(cx) {
            self.submit_message(true, window, cx);
        } else {
            self.submit(&Submit, window, cx);
        }
    }

    pub(super) fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        self.submit_message(self.runtime.follow_up, window, cx)
    }

    fn submit_message(&mut self, follow_up: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_submit(cx) {
            return;
        }
        if self.dialog.is_some() {
            // 对话框答案只交给当前提问，不允许落入新任务或斜杠命令。
            let text = self.composer.read(cx).text();
            self.submit_to_dialog(&text, cx);
            return;
        }
        if self.editing.is_some() {
            self.submit_revision(cx);
            return;
        }
        if let Some(&index) = self.slash_matches(cx).get(self.slash_highlight) {
            self.accept_slash(index, true, window, cx);
            return;
        }
        // 只在发送时展开附件。失败恢复时仍然使用编辑器里的标签。
        let text = self.composer.read(cx).submit_text();
        let message = text.trim();
        if message.is_empty() {
            return;
        }
        if let Some((command, private)) = shell_request(message) {
            let before = self.rows.len();
            if !command.is_empty() && self.can_reload_after_update() {
                self.ask_bash(command, private, window, cx);
                self.composer.update(cx, |composer, cx| composer.clear(cx));
            } else {
                self.push_notice(Tone::Warning, t!("chat-bash-wait"));
            }
            self.sync_list(before, Vec::new());
            cx.notify();
            return;
        }
        if let Some((name, arguments)) = slash::parse(message) {
            if name == "bug" && self.composer.read(cx).text().as_ref() != text {
                let before = self.rows.len();
                self.push_notice(Tone::Warning, t!("cmd-no-files"));
                self.sync_list(before, Vec::new());
                cx.notify();
                return;
            }
            if slash::unavailable(&self.slash_commands, name) {
                let before = self.rows.len();
                self.push_notice(Tone::Warning, t!("chat-unknown-command", name = name));
                self.sync_list(before, Vec::new());
                cx.notify();
                return;
            }
            let preserve = !arguments.is_empty()
                && (slash::terminal_only(&self.slash_commands, name)
                    || (name == "export"
                        && super::commands::html_target(&self.workspace, arguments).is_none()));
            if self.run_builtin(name, arguments, window, cx) {
                let blocked = AssistantAction::parse(name).is_some() && self.action_panel.is_none();
                if !preserve && !blocked {
                    self.composer.update(cx, |composer, cx| composer.clear(cx));
                }
                cx.notify();
                return;
            }
        }

        if self.received_state && self.model.is_none() && !message.starts_with('/') {
            self.toggle_model_picker(&ToggleModelPicker, window, cx);
            return;
        }

        self.send_chat_message(message, follow_up, Vec::new(), cx);
    }

    // 已完成命令分流或编辑分支校验。发送和回执始终使用同一个入口。
    pub(super) fn send_chat_message(
        &mut self,
        message: &str,
        follow_up: bool,
        inline: Vec<Value>,
        cx: &mut Context<Self>,
    ) -> bool {
        let (sent, kept) = slash::with_skills(message, &self.slash_commands);
        let steering = self.running;
        let previous_len = self.rows.len();
        let mut command = prompt_command(sent, steering, follow_up);
        if !inline.is_empty() {
            command["images"] = Value::Array(inline)
        }
        let pictures = Picture::of_message(&command["images"], message);
        let accepted = match self.send(command) {
            Ok(id) => {
                let draft = self.composer.read(cx).text();
                if steering {
                    self.runtime
                        .track(&id, previous_len, draft.clone(), follow_up);
                }
                let has_attachments = draft.trim() != message;
                self.first_user_title.get_or_insert_with(|| {
                    if has_attachments {
                        sessions::one_line(&draft, 80)
                    } else {
                        history::user_title(&kept)
                    }
                });
                let display = if kept == message && has_attachments {
                    // 当场发送保留编辑器里的原标签，历史记录再按临时路径还原。
                    std::cell::OnceCell::from(SharedString::from(draft.trim().to_owned()))
                } else {
                    Default::default()
                };
                self.pending_draft = Some(PendingDraft {
                    id,
                    row: previous_len,
                    text: draft,
                });
                self.rows.push(Row::User {
                    display,
                    at: Some(now_ms()),
                    text: SharedString::from(kept),
                    steering,
                    follow_up: steering && follow_up,
                    images: pictures,
                });
                self.pending_prompt = true;
                self.runtime.follow_up = false;
                self.refresh_placeholder(cx);
                // 写入管道不等于 Pi 收下。拒收时让编辑器保留附件、原图开关和撤销记录。
                if self.editing.is_none() {
                    self.composer.update(cx, |composer, cx| composer.clear(cx));
                }
                // 回放完成时外层批次统一刷新。手动发送后重新跟随最新消息。
                if !self.needs_list_reset {
                    self.sync_list(previous_len, Vec::new());
                    self.list_state.reset(self.timeline.len());
                }
                cx.emit(ChatEvent::Changed);
                true
            }
            Err(error) => {
                self.push_notice(Tone::Error, error);
                if !self.needs_list_reset {
                    self.sync_list(previous_len, Vec::new());
                }
                false
            }
        };
        cx.notify();
        accepted
    }

    /// 同一进程也接受扩展请求。其他请求的回执不能清掉当前草稿。
    pub(super) fn receive_submission(
        &mut self,
        record: &Value,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self
            .pending_draft
            .as_ref()
            .is_some_and(|draft| !draft.matches(record))
        {
            return false;
        }
        let rejected = record["success"] == false;
        if rejected || record["data"]["disposition"] != "started" {
            self.pending_prompt = false;
        }
        if rejected && self.pending_draft.is_some() {
            let reason = record["error"]
                .as_str()
                .map_or_else(|| t!("chat-unknown-error"), str::to_string);
            let reason = t!("chat-not-sent", reason = reason);
            if self.editing.is_some() {
                if let Some(draft) = self.pending_draft.take()
                    && let Some(row @ Row::User { .. }) = self.rows.get_mut(draft.row)
                {
                    *row = Row::Notice {
                        tone: Tone::Error,
                        text: reason,
                    };
                    changed.push(draft.row);
                    self.first_user_title = history::first_title(&self.rows);
                }
            } else {
                self.return_draft(reason, changed, cx);
            }
            return true;
        }
        if self.pending_draft.is_some() {
            self.restore_revision_draft(cx);
        }
        self.pending_draft = None;
        false
    }

    fn can_restore_draft(&self, cx: &App) -> bool {
        let input = self.composer.read(cx);
        self.editing.is_none()
            && self.dialog.is_none()
            && !self.attaching
            && !input.composing()
            && input.text().is_empty()
    }

    pub(super) fn return_draft(
        &mut self,
        reason: String,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        let Some(draft) = self.pending_draft.take() else {
            return;
        };
        if self.can_restore_draft(cx) {
            self.composer
                .update(cx, |input, cx| input.set_text(draft.text.clone(), cx));
        }
        // 失败行只在本地显示，不参与会话标题、分叉或撤回的行号计算。
        if let Some(row) = draft.mark_unsent(&mut self.rows, reason) {
            changed.push(row);
            self.first_user_title = history::first_title(&self.rows);
        }
    }

    pub(super) fn render_unsent(
        &self,
        index: usize,
        draft: &SharedString,
        reason: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = draft.clone();
        let colors = &cx.theme().colors;
        colors
            .reply_block(v_flex())
            .min_w(px(0.))
            .max_w_full()
            .px(px(14.))
            .py(px(10.))
            .gap(px(4.))
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        div().flex_1().min_w(px(0.)).child(
                            SelectableText::new(
                                format!("{index}:reason"),
                                reason.to_owned(),
                                &self.selection,
                            )
                            .size(LabelSize::Small)
                            .color(Color::Error),
                        ),
                    )
                    .child(
                        Button::new(("restore-draft", index), t!("chat-restore-draft"))
                            .disabled(!self.can_restore_draft(cx))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.can_restore_draft(cx) {
                                    this.composer
                                        .update(cx, |input, cx| input.set_text(text.clone(), cx));
                                    window.focus(&this.composer_focus_handle(cx));
                                }
                            })),
                    ),
            )
            .child(
                SelectableText::new(format!("{index}:unsent"), draft.clone(), &self.selection)
                    .size(LabelSize::Small),
            )
            .into_any_element()
    }
}

pub(super) fn shell_request(text: &str) -> Option<(&str, bool)> {
    if let Some(command) = text.strip_prefix('!') {
        return Some((
            command.strip_prefix('!').unwrap_or(command).trim(),
            command.starts_with('!'),
        ));
    }
    slash::parse(text).and_then(|(name, rest)| (name == "bash").then_some((rest, false)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bash_shortcuts_follow_the_same_confirmation_path() {
        assert_eq!(shell_request("/bash echo hi"), Some(("echo hi", false)));
        assert_eq!(shell_request("! echo hi"), Some(("echo hi", false)));
        assert_eq!(shell_request("!! echo hi"), Some(("echo hi", true)));
        assert_eq!(shell_request("/bash-docs"), None);
        assert_eq!(shell_request("text !a"), None);
    }

    #[test]
    fn a_rejected_draft_uses_its_own_id_and_never_becomes_a_session_title() {
        let mut rows = history::history_rows(
            &[
                json!({"role":"user","content":"检查 C:/tmp/f.txt"}),
                json!({"role":"assistant","content":[{"type":"text","text":"另一条回复"}]}),
            ],
            &[],
        );
        let pending = PendingDraft {
            id: "ui-1".into(),
            row: 0,
            text: "检查 [f.txt]".into(),
        };
        assert!(!pending.matches(&json!({"id":"ui-2"})));
        assert!(!pending.matches(&json!({})));
        assert!(pending.matches(&json!({"id":"ui-1"})));
        assert_eq!(pending.mark_unsent(&mut rows, "拒收".into()), Some(0));
        assert!(history::first_title(&rows).is_none());
        assert!(matches!(&rows[0],Row::Unsent{text,..} if text.as_ref()=="检查 [f.txt]"));
        assert!(matches!(&rows[1],Row::Assistant{text,..} if text=="另一条回复"));
    }

    #[test]
    fn a_supplement_steers_the_run_and_an_idle_message_starts_a_task() {
        assert_eq!(
            prompt_command("先整理清单".into(), false, false),
            json!({
                "type":"prompt", "message":"先整理清单"
            })
        );
        assert_eq!(
            prompt_command("按时间排".into(), true, false),
            json!({
                "type":"prompt", "message":"按时间排", "streamingBehavior":"steer"
            })
        );
        assert_eq!(
            prompt_command("继续".into(), true, true)["streamingBehavior"],
            "followUp"
        );
        assert!(
            prompt_command("继续".into(), false, true)
                .get("streamingBehavior")
                .is_none()
        );
    }
}
