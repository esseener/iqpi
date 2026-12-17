//! [INPUT]: 打开的 Pi 会话、未发送内容、窗口退出事件、更新重启请求与主题确认框。
//! [OUTPUT]: 关闭会话、移除项目、退出窗口和重启更新前统一提示并在真退出前并发停机全部活跃 Pi 子进程；Windows 开启托盘关闭隐藏且托盘存活时先隐藏窗口。
//! [POS]: 只决定是否可以关闭或重启。HubView 与 AutoUpdater 负责执行释放和切换。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

#[derive(Clone)]
enum Target {
    Session(Entity<ChatView>),
    All,
    Project(PathBuf),
    Quit,
    RestartToUpdate,
}

#[derive(Default)]
struct Pending {
    drafts: HashSet<gpui::EntityId>,
    running: HashSet<gpui::EntityId>,
    terminal: bool,
}

impl Pending {
    fn collect(target: &Target, hub: &HubView, cx: &App) -> Self {
        let mut state = Self::default();
        for project in &hub.workspaces {
            if matches!(target, Target::Project(path) if *path != project.path) {
                continue;
            }
            for open in &project.chats {
                if matches!(target, Target::Session(view) if view != &open.view) {
                    continue;
                }
                let chat = open.view.read(cx);
                let id = open.view.entity_id();
                state.terminal |= chat.in_terminal();
                if chat.has_unsent(cx) {
                    state.drafts.insert(id);
                }
                if chat.is_running() || chat.session_activity() == SessionActivity::Waiting {
                    state.running.insert(id);
                }
            }
        }
        state
    }

    fn covered_by(&self, previous: &Self) -> bool {
        (!self.terminal || previous.terminal)
            && self.drafts.is_subset(&previous.drafts)
            && self.running.is_subset(&previous.running)
    }

    fn question(&self, target: &Target, cx: &App) -> (String, String, String) {
        let (title, accept) = match target {
            Target::Session(view) => (
                t!(
                    "hub-close-question",
                    title = sessions::one_line(&view.read(cx).title(), 60)
                ),
                t!("hub-close"),
            ),
            Target::All => (
                if self.running.is_empty() {
                    t!("hub-close-drafts-question")
                } else {
                    t!("hub-close-all-question", count = self.running.len())
                },
                t!("hub-close-all"),
            ),
            Target::Project(_) => (t!("hub-remove-drafts-question"), t!("hub-remove-project")),
            Target::Quit => (t!("hub-quit-question"), t!("hub-quit")),
            Target::RestartToUpdate => (
                if self.running.is_empty() {
                    t!("hub-restart-drafts-question")
                } else {
                    t!("hub-restart-question")
                },
                t!("hub-restart"),
            ),
        };
        let mut detail = Vec::new();
        if !self.drafts.is_empty() {
            detail.push(t!("hub-unsent-warning"));
        }
        if !self.running.is_empty() {
            detail.push(if matches!(target, Target::Session(_)) {
                t!("hub-close-about")
            } else if matches!(target, Target::RestartToUpdate) {
                t!("hub-restart-about")
            } else {
                t!("hub-close-all-about")
            });
        }
        (title, detail.join("\n"), accept)
    }
}

