//! [INPUT]: 输入栏草稿、问答、命令、Pi 请求编号和回执。
//! [OUTPUT]: 分流命令（含 `/wechat start|login` 接管转发）、编辑重发与普通提交；微信专用标签把文本与图片编码为直连发送事件。发出提问时通知侧栏。拒收时恢复图文草稿。
//! [POS]: 按钮与回车共用 Pi 的 prompt.images。先校验模型，再提交或分叉。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};

pub(super) struct PendingDraft {
    id: String,
    pub(super) row: usize,
    draft: text_input::Draft,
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
            draft: self.draft,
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

fn attach_images(command: &mut Value, images: &[Arc<gpui::Image>]) {
    if !images.is_empty() {
        command["images"] = Value::Array(images.iter().map(|image| json!({
            "type": "image", "mimeType": image.format.mime_type(), "data": STANDARD.encode(&image.bytes)
        })).collect());
    }
}

// Pi 模板和技能沿用 prompt，壳内动作和终端命令没有图片参数。
pub(super) fn command_ignores_images(message: &str, commands: &[slash::SlashCommand]) -> bool {
    shell_request(message).is_some()
        || slash::parse(message).is_some_and(|(name, _)| {
            commands.iter().any(|cmd| {
                cmd.name.as_ref() == name
                    && matches!(
                        cmd.source,
                        slash::Source::App | slash::Source::Terminal | slash::Source::Extension
                    )
            })
        })
}

impl ChatView {
    pub(super) fn outgoing_images(&self, cx: &App) -> Vec<Arc<gpui::Image>> {
        self.editing
            .as_ref()
            .into_iter()
            .flat_map(|edit| edit.images())
            .chain(self.composer.read(cx).images())
            .cloned()
            .collect()
    }

    fn image_issue(&self, images: &[Arc<gpui::Image>]) -> Option<String> {
        if images.is_empty() {
            return None;
        }
        if self
            .model
            .as_ref()
            .is_some_and(|model| model.accepts_images == Some(false))
        {
            return Some(t!("chat-images-text-only"));
        }
        if images.iter().map(|image| image.bytes.len()).sum::<usize>() > attachments::BATCH_LIMIT {
            return Some(t!("chat-images-too-large"));
        }
        None
    }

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
        if self.is_external_mirror() {
            self.submit_weixin_direct(cx);
            return;
        }
        if self.dialog.is_some() {
            // 对话框答案只交给当前提问，不允许落入新任务或斜杠命令。
            let text = self.composer.read(cx).text();
            self.submit_to_dialog(&text, cx);
            return;
        }
        let images = self.outgoing_images(cx);
        let issue = if !images.is_empty()
            && self.editing.is_none()
            && command_ignores_images(
                self.composer.read(cx).submit_text().trim(),
                &self.slash_commands,
            ) {
            Some(t!("chat-images-command"))
        } else {
            self.image_issue(&images)
        };
        if let Some(reason) = issue {
            let before = self.rows.len();
            self.push_notice(Tone::Warning, reason);
            self.sync_list(before, Vec::new());
            cx.notify();
            return;
        }
        if self.editing.is_some() {
            self.submit_revision(cx);
            return;
        }
        let slash_matches = self.slash_matches(cx);
        if !slash_matches.is_empty() {
            let idx = slash_matches[self.slash_highlight.min(slash_matches.len() - 1)];
            self.accept_slash(idx, true, window, cx);
            return;
        }
        let mention_matches = self.mention_matches(cx);
        if !mention_matches.is_empty() {
            let file_idx = mention_matches[self.mentions.highlight.min(mention_matches.len() - 1)];
            self.accept_mention(file_idx, cx);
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
            if name == "wechat" && self.has_slash_command("wechat") {
                let sub = arguments.split_whitespace().next();
                if matches!(sub, Some("start" | "login")) {
                    let before = self.rows.len();
                    if !matches!(self.connection, Connection::Ready(_)) {
                        self.push_notice(Tone::Error, t!("chat-pi-is-not-connected"));
                        self.sync_list(before, Vec::new());
                        cx.notify();
                        return;
                    }
                    if self.running || self.pending_prompt {
                        self.push_notice(Tone::Warning, t!("chat-bash-wait"));
                        self.sync_list(before, Vec::new());
                        cx.notify();
                        return;
                    }
                    self.composer.update(cx, |composer, cx| composer.clear(cx));
                    cx.emit(ChatEvent::WechatCommand {
                        command: message.to_owned(),
                    });
                    cx.notify();
                    return;
                }
                if matches!(sub, Some("stop" | "logout")) {
                    cx.emit(ChatEvent::WechatStopped);
                }
            }
            let preserve = !arguments.is_empty()
                && (slash::terminal_only(&self.slash_commands, name)
                    || (name == "export"
                        && super::commands::html_target(&self.workspace, arguments).is_none()
                        && !arguments.trim().eq_ignore_ascii_case("jsonl")
                        && super::commands::jsonl_target(&self.workspace, arguments).is_none()));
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

        self.send_chat_message(message, follow_up, cx);
    }

