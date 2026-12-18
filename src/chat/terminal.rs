//! [INPUT]: 终端切换请求、窗口内选择、当前进程、项目和会话文件。
//! [OUTPUT]: 等待旧连接退出，按需运行原生终端，再用 RPC 读取同一会话。微信专用标签禁止终端交接。
//! [POS]: 终端、模型刷新和普通重载共用进程互斥。仅刷新模型时保留选模器。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

impl ChatView {
    pub fn pi_status(&self) -> (pi::Version, Option<usize>) {
        (
            self.installation.version,
            if matches!(self.connection, Connection::Ready(_)) {
                self.dynamic_commands
            } else {
                None
            },
        )
    }

    pub fn in_terminal(&self) -> bool {
        matches!(self.connection, Connection::Terminal)
    }

    pub fn handing_off(&self) -> bool {
        matches!(
            self.connection,
            Connection::Terminal | Connection::Restarting
        )
    }

    pub fn can_use_terminal(&self) -> bool {
        !self.is_weixin_bridge_tab()
            && matches!(self.connection, Connection::Ready(_))
            && self.received_state
            && self.session_file.is_some()
            && pi::terminal::supported(&self.installation)
            && self.allows_automatic_reload()
    }

    pub(super) fn handoff_banner(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        h_flex()
            .w_full()
            .px(px(16.))
            .py(px(8.))
            .gap(px(8.))
            .map(|bar| colors.wallpaper_block(bar))
            .child(Icon::new(IconName::Terminal).color(Color::Muted))
            .child(
                Label::new(if self.in_terminal() {
                    t!("terminal-in-use")
                } else {
                    t!("pi-reconnecting")
                })
                .size(LabelSize::Small),
            )
            .into_any_element()
    }

    fn terminal_note(&mut self, text: String, cx: &mut Context<Self>) {
        let before = self.rows.len();
        self.push_notice(Tone::Warning, text);
        self.sync_list(before, Vec::new());
        cx.notify();
    }

    pub fn open_terminal(
        &mut self,
        command: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_weixin_bridge_tab() {
            self.terminal_note(t!("weixin-locked-session"), cx);
            return;
        }
        if !self.can_use_terminal() {
            self.terminal_note(t!("terminal-unavailable"), cx);
            return;
        }
        // 菜单内的终端命令仅做引导。分享、上报和信任操作都须在原生界面再次主动输入。
        if let Some(name) = command {
            let mcp = name == "mcp"
                && self.slash_commands.iter().any(|cmd| {
                    cmd.name.as_ref() == "mcp"
                        && cmd.source == slash::Source::Terminal
                        && cmd.path.as_deref() == Some(Path::new("builtin:mcp"))
                });
            let title = if mcp {
                t!("terminal-mcp")
            } else {
                t!("terminal-only", name = name)
            };
            let mut buttons = Vec::with_capacity(3);
            if mcp {
                buttons.push(gpui::PromptButton::new(t!("terminal-mcp-status")));
            }
            buttons.extend(crate::ui::prompt::confirm_actions(t!("piup-terminal")));
            let answer = window.prompt(
                gpui::PromptLevel::Info,
                &title,
                Some(&t!("terminal-guide", name = name)),
                &buttons,
                cx,
            );
            let file = self.session_file.clone();
            let epoch = self.runtime.epoch;
            cx.spawn(async move |this, cx| {
                if let Ok(choice) = answer.await
                    && choice <= usize::from(mcp)
                {
                    this.update(cx, |this, cx| {
                        if this.runtime.epoch != epoch
                            || this.session_file != file
                            || !this.can_use_terminal()
                        {
                            this.terminal_note(t!("terminal-unavailable"), cx);
                        } else if mcp && choice == 0 {
                            let before = this.rows.len();
                            this.send_all([json!({"type":"prompt","message":"/mcp"})]);
                            this.sync_list(before, Vec::new());
                            cx.notify();
                        } else {
                            this.begin_terminal(cx);
                        }
                    })
                    .ok();
                }
            })
            .detach();
        } else {
            self.begin_terminal(cx);
        }
    }

    fn begin_terminal(&mut self, cx: &mut Context<Self>) {
        if self.is_weixin_bridge_tab() {
            self.terminal_note(t!("weixin-locked-session"), cx);
            return;
        }
        let Some(file) = &self.session_file else {
            return;
        };
        let Ok(command) = pi::terminal::interactive(&self.installation, &self.workspace, file)
        else {
            self.terminal_note(t!("terminal-open-failed"), cx);
            return;
        };
        self.handoff(self.installation.clone(), Some(command), cx);
    }

    pub(super) fn handoff(
        &mut self,
        installation: Installation,
        command: Option<std::process::Command>,
        cx: &mut Context<Self>,
    ) {
        self._events_task = Task::ready(());
        let next = if command.is_some() {
            Connection::Terminal
        } else {
            Connection::Restarting
        };
        let Connection::Ready(process) = std::mem::replace(&mut self.connection, next) else {
            unreachable!()
        };
        if matches!(self.available_models, Catalog::Reconnecting) {
            self.close_usage(cx);
        } else {
            self.close_popovers(cx);
        }
        self.tree = None;
        self.fail_plugin_calls(cx);
        self.received_state = false;
        self.dynamic_commands = None;
        cx.emit(ChatEvent::Changed);
        cx.notify();
        let (done, waiting) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = process.stop_and_wait().then(|| {
                let Some(mut cmd) = command else {
                    return (true, Ok(installation));
                };
                let success = cmd.status().is_ok_and(|status| status.success());
                // 用户能在终端更新 Pi。归还会话前必须再次检查兼容性。
                (success, pi::check_installation(&installation.launch))
            });
            done.send(result).ok();
        });
        self._events_task = cx.spawn(async move |this, cx| {
            let result = waiting.await.ok().flatten();
            this.update(cx, |this, cx| {
                if !this.handing_off() {
                    return;
                }
                let terminal = this.in_terminal();
                let (success, installation) = match result {
                    Some((success, Ok(found))) => (success, found),
                    failed => {
                        let message = if let Some((_, Err(error))) = failed {
                            cx.emit(ChatEvent::InstallationChanged);
                            error.to_string()
                        } else {
                            t!("pi-stop-failed")
                        };
                        this.connection = Connection::Failed(message);
                        this.available_models = Catalog::Idle;
                        this.model_picker = None;
                        this.running = false;
                        this.pending_prompt = false;
                        this.runtime = runtime::Runtime::default();
                        cx.notify();
                        return;
                    }
                };
                if terminal && installation != this.installation {
                    cx.emit(ChatEvent::InstallationChanged);
                }
                this.resume_rpc(installation, cx);
                if !success {
                    this.terminal_note(t!("terminal-open-failed"), cx);
                }
                if terminal {
                    cx.emit(ChatEvent::Settled);
                }
            })
            .ok();
        });
    }
}
