//! [INPUT]: 会话正文、输入栏独立草稿和 Pi 活动分支回执。
//! [OUTPUT]: 编辑、取消和从选中消息重发。分叉后按新分支回放消息与提醒。区分原图和新增图片。微信专用标签禁止编辑与重新生成。
//! [POS]: 确认发送前不改变会话。按请求编号匹配查找、分叉和回放三个阶段。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

pub(super) struct Revision {
    pub row: usize,
    saved: Box<TextInput>,
    session: Option<String>,
    inline: Vec<Arc<gpui::Image>>,
    keep_images: bool,
    pending: Option<Request>,
    branched: bool,
    pub(super) regenerate: bool,
}

enum Stage {
    Find,
    Fork,
    History,
}

struct Request {
    id: String,
    text: String,
    images: Vec<Arc<gpui::Image>>,
    stage: Stage,
}

impl Revision {
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub(super) fn images(&self) -> &[Arc<gpui::Image>] {
        if !self.keep_images {
            return &[];
        }
        &self.inline
    }
}

/// 只在当前叶节点的祖先中计数。重复提问和分支中的同名消息不能互相替代。
fn edit_target<'a>(data: &'a Value, rows: &[Row], row: usize) -> Option<&'a str> {
    if !matches!(rows.get(row), Some(Row::User { .. })) {
        return None;
    }
    // 对齐选中消息及之后的每条提问，防止同名问题在旧快照中被误选。
    let mut expected = rows[row..]
        .iter()
        .rev()
        .filter_map(|entry| match entry {
            Row::User { text, .. } => Some(text.as_ref()),
            _ => None,
        })
        .peekable();
    let entries = data["entries"].as_array()?;
    let mut branch = HashMap::with_capacity(entries.len());
    for entry in entries {
        let id = entry["id"].as_str()?;
        if id.is_empty() || branch.insert(id, entry).is_some() {
            return None;
        }
    }
    let mut id = data["leafId"].as_str()?;
    // 删除已遍历的节点也能阻止错误的父级循环。
    while let Some(entry) = branch.remove(id) {
        let msg = &entry["message"];
        if entry["type"] == "message" && msg["role"] == "user" {
            if sessions::typed_text(expected.next()?)
                != sessions::typed_text(&sessions::message_text(msg))
            {
                return None;
            }
            if expected.peek().is_none() {
                return Some(id);
            }
        }
        id = entry["parentId"].as_str()?;
    }
    None
}

fn is_command(text: &str) -> bool {
    submission::shell_request(text).is_some()
        || slash::parse(text).is_some_and(|(name, _)| !name.starts_with("skill:"))
}

impl ChatView {
    pub(super) fn turn_user_row(&self, row: usize) -> Option<usize> {
        if let Some(turn) = self.timeline.turn(row)
            && matches!(self.rows.get(turn.start), Some(Row::User { .. }))
        {
            return Some(turn.start);
        }
        (0..row)
            .rev()
            .find(|&idx| matches!(self.rows.get(idx), Some(Row::User { .. })))
    }

    pub(super) fn regenerate_answer(
        &mut self,
        assistant_row: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(user_row) = self.turn_user_row(assistant_row) else {
            return;
        };
        if !self.can_regenerate_message(user_row) {
            return;
        }
        self.begin_edit_row(user_row, false, window, cx);
        if let Some(edit) = &mut self.editing {
            edit.regenerate = true;
        }
        self.submit_revision(cx);
    }

    /// 重新生成不依赖输入法状态：拼音未上屏时按钮也保持可见和可点。
    pub(super) fn can_regenerate_message(&self, row: usize) -> bool {
        !self.is_weixin_bridge_tab()
            && self.can_modify_session()
            && self.received_state
            && self.session_file.is_some()
            && matches!(self.connection, Connection::Ready(_))
            && self.action_panel.is_none()
            && self.tree.is_none()
            && matches!(self.rows.get(row), Some(Row::User { .. }))
    }

    pub(super) fn can_edit_message(&self, row: usize, cx: &App) -> bool {
        !self.is_weixin_bridge_tab()
            && self.can_modify_session()
            && self.received_state
            && self.session_file.is_some()
            && matches!(self.connection, Connection::Ready(_))
            && self.action_panel.is_none()
            && self.tree.is_none()
            && !self.composer.read(cx).composing()
            && matches!(self.rows.get(row), Some(Row::User { .. }))
    }