    fn submit_weixin_direct(&mut self, cx: &mut Context<Self>) {
        let (draft, text, images, preview_images) = {
            let composer = self.composer.read(cx);
            let draft = composer.draft();
            let text = composer.submit_text_raw().trim().to_string();
            let images: Vec<(String, String)> = composer
                .images()
                .map(|image| {
                    (
                        image.format.mime_type().to_string(),
                        STANDARD.encode(&image.bytes),
                    )
                })
                .collect();
            let preview_images: Vec<Picture> =
                composer.images().cloned().map(Picture::Data).collect();
            (draft, text, images, preview_images)
        };
        if text.is_empty() && images.is_empty() {
            return;
        }
        let sync_to_weixin = crate::settings::Settings::get(cx).wechat_sync_pc_to_phone;
        if let Err(err) =
            crate::weixin_bridge::local_api::validate_chat_payload(&text, &images, sync_to_weixin)
        {
            let message = match err {
                crate::weixin_bridge::local_api::ChatPayloadError::TooManyImages { max } => {
                    t!("weixin-images-too-many", max = max)
                }
                crate::weixin_bridge::local_api::ChatPayloadError::BodyTooLarge { max_mib } => {
                    t!("weixin-payload-too-large", limit = max_mib)
                }
            };
            if let Some(mirror) = &mut self.weixin_mirror {
                mirror.error = Some(message.clone());
            }
            crate::ui::toast::error(message, cx);
            cx.notify();
            return;
        }
        self.composer.update(cx, |composer, cx| composer.clear(cx));
        let baseline = self.rows.len();
        let pending = if text.is_empty() {
            t!("weixin-live-image-sent")
        } else {
            text.clone()
        };
        if let Some(mirror) = &mut self.weixin_mirror {
            mirror.sending = true;
            mirror.send_started_at = Some(now_ms());
            mirror.pending_user_draft = Some(draft);
            mirror.pending_user_text = Some(pending);
            mirror.pending_user_images = preview_images;
            mirror.pending_row_baseline = baseline;
            mirror.command_notice = None;
            mirror.error = None;
        }
        self.refresh_placeholder(cx);
        cx.emit(ChatEvent::WeixinSend {
            text,
            images,
            sync_to_weixin,
        });
        cx.notify();
    }

