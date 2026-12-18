//! [INPUT]: 用户的刷新请求、当前 Pi 配置文件的元数据与会话忙闲状态。
//! [OUTPUT]: 只在空闲时交接同一份会话。合并写入和连点，保留搜索词及输入草稿。
//! [POS]: Pi 的 get_available_models 读取进程缓存。重读本地配置必须重新连接；微信专用标签不自动重连。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::AppContext;

use super::{Catalog, ChatView, Connection, Context, Row, Task};
use crate::pi::profile::{Stamp, Watch};

#[derive(Default)]
pub(super) struct ModelSync {
    watch: Watch,
    poll: Option<Task<()>>,
    pub(super) pending: bool,
}

// 自动交接不能再次执行启动参数内的提示词或改选会话。
fn replayable(args: &[String]) -> bool {
    if !crate::pi::terminal::supports_handoff(args) {
        return false;
    }
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--agent-dir"
            | "--session-dir"
            | "--model"
            | "--models"
            | "--provider"
            | "--thinking"
            | "--tools"
            | "--extension"
            | "-e"
            | "--skill"
            | "--prompt-template"
            | "--theme"
            | "--append-system-prompt"
            | "--system-prompt"
            | "--api-key" => {
                if args.next().is_none() {
                    return false;
                }
            }
            flag if flag.starts_with('-') => {}
            _ => return false,
        }
    }
    true
}

impl ChatView {
    pub(super) fn can_refresh_model_profile(&self) -> bool {
        matches!(self.connection, Connection::Ready(_))
            && replayable(&self.installation.launch.args)
            && !self.is_weixin_bridge_tab()
            && (self.rows.is_empty() || self.session_file.is_some())
            && !self
                .rows
                .iter()
                .any(|row| matches!(row, Row::Unsent { .. }))
    }

    pub(super) fn model_refresh_tip(&self) -> String {
        if self.available_models.loading() {
            t!("chat-loading-models")
        } else if self.is_external_mirror() {
            if self.weixin_can_send() {
                t!("chat-refresh-models")
            } else {
                t!("weixin-toast-not-ready")
            }
        } else if !self.can_refresh_model_profile() {
            t!("chat-models-protected")
        } else if self.model_sync.pending || !self.allows_automatic_reload() {
            t!("chat-models-queued")
        } else if let Some(dir) = self.installation.launch.agent_directory() {
            t!(
                "chat-refresh-from",
                path = crate::sessions::display_path(&self.workspace.join(dir))
            )
        } else {
            t!("chat-refresh-models")
        }
    }

    pub(super) fn refresh_model_profile(&mut self, cx: &mut Context<Self>) {
        if !self.can_refresh_model_profile() || self.available_models.loading() {
            return;
        }
        if !self.allows_automatic_reload() || self.tree.is_some() {
            self.model_sync.pending = true;
            cx.notify();
            return;
        }
        self.model_sync.pending = false;
        self.available_models = Catalog::Reconnecting;
        self.handoff(self.installation.clone(), None, cx);
    }

    // 窗口只轮询当前会话。切回旧会话时保留其上次读数。
    pub(crate) fn poll_model_profile(&mut self, cx: &mut Context<Self>) {
        if !self.received_state || !matches!(self.connection, Connection::Ready(_)) {
            return;
        }
        if self.model_sync.pending {
            if !self.can_refresh_model_profile() {
                self.model_sync.pending = false;
                cx.notify();
            } else if self.allows_automatic_reload() && self.tree.is_none() {
                self.refresh_model_profile(cx);
            }
            return;
        }
        if self.model_sync.poll.is_some() {
            return;
        }
        let Some(dir) = self.installation.launch.agent_directory() else {
            return;
        };
        let project = self.workspace.clone();
        let read =
            cx.background_spawn(async move { Stamp::read(&project.join(dir), Some(&project)) });
        self.model_sync.poll = Some(cx.spawn(async move |this, cx| {
            let stamp = read.await;
            this.update(cx, |this, cx| {
                this.model_sync.poll = None;
                if this.model_sync.watch.changed(stamp) && this.can_refresh_model_profile() {
                    if this.available_models.loading() {
                        this.model_sync.pending = true;
                    } else {
                        this.refresh_model_profile(cx);
                    }
                }
            })
            .ok();
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_refresh_never_replays_prompts_or_session_arguments() {
        let safe =
            |args: &[&str]| replayable(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(safe(&[]));
        assert!(safe(&["--no-mcp", "--model", "abc", "--agent-dir", "dir"]));
        for args in [
            vec!["--", "do work"],
            vec!["--model", "x", "message"],
            vec!["--session", "other"],
            vec!["@file"],
            vec!["--continue"],
            vec!["--session=other"],
            vec!["--mode=rpc"],
            vec!["--no-session"],
        ] {
            assert!(!safe(&args));
        }
    }
}
