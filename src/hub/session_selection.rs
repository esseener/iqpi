//! [INPUT]: 项目内可见的会话行、Ctrl 或 Shift 单击、分组右键和整理菜单。
//! [OUTPUT]: 按文件标识多选，在同一次撤销中提交整组修改，并排除微信专用标签。
//! [POS]: 选择只在当前窗口存活。批量操作不关闭、归档或删除会话。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use sidebar::{Change, Lane};

#[derive(Default)]
pub(super) struct Selection {
    project: PathBuf,
    anchor: Option<PathBuf>,
    files: HashSet<PathBuf>,
}

impl Selection {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn contains(&self, row: &SessionRow) -> bool {
        self.project == row.workspace && row.file.as_ref().is_some_and(|p| self.files.contains(p))
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    fn select(
        &mut self,
        workspace: &Path,
        target: &Path,
        toggle: bool,
        range: Option<&[PathBuf]>,
        active: Option<&Path>,
    ) {
        if self.project != workspace {
            self.clear();
            self.project = workspace.to_path_buf();
        }
        if let Some(order) = range {
            let start = self.anchor.as_deref().or(active).unwrap_or(target);
            let pos = |path: &Path| order.iter().position(|file| file == path);
            if let (Some(a), Some(b)) = (pos(start), pos(target)) {
                if !toggle {
                    self.files.clear();
                }
                self.anchor = Some(start.to_path_buf());
                self.files
                    .extend(order[a.min(b)..=a.max(b)].iter().cloned());
                return;
            }
        }
        if toggle && self.files.remove(target) {
            self.anchor = None;
        } else {
            if !toggle {
                self.files.clear();
            }
            self.anchor = Some(target.to_path_buf());
            self.files.insert(target.to_path_buf());
        }
    }
}

impl HubView {
    pub(super) fn extend_session_selection(
        &mut self,
        row: &SessionRow,
        event: &ClickEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if row
            .open_chat
            .as_ref()
            .is_some_and(|v| v.read(cx).is_weixin_bridge_tab())
            || row
                .file
                .as_deref()
                .is_some_and(crate::weixin_bridge::is_bridge_session_path)
        {
            if !self.selection.is_empty() {
                self.selection.clear();
                cx.notify();
            }
            return false;
        }
        let modifiers = event.modifiers();
        let toggle = modifiers.secondary();
        if (!toggle && !modifiers.shift) || row.mark.lane == Lane::Archived {
            if !self.selection.is_empty() {
                self.selection.clear();
                cx.notify();
            }
            return false;
        }
        let Some(target) = row.file.as_deref() else {
            return true;
        };
        let Some(project) = self
            .workspaces
            .iter()
            .find(|entry| entry.path == row.workspace)
        else {
            return true;
        };
        let range = modifiers.shift.then(|| {
            let rows = self.session_rows(project, cx);
            let compact = rows.iter().all(|r| r.section() == Lane::Active);
            rows.into_iter()
                .filter(|r| {
                    !r.open_chat
                        .as_ref()
                        .is_some_and(|v| v.read(cx).is_weixin_bridge_tab())
                        && !r
                            .file
                            .as_deref()
                            .is_some_and(crate::weixin_bridge::is_bridge_session_path)
                })
                .filter(|r| r.mark.lane != Lane::Archived && self.visible_row(r, compact))
                .filter_map(|r| r.file)
                .collect::<Vec<_>>()
        });
        let active = self
            .active_chat
            .as_ref()
            .and_then(|view| view.read(cx).session_file());
        self.selection
            .select(&row.workspace, target, toggle, range.as_deref(), active);
        cx.notify();
        true
    }

    pub(super) fn visible_row(&self, row: &SessionRow, compact: bool) -> bool {
        if row.open_chat.is_some() && row.open_chat == self.active_chat {
            return true;
        }
        let lane = row.section();
        (compact || !self.sidebar.collapsed(&row.workspace, lane, ""))
            && (row.mark.group.is_empty()
                || !self
                    .sidebar
                    .collapsed(&row.workspace, lane, &row.mark.group))
    }

    pub(super) fn selected_sessions(&self, cx: &App) -> Vec<SessionRow> {
        let Some(entry) = self
            .workspaces
            .iter()
            .find(|entry| entry.path == self.selection.project)
        else {
            return Vec::new();
        };
        self.session_rows(entry, cx)
            .into_iter()
            .filter(|row| self.selection.contains(row) && row.mark.lane != Lane::Archived)
            .collect()
    }

