//! [INPUT]: Pi 交互请求、会话消息行、助理回复样式与输入栏。
//! [OUTPUT]: 响应选择、确认、输入和编辑。替换提问时取消旧请求并保留草稿。
//! [POS]: 历史插入前端时，活动问答与回复行一起调整位置。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! Extension dialogs (`extension_ui_request` with `select`, `confirm`,
//! `input` or `editor`), asked inline in the transcript instead of a popup.
//!
//! pi blocks the extension until the answer arrives, so a dialog must always
//! end with exactly one `extension_ui_response`: an answer or a cancel.
//!
//! - `select` and `confirm` show their choices in the card. Arrows and Enter,
//!   digits 1 to 9 (or Y and N) pick; Esc cancels.
//! - `input` and `editor` are answered in the composer: Enter sends the text
//!   as the answer, Esc cancels.
//!
//! Extensions often ask a chain of dialogs for one question (ask_user_question
//! asks "Other…" as a select followed by an input). A dialog that follows an
//! answered one right away reuses its card, so the chain reads as one card.

use super::*;

pub(super) const DIALOG_CONTEXT: &str = "ChatDialog";
/// ask_user_question marks its free-text choice with this prefix.
const FREE_TEXT_PREFIX: &str = "✎";

#[derive(Clone)]
pub(super) enum DialogKind {
    Select(Vec<String>),
    Confirm(String),
    Input,
    Editor,
}

#[derive(Clone, PartialEq)]
pub(super) enum DialogState {
    Pending,
    Answered(String),
    Cancelled,
    /// pi resolved it by itself (timeout) or the run ended.
    Closed,
}

pub(super) struct DialogRow {
    pub title: String,
    pub kind: DialogKind,
    pub state: DialogState,
    /// 同一张卡片里已经回答过的前序提问（问题，回答），连续问答不会丢失记录。
    pub history: Vec<(String, String)>,
}

const MAX_DIALOG_HISTORY: usize = 12;

impl DialogRow {
    /// 上一题已回答时，把它并入前序记录并显示下一题；否则原样退还。
    fn follow_answered(&mut self, next: DialogRow) -> Result<(), DialogRow> {
        let DialogState::Answered(answer) = self.state.clone() else {
            return Err(next);
        };
        let mut history = std::mem::take(&mut self.history);
        history.push((std::mem::take(&mut self.title), answer));
        if history.len() > MAX_DIALOG_HISTORY {
            history.remove(0);
        }
        *self = DialogRow { history, ..next };
        Ok(())
    }
}

/// The dialog pi is waiting on.
pub(super) struct PendingDialog {
    id: String,
    pub(super) row: usize,
    highlight: usize,
    /// 提问期间只编辑临时答案，结束后完整归还原输入状态。
    pub(super) saved_draft: Box<TextInput>,
    _timeout: Task<()>,
}

impl DialogKind {
    fn choices(&self) -> Vec<String> {
        match self {
            DialogKind::Select(options) => options.clone(),
            DialogKind::Confirm(_) => vec![t!("dialog-yes"), t!("dialog-no")],
            DialogKind::Input | DialogKind::Editor => Vec::new(),
        }
    }

    fn typed_choice(&self, text: &str) -> Option<usize> {
        let Self::Select(options) = self else {
            return None;
        };
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if let Ok(index) = text.parse::<usize>()
            && (1..=options.len()).contains(&index)
        {
            return Some(index - 1);
        }
        options
            .iter()
            .position(|item| item.starts_with(FREE_TEXT_PREFIX))
    }

    pub(super) fn accepts(&self, text: &str) -> bool {
        match self {
            Self::Input => !text.trim().is_empty(),
            // 编辑器允许用户有意清空原文。
            Self::Editor => true,
            Self::Select(_) => self.typed_choice(text).is_some(),
            Self::Confirm(_) => false,
        }
    }

    fn uses_composer(&self) -> bool {
        matches!(self, DialogKind::Input | DialogKind::Editor)
    }
}