    // 已完成命令分流或编辑分支校验。发送和回执始终使用同一个入口。
    pub(super) fn send_chat_message(
        &mut self,
        message: &str,
        follow_up: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let (sent, kept) = slash::with_skills(message, &self.slash_commands);
        let steering = self.running;
        let previous_len = self.rows.len();
        let inline = self.outgoing_images(cx);
        if let Some(reason) = self.image_issue(&inline) {
            self.push_notice(Tone::Warning, reason);
            if !self.needs_list_reset {
                self.sync_list(previous_len, Vec::new());
            }
            cx.notify();
            return false;
        }
        let mut command = prompt_command(sent, steering, follow_up);
        attach_images(&mut command, &inline);
        let with_images = !inline.is_empty();
        let pictures = inline
            .into_iter()
            .map(Picture::Data)
            .chain(
                attachments::image_paths_in(message)
                    .into_iter()
                    .map(Picture::File),
            )
            .collect();
        let accepted = match self.send(command) {
            Ok(id) => {
                let draft = self.composer.read(cx).draft();
                if steering {
                    self.runtime
                        .track(&id, previous_len, draft.clone(), follow_up);
                } else {
                    self.runtime.direct = Some(id.clone());
                }
                let has_attachments = !with_images && draft.content.trim() != message;
                self.first_user_title.get_or_insert_with(|| {
                    if has_attachments {
                        sessions::one_line(&draft.content, 80)
                    } else {
                        history::user_title(&kept)
                    }
                });
                let display = if kept == message && has_attachments {
                    // 当场发送保留编辑器里的原标签，历史记录再按临时路径还原。
                    std::cell::OnceCell::from(SharedString::from(draft.content.trim().to_owned()))
                } else {
                    Default::default()
                };
                self.pending_draft = Some(PendingDraft {
                    id,
                    row: previous_len,
                    draft,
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
                cx.emit(ChatEvent::Submitted);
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
                if self.editing.as_ref().is_some_and(|e| e.regenerate) {
                    self.restore_revision_draft(cx);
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
                .update(cx, |input, cx| input.restore_draft(draft.draft.clone(), cx));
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
        draft: &text_input::Draft,
        reason: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let saved = draft.clone();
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
                                    this.composer.update(cx, |input, cx| {
                                        input.restore_draft(saved.clone(), cx)
                                    });
                                    window.focus(&this.composer_focus_handle(cx));
                                }
                            })),
                    ),
            )
            .child(
                SelectableText::new(
                    format!("{index}:unsent"),
                    draft.content.clone(),
                    &self.selection,
                )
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
    fn images_follow_the_prompt_in_order_and_keep_their_real_mime_types() {
        let mut command = prompt_command("看看这两张".into(), true, true);
        let images = [
            Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                vec![137, 80, 78, 71],
            )),
            Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Jpeg,
                vec![255, 216, 255],
            )),
        ];
        attach_images(&mut command, &images);
        assert_eq!(
            command,
            json!({
                "type": "prompt", "message": "看看这两张", "streamingBehavior": "followUp",
                "images": [
                    {"type":"image", "mimeType":"image/png", "data":"iVBORw=="},
                    {"type":"image", "mimeType":"image/jpeg", "data":"/9j/"}
                ]
            })
        );
        let mut text_only = prompt_command("没有附件".into(), false, false);
        attach_images(&mut text_only, &[]);
        assert!(text_only.get("images").is_none());
    }

    #[test]
    fn shell_and_local_actions_cannot_silently_discard_attached_images() {
        let commands = slash::builtin();
        for message in ["! echo 1", "/bash echo 1", "/new", "/bug detail", "/model"] {
            assert!(command_ignores_images(message, &commands), "{message}");
        }
        for message in ["帮我看这张截图", "/skill:photo 看图", "路径 /model"] {
            assert!(!command_ignores_images(message, &commands), "{message}");
        }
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
            draft: "检查 [f.txt]".into(),
        };
        assert!(!pending.matches(&json!({"id":"ui-2"})));
        assert!(!pending.matches(&json!({})));
        assert!(pending.matches(&json!({"id":"ui-1"})));
        assert_eq!(pending.mark_unsent(&mut rows, "拒收".into()), Some(0));
        assert!(history::first_title(&rows).is_none());
        assert!(matches!(&rows[0],Row::Unsent{draft,..} if draft.content.as_ref()=="检查 [f.txt]"));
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
