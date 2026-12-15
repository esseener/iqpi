//! [INPUT]: 队列、命令输出、扩展状态与本配置的思考显示偏好。
//! [OUTPUT]: 配对排队草稿和实际入场顺序。撤回时保留图片。接收命令回执。
//! [POS]: 状态只属于本次连接。临时组件不进入历史，不改写用户命名。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

#[derive(Clone)]
struct QueuedDraft {
    id: String,
    row: usize,
    original: text_input::Draft,
}

type DraftQueues = [std::collections::VecDeque<QueuedDraft>; 2];

#[derive(Default)]
pub(super) struct Runtime {
    pub epoch: u64,
    pub retrying: bool,
    retry_row: Option<usize>,
    pub stopping_retry: bool,
    pub summary_retry: bool,
    pub bash: Option<(String, usize)>,
    pub follow_up: bool,
    pub hide_thinking: Option<bool>,
    queue: [usize; 2],
    drafts: DraftQueues,
    // 队列缩短先于 message_start。撤回队列时不将消息当成已发送。
    delivered: std::collections::VecDeque<usize>,
    clearing: Option<(String, DraftQueues)>,
    title: Option<String>,
    statuses: BTreeMap<String, String>,
    widgets: BTreeMap<String, (bool, String)>,
    unknown: std::collections::HashSet<String>,
}

const MAX_ITEMS: usize = 24;

fn clean(text: &str, limit: usize) -> String {
    static ESC: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\))").unwrap()
    });
    let plain = ESC.replace_all(text, "");
    plain
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .take(limit)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn replace<T>(map: &mut BTreeMap<String, T>, key: &Value, value: Option<T>) {
    let Some(key) = key.as_str().filter(|v| !v.is_empty() && v.len() <= 256) else {
        return;
    };
    if let Some(item) = value {
        if map.len() < MAX_ITEMS || map.contains_key(key) {
            map.insert(key.to_owned(), item);
        }
    } else {
        map.remove(key);
    }
}

impl Runtime {
    pub(super) fn visible_thoughts(&self, thinking: &[String]) -> Vec<Thought> {
        if self.hide_thinking == Some(true) {
            Vec::new()
        } else {
            split_thoughts(thinking)
        }
    }

    pub fn busy(&self) -> bool {
        self.bash.is_some() || self.retrying || self.summary_retry
    }
    pub fn pending(&self) -> usize {
        self.queue.iter().sum()
    }

    fn update_queue(&mut self, record: &Value) {
        self.queue = ["steering", "followUp"].map(|key| record[key].as_array().map_or(0, Vec::len));
        for (entries, count) in self.drafts.iter_mut().zip(self.queue) {
            let sent = entries.drain(..entries.len().saturating_sub(count));
            if self.clearing.is_none() {
                self.delivered.extend(sent.map(|draft| draft.row));
            }
        }
    }

    pub fn track(&mut self, id: &str, row: usize, original: text_input::Draft, follow: bool) {
        self.drafts[usize::from(follow)].push_back(QueuedDraft {
            id: id.to_owned(),
            row,
            original,
        });
    }

    pub fn next_delivered(&mut self) -> Option<usize> {
        self.delivered.pop_front()
    }

    pub fn finish_delivery(&mut self) {
        self.delivered.clear();
    }

    pub fn resolve_prompt(&mut self, record: &Value) {
        if record["data"]["disposition"] != "queued"
            && let Some(id) = record["id"].as_str()
        {
            for entries in &mut self.drafts {
                entries.retain(|entry| entry.id != id);
            }
        }
    }

    pub fn start_clear(&mut self, id: &str) {
        // Pi 先发空快照，再回传清空结果。原文只保留到对应的回执到达。
        if self.clearing.is_none() {
            self.clearing = Some((id.to_owned(), self.drafts.clone()));
        }
    }

    pub fn clearing(&self) -> bool {
        self.clearing.is_some()
    }