impl ChatView {
    /// Shows a dialog request in the transcript. Returns false for other methods.
    pub(super) fn open_dialog(
        &mut self,
        record: &Value,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) -> bool {
        let method = record["method"].as_str().unwrap_or_default();
        let Some(id) = record["id"].as_str().map(str::to_string) else {
            return matches!(method, "select" | "confirm" | "input" | "editor");
        };
        let title = record["title"].as_str().unwrap_or_default().to_string();
        let kind = match method {
            "select" => DialogKind::Select(
                record["options"]
                    .as_array()
                    .map(|options| {
                        options
                            .iter()
                            .filter_map(|option| option.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default(),
            ),
            "confirm" => {
                DialogKind::Confirm(record["message"].as_str().unwrap_or_default().to_string())
            }
            "input" => DialogKind::Input,
            "editor" => DialogKind::Editor,
            _ => return false,
        };

        // Pi 的两个提问可以重叠。先取消被替换的请求，不能只关闭它的卡片。
        if let Some(old) = self.dialog.as_ref().map(|dialog| dialog.id.clone())
            && old != id
        {
            self.respond_dialog(&old, json!({"cancelled":true}));
        }
        self.close_dialog(DialogState::Closed, changed, cx);

        let queued_answer = self.queued_dialog_answer.take();
        if let (DialogKind::Input, Some(answer)) = (&kind, &queued_answer)
            && self.respond_dialog(&id, json!({ "value": answer }))
        {
            self.push_dialog_row(title, kind, DialogState::Answered(answer.clone()), changed);
            return true;
        }

        let row = self.push_dialog_row(title, kind.clone(), DialogState::Pending, changed);
        self.close_popovers(cx);
        let prefill = match kind {
            DialogKind::Editor => record["prefill"].as_str().unwrap_or_default(),
            _ => "",
        };
        let saved_draft = self
            .composer
            .update(cx, |input, cx| input.begin_answer(prefill, cx));
        // pi answers by itself when the timeout passes; close the card then.
        let timeout = match record["timeout"].as_u64() {
            Some(ms) if ms > 0 => {
                let timer = cx.background_executor().timer(Duration::from_millis(ms));
                let dialog_id = id.clone();
                cx.spawn(async move |this, cx| {
                    timer.await;
                    this.update(cx, |this, cx| {
                        if this.dialog.as_ref().is_some_and(|d| d.id == dialog_id) {
                            let mut changed = Vec::new();
                            this.close_dialog(DialogState::Closed, &mut changed, cx);
                            this.sync_list(this.rows.len(), changed);
                            cx.notify();
                        }
                    })
                    .ok();
                })
            }
            _ => Task::ready(()),
        };
        self.dialog = Some(PendingDialog {
            id,
            row,
            highlight: 0,
            saved_draft,
            _timeout: timeout,
        });
        self.refresh_placeholder(cx);
        self.sync_composer_menu_passthrough(cx);
        self.focus_dialog = true;
        true
    }

    /// Appends a dialog card, or reuses the card of the dialog answered just
    /// before (the last row), so a chain of dialogs reads as one card.
    fn push_dialog_row(
        &mut self,
        title: String,
        kind: DialogKind,
        state: DialogState,
        changed: &mut Vec<usize>,
    ) -> usize {
        let dialog = DialogRow {
            title,
            kind,
            state,
            history: Vec::new(),
        };
        let dialog = if let Some(Row::Dialog(last)) = self.rows.last_mut() {
            match last.follow_answered(dialog) {
                Ok(()) => {
                    let index = self.rows.len() - 1;
                    changed.push(index);
                    return index;
                }
                Err(dialog) => dialog,
            }
        } else {
            dialog
        };
        self.rows.push(Row::Dialog(dialog));
        self.rows.len() - 1
    }

    /// Ends the pending dialog's card in `state` without answering pi.
    pub(super) fn close_dialog(
        &mut self,
        state: DialogState,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        if let Some(Row::Dialog(row)) = self.rows.get_mut(dialog.row) {
            row.state = state;
            changed.push(dialog.row);
        }
        self.composer.update(cx, |input, cx| {
            *input = *dialog.saved_draft;
            cx.notify();
        });
        self.refresh_placeholder(cx);
        self.sync_composer_menu_passthrough(cx);
        self.focus_dialog = true;
    }

    /// Sends the response for the pending dialog and updates its card.
    fn answer_dialog(&mut self, response: Value, state: DialogState, cx: &mut Context<Self>) {
        let Some(id) = self.dialog.as_ref().map(|dialog| dialog.id.clone()) else {
            return;
        };
        let previous_len = self.rows.len();
        let mut changed = Vec::new();
        if self.respond_dialog(&id, response) {
            self.close_dialog(state, &mut changed, cx);
        } else {
            self.queued_dialog_answer = None;
        }
        self.sync_list(previous_len, changed);
        cx.emit(ChatEvent::Changed);
        cx.notify();
    }

    /// Writes an `extension_ui_response`. Its id must be the request's, so it
    /// bypasses `send`, which stamps a fresh id on every command.
    pub(super) fn respond_dialog(&mut self, id: &str, mut response: Value) -> bool {
        response["type"] = json!("extension_ui_response");
        response["id"] = json!(id);
        let result = match &self.connection {
            Connection::Ready(process) => process.send(response),
            _ => Err(t!("chat-pi-is-not-connected")),
        };
        if let Err(error) = result {
            self.push_notice(Tone::Error, error);
            return false;
        }
        true
    }

    /// The question pi waits on, for plugins (`sessions.get`).
    pub(super) fn pending_dialog_info(&self) -> Value {
        let Some(dialog) = &self.dialog else {
            return Value::Null;
        };
        let Some(Row::Dialog(row)) = self.rows.get(dialog.row) else {
            return Value::Null;
        };
        let (kind, message) = match &row.kind {
            DialogKind::Select(_) => ("select", None),
            DialogKind::Confirm(message) => ("confirm", Some(message.clone())),
            DialogKind::Input => ("input", None),
            DialogKind::Editor => ("editor", None),
        };
        json!({
            "id": dialog.id,
            "kind": kind,
            "title": row.title,
            "message": message,
            "options": row.kind.choices(),
        })
    }

    /// A plugin answers the pending dialog: `answer` (an option, its 1-based
    /// number, or text), `confirmed`, or `cancel`.
    pub(super) fn answer_dialog_for_plugin(
        &mut self,
        id: &str,
        params: &Value,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let Some(dialog) = &self.dialog else {
            return Err("pi is not waiting for an answer".into());
        };
        if dialog.id != id {
            return Err(format!("pi is not waiting on question {id}"));
        }
        let Some(Row::Dialog(row)) = self.rows.get(dialog.row) else {
            return Err("the question is gone".into());
        };
        if params["cancel"].as_bool() == Some(true) {
            self.cancel_dialog(cx);
            return Ok(());
        }
        let answer = params["answer"].as_str().map(str::trim);
        match &row.kind {
            DialogKind::Confirm(_) => {
                let confirmed = match (params["confirmed"].as_bool(), answer) {
                    (Some(confirmed), _) => confirmed,
                    (None, Some(answer)) => matches!(
                        answer.to_lowercase().as_str(),
                        "yes" | "y" | "true" | "1" | "да"
                    ),
                    (None, None) => return Err("give confirmed: true or false".into()),
                };
                let label = if confirmed {
                    t!("dialog-yes")
                } else {
                    t!("dialog-no")
                };
                self.answer_dialog(
                    json!({ "confirmed": confirmed }),
                    DialogState::Answered(label.to_string()),
                    cx,
                );
            }
            DialogKind::Select(options) => {
                let answer = answer.ok_or("give answer: one of the options")?;
                let choice = match answer.parse::<usize>() {
                    Ok(number) if (1..=options.len()).contains(&number) => {
                        options[number - 1].clone()
                    }
                    _ => options
                        .iter()
                        .find(|option| option.trim() == answer)
                        .cloned()
                        .ok_or_else(|| format!("not an option: {answer}"))?,
                };
                self.answer_dialog(
                    json!({ "value": choice }),
                    DialogState::Answered(choice.clone()),
                    cx,
                );
            }
            DialogKind::Input | DialogKind::Editor => {
                let text = answer.ok_or("give answer: the text")?.to_string();
                self.answer_dialog(
                    json!({ "value": text }),
                    DialogState::Answered(text.clone()),
                    cx,
                );
            }
        }
        Ok(())
    }

    pub(super) fn cancel_dialog(&mut self, cx: &mut Context<Self>) {
        self.answer_dialog(json!({ "cancelled": true }), DialogState::Cancelled, cx);
    }

    fn pick_choice(&mut self, index: usize, cx: &mut Context<Self>) {
        match self.question() {
            Some(DialogKind::Confirm(_)) if index < 2 => self.answer_dialog(
                json!({ "confirmed": index == 0 }),
                DialogState::Answered(if index == 0 {
                    t!("dialog-yes")
                } else {
                    t!("dialog-no")
                }),
                cx,
            ),
            Some(DialogKind::Select(options)) => {
                if let Some(choice) = options.get(index).cloned() {
                    self.answer_dialog(
                        json!({ "value": choice }),
                        DialogState::Answered(choice),
                        cx,
                    );
                }
            }
            _ => {}
        }
    }

    pub(super) fn question(&self) -> Option<&DialogKind> {
        let Row::Dialog(row) = self.rows.get(self.dialog.as_ref()?.row)? else {
            return None;
        };
        Some(&row.kind)
    }

    fn choice_count(&self) -> Option<usize> {
        match self.question()? {
            DialogKind::Select(options) => Some(options.len()),
            DialogKind::Confirm(_) => Some(2),
            _ => None,
        }
    }

    pub(super) fn dialog_takes_keys(&self) -> bool {
        self.choice_count().is_some()
    }

    /// 编号、点击和键盘选项使用同一索引。自由回答仅交给紧随其后的输入提问。
    pub(super) fn submit_to_dialog(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(kind) = self.question() else { return };
        match kind {
            DialogKind::Input | DialogKind::Editor => {
                let answer = if matches!(kind, DialogKind::Editor) {
                    text
                } else {
                    text.trim()
                };
                self.answer_dialog(
                    json!({ "value": answer }),
                    DialogState::Answered(answer.to_owned()),
                    cx,
                );
            }
            DialogKind::Select(_) => {
                if let Some(index) = kind.typed_choice(text) {
                    let text = text.trim();
                    if text.parse::<usize>().ok() != Some(index + 1) {
                        self.queued_dialog_answer = Some(text.to_owned());
                    }
                    self.pick_choice(index, cx);
                }
            }
            DialogKind::Confirm(_) => {}
        }
    }

    pub(super) fn dialog_up(&mut self, _: &DialogUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_dialog_highlight(-1, cx);
    }

    pub(super) fn dialog_down(&mut self, _: &DialogDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_dialog_highlight(1, cx);
    }

    fn move_dialog_highlight(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(count) = self.choice_count() else {
            return;
        };
        if count == 0 {
            return;
        }
        if let Some(dialog) = &mut self.dialog {
            dialog.highlight =
                (dialog.highlight as isize + delta).rem_euclid(count as isize) as usize;
            let row = dialog.row;
            self.invalidate_row(row);
        }
        cx.notify();
    }

    pub(super) fn dialog_confirm(
        &mut self,
        _: &DialogConfirm,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(highlight) = self.dialog.as_ref().map(|dialog| dialog.highlight) {
            self.pick_choice(highlight, cx);
        }
    }

    pub(super) fn dialog_cancel(
        &mut self,
        _: &DialogCancel,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cancel_dialog(cx);
    }

    /// Digits pick a choice, Y and N answer a confirm.
    pub(super) fn dialog_key_down(&mut self, event: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        let modifiers = &event.keystroke.modifiers;
        if modifiers.platform || modifiers.control || modifiers.alt || modifiers.function {
            return;
        }
        let Some(count) = self.choice_count() else {
            return;
        };
        let confirm = matches!(self.question(), Some(DialogKind::Confirm(_)));
        let key = event.keystroke.key.as_str();
        let index = match key {
            "y" if confirm => Some(0),
            "n" if confirm => Some(1),
            _ => key
                .parse::<usize>()
                .ok()
                .filter(|number| (1..=count.min(9)).contains(number))
                .map(|number| number - 1),
        };
        if let Some(index) = index {
            cx.stop_propagation();
            self.pick_choice(index, cx);
        }
    }

    /// Moves focus where the new dialog is answered. Called from render.
    pub(super) fn focus_pending_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.focus_dialog) {
            return;
        }
        if self.dialog.is_none() && !self.focus_handle.is_focused(window) {
            return;
        }
        if self.dialog_takes_keys() {
            window.focus(&self.focus_handle);
        } else {
            window.focus(&self.composer.read(cx).focus_handle(cx));
        }
    }