    pub(super) fn start_edit(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_edit_message(row, cx) {
            return;
        }
        self.begin_edit_row(row, true, window, cx);
    }

    fn begin_edit_row(
        &mut self,
        row: usize,
        focus_composer: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Row::User { text, images, .. }) = self.rows.get(row) else {
            return;
        };
        let text = sessions::typed_text(text);
        let inline = images
            .iter()
            .filter_map(|picture| match picture {
                Picture::Data(img) => Some(img.clone()),
                Picture::File(_) => None,
            })
            .collect();
        self.close_popovers(cx);
        let saved = self
            .composer
            .update(cx, |input, cx| input.begin_revision(&text, cx));
        self.editing = Some(Revision {
            row,
            saved,
            session: self.session_id.clone(),
            inline,
            keep_images: true,
            pending: None,
            branched: false,
            regenerate: false,
        });
        self.refresh_placeholder(cx);
        self.sync_composer_menu_passthrough(cx);
        if focus_composer {
            window.focus(&self.composer_focus_handle(cx));
        }
        cx.notify();
    }

    pub(super) fn revision_pending(&self) -> bool {
        self.editing
            .as_ref()
            .is_some_and(|edit| edit.busy() || self.pending_draft.is_some())
    }

    pub(super) fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some()
            || self.attaching
            || self.revision_pending()
            || self.composer.read(cx).composing()
        {
            return;
        }
        self.restore_revision_draft(cx);
        window.focus(&self.composer_focus_handle(cx));
    }

    pub(super) fn restore_revision_draft(&mut self, cx: &mut Context<Self>) {
        if let Some(edit) = self.editing.take() {
            self.composer.update(cx, |input, cx| {
                *input = *edit.saved;
                cx.notify();
            });
            self.refresh_placeholder(cx);
            self.sync_composer_menu_passthrough(cx);
            cx.notify();
        }
    }

    pub(super) fn end_revision_on_exit(&mut self, cx: &mut Context<Self>) {
        if self.editing.is_some() {
            let draft = self.composer.read(cx).draft();
            self.restore_revision_draft(cx);
            if !draft.content.trim().is_empty() && self.pending_draft.is_none() {
                self.rows.push(Row::Unsent {
                    draft,
                    reason: t!("chat-no-receipt"),
                });
            }
        }
    }

    pub(super) fn submit_revision(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.editing.as_ref() else {
            return;
        };
        let is_regen = edit.regenerate;
        if self.revision_pending() || self.running || self.dialog.is_some() || self.attaching {
            if is_regen && !self.revision_pending() {
                self.restore_revision_draft(cx);
            }
            return;
        }
        let text = self.composer.read(cx).submit_text().trim().to_owned();
        if text.is_empty() {
            if is_regen {
                self.restore_revision_draft(cx);
            }
            return;
        }
        let before = self.rows.len();
        let session_match = self.session_id == edit.session;
        if is_command(&text) {
            self.push_notice(Tone::Warning, t!("chat-edit-command"));
            if is_regen {
                self.restore_revision_draft(cx);
            }
        } else if !session_match {
            self.push_notice(Tone::Error, t!("chat-command-changed"));
            if is_regen {
                self.restore_revision_draft(cx);
            }
        } else if self.model.is_none() {
            self.push_notice(Tone::Warning, t!("chat-choose-model-hint"));
            if is_regen {
                self.restore_revision_draft(cx);
            }
        } else if edit.branched {
            self.send_chat_message(&text, false, cx);
            return;
        } else {
            let images = self.outgoing_images(cx);
            match self.send(json!({"type":"get_entries"})) {
                Ok(id) => {
                    if let Some(edit) = self.editing.as_mut() {
                        edit.pending = Some(Request {
                            id,
                            text,
                            images,
                            stage: Stage::Find,
                        });
                    }
                }
                Err(error) => {
                    self.push_notice(Tone::Error, error);
                    if is_regen {
                        self.restore_revision_draft(cx);
                    }
                }
            }
        }
        self.sync_list(before, Vec::new());
        cx.notify();
    }

    pub(super) fn receive_revision(&mut self, record: &Value, cx: &mut Context<Self>) -> bool {
        let Some(edit) = self.editing.as_mut() else {
            return false;
        };
        let Some(request) = edit.pending.as_ref() else {
            return false;
        };
        if record["id"].as_str() != Some(request.id.as_str()) {
            return false;
        }
        let Some(Request {
            stage,
            text,
            images,
            ..
        }) = edit.pending.take()
        else {
            return false;
        };
        let row = edit.row;
        let is_regen = edit.regenerate;
        let previous_session = edit.session.clone();
        let data = &record["data"];
        let command = match stage {
            Stage::Find => "get_entries",
            Stage::Fork => "fork",
            Stage::History => "get_messages",
        };
        if matches!(stage, Stage::History) {
            self.loading_history = false;
        }
        if record["success"] != true || record["command"] != command {
            self.push_notice(
                Tone::Error,
                record["error"]
                    .as_str()
                    .map_or_else(|| t!("chat-command-changed"), str::to_string),
            );
            if is_regen {
                self.restore_revision_draft(cx);
            }
            return true;
        }
        let stable = self.dialog.is_none()
            && !self.attaching
            && !self.composer.read(cx).composing()
            && self.composer.read(cx).submit_text().trim() == text
            && self
                .outgoing_images(cx)
                .iter()
                .map(Arc::as_ptr)
                .eq(images.iter().map(Arc::as_ptr))
            && !self.running;
        let next = match stage {
            Stage::Find => {
                let Some(entry) = edit_target(data, &self.rows, row)
                    .filter(|_| stable && self.session_id == previous_session)
                else {
                    self.push_notice(Tone::Warning, t!("chat-fork-not-a-point"));
                    if is_regen {
                        self.restore_revision_draft(cx);
                    }
                    return true;
                };
                match self.send(json!({"type":"fork","entryId":entry})) {
                    Ok(id) => Some(Request {
                        id,
                        stage: Stage::Fork,
                        text,
                        images,
                    }),
                    Err(error) => {
                        self.push_notice(Tone::Error, error);
                        if is_regen {
                            self.restore_revision_draft(cx);
                        }
                        None
                    }
                }
            }
            Stage::Fork => {
                if data["cancelled"] == true {
                    self.push_notice(Tone::Warning, t!("chat-fork-cancelled"));
                    if is_regen {
                        self.restore_revision_draft(cx);
                    }
                    return true;
                }
                // 等新会话状态和历史回执到达再发送，防止行号错位或在旧会话误发。
                let next = self
                    .reload_transcript(self.session_file.clone(), cx)
                    .map(|id| Request {
                        id,
                        stage: Stage::History,
                        text,
                        images,
                    });
                if next.is_none() && is_regen {
                    self.restore_revision_draft(cx);
                }
                next
            }
            Stage::History => {
                let Some(messages) = data["messages"].as_array() else {
                    self.push_notice(Tone::Error, t!("chat-command-changed"));
                    if is_regen {
                        self.restore_revision_draft(cx);
                    }
                    return true;
                };
                self.restore_messages(messages, cx);
                self.request_stats();
                if self.session_id.is_none() || self.session_id == previous_session {
                    self.push_notice(Tone::Warning, t!("chat-command-changed"));
                    if is_regen {
                        self.restore_revision_draft(cx);
                    }
                    return true;
                }
                let Some(edit) = self.editing.as_mut() else {
                    return true;
                };
                edit.branched = true;
                edit.session = self.session_id.clone();
                if !stable || self.model.is_none() {
                    self.push_notice(Tone::Warning, t!("chat-edit-changed"));
                    if is_regen {
                        self.restore_revision_draft(cx);
                    }
                    return true;
                }
                if !self.send_chat_message(&text, false, cx) && is_regen {
                    self.restore_revision_draft(cx);
                }
                return true;
            }
        };
        if let Some(edit) = self.editing.as_mut() {
            edit.pending = next;
        }
        true
    }

    pub(super) fn render_edit_header(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let edit = self.editing.as_ref()?;
        let busy = self.revision_pending();
        let help = if edit.branched {
            t!("chat-edit-on-branch")
        } else {
            t!("chat-edit-note")
        };
        Some(
            h_flex()
                .w_full()
                .min_w(px(0.))
                .gap(px(6.))
                .child(
                    Icon::new(IconName::Pencil)
                        .size(IconSize::Small)
                        .color(Color::Brand),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .id("edit-instructions")
                        .tooltip(Tooltip::text(help.clone()))
                        .child(
                            Label::new(if self.pending_prompt {
                                t!("chat-status-sending")
                            } else if busy {
                                t!("chat-status-forking")
                            } else {
                                help
                            })
                            .size(LabelSize::Small)
                            .color(Color::Muted)
                            .truncate(),
                        ),
                )
                .when(!edit.inline.is_empty(), |bar| {
                    bar.child(
                        Button::new(
                            "edit-inline",
                            t!("chat-edit-images", count = edit.inline.len()),
                        )
                        .icon(if edit.keep_images {
                            IconName::Check
                        } else {
                            IconName::Image
                        })
                        .toggle_state(edit.keep_images)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(edit) = this.editing.as_mut().filter(|e| !e.busy()) {
                                edit.keep_images = !edit.keep_images;
                                cx.notify();
                            }
                        })),
                    )
                })
                .child(
                    Button::new("cancel-edit", t!("hub-cancel"))
                        .disabled(busy || self.attaching)
                        .tooltip(Tooltip::with_keys(t!("hub-cancel"), "Esc"))
                        .on_click(cx.listener(|this, _, window, cx| this.cancel_edit(window, cx))),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_active_branch_and_correct_occurrence_can_be_edited() {
        let messages = [
            json!({"role":"user","content":"same"}),
            json!({"role":"user","content":"same"}),
        ];
        let rows = history_rows(&messages, &[]);
        let data = json!({"entries":[
            {"id":"old","type":"message","message":messages[0]},
            {"id":"current","parentId":"old","type":"message","message":messages[1]},
            {"id":"offpath","parentId":"old","type":"message","message":messages[0]}
        ],"leafId":"current"});
        assert_eq!(edit_target(&data, &rows, 0), Some("old"));
        assert_eq!(edit_target(&data, &rows, 1), Some("current"));
        let mut changed = data.clone();
        changed["entries"][1]["message"]["content"] = json!("new");
        assert_eq!(edit_target(&changed, &rows, 1), None);
        assert_eq!(edit_target(&changed, &rows, 0), None);
        changed["leafId"] = json!("missing");
        assert_eq!(edit_target(&changed, &rows, 1), None);
        let mut duplicate = data.clone();
        duplicate["entries"][2]["id"] = json!("old");
        assert_eq!(edit_target(&duplicate, &rows, 0), None);
        let mut cycle = data;
        cycle["entries"][1]["parentId"] = json!("current");
        assert_eq!(edit_target(&cycle, &rows, 0), None);
    }

    #[test]
    fn normalized_inline_images_still_match_the_original_question() {
        let note = "[Image: original 2000x2000, displayed at 2000x2000. Multiply coordinates by 1.00 to map to original image.]";
        let mut msg = json!({"role":"user", "content":[{"type":"text","text":"看这张图片"},
            {"type":"image","mimeType":"image/png","data":"YQ=="}]});
        let rows = history_rows(&[msg.clone()], &[]);
        msg["content"][0]["text"] = json!(format!("看这张图片\n\n{note}"));
        msg["content"][1]["mimeType"] = json!("image/jpeg");
        let mut data =
            json!({"entries":[{"id":"image","type":"message","message":msg}], "leafId":"image"});
        assert_eq!(edit_target(&data, &rows, 0), Some("image"));
        data["entries"][0]["message"]["content"][0]["text"] =
            json!(format!("另一个问题\n\n{note}"));
        assert_eq!(edit_target(&data, &rows, 0), None);
    }

    #[test]
    fn edit_does_not_execute_local_or_extension_commands() {
        for input in [
            "! echo draft",
            "/bash example",
            "/share",
            "/plugin-action x",
        ] {
            assert!(is_command(input));
        }
        for input in ["帮我整理日程", "/skill:plan today", "怎么用 /share"] {
            assert!(!is_command(input));
        }
    }
}