    pub fn row_indices(&mut self) -> impl Iterator<Item = &mut usize> {
        self.drafts
            .iter_mut()
            .chain(self.clearing.iter_mut().flat_map(|(_, q)| q.iter_mut()))
            .flatten()
            .map(|entry| &mut entry.row)
            .chain(self.delivered.iter_mut())
            .chain(self.bash.iter_mut().map(|(_, row)| row))
            .chain(self.retry_row.iter_mut())
    }

    fn take_cleared(&mut self, record: &Value) -> Option<(usize, Vec<QueuedDraft>)> {
        let (id, _) = self.clearing.as_ref()?;
        if record["id"].as_str() != Some(id.as_str()) {
            return None;
        }
        let (_, queues) = self.clearing.take()?;
        if record["success"] != true {
            return None;
        }
        let mut removed = Vec::new();
        let mut count = 0;
        for (key, entries) in ["steering", "followUp"].into_iter().zip(queues) {
            let n = record["data"][key].as_array().map_or(0, Vec::len);
            count += n;
            removed.extend(entries.into_iter().rev().take(n));
        }
        Some((count, removed))
    }

    fn update_ui(&mut self, record: &Value) -> bool {
        match record["method"].as_str() {
            Some("setStatus") => {
                let text = record["statusText"]
                    .as_str()
                    .map(|s| clean(s, 512))
                    .filter(|s| !s.is_empty());
                replace(&mut self.statuses, &record["statusKey"], text);
            }
            Some("setTitle") => {
                self.title = record["title"]
                    .as_str()
                    .map(|s| clean(s, 160))
                    .filter(|s| !s.is_empty())
            }
            Some("setWidget") => {
                let below = record["widgetPlacement"] == "belowEditor";
                let lines = record["widgetLines"]
                    .as_array()
                    .map(|lines| {
                        lines
                            .iter()
                            .take(48)
                            .filter_map(Value::as_str)
                            .map(|line| clean(line, 512))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .filter(|s| !s.trim().is_empty());
                replace(
                    &mut self.widgets,
                    &record["widgetKey"],
                    lines.map(|s| (below, s)),
                );
            }
            _ => return false,
        }
        true
    }

    pub fn abort_command(&self) -> &'static str {
        if self.bash.is_some() {
            "abort_bash"
        } else if self.retrying {
            "abort_retry"
        } else {
            "abort"
        }
    }
}

impl ChatView {
    pub(super) fn retry_started(&mut self, record: &Value, changed: &mut Vec<usize>) {
        self.runtime.retrying = true;
        self.runtime.stopping_retry = false;
        let text = t!(
            "chat-retry",
            attempt = record["attempt"],
            attempts = record["maxAttempts"],
            error = record["errorMessage"]
                .as_str()
                .map_or_else(|| t!("chat-provider-error-short"), str::to_owned)
        );
        // 只合并无正文的失败行。模型已经输出的内容必须保留。
        let empty_failure = matches!(self.rows.last(),Some(Row::Assistant{text,thinking,error:Some(_),streaming:false,..})
            if text.is_empty() && thinking.is_empty());
        if empty_failure {
            let index = self.rows.len() - 1;
            self.rows[index] = Row::Notice {
                tone: Tone::Warning,
                text,
            };
            changed.push(index);
            self.runtime.retry_row = Some(index);
        } else {
            self.runtime.retry_row = Some(self.rows.len());
            self.push_notice(Tone::Warning, text);
        }
    }

