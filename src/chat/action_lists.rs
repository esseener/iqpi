//! [INPUT]: 当前 Pi 的按键映射、可用模型目录、搜索词及选择顺序。
//! [OUTPUT]: 按中英文、按键或动作标识搜索。两种列表只绘制可见行。
//! [POS]: 命令面板中的两种列表。保存与重启由 action_panel 统一执行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use std::collections::HashSet;

fn search(input: &Entity<TextInput>, cx: &App) -> gpui::Div {
    let colors = &cx.theme().colors;
    let focus = input.read(cx).focus_handle(cx);
    h_flex()
        .gap(px(8.))
        .h(px(38.))
        .w_full()
        .flex_none()
        .px(px(12.))
        .rounded(px(12.))
        .bg(colors.element_background)
        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            window.focus(&focus);
            cx.stop_propagation();
        })
        .child(Icon::new(IconName::Search).color(Color::Muted))
        .child(div().flex_1().min_w(px(0.)).child(input.clone()))
}

impl Shortcut {
    fn new(title: String, keys: String, aliases: &str) -> Self {
        let terms = format!("{title} {keys} {aliases}").to_lowercase();
        Self {
            title: title.into(),
            keys: keys.into(),
            context: None,
            terms,
        }
    }

    pub(in crate::chat::action_panel) fn terminal(mut rows: Vec<[String; 3]>) -> Arc<[Self]> {
        rows.sort_by_key(|[id, _, keys]| (keys.is_empty(), !id.starts_with("app.")));
        rows.into_iter()
            .map(|[id, native, keys]| {
                let name = format!("keys-pi-{}", id.replace('.', "-").to_ascii_lowercase());
                let translated = crate::i18n::text(&name, None);
                // 新版 Pi 添加的按键没有译文时，照常显示并索引原始说明。
                let title = if translated == name {
                    native.clone()
                } else {
                    translated
                };
                let keys = if keys.is_empty() {
                    t!("keys-unbound")
                } else {
                    keys
                };
                let context = match id.rsplit_once('.').map(|v| v.0) {
                    Some("app.models") => t!("keys-model-list"),
                    Some("app.tree" | "app.tree.filter") => t!("menu-session-tree"),
                    Some("app.session")
                        if !matches!(
                            id.as_str(),
                            "app.session.new"
                                | "app.session.fork"
                                | "app.session.resume"
                                | "app.session.tree"
                        ) =>
                    {
                        t!("keys-session-list")
                    }
                    Some("tui.select") => t!("keys-dialog-list"),
                    Some("tui.editor" | "tui.input") => t!("keys-text-editor"),
                    Some("tui.altScreen") => t!("keys-fullscreen"),
                    _ => t!("keys-conversation"),
                };
                let mut row = Self::new(title, keys, &format!("{native} {id} {context}"));
                row.context = Some(context.into());
                row
            })
            .collect()
    }
}

impl Page {
    pub(in crate::chat::action_panel) fn app_keys() -> Self {
        let rows = [
            (t!("chat-send"), "Enter"),
            (t!("keys-newline"), "⇧↩"),
            (t!("chat-follow-up"), "⌘↩"),
            (t!("chat-stop"), "Esc"),
            (t!("slash-model"), "⌘⇧M"),
            (t!("menu-session-tree"), "⌘⇧T"),
            (t!("chat-compact-context"), "⌘⇧C"),
            (t!("menu-toggle-details"), "⌘⇧E"),
            (t!("hub-new-session"), "⌘N"),
            (t!("hub-close-session"), "⌘W"),
            (t!("hub-search-sessions"), "⌘⇧F"),
            (t!("menu-reload-sessions"), "⌘⇧R"),
            (t!("keys-open-tab"), "⌘1–9"),
            (t!("search-match-case"), "⌘⌥C"),
            (t!("search-match-whole-words"), "⌘⌥W"),
            (t!("search-use-regular-expression"), "⌘⌥X"),
            (
                t!("keys-fullscreen-toggle"),
                if cfg!(target_os = "macos") {
                    "⌃⌘F"
                } else {
                    "F11"
                },
            ),
            (t!("hub-add-project"), "⌘O"),
            (t!("menu-left-panel"), "⌘B"),
            (t!("menu-right-panel"), "⌘R"),
            (t!("hub-settings"), "⌘,"),
        ]
        .into_iter()
        .map(|(title, code)| Shortcut::new(title, crate::keys::label(code), ""))
        .collect();
        Self::Keys {
            terminal: false,
            rows: Ok(rows),
        }
    }
}