impl HubView {
    pub(super) fn protect_window(window: &Window, cx: &Context<Self>) {
        let hub = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            #[cfg(target_os = "windows")]
            if Settings::get(cx).tray_icon && crate::platform::tray::is_running() {
                match Settings::get(cx).close_behavior {
                    crate::settings::CloseBehavior::Tray => {
                        crate::platform::hide_window(window);
                        return false;
                    }
                    crate::settings::CloseBehavior::Ask => {
                        hub.update(cx, |hub, cx| hub.prompt_close_to_tray(window, cx))
                            .ok();
                        return false;
                    }
                    crate::settings::CloseBehavior::Quit => {}
                }
            }
            hub.update(cx, |hub, cx| {
                let can = hub.can_close_now(&Target::Quit, window, cx);
                if can {
                    hub.shutdown_open_chats(cx);
                }
                can
            })
            .unwrap_or(true)
        });
    }

    #[cfg(target_os = "windows")]
    fn prompt_close_to_tray(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirming_close || crate::ui::prompt::is_active(&window.context_stack()) {
            return;
        }
        self.confirming_close = true;
        let actions = [
            gpui::PromptButton::ok(t!("close-tray-hide")),
            gpui::PromptButton::new(t!("close-tray-always-hide")),
            gpui::PromptButton::new(t!("close-tray-quit")),
            gpui::PromptButton::cancel(t!("hub-cancel")),
        ];
        let answer = window.prompt(
            gpui::PromptLevel::Info,
            &t!("close-tray-prompt-title"),
            Some(&t!("close-tray-prompt-about")),
            &actions,
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let choice = answer.await.ok();
            let _ = this.update_in(cx, |this, window, cx| {
                this.confirming_close = false;
                match choice {
                    Some(0) => {
                        crate::platform::hide_window(window);
                    }
                    Some(1) => {
                        crate::settings::set(cx, "close_behavior", serde_json::json!("tray"));
                        crate::platform::hide_window(window);
                    }
                    Some(2) => {
                        if this.can_close_now_with(&Target::Quit, true, window, cx) {
                            this.finish_close(Target::Quit, cx);
                        }
                    }
                    _ => cx.notify(),
                }
            });
        })
        .detach();
    }

    pub fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.request_close(Target::Quit, window, cx);
    }

    pub(super) fn confirm_restart_to_update(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request_close(Target::RestartToUpdate, window, cx);
    }

    pub(super) fn confirm_remove(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request_close(Target::Project(path), window, cx);
    }

    pub(super) fn confirm_close(
        &mut self,
        view: Entity<ChatView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request_close(Target::Session(view), window, cx);
    }

    pub(super) fn confirm_close_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.request_close(Target::All, window, cx);
    }

    fn request_close(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_close_now(&target, window, cx) {
            self.finish_close(target, cx);
        }
    }

    // 系统关闭请求需要同步决定是否让行。若弹出确认框，异步应答只执行一次。
    fn can_close_now(
        &mut self,
        target: &Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.can_close_now_with(target, false, window, cx)
    }

    fn can_close_now_with(
        &mut self,
        target: &Target,
        from_prompt: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.confirming_close
            || (!from_prompt && crate::ui::prompt::is_active(&window.context_stack()))
        {
            return false;
        }
        let pending = Pending::collect(target, self, cx);
        if pending.terminal && !matches!(target, Target::Quit | Target::RestartToUpdate) {
            self.notice = Some((t!("terminal-in-use"), Color::Warning));
            cx.notify();
            return false;
        }
        if pending.drafts.is_empty() && pending.running.is_empty() {
            return true;
        }
        self.confirming_close = true;
        let (question, detail, accept) = pending.question(target, cx);
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &question,
            Some(&detail),
            &crate::ui::prompt::confirm_actions(accept),
            cx,
        );
        let target = target.clone();
        cx.spawn(async move |this, cx| {
            let confirmed = answer.await.ok() == Some(0);
            this.update(cx, |this, cx| {
                this.confirming_close = false;
                if confirmed {
                    // 等待期间其他会话可能收到了草稿或开始工作。
                    if Pending::collect(&target, this, cx).covered_by(&pending) {
                        this.finish_close(target, cx);
                    } else {
                        this.notice = Some((t!("hub-close-changed"), Color::Warning));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        false
    }

    fn finish_close(&mut self, target: Target, cx: &mut Context<Self>) {
        match target {
            Target::Session(view) => self.close_chat(&view, cx),
            Target::All => {
                for chat in self.open_chats() {
                    self.close_chat(&chat, cx);
                }
            }
            Target::Project(path) => self.remove_workspace(&path, cx),
            Target::Quit => {
                self.shutdown_open_chats(cx);
                cx.quit();
            }
            Target::RestartToUpdate => {
                self.shutdown_open_chats(cx);
                crate::updater::AutoUpdater::global(cx)
                    .update(cx, |updater, cx| updater.restart_to_update(cx));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approving_one_draft_cannot_discard_another_or_stop_new_work() {
        let before = Pending {
            drafts: HashSet::from([1.into()]),
            running: HashSet::from([2.into()]),
            terminal: false,
        };
        assert!(before.covered_by(&before));
        assert!(Pending::default().covered_by(&before));
        for changes in [
            Pending {
                drafts: HashSet::from([2.into()]),
                ..Pending::default()
            },
            Pending {
                running: HashSet::from([1.into()]),
                ..Pending::default()
            },
            Pending {
                terminal: true,
                ..Pending::default()
            },
        ] {
            assert!(!changes.covered_by(&before));
        }
    }
}