    pub(super) fn retry_finished(&mut self, record: &Value, changed: &mut Vec<usize>) {
        self.runtime.retrying = false;
        let stopped = std::mem::take(&mut self.runtime.stopping_retry);
        let (tone, text) = if record["success"] == true {
            (Tone::Process, t!("chat-retry-restored"))
        } else if stopped {
            (Tone::Info, t!("chat-retry-stopped"))
        } else {
            (
                Tone::Error,
                record["finalError"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map_or_else(|| t!("chat-retries-did-not-help"), str::to_owned),
            )
        };
        if let Some(index) = self.runtime.retry_row.take()
            && let Some(row @ Row::Notice { .. }) = self.rows.get_mut(index)
        {
            *row = Row::Notice { tone, text };
            changed.push(index);
        } else if tone == Tone::Error {
            self.push_notice(tone, text);
        }
    }

    pub(super) fn load_thinking_preference(&self, cx: &mut Context<Self>) {
        let Some(directory) = self.installation.launch.agent_directory() else {
            return;
        };
        let path = self.workspace.join(directory).join("settings.json");
        let epoch = self.runtime.epoch;
        let read = cx.background_spawn(async move {
            crate::pi_config::read_settings(&path)
                .is_ok_and(|json| json["hideThinkingBlock"] == true)
        });
        cx.spawn(async move |this, cx| {
            let hidden = read.await;
            this.update(cx, |this, cx| {
                if this.runtime.epoch == epoch && this.runtime.hide_thinking.is_none() {
                    this.set_thinking_visibility(hidden, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn set_thinking_visibility(&mut self, hidden: bool, cx: &mut Context<Self>) {
        if self.runtime.hide_thinking.replace(hidden).unwrap_or(false) != hidden {
            self.reset_timeline(false);
            cx.notify();
        }
    }

    fn uses_agent_directory(&self, directory: &Path) -> bool {
        self.installation
            .launch
            .agent_directory()
            .is_some_and(|dir| self.workspace.join(dir) == directory)
    }

    pub fn set_hidden_thoughts(&mut self, directory: &Path, hidden: bool, cx: &mut Context<Self>) {
        if self.uses_agent_directory(directory) {
            self.set_thinking_visibility(hidden, cx);
        }
    }

    pub fn apply_live_setting(
        &mut self,
        directory: &Path,
        command: &Value,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.connection, Connection::Ready(_)) || !self.uses_agent_directory(directory)
        {
            return;
        }
        let prev = self.rows.len();
        self.send_all([command.clone()]);
        self.sync_list(prev, Vec::new());
        cx.notify();
    }

    pub(super) fn receive_runtime_ui(&mut self, record: &Value) {
        if !self.runtime.update_ui(record) {
            let name = record["method"].as_str().unwrap_or("?");
            if self.runtime.unknown.len() < MAX_ITEMS
                && self.runtime.unknown.insert(clean(name, 80))
            {
                self.push_notice(Tone::Warning, t!("chat-unknown-ui", name = clean(name, 80)));
            }
            // 新的交互类型不能由薄壳臆造肯定答案。取消未知请求，避免 Pi 挂起。
            if let Some(id) = record["id"].as_str() {
                self.respond_dialog(id, json!({"cancelled":true}));
            }
        }
    }

    pub(super) fn start_bash(&mut self, command: Value) {
        let detail = tool_detail(&command);
        let private = command["excludeFromContext"] == true;
        match self.send(command) {
            Ok(id) => {
                self.runtime.bash = Some((id, self.rows.len()));
                self.rows.push(Row::Tool {
                    manual: true,
                    name: if private {
                        t!("chat-bash-private")
                    } else {
                        "bash".into()
                    },
                    detail,
                    status: ToolStatus::Running,
                    output: String::new(),
                    images: Vec::new(),
                    expanded: Some(true),
                    view: None,
                    log: ToolLog {
                        started: Some(Instant::now()),
                        ..Default::default()
                    },
                    links: Vec::new(),
                });
            }
            Err(error) => self.push_notice(Tone::Error, error),
        }
    }

    pub(super) fn finish_bash(&mut self, record: &Value, changed: &mut Vec<usize>) {
        let Some((id, index)) = self.runtime.bash.as_ref() else {
            return;
        };
        if record["id"].as_str() != Some(id) {
            return;
        }
        let index = *index;
        self.runtime.bash = None;
        if let Some(Row::Tool {
            status,
            output,
            log,
            ..
        }) = self.rows.get_mut(index)
        {
            let result = &record["data"];
            let text = result["output"]
                .as_str()
                .or_else(|| record["error"].as_str())
                .unwrap_or_default();
            *status = if record["success"] == true
                && result["exitCode"] == 0
                && result["cancelled"] != true
            {
                ToolStatus::Done
            } else {
                ToolStatus::Failed
            };
            *output = tail_lines(text);
            log.text = Arc::from(text);
            log.file = result["fullOutputPath"].as_str().map(PathBuf::from);
            log.duration_ms = log.started.map(|start| start.elapsed().as_millis() as u64);
            if self
                .log_viewer
                .as_ref()
                .is_some_and(|view| view.row == index)
            {
                self.log_finished = Some(index);
            }
            changed.push(index);
        }
    }

    pub(super) fn apply_runtime_event(&mut self, record: &Value, changed: &mut Vec<usize>) {
        match record["type"].as_str() {
            Some("queue_update") => self.runtime.update_queue(record),
            Some("session_info_changed") => {
                self.session_name = record["name"].as_str().map(str::to_owned)
            }
            Some("thinking_level_changed") => {
                self.thinking_level = record["level"].as_str().map(str::to_owned)
            }
            Some("summarization_retry_scheduled" | "summarization_retry_attempt_start") => {
                self.runtime.summary_retry = true
            }
            Some("summarization_retry_finished") => self.runtime.summary_retry = false,
            Some("bash_execution_update") => {
                if let Some((id, row)) = &self.runtime.bash
                    && record["id"].as_str() == Some(id)
                    && let Some(delta) = record["delta"].as_str()
                    && let Some(Row::Tool { output, .. }) = self.rows.get_mut(*row)
                {
                    output.push_str(delta);
                    *output = tail_lines(output);
                    changed.push(*row);
                }
            }
            Some("message_end")
                if record["message"]["role"] == "custom"
                    && record["message"]["display"] == true =>
            {
                self.push_notice(Tone::Info, sessions::message_text(&record["message"]));
            }
            _ => {}
        }
    }

    pub(super) fn cleared_queue(&mut self, record: &Value, changed: &mut Vec<usize>) {
        let Some((count, removed)) = self.runtime.take_cleared(record) else {
            return;
        };
        for entry in removed {
            if let Some(row @ Row::User { steering: true, .. }) = self.rows.get_mut(entry.row) {
                *row = Row::Unsent {
                    draft: entry.original,
                    reason: t!("queue-unsent"),
                };
                changed.push(entry.row);
            }
        }
        self.first_user_title = history::first_title(&self.rows);
        self.push_notice(Tone::Info, t!("queue-removed", count = count));
    }

    pub(super) fn render_runtime_strip(
        &self,
        below: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !matches!(self.connection, Connection::Ready(_)) {
            return None;
        }
        let rt = &self.runtime;
        let show_queue = !below && rt.pending() > 0;
        let show_info = below && (rt.title.is_some() || !rt.statuses.is_empty());
        if !show_queue && !show_info && !rt.widgets.values().any(|(b, _)| *b == below) {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let mut body = v_flex()
            .w_full()
            .min_w(px(0.))
            .gap(px(4.))
            .px(px(12.))
            .py(px(6.))
            .when(!colors.is_wallpaper_mode(), |row| {
                row.bg(colors.element_background).rounded(px(10.))
            })
            .map(|row| colors.wallpaper_block(row));
        if show_queue {
            body = body.child(
                h_flex()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        Label::new(t!("queue-count", steer = rt.queue[0], follow = rt.queue[1]))
                            .size(LabelSize::Small),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("clear-pi-queue", t!("slash-clear-queue"))
                            .size(ButtonSize::Compact)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let before = this.rows.len();
                                this.clear_queued();
                                this.sync_list(before, Vec::new());
                                cx.notify();
                            })),
                    ),
            );
        }
        if show_info {
            let text = rt
                .title
                .iter()
                .chain(rt.statuses.values())
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join("  ·  ");
            body = body.child(Label::new(text).size(LabelSize::Small).color(Color::Muted));
        }
        for (_, text) in rt.widgets.values().filter(|(b, _)| *b == below) {
            body = body.child(Label::new(text.clone()).size(LabelSize::Small));
        }
        Some(
            h_flex()
                .w_full()
                .flex_none()
                .justify_center()
                .px(px(12.))
                .pb(px(6.))
                .child(
                    div()
                        .id(if below { "pi-below" } else { "pi-above" })
                        .w_full()
                        .max_w(px(self.transcript_width.max(1.)))
                        .max_h(px(if self.narrow_composer { 64. } else { 96. }))
                        .overflow_y_scroll()
                        .child(body),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn widgets_have_identity_placement_and_removal() {
        let mut state = Runtime::default();
        state.update_ui(&json!({"method":"setWidget","widgetKey":"test","widgetLines":["hi"]}));
        assert_eq!(state.widgets["test"], (false, "hi".into()));
        state.update_ui(&json!({"method":"setWidget","widgetKey":"test","widgetPlacement":"belowEditor","widgetLines":["a","b"]}));
        assert_eq!(state.widgets["test"], (true, "a\nb".into()));
        state.update_ui(&json!({"method":"setWidget","widgetKey":"test"}));
        assert!(state.widgets.is_empty());
        state.update_ui(
            &json!({"method":"setStatus","statusKey":"ok","statusText":"\u{1b}[32m正常\u{1b}[0m"}),
        );
        state.update_ui(&json!({"method":"setTitle","title":"进度"}));
        assert_eq!(state.statuses["ok"], "正常");
        assert_eq!(state.title.as_deref(), Some("进度"));
        state.update_ui(&json!({"method":"setStatus","statusKey":"ok"}));
        state.update_ui(&json!({"method":"setTitle","title":""}));
        assert!(state.statuses.is_empty() && state.title.is_none());
        assert!(!state.update_ui(&json!({"method":"other"})));
    }

    #[test]
    fn clearing_an_identical_message_only_restores_its_original_draft() {
        let mut state = Runtime::default();
        state.track("1", 1, "same".into(), false);
        state.update_queue(&json!({"steering":["same"]}));
        state.update_queue(&json!({"steering":[]}));
        state.track("2", 5, "same".into(), false);
        state.track("3", 6, "@附件".into(), true);
        state.track("4", 7, "handled".into(), true);
        state.resolve_prompt(&json!({"id":"4","data":{"disposition":"handled"}}));
        state.update_queue(&json!({"steering":["same"],"followUp":["expanded"]}));
        state.start_clear("req");
        for row in state.row_indices() {
            *row += 10;
        }
        state.update_queue(&json!({"steering":[],"followUp":[]}));
        assert!(state.take_cleared(&json!({"id":"other"})).is_none());
        let (count,removed)=state.take_cleared(&json!({"id":"req","success":true,"data":{"steering":["same"],"followUp":["expanded"]}})).unwrap();
        assert_eq!(count, 2);
        assert_eq!(removed[0].row, 15);
        assert_eq!(removed[1].row, 16);
        assert_eq!(removed[1].original.content.as_ref(), "@附件");
        assert!(!state.clearing());
    }

    #[test]
    fn steering_precedes_identical_follow_ups_and_clearing_does_not_deliver() {
        let mut state = Runtime::default();
        state.track("f1", 2, "same".into(), true);
        state.track("f2", 3, "same".into(), true);
        state.track("s", 4, "extra".into(), false);
        state.update_queue(&json!({"steering":["extra"],"followUp":["same","same"]}));
        assert_eq!(state.next_delivered(), None);
        state.update_queue(&json!({"steering":[],"followUp":["same","same"]}));
        assert_eq!(state.next_delivered(), Some(4));
        state.update_queue(&json!({"steering":[],"followUp":["same"]}));
        assert_eq!(state.next_delivered(), Some(2));
        state.start_clear("clear");
        state.update_queue(&json!({"steering":[],"followUp":[]}));
        assert_eq!(state.next_delivered(), None);
    }

    #[test]
    fn snapshots_replace_queue_and_cancel_targets_only_the_active_operation() {
        let mut state = Runtime::default();
        state.update_queue(&json!({"steering":["one"],"followUp":["two","three"]}));
        assert_eq!(state.pending(), 3);
        state.update_queue(&json!({"steering":[],"followUp":[]}));
        assert_eq!(state.pending(), 0);
        assert_eq!(state.abort_command(), "abort");
        state.retrying = true;
        assert_eq!(state.abort_command(), "abort_retry");
        state.bash = Some(("id".into(), 1));
        assert_eq!(state.abort_command(), "abort_bash");
    }
}