    pub(super) fn render_dialog(
        &self,
        index: usize,
        row: &DialogRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let pending = row.state == DialogState::Pending
            && self
                .dialog
                .as_ref()
                .is_some_and(|dialog| dialog.row == index);
        let highlight = if pending
            && matches!(row.kind, DialogKind::Select(_))
            && !self.composer.read(cx).text().is_empty()
        {
            row.kind.typed_choice(&self.composer.read(cx).text())
        } else {
            self.dialog.as_ref().map(|dialog| dialog.highlight)
        };
        let key = |part: &str| SharedString::from(format!("{index}:{part}"));

        let title = (!row.title.trim().is_empty()).then(|| {
            let nodes = markdown::parse(row.title.trim());
            markdown::render(
                &format!("{index}:dialog-title"),
                &nodes,
                &self.selection,
                window,
                cx,
            )
        });
        let message = match &row.kind {
            DialogKind::Confirm(message) if !message.trim().is_empty() => {
                let nodes = markdown::parse(message.trim());
                Some(markdown::render(
                    &format!("{index}:dialog-message"),
                    &nodes,
                    &self.selection,
                    window,
                    cx,
                ))
            }
            _ => None,
        };

        let body: AnyElement = match &row.state {
            DialogState::Pending if pending && !row.kind.uses_composer() => {
                let choices = row.kind.choices();
                let confirm = matches!(row.kind, DialogKind::Confirm(_));
                if confirm {
                    h_flex()
                        .gap(px(8.))
                        .children(choices.into_iter().enumerate().map(|(position, choice)| {
                            let active = Some(position) == highlight;
                            Button::new(
                                ("dialog-confirm", position),
                                format!("{choice} ({})", if position == 0 { "Y" } else { "N" }),
                            )
                            .style(if active {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Outlined
                            })
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.pick_choice(position, cx)),
                            )
                        }))
                        .into_any_element()
                } else {
                    v_flex()
                        .gap(px(2.))
                        .children(choices.into_iter().enumerate().map(|(position, choice)| {
                            let (label, description) = match choice.split_once(" — ") {
                                Some((label, description)) => {
                                    (label.to_string(), Some(description.to_string()))
                                }
                                None => (choice.clone(), None),
                            };
                            let active = Some(position) == highlight;
                            h_flex()
                                .id(("dialog-choice", position))
                                .items_start()
                                .gap(px(8.))
                                .px(px(8.))
                                .py(px(5.))
                                .rounded(px(10.))
                                .cursor_pointer()
                                .when(active, |this| this.bg(colors.element_selected))
                                .hover(|style| style.bg(colors.element_hover))
                                .child(if position < 9 {
                                    KeyHint::new((position + 1).to_string()).into_any_element()
                                } else {
                                    div().w(px(18.)).into_any_element()
                                })
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .child(Label::new(label).size(LabelSize::Small))
                                        .when_some(description, |this, description| {
                                            this.child(
                                                Label::new(description)
                                                    .size(LabelSize::XSmall)
                                                    .color(Color::Muted),
                                            )
                                        }),
                                )
                                .on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.pick_choice(position, cx)
                                    }),
                                )
                        }))
                        .into_any_element()
                }
            }
            DialogState::Pending => h_flex()
                .gap(px(6.))
                .child(
                    Icon::new(IconName::Pencil)
                        .size(IconSize::XSmall)
                        .color(Color::Accent),
                )
                .child(
                    Label::new(t!("dialog-answer-below"))
                        .size(LabelSize::Small)
                        .color(Color::Accent),
                )
                .into_any_element(),
            DialogState::Answered(answer) => h_flex()
                .items_start()
                .gap(px(6.))
                .child(
                    div().pt(px(2.)).child(
                        Icon::new(IconName::Check)
                            .size(IconSize::XSmall)
                            .color(Color::Success),
                    ),
                )
                .child(
                    SelectableText::new(
                        key("dialog-answer"),
                        SharedString::from(if answer.is_empty() {
                            t!("dialog-empty-answer")
                        } else {
                            answer.clone()
                        }),
                        &self.selection,
                    )
                    .size(LabelSize::Small),
                )
                .into_any_element(),
            DialogState::Cancelled | DialogState::Closed => {
                Label::new(if row.state == DialogState::Cancelled {
                    t!("dialog-cancelled")
                } else {
                    t!("dialog-closed")
                })
                .size(LabelSize::Small)
                .color(Color::Placeholder)
                .into_any_element()
            }
        };

        let (badge_text, badge_color) = match &row.state {
            DialogState::Pending => (t!("dialog-status-pending"), Color::Accent),
            DialogState::Answered(_) => (t!("dialog-status-answered"), Color::Success),
            DialogState::Cancelled => (t!("dialog-status-cancelled"), Color::Placeholder),
            DialogState::Closed => (t!("dialog-status-closed"), Color::Placeholder),
        };
        let history = (!row.history.is_empty()).then(|| {
            v_flex()
                .gap(px(4.))
                .children(row.history.iter().map(|(question, answer)| {
                    h_flex()
                        .items_start()
                        .gap(px(6.))
                        .child(
                            div().pt(px(2.)).child(
                                Icon::new(IconName::Check)
                                    .size(IconSize::XSmall)
                                    .color(Color::Success),
                            ),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    Label::new(sessions::one_line(question, 140))
                                        .size(LabelSize::XSmall)
                                        .color(Color::Muted)
                                        .truncate(),
                                )
                                .child(
                                    Label::new(if answer.is_empty() {
                                        t!("dialog-empty-answer")
                                    } else {
                                        sessions::one_line(answer, 200)
                                    })
                                    .size(LabelSize::Small)
                                    .truncate(),
                                ),
                        )
                }))
        });
        let hints = pending.then(|| {
            let hint = |keys: &'static str, text: String| {
                h_flex().gap(px(4.)).child(KeyHint::new(keys)).child(
                    Label::new(text)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
            };
            h_flex()
                .flex_wrap()
                .gap(px(8.))
                .when(!row.kind.uses_composer(), |this| {
                    this.child(hint("↑↓", t!("dialog-key-choose")))
                        .child(hint("Enter", t!("dialog-key-answer")))
                })
                .when(row.kind.uses_composer(), |this| {
                    this.child(hint("Enter", t!("dialog-key-send")))
                })
                .child(hint("Esc", t!("dialog-key-cancel")))
                .when(matches!(&row.kind, DialogKind::Select(options) if options.iter().any(|option| option.starts_with(FREE_TEXT_PREFIX))), |this| {
                    this.child(
                        Label::new(t!("dialog-or-type"))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                })
        });

        v_flex()
            .gap(px(8.))
            .px(px(12.))
            .py(px(10.))
            .map(|dialog| colors.reply_with_radius(dialog, 18.))
            .when(pending, |dialog| dialog.border_color(colors.border_focused))
            .min_w(px(0.))
            .overflow_hidden()
            .child(
                h_flex()
                    .gap(px(6.))
                    .child(assistant_avatar(26., cx))
                    .child(
                        Label::new(if pending {
                            t!("dialog-pi-is-asking")
                        } else {
                            t!("dialog-pi-asked")
                        })
                        .size(LabelSize::XSmall)
                        .color(Color::Muted)
                        .weight(FontWeight::MEDIUM),
                    )
                    .child(
                        Label::new(badge_text)
                            .size(LabelSize::XSmall)
                            .color(badge_color),
                    ),
            )
            .children(history)
            .children(title)
            .children(message)
            .child(body)
            .children(hints)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_choices_or_explicit_free_text_answer_a_selection() {
        let choices = DialogKind::Select(vec!["上午".into(), "下午".into()]);
        assert!(choices.accepts(" 2 "));
        assert_eq!(choices.typed_choice(" 2 "), Some(1));
        for invalid in ["", "0", "3", "/login", "下午"] {
            assert!(!choices.accepts(invalid));
        }
        let custom = DialogKind::Select(vec![format!("{FREE_TEXT_PREFIX} 其他")]);
        assert!(custom.accepts("明天再说"));
        assert!(!custom.accepts("  "));
        assert!(!DialogKind::Confirm(String::new()).accepts("1"));
    }

    #[test]
    fn an_answer_can_start_with_slash_and_an_editor_can_clear_its_prefill() {
        assert!(DialogKind::Input.accepts("/login"));
        assert!(!DialogKind::Input.accepts("  "));
        assert!(DialogKind::Editor.accepts(""));
    }

    #[test]
    fn a_chain_of_questions_keeps_every_earlier_answer() {
        let row = |title: &str, state: DialogState| DialogRow {
            title: title.into(),
            kind: DialogKind::Input,
            state,
            history: Vec::new(),
        };
        let mut card = row("第一题", DialogState::Answered("甲".into()));
        assert!(
            card.follow_answered(row("第二题", DialogState::Answered("乙".into())))
                .is_ok()
        );
        assert_eq!(card.title, "第二题");
        assert_eq!(card.history, [("第一题".to_string(), "甲".to_string())]);
        assert!(
            card.follow_answered(row("第三题", DialogState::Pending))
                .is_ok()
        );
        assert_eq!(card.history.len(), 2);
        assert_eq!(card.history[1].1, "乙");
        // 待答的卡片不吸收下一题。
        let rejected = card.follow_answered(row("第四题", DialogState::Pending));
        assert!(rejected.is_err());
        assert_eq!(card.title, "第三题");
    }
}
