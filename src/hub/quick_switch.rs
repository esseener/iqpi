//! [INPUT]: 项目、已打开会话、侧栏分组和按需读取的 Pi 历史标题。
//! [OUTPUT]: 快速切换、方向键选择和转入全文搜索。Esc 还原此前的焦点。
//! [POS]: 首帧只取已加载的摘要。关闭时取消后台读取，历史行沿用会话占用检查。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use crate::text_input;
use sidebar::Lane;

const MAX_RESULTS: usize = 60;

struct Choice {
    workspace: PathBuf,
    title: String,
    subtitle: String,
    search: String,
    file: Option<PathBuf>,
    view: Option<Entity<ChatView>>,
    marker: IconName,
    highlighted: bool,
}

impl Choice {
    fn new(row: SessionRow, project: &str) -> Self {
        let subtitle = if row.mark.group.is_empty() {
            project.to_owned()
        } else {
            format!("{project} · {}", row.mark.group)
        };
        let search = format!("{} {subtitle}", row.title).to_lowercase();
        let marker = match row.activity {
            SessionActivity::Waiting => IconName::Message,
            SessionActivity::Working => IconName::LoadCircle,
            SessionActivity::Failed => IconName::Warning,
            SessionActivity::Terminal => IconName::Terminal,
            _ => match row.mark.lane {
                Lane::Pinned => IconName::Pin,
                Lane::Snoozed => IconName::Clock,
                Lane::Settled => IconName::Check,
                _ => IconName::Message,
            },
        };
        Self {
            workspace: row.workspace,
            title: row.title,
            subtitle,
            search,
            file: row.file,
            view: row.open_chat,
            marker,
            highlighted: row.mark.unread
                || row.mark.lane == Lane::Pinned
                || row.activity == SessionActivity::Waiting,
        }
    }
}

pub(super) struct Switcher {
    pub(super) input: Entity<TextInput>,
    previous: Option<FocusHandle>,
    choices: Vec<Choice>,
    matching: Vec<usize>,
    filter: String,
    selected: usize,
    loading: bool,
    scroll: ScrollHandle,
    _subscription: Subscription,
    _loader: Task<()>,
}

impl Switcher {
    fn filter(&mut self, text: String) {
        self.filter = text;
        let parts: Vec<_> = self.filter.split_whitespace().collect();
        self.matching = self
            .choices
            .iter()
            .enumerate()
            .filter(|(_, choice)| parts.iter().all(|word| choice.search.contains(word)))
            .map(|(i, _)| i)
            .take(MAX_RESULTS)
            .collect();
        self.selected = 0;
        self.scroll.scroll_to_item(0);
    }
}