impl Selection {
    fn set_matches(&mut self, indices: &[usize], enabled: bool) {
        let ids = indices.iter().filter_map(|index| self.ids.get(*index));
        if enabled {
            let mut chosen: HashSet<_> = self.selected.iter().map(|s| base_id(s)).collect();
            let added = ids
                .filter(|id| chosen.insert(id.as_str()))
                .cloned()
                .collect::<Vec<_>>();
            self.selected.extend(added);
        } else {
            let remove: HashSet<_> = ids.map(String::as_str).collect();
            self.selected.retain(|item| !remove.contains(base_id(item)));
        }
    }

    fn reorder(&mut self, key: &str, step: isize) {
        if let Some(i) = self.selected_index(key)
            && let Some(j) = i.checked_add_signed(step)
            && j < self.selected.len()
        {
            self.selected.swap(i, j);
        }
    }
}

impl ChatView {
    pub(super) fn render_keys(
        &self,
        terminal: bool,
        rows: &Result<Arc<[Shortcut]>, String>,
        p: &Panel,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let query = p.input.read(cx).text().to_lowercase();
        let tabs = h_flex()
            .flex_wrap()
            .gap(px(4.))
            .child(
                option("keys-app", t!("keys-app"), !terminal).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(panel) = &mut this.action_panel {
                            panel.page = Page::app_keys();
                            panel.rows.scroll_to_item(0, gpui::ScrollStrategy::Top);
                            panel.input.update(cx, |editor, cx| editor.clear(cx));
                            panel.needs_focus = true;
                            cx.notify();
                        }
                    },
                )),
            )
            .child(
                option("keys-terminal", t!("keys-terminal"), terminal).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(panel) = &this.action_panel {
                            panel.input.update(cx, |editor, cx| editor.clear(cx));
                        }
                        this.terminal_keys(cx);
                    },
                )),
            );
        let body = v_flex()
            .w_full()
            .flex_none()
            .gap(px(12.))
            .child(tabs)
            .child(search(&p.input, cx));
        let rows = match rows {
            Ok(rows) => rows.clone(),
            Err(error) => return body.child(muted(error.clone())).into_any_element(),
        };
        let words: Vec<_> = query.split_whitespace().collect();
        let indices = rows
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                words
                    .iter()
                    .all(|word| item.terms.contains(word))
                    .then_some(i)
            })
            .collect::<Vec<_>>();
        if indices.is_empty() {
            return body.child(muted(t!("cmd-no-matches"))).into_any_element();
        }
        let available = (window.viewport_size().height - px(290.)).clamp(px(114.), px(476.));
        let height = px((indices.len() * 34) as f32).min(available);
        let list = gpui::uniform_list("key-rows", indices.len(), move |range, _, _| {
            range
                .map(|i| {
                    let row = &rows[indices[i]];
                    h_flex()
                        .id(("key-binding", indices[i]))
                        .gap(px(14.))
                        .w_full()
                        .h(px(34.))
                        .tooltip(Tooltip::text(format!("{}  ·  {}", row.title, row.keys)))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .child(Label::new(row.title.clone()).truncate()),
                        )
                        .when_some(row.context.clone(), |line, context| {
                            line.child(muted(context))
                        })
                        .child(
                            div().max_w(gpui::relative(0.45)).min_w(px(0.)).child(
                                Label::new(row.keys.clone())
                                    .size(LabelSize::Small)
                                    .color(Color::Brand)
                                    .truncate(),
                            ),
                        )
                })
                .collect()
        })
        .track_scroll(p.rows.clone())
        .w_full()
        .h(height)
        .flex_none();
        body.child(list).into_any_element()
    }

    pub(super) fn render_scope(
        &self,
        scope: &Selection,
        p: &Panel,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let query = p.input.read(cx).text().to_lowercase();
        let words: Vec<_> = query.split_whitespace().collect();
        let found: Arc<[usize]> = self
            .available_models
            .entries()
            .iter()
            .zip(&scope.ids)
            .enumerate()
            .filter_map(|(i, (m, _))| m.matches(&words).then_some(i))
            .collect();
        let matches = found.clone();
        let count = matches.len();
        // 用整行高度约束内部列表，矮窗滚到底也能看见最后一个选项。
        let visible = ((f32::from(window.viewport_size().height) - 384.) / 48.)
            .floor()
            .clamp(2., 6.) as usize;
        let rows = gpui::uniform_list(
            "model-rows",
            count,
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                let Some(Panel {
                    page: Page::Scope(scope),
                    ..
                }) = &this.action_panel
                else {
                    return Vec::new();
                };
                range
                    .filter_map(|position| {
                        let i = *matches.get(position)?;
                        let model = this.available_models.entries().get(i)?;
                        let key = scope.ids.get(i)?;
                        Some(this.render_scope_row(i, model, key, scope, cx))
                    })
                    .collect()
            }),
        )
        .track_scroll(p.rows.clone())
        .w_full()
        .h(px((count.min(visible) * 48) as f32))
        .flex_none();
        let filtered = !words.is_empty();
        let select = |all: bool| {
            let found = found.clone();
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                if let Some(Panel {
                    page: Page::Scope(v),
                    ..
                }) = &mut this.action_panel
                {
                    if filtered {
                        v.set_matches(&found, all);
                    } else if all {
                        v.selected.clone_from(&v.ids);
                    } else {
                        v.selected.clear();
                    }
                    cx.notify();
                }
            })
        };
        let available: HashSet<_> = scope.ids.iter().map(String::as_str).collect();
        let unmatched = scope
            .selected
            .iter()
            .filter(|key| !available.contains(base_id(key)))
            .count();
        v_flex()
            .gap(px(12.))
            .w_full()
            .flex_none()
            .child(muted(t!("scope-help")))
            .child(search(&p.input, cx))
            .child(
                h_flex()
                    .gap(px(4.))
                    .flex_wrap()
                    .child(
                        div()
                            .flex_1()
                            .child(muted(t!("scope-count", count = scope.selected.len()))),
                    )
                    .child(
                        Button::new(
                            "scope-all",
                            if filtered {
                                t!("scope-add-shown")
                            } else {
                                t!("menu-select-all")
                            },
                        )
                        .disabled(count == 0)
                        .on_click(select(true)),
                    )
                    .child(
                        Button::new(
                            "scope-clear",
                            if filtered {
                                t!("scope-clear-shown")
                            } else {
                                t!("scope-clear")
                            },
                        )
                        .disabled(count == 0)
                        .on_click(select(false)),
                    ),
            )
            .when(count > 0, |body| body.child(rows))
            .when(count == 0, |body| {
                body.child(muted(t!("chat-no-models-match")))
            })
            .when(unmatched > 0, |body| {
                body.child(muted(t!("scope-offline", count = unmatched)))
            })
            .when(unmatched > 0 && unmatched == scope.selected.len(), |body| {
                body.child(
                    Label::new(t!("scope-list-missing"))
                        .size(LabelSize::Small)
                        .color(Color::Warning),
                )
            })
            .when(scope.explicit, |body| {
                body.child(muted(t!("scope-override")))
            })
            .into_any_element()
    }

    fn render_scope_row(
        &self,
        i: usize,
        model: &ModelInfo,
        key: &str,
        scope: &Selection,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let selected = scope.selected_index(key);
        let key = key.to_owned();
        let label_width = (self.action_width() - 182.).max(1.);
        let reorder = |step: isize| {
            let key = key.clone();
            let (id, arrow, label) = if step < 0 {
                ("model-up", "↑", t!("keys-pi-app-models-reorderup"))
            } else {
                ("model-down", "↓", t!("keys-pi-app-models-reorderdown"))
            };
            Button::new((id, i), arrow)
                .size(ButtonSize::Compact)
                .tooltip(Tooltip::text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(Panel {
                        page: Page::Scope(scope),
                        ..
                    }) = &mut this.action_panel
                    {
                        scope.reorder(&key, step);
                        cx.notify();
                    }
                }))
        };
        div().w_full().h(px(48.)).child(
            h_flex()
                .id(("cycle-model", i))
                .group("scope-choice")
                .flex_none()
                .h(px(44.))
                .rounded(px(10.))
                .w_full()
                .px(px(10.))
                .gap(px(10.))
                .cursor_pointer()
                .when(selected.is_some(), |row| {
                    row.bg(cx.theme().colors.element_background)
                })
                .hover(|s| s.bg(cx.theme().colors.ghost_element_hover))
                .child(
                    Icon::new(if selected.is_some() {
                        IconName::Check
                    } else {
                        IconName::Plus
                    })
                    .color(if selected.is_some() {
                        Color::Brand
                    } else {
                        Color::Muted
                    }),
                )
                .child(
                    v_flex()
                        .w(px(label_width))
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(Label::new(model.name.clone()))
                        .child(muted(key.clone())),
                )
                .child(div().flex_1())
                .tooltip(Tooltip::text(key.clone()))
                .when_some(selected, |row, index| {
                    row.child(
                        h_flex()
                            .gap(px(2.))
                            .opacity(0.5)
                            .group_hover("scope-choice", |style| style.opacity(1.))
                            .when(index > 0, |buttons| buttons.child(reorder(-1)))
                            .when(index + 1 < scope.selected.len(), |buttons| {
                                buttons.child(reorder(1))
                            }),
                    )
                    .child(muted((index + 1).to_string()))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(Panel {
                        page: Page::Scope(scope),
                        ..
                    }) = &mut this.action_panel
                    {
                        scope.toggle(&key);
                        cx.notify();
                    }
                })),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_filtered_models_preserves_hidden_choices_and_their_levels() {
        let mut selection = Selection {
            ids: vec!["a/one".into(), "b/two".into(), "a/three".into()],
            selected: vec!["b/two:high".into(), "other/kept".into()],
            original: None,
            explicit: false,
        };
        selection.set_matches(&[0, 2, 0], true);
        selection.set_matches(&[0, 2], true);
        assert_eq!(
            selection.selected,
            ["b/two:high", "other/kept", "a/one", "a/three"]
        );
        selection.reorder("a/three", -1);
        assert_eq!(selection.selected[2], "a/three");
        selection.reorder("b/two", -1);
        selection.set_matches(&[0, 2], false);
        assert_eq!(selection.selected, ["b/two:high", "other/kept"]);
        selection.set_matches(&[1], false);
        assert!(selection.patterns().is_none());
    }

    #[test]
    fn key_search_includes_custom_bindings_and_future_descriptions() {
        let rows = Shortcut::terminal(vec![
            ["tui.future".into(), "Future action".into(), "".into()],
            [
                "app.model.select".into(),
                "Choose engine".into(),
                "alt+l".into(),
            ],
        ]);
        assert_eq!(rows[0].keys.as_ref(), "alt+l");
        for word in ["choose engine", "app.model.select", "alt+l"] {
            assert!(rows[0].terms.contains(word));
        }
        assert_eq!(rows[1].title.as_ref(), "Future action");
        assert!(!rows[1].keys.is_empty());
    }
}
