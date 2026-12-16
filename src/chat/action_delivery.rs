//! [INPUT]: 用户提交的分享或反馈选项、当前会话文件和 get_entries 回执。
//! [OUTPUT]: 验证文件版本和当前分支后，生成待确认的操作。
//! [POS]: 本模块没有上传入口。用户在复核页确认后，action_panel 才调用 Pi。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

pub(super) struct Pending {
    request_id: String,
    snapshot: Snapshot,
    delivery: Delivery,
    _timeout: Task<()>,
}

pub(in crate::chat) fn active_branch(
    data: &Value,
    since: Option<&str>,
) -> Result<Option<String>, String> {
    let changed = || t!("chat-command-changed");
    let entries = data["entries"].as_array().ok_or_else(changed)?;
    // 本地末行应与 Pi 的末行一致。分支指针则可以指向更早的任意一条记录。
    if since.is_some() && !entries.is_empty() {
        return Err(changed());
    }
    match data.get("leafId") {
        Some(Value::String(id)) if !id.is_empty() => Ok(Some(id.clone())),
        Some(Value::Null) => Ok(None),
        _ => Err(changed()),
    }
}

impl ChatView {
    pub(super) fn review_delivery(&mut self, upload: bool, cx: &mut Context<Self>) {
        let Some(p) = &self.action_panel else { return };
        let delivery = match p.page {
            Page::Share(target) => Delivery::Share(target),
            Page::Report(attachment) => {
                let hint = p.input.read(cx).text();
                if hint.len() > 16 * 1024 {
                    self.set_panel_error(t!("bug-long"), cx);
                    return;
                }
                Delivery::Report {
                    attachment,
                    hint: hint.trim().to_owned(),
                    upload,
                }
            }
            _ => return,
        };
        if delivery.online() && crate::pi_updates::offline(&self.installation) {
            self.set_panel_error(t!("cmd-offline"), cx);
            return;
        }
        let mut snapshot = Snapshot {
            workspace: self.workspace.clone(),
            file: self.session_file.clone(),
            id: self.session_id.clone(),
            revision: None,
            leaf: None,
            model: self
                .model
                .as_ref()
                .map(|m| (m.provider.to_string(), m.id.to_string())),
            thinking: self.thinking_level.clone(),
        };
        self.panel_job(
            move || {
                snapshot.revision = sdk::Revision::read(snapshot.file.as_deref())?;
                if snapshot.revision.is_none() && delivery.needs_messages() {
                    return Err(t!("cmd-empty"));
                }
                Ok(Page::Prepared(Box::new((snapshot, delivery))))
            },
            cx,
        );
    }

    pub(super) fn request_review_branch(
        &mut self,
        (snapshot, delivery): (Snapshot, Delivery),
        cx: &mut Context<Self>,
    ) {
        if !self.panel_current() || snapshot.id != self.session_id {
            self.set_panel_error(t!("chat-command-changed"), cx);
            return;
        }
        let Some(stamp) = &snapshot.revision else {
            self.review(Confirm::Send(snapshot, delivery), cx);
            return;
        };
        let mut query = json!({"type":"get_entries"});
        if let Some(last) = &stamp.last {
            query["since"] = json!(last);
        }
        let Ok(id) = self.send(query) else {
            self.set_panel_error(t!("chat-command-changed"), cx);
            return;
        };
        let request_id = id.clone();
        let timeout = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(20))
                .await;
            this.update(cx, |this, cx| {
                this.receive_review_branch(&json!({"id": id, "success":false}), cx);
            })
            .ok();
        });
        if let Some(panel) = &mut self.action_panel {
            panel.busy = true;
            panel.branch = Some(Pending {
                request_id,
                snapshot,
                delivery,
                _timeout: timeout,
            });
        }
        cx.notify();
    }

    pub(in crate::chat) fn receive_review_branch(
        &mut self,
        response: &Value,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(panel) = self.action_panel.as_mut() else {
            return false;
        };
        if panel
            .branch
            .as_ref()
            .is_none_or(|b| response["id"].as_str() != Some(b.request_id.as_str()))
        {
            return false;
        }
        let Pending {
            mut snapshot,
            delivery,
            ..
        } = panel.branch.take().unwrap();
        panel.busy = false;
        panel.needs_focus = true;
        let since = snapshot.revision.as_ref().and_then(|s| s.last.as_deref());
        let leaf = if response["success"] == true {
            active_branch(&response["data"], since)
        } else {
            Err(t!("chat-command-changed"))
        };
        match leaf {
            Ok(None) if delivery.needs_messages() => self.set_panel_error(t!("cmd-empty"), cx),
            Ok(leaf) => {
                snapshot.leaf = leaf;
                self.review(Confirm::Send(snapshot, delivery), cx);
            }
            Err(message) => self.set_panel_error(message, cx),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_active_branch_is_not_the_end_of_the_file() {
        let data = json!({"entries":[],"leafId":"chosen"});
        assert_eq!(
            active_branch(&data, Some("other")).unwrap().as_deref(),
            Some("chosen")
        );
        assert!(active_branch(&json!({"entries":[]}), Some("other")).is_err());
        assert!(
            active_branch(
                &json!({"entries":[{"id":"later"}],"leafId":"later"}),
                Some("other")
            )
            .is_err()
        );
        assert!(
            active_branch(&json!({"entries":[],"leafId":null}), Some("other"))
                .unwrap()
                .is_none()
        );
    }
}