impl HubView {
    pub(super) fn close_switcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(popup) = self.switcher.take() {
            if let Some(focus) = &popup.previous {
                window.focus(focus);
            } else {
                self.focus_active_chat = true;
            }
            cx.notify();
        }
    }

    pub(super) fn open_switcher(
        &mut self,
        _: &SwitchSessions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.switcher.is_some() {
            self.close_switcher(window, cx);
            return;
        }
        self.dismiss_menus(cx);
        self.close_settings(cx);
        self.focus_active_chat = false;
        let previous = window.focused(cx);
        let mut choices = Vec::new();
        let mut more = Vec::new();
        let mut known = HashSet::new();
        for entry in &self.workspaces {
            for row in self.session_rows(entry, cx) {
                if row.mark.lane == Lane::Archived {
                    continue;
                }
                if let Some(file) = &row.file {
                    known.insert(file.clone());
                }
                choices.push(Choice::new(row, &entry.name));
            }
            if entry.more || entry.sessions_state != SessionsState::Loaded {
                more.push((
                    entry.path.clone(),
                    entry.name.clone(),
                    entry.sessions.clone(),
                ));
            }
        }
        let input = cx.new(|cx| TextInput::single_line(t!("sidebar-switch-placeholder"), cx));
        let subscription = cx.observe(&input, |this, input, cx| {
            if let Some(switcher) = &mut this.switcher {
                let value = input.read(cx).text().to_lowercase();
                if switcher.filter != value {
                    switcher.filter(value);
                    cx.notify();
                }
            }
        });
        window.focus(&input.read(cx).focus_handle(cx));
        let mut popup = Switcher {
            previous,
            input,
            choices,
            matching: Vec::new(),
            filter: String::new(),
            selected: 0,
            loading: !more.is_empty(),
            scroll: ScrollHandle::new(),
            _subscription: subscription,
            _loader: Task::ready(()),
        };
        popup.filter(String::new());
        if popup.loading {
            popup._loader = cx.spawn(async move |this, cx| {
                for (project, name, cached) in more {
                    let path = project.clone();
                    let older = cx
                        .background_spawn(async move {
                            sessions::sidebar_sessions(&path, usize::MAX, &HashSet::new(), cached).0
                        })
                        .await;
                    if this
                        .update(cx, |this, cx| {
                            let Some(switcher) = &mut this.switcher else {
                                return;
                            };
                            for session in older {
                                if !known.insert(session.path.clone())
                                    || this.sidebar.archived(&session.path)
                                {
                                    continue;
                                }
                                let row = SessionRow {
                                    id: ElementId::Path(session.path.as_path().into()),
                                    title: session.title,
                                    workspace: project.clone(),
                                    open_chat: None,
                                    mark: this.sidebar.mark(Some(&session.path)),
                                    file: Some(session.path),
                                    activity: SessionActivity::Idle,
                                    age: None,
                                    badges: Vec::new(),
                                };
                                switcher.choices.push(Choice::new(row, &name));
                            }
                            let selected = switcher.selected;
                            switcher.filter(switcher.filter.clone());
                            switcher.selected = selected;
                            switcher.scroll.scroll_to_item(selected);
                            cx.notify();
                        })
                        .is_err()
                    {
                        return;
                    }
                }
                this.update(cx, |this, cx| {
                    if let Some(popup) = &mut this.switcher {
                        popup.loading = false;
                        cx.notify();
                    }
                })
                .ok();
            });
        }
        self.switcher = Some(popup);
        cx.notify();
    }

    fn move_choice(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(popup) = &mut self.switcher
            && !popup.matching.is_empty()
        {
            popup.selected = popup
                .selected
                .saturating_add_signed(delta)
                .min(popup.matching.len() - 1);
            popup.scroll.scroll_to_item(popup.selected);
            cx.notify();
        }
    }

    fn accept_choice(
        &mut self,
        position: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(popup) = &self.switcher else {
            return;
        };
        if popup.input.read(cx).composing() {
            return;
        }
        if let Some(index) = popup.matching.get(position.unwrap_or(popup.selected)) {
            let row = &popup.choices[*index];
            let (project, file, view) = (row.workspace.clone(), row.file.clone(), row.view.clone());
            self.close_switcher(window, cx);
            if let Some(view) = view {
                self.activate(view, cx);
            } else if let Some(file) = file {
                self.open_session(&project, file, cx);
            }
        } else if !popup.loading {
            self.open_session_search(&SearchSessions, window, cx);
        }
    }

    pub(super) fn render_switcher(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let popup = self.switcher.as_ref()?;
        let colors = &cx.theme().colors;
        let rows = popup.matching.iter().enumerate().map(|(i, &index)| {
            let choice = &popup.choices[index];
            let label = if choice.highlighted {
                Color::Brand
            } else {
                Color::Muted
            };
            h_flex()
                .id(("switch-choice", index))
                .min_w(px(0.))
                .flex_none()
                .h(px(36.))
                .gap(px(10.))
                .px(px(10.))
                .rounded(px(9.))
                .cursor_pointer()
                .when(i == popup.selected, |row| {
                    row.bg(colors.ghost_element_selected)
                })
                .hover(|row| row.bg(colors.ghost_element_hover))
                .on_click(cx.listener(move |this, _, w, c| this.accept_choice(Some(i), w, c)))
                .child(Icon::new(choice.marker).size(IconSize::Small).color(label))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Label::new(choice.title.clone()).truncate()),
                )
                .child(
                    div().max_w(gpui::relative(0.4)).min_w(px(0.)).child(
                        Label::new(choice.subtitle.clone())
                            .size(LabelSize::XSmall)
                            .color(Color::Muted)
                            .truncate(),
                    ),
                )
        });
        let panel = colors
            .popup_with_radius(v_flex(), 20.)
            .w(px(510.))
            .max_w(gpui::relative(0.9))
            .max_h(gpui::relative(0.76))
            .p(px(9.))
            .gap(px(6.))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_action(cx.listener(|this, _: &text_input::Up, _, cx| this.move_choice(-1, cx)))
            .on_action(cx.listener(|this, _: &text_input::Down, _, cx| this.move_choice(1, cx)))
            .on_action(
                cx.listener(|this, _: &crate::chat::Submit, w, cx| this.accept_choice(None, w, cx)),
            )
            .child(
                h_flex()
                    .gap(px(10.))
                    .min_w(px(0.))
                    .h(px(38.))
                    .flex_none()
                    .px(px(10.))
                    .child(
                        Icon::new(IconName::Search)
                            .size(IconSize::Small)
                            .color(Color::Muted),
                    )
                    .child(div().flex_1().min_w(px(0.)).child(popup.input.clone()))
                    .when(popup.loading, |row| {
                        row.child(Spinner::new().size(IconSize::Small))
                    })
                    .child(
                        IconButton::new("switch-close", IconName::Close)
                            .size(ButtonSize::Compact)
                            .on_click(cx.listener(|this, _, w, cx| this.close_switcher(w, cx))),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .h(px(1.))
                    .mx(px(7.))
                    .bg(colors.border_variant),
            )
            .child(
                v_flex()
                    .id("switch-list")
                    .track_scroll(&popup.scroll)
                    .overflow_y_scroll()
                    .min_h(px(0.))
                    .max_h(px(360.))
                    .children(rows)
                    .when(popup.matching.is_empty() && !popup.loading, |list| {
                        list.child(
                            div().p(px(14.)).child(
                                Label::new(t!("sidebar-no-match"))
                                    .color(Color::Muted)
                                    .size(LabelSize::Small),
                            ),
                        )
                    }),
            )
            .child(
                h_flex()
                    .id("switch-search")
                    .h(px(32.))
                    .flex_none()
                    .gap(px(8.))
                    .px(px(10.))
                    .cursor_pointer()
                    .rounded(px(8.))
                    .hover(|row| row.bg(colors.ghost_element_hover))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_session_search(&SearchSessions, window, cx)
                    }))
                    .child(
                        Icon::new(IconName::Message)
                            .size(IconSize::Small)
                            .color(Color::Muted),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(Label::new(t!("sidebar-search-body")).size(LabelSize::Small)),
                    )
                    .child(
                        Label::new(crate::keys::label("⌘⇧F"))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    ),
            );
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .justify_center()
                .items_center()
                .bg(gpui::black().opacity(0.3))
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| this.close_switcher(w, cx)),
                )
                .child(panel)
                .into_any_element(),
        )
    }
}