    pub(super) fn group_menu(
        &mut self,
        path: &Path,
        lane: Lane,
        name: &str,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(project) = self.workspaces.iter().find(|entry| entry.path == path) else {
            return;
        };
        let rows: Vec<_> = self
            .session_rows(project, cx)
            .into_iter()
            .filter(|r| {
                r.section() == lane
                    && r.mark.group == name
                    && r.file.is_some()
                    && !r
                        .open_chat
                        .as_ref()
                        .is_some_and(|v| v.read(cx).is_weixin_bridge_tab())
                    && !r
                        .file
                        .as_deref()
                        .is_some_and(crate::weixin_bridge::is_bridge_session_path)
            })
            .collect();
        let mut group = rows.into_iter();
        let Some(row) = group.next() else { return };
        self.selection = Selection {
            project: path.to_owned(),
            anchor: row.file.clone(),
            files: group
                .filter_map(|r| r.file)
                .chain(row.file.clone())
                .collect(),
        };
        self.open_session_menu(row, position, cx);
    }

    pub(super) fn organize_selection(
        &mut self,
        rows: &[SessionRow],
        change: Change,
        cx: &mut Context<Self>,
    ) {
        if !matches!(
            change,
            Change::Group(_)
                | Change::Read(_)
                | Change::Snooze(_)
                | Change::Move(Lane::Active | Lane::Settled | Lane::Pinned)
        ) {
            return;
        }
        let now = sidebar::now();
        let mut changes = Vec::with_capacity(rows.len());
        for row in rows {
            if row
                .open_chat
                .as_ref()
                .is_some_and(|v| v.read(cx).is_weixin_bridge_tab())
                || row
                    .file
                    .as_deref()
                    .is_some_and(crate::weixin_bridge::is_bridge_session_path)
            {
                self.notice = Some((t!("sidebar-batch-changed"), Color::Warning));
                cx.notify();
                return;
            }
            let Some(file) = row.file.as_ref() else {
                return;
            };
            let mut mark = self.sidebar.mark(Some(file));
            let activity = row
                .open_chat
                .as_ref()
                .map(|v| v.read(cx).session_activity())
                .unwrap_or_default();
            if !self.current_session_row(row, cx)
                || mark.lane == Lane::Archived
                || !change.allowed(activity)
            {
                self.notice = Some((t!("sidebar-batch-changed"), Color::Warning));
                cx.notify();
                return;
            }
            change.clone().apply(&mut mark, now);
            changes.push((file.clone(), mark));
        }
        self.selection.clear();
        self.commit_layout(changes, cx);
        cx.notify();
    }

    pub(super) fn selection_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let count = self.selection.files.len();
        if count == 0 {
            return None;
        }
        let colors = &cx.theme().colors;
        Some(
            h_flex()
                .min_w(px(0.))
                .flex_none()
                .gap(px(3.))
                .px(px(7.))
                .py(px(4.))
                .map(|bar| colors.wallpaper_block(bar))
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(t!("sidebar-selected", count = count.to_string()))
                            .size(LabelSize::Small),
                    ),
                )
                .child(
                    IconButton::new("organize-selected", IconName::Ellipsis)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::text(t!("sidebar-organize")))
                        .on_click(cx.listener(|this, _, window, cx| {
                            if let Some(row) = this.selected_sessions(cx).into_iter().next() {
                                this.open_session_menu(row, window.mouse_position(), cx);
                            } else {
                                this.selection.clear();
                                cx.notify();
                            }
                        })),
                )
                .child(
                    IconButton::new("cancel-selection", IconName::Close)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::with_keys(t!("sidebar-cancel-selection"), "Esc"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.selection.clear();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_uses_visible_order_in_both_directions_and_resets_across_projects() {
        let mut sel = Selection::default();
        let project = Path::new("p");
        let order = ["2", "5", "1", "4"].map(PathBuf::from);
        sel.select(project, &order[2], false, Some(&order), Some(&order[1]));
        assert_eq!(
            sel.files,
            HashSet::from([order[1].clone(), order[2].clone()])
        );
        sel.select(project, &order[0], false, Some(&order), None);
        assert_eq!(
            sel.files,
            HashSet::from([order[0].clone(), order[1].clone()])
        );
        sel.select(project, &order[3], true, None, None);
        assert_eq!(sel.files.len(), 3);
        sel.select(project, &order[0], true, None, None);
        assert!(!sel.files.contains(&order[0]));
        sel.select(Path::new("other"), &order[1], true, None, None);
        assert_eq!(sel.files, HashSet::from([order[1].clone()]));
    }

    #[test]
    fn selection_cannot_hide_waiting_sessions_or_settle_busy_ones() {
        let later = Change::Snooze(3600);
        for state in [
            SessionActivity::Working,
            SessionActivity::Waiting,
            SessionActivity::Terminal,
        ] {
            assert!(!Change::Move(Lane::Settled).allowed(state));
            assert!(Change::Move(Lane::Pinned).allowed(state));
            assert_eq!(later.allowed(state), state != SessionActivity::Waiting);
        }
    }
}
