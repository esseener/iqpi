//! [INPUT]: Pi RPC 模型列表、当前模型与键盘输入。
//! [OUTPUT]: 模型列表、上下文容量、缓存读取单价和明确声明的图片输入能力。
//! [POS]: 列表和超时绑定至请求编号。手动重读配置由 model_sync 执行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Context, Corner, ElementId, Entity, Focusable, MouseButton, ScrollStrategy,
    SharedString, Subscription, Task, UniformListScrollHandle, Window, anchored, deferred, div, px,
};
use serde_json::{Value, json};

use super::{
    ChatEvent, ChatView, Connection, DismissModelPicker, FollowUp, MODEL_PICKER_CONTEXT,
    PICKER_REOPEN_GUARD, Submit, ToggleModelPicker, Tone, format_tokens,
};
use crate::text_input::{self, TextInput};
use crate::ui::prelude::*;

const MODEL_ROW_HEIGHT: f32 = 28.;

#[derive(Clone, PartialEq)]
pub(super) struct ModelInfo {
    pub(super) provider: SharedString,
    pub(super) id: SharedString,
    pub(super) name: SharedString,
    pub(super) context_window: Option<u64>,
    pub(super) accepts_images: Option<bool>,
    pub(super) cache_read_per_million: Option<f64>,
    search_key: String,
}

impl ModelInfo {
    pub(super) fn from_value(value: &Value) -> Option<Self> {
        let provider = value["provider"].as_str()?;
        let id = value["id"].as_str()?;
        let name = value["name"].as_str().unwrap_or(id);
        let search_key = format!("{name} {id} {provider}").to_lowercase();
        Some(Self {
            provider: SharedString::from(provider.to_string()),
            id: SharedString::from(id.to_string()),
            name: SharedString::from(name.to_string()),
            context_window: value["contextWindow"].as_u64(),
            cache_read_per_million: value["cost"]["cacheRead"].as_f64(),
            accepts_images: value["input"]
                .as_array()
                .filter(|inputs| !inputs.is_empty() && inputs.iter().all(Value::is_string))
                .map(|inputs| inputs.iter().any(|kind| kind == "image")),
            search_key,
        })
    }

    pub(super) fn matches(&self, words: &[&str]) -> bool {
        if words.is_empty() {
            return true;
        }
        words.iter().all(|word| self.search_key.contains(word))
    }
}

pub(super) struct ModelPicker {
    filter: Entity<TextInput>,
    highlighted: usize,
    thinking_expanded: bool,
    scroll: UniformListScrollHandle,
    scroll_to_highlight: std::cell::Cell<bool>,
    _filter_subscription: Subscription,
}

#[derive(Default)]
pub(super) enum Catalog {
    #[default]
    Idle,
    Reconnecting,
    Loading {
        id: String,
        _timeout: Task<()>,
    },
    Ready(Vec<ModelInfo>),
    Failed,
}

impl Catalog {
    pub(super) fn loading(&self) -> bool {
        matches!(self, Self::Reconnecting | Self::Loading { .. })
    }

    pub(super) fn entries(&self) -> &[ModelInfo] {
        match self {
            Self::Ready(models) => models,
            _ => &[],
        }
    }

    // 只有本次请求返回有效列表，才能移动用户正在操作的高亮项。
    fn complete(&mut self, record: &Value) -> bool {
        let Self::Loading { id, .. } = self else {
            return false;
        };
        if record["id"].as_str().is_some_and(|reply| reply != id) {
            return false;
        }
        let Some(entries) = record["data"]["models"]
            .as_array()
            .filter(|_| record["success"] != false)
        else {
            *self = Self::Failed;
            return false;
        };
        let mut seen = HashSet::new();
        let mut models: Vec<_> = entries
            .iter()
            .filter_map(ModelInfo::from_value)
            .filter(|m| seen.insert((m.provider.clone(), m.id.clone())))
            .collect();
        if !entries.is_empty() && models.is_empty() {
            *self = Self::Failed;
            return false;
        }
        models.sort_by(|left, right| left.provider.cmp(&right.provider));
        *self = Self::Ready(models);
        true
    }
}

impl ChatView {
    pub(super) fn request_models(&mut self, cx: &mut Context<Self>) {
        if self.available_models.loading() {
            return;
        }
        self.available_models = match self.send(json!({"type":"get_available_models"})) {
            Ok(id) => Catalog::Loading {
                id,
                _timeout: cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_secs(20))
                        .await;
                    this.update(cx, |this, cx| {
                        if this.available_models.loading() {
                            this.available_models = Catalog::Failed;
                            this.fill_scope(cx);
                            cx.notify();
                        }
                    })
                    .ok();
                }),
            },
            Err(_) => Catalog::Failed,
        };
        cx.notify();
    }

    pub(super) fn receive_models(&mut self, record: &Value, cx: &App) {
        if !self.available_models.complete(record) {
            return;
        }
        let index = self.current_model_index(cx).unwrap_or(0);
        if let Some(picker) = &mut self.model_picker {
            picker.highlighted = index;
            picker.scroll_to_highlight.set(true);
        }
    }

    pub(super) fn toggle_model_picker(
        &mut self,
        _: &ToggleModelPicker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model_picker.is_some() {
            self.close_model_picker(window, cx);
            return;
        }
        if self
            .picker_closed_at
            .is_some_and(|closed| closed.elapsed() < PICKER_REOPEN_GUARD)
            || !matches!(self.connection, Connection::Ready(_))
            || self.dialog.is_some()
            || self.tree.is_some()
            || self.log_viewer.is_some()
        {
            return;
        }
        self.close_popovers(cx);
        if self.find_bar.is_some() {
            self.close_find(&super::CloseFind, window, cx);
        }
        let filter = cx.new(|cx| TextInput::single_line(t!("chat-search-models"), cx));
        let mut previous = SharedString::default();
        let filter_subscription = cx.observe(&filter, move |this, filter, cx| {
            // 光标移动与焦点变化也会触发通知，只有搜索词变化才重置高亮。
            let query = filter.read(cx).text();
            if query == previous {
                return;
            }
            previous = query;
            if let Some(picker) = &mut this.model_picker {
                picker.highlighted = 0;
                picker.scroll_to_highlight.set(true);
            }
            cx.notify();
        });
        window.focus(&filter.read(cx).focus_handle(cx));
        self.model_picker = Some(ModelPicker {
            filter,
            highlighted: self.current_model_index(cx).unwrap_or(0),
            thinking_expanded: false,
            scroll: UniformListScrollHandle::new(),
            scroll_to_highlight: std::cell::Cell::new(true),
            _filter_subscription: filter_subscription,
        });
        if matches!(self.available_models, Catalog::Idle | Catalog::Failed) {
            self.request_models(cx);
        }
        self.poll_model_profile(cx);
        self.sync_composer_menu_passthrough(cx);
        cx.notify();
    }

    fn dismiss_model_picker(
        &mut self,
        _: &DismissModelPicker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_model_picker(window, cx);
    }

    pub(super) fn close_model_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_picker.take().is_some() {
            self.picker_closed_at = Some(Instant::now());
            self.sync_composer_menu_passthrough(cx);
            window.focus(&self.composer_focus_handle(cx));
            cx.notify();
        }
    }

    fn filtered_models(&self, cx: &App) -> Vec<&ModelInfo> {
        let query = self
            .model_picker
            .as_ref()
            .map(|picker| picker.filter.read(cx).text())
            .unwrap_or_default();
        let query = query.to_lowercase();
        let words: Vec<_> = query.split_whitespace().collect();
        self.available_models
            .entries()
            .iter()
            .filter(|model| model.matches(&words))
            .collect()
    }

    fn current_model_index(&self, cx: &App) -> Option<usize> {
        let current = self.model.as_ref()?;
        self.filtered_models(cx)
            .iter()
            .position(|model| model.provider == current.provider && model.id == current.id)
    }

    fn move_model_highlight(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.filtered_models(cx).len();
        if let Some(picker) = &mut self.model_picker
            && count > 0
        {
            let next = (picker.highlighted as isize + delta).rem_euclid(count as isize);
            picker.highlighted = next as usize;
            picker.scroll_to_highlight.set(true);
            cx.notify();
        }
    }

    fn confirm_model(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picker) = &self.model_picker else {
            return;
        };
        let models = self.filtered_models(cx);
        if models.is_empty() {
            return;
        }
        let model = models[picker.highlighted.min(models.len() - 1)].clone();
        self.select_model(model, window, cx);
    }

    fn select_model(&mut self, model: ModelInfo, window: &mut Window, cx: &mut Context<Self>) {
        if self.available_models.loading() || self.model_sync.pending {
            return;
        }
        self.close_model_picker(window, cx);
        if self
            .model
            .as_ref()
            .is_some_and(|active| active.provider == model.provider && active.id == model.id)
        {
            return;
        }
        if let Err(error) = self.send(json!({
            "type": "set_model",
            "provider": model.provider,
            "modelId": model.id,
        })) {
            self.push_notice(Tone::Error, error);
        } else {
            self.switching_model = true;
        }
        cx.notify();
    }

    pub(super) fn open_picker_for(
        &mut self,
        search: &str,
        thinking: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_model_picker(&ToggleModelPicker, window, cx);
        if let Some(picker) = &mut self.model_picker {
            picker.thinking_expanded = thinking;
            if !search.is_empty() {
                picker
                    .filter
                    .update(cx, |input, cx| input.set_text(search.to_owned(), cx));
            }
        }
    }

    pub(super) fn select_thinking_level(&mut self, level: SharedString, cx: &mut Context<Self>) {
        if let Some(picker) = &mut self.model_picker {
            picker.thinking_expanded = false;
        }
        if self.thinking_level.as_deref() != Some(level.as_ref()) {
            self.send_all([json!({ "type": "set_thinking_level", "level": level })]);
        }
        cx.notify();
    }

    fn render_model_picker(
        &self,
        picker: &ModelPicker,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        #[derive(Clone)]
        enum PickerRow {
            Header { provider: SharedString, first: bool },
            Model { model: ModelInfo, index: usize },
        }

        let colors = cx.theme().colors.clone();
        let models = self.filtered_models(cx);
        let highlighted = picker.highlighted.min(models.len().saturating_sub(1));

        let mut flat_rows: Vec<PickerRow> = Vec::new();
        let mut highlighted_child = 0usize;
        let mut provider: Option<SharedString> = None;
        for (index, model) in models.iter().enumerate() {
            if provider.as_ref() != Some(&model.provider) {
                provider = Some(model.provider.clone());
                flat_rows.push(PickerRow::Header {
                    provider: model.provider.clone(),
                    first: index == 0,
                });
            }
            if index == highlighted {
                highlighted_child = flat_rows.len();
            }
            flat_rows.push(PickerRow::Model {
                model: (*model).clone(),
                index,
            });
        }
        let body_visible =
            !self.model_sync.pending && matches!(self.available_models, Catalog::Ready(_));
        if body_visible && !flat_rows.is_empty() && picker.scroll_to_highlight.get() {
            picker
                .scroll
                .scroll_to_item(highlighted_child, ScrollStrategy::Center);
            picker.scroll_to_highlight.set(false);
        }

        let body = if self.model_sync.pending {
            div()
                .p(px(10.))
                .child(
                    Label::new(t!("chat-models-queued"))
                        .color(Color::Muted)
                        .size(LabelSize::Small),
                )
                .into_any_element()
        } else if matches!(self.available_models, Catalog::Failed) {
            v_flex()
                .gap(px(8.))
                .p(px(12.))
                .child(
                    Label::new(t!("chat-model-list-failed"))
                        .size(LabelSize::Small)
                        .color(Color::Warning),
                )
                .child(
                    Button::new("model-retry", t!("chat-retry-models"))
                        .icon(IconName::Refresh)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.received_state && this.can_refresh_model_profile() {
                                this.refresh_model_profile(cx);
                            } else {
                                this.request_models(cx);
                            }
                        })),
                )
                .into_any_element()
        } else if self.available_models.loading() {
            h_flex()
                .gap(px(6.))
                .px(px(10.))
                .py(px(10.))
                .child(Spinner::new().size(IconSize::XSmall))
                .child(LoadingLabel::new(t!("chat-loading-models")).size(LabelSize::Small))
                .into_any_element()
        } else if self.available_models.entries().is_empty() {
            v_flex()
                .gap(px(8.))
                .p(px(12.))
                .child(
                    Label::new(t!("chat-no-available-models"))
                        .color(Color::Muted)
                        .size(LabelSize::Small),
                )
                .child(
                    Button::new("model-picker-accounts", t!("settings-sec-models"))
                        .icon(IconName::Settings)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.close_model_picker(window, cx);
                            cx.emit(ChatEvent::Login { provider: None });
                        })),
                )
                .into_any_element()
        } else if flat_rows.is_empty() {
            div()
                .px(px(10.))
                .py(px(10.))
                .child(
                    Label::new(t!("chat-no-models-match"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
                .into_any_element()
        } else {
            let max_h = (f32::from(window.viewport_size().height) - 248.).clamp(84., 168.);
            let count = flat_rows.len();
            let list_h = ((count as f32) * MODEL_ROW_HEIGHT).min(max_h);
            let current_model = self.model.clone();
            let list = gpui::uniform_list(
                "model-list",
                count,
                cx.processor(move |_, range: std::ops::Range<usize>, _, cx| {
                    range
                        .filter_map(|pos| {
                            let entry = flat_rows.get(pos)?;
                            Some(match entry {
                                PickerRow::Header { provider, first } => div()
                                    .h(px(MODEL_ROW_HEIGHT))
                                    .px(px(8.))
                                    .pt(px(if *first { 2. } else { 8. }))
                                    .pb(px(2.))
                                    .flex()
                                    .items_end()
                                    .child(
                                        Label::new(provider.to_uppercase())
                                            .size(LabelSize::XSmall)
                                            .color(Color::Placeholder),
                                    )
                                    .into_any_element(),
                                PickerRow::Model { model, index } => {
                                    let is_current = current_model.as_ref().is_some_and(|cur| {
                                        cur.provider == model.provider && cur.id == model.id
                                    });
                                    let selected = model.clone();
                                    ListItem::new(ElementId::Name(
                                        format!("model:{}/{}", model.provider, model.id).into(),
                                    ))
                                    .toggle_state(*index == highlighted)
                                    .start_slot(div().w(px(14.)).flex().justify_center().when(
                                        is_current,
                                        |this| {
                                            this.child(
                                                Icon::new(IconName::Check)
                                                    .size(IconSize::XSmall)
                                                    .color(Color::Accent),
                                            )
                                        },
                                    ))
                                    .child(
                                        Label::new(model.name.clone())
                                            .size(LabelSize::Small)
                                            .truncate(),
                                    )
                                    .tooltip(Tooltip::text(match model.context_window {
                                        Some(tokens) => format!(
                                            "{}/{} · {}",
                                            model.provider,
                                            model.id,
                                            format_tokens(tokens)
                                        ),
                                        None => format!("{}/{}", model.provider, model.id),
                                    }))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select_model(selected.clone(), window, cx)
                                    }))
                                    .into_any_element()
                                }
                            })
                        })
                        .collect()
                }),
            )
            .track_scroll(picker.scroll.clone())
            .w_full()
            .h(px(list_h));
            div().p(px(4.)).child(list).into_any_element()
        };

        let current_level = self.thinking_level.as_deref().unwrap_or_default();
        v_flex()
            .id("model-picker")
            .key_context(MODEL_PICKER_CONTEXT)
            .w(px(
                (f32::from(window.viewport_size().width) - 24.).clamp(200., 328.)
            ))
            .gap(px(7.))
            .occlude()
            .on_action(cx.listener(Self::confirm_model))
            .on_action(
                cx.listener(|this, _: &FollowUp, window, cx| {
                    this.confirm_model(&Submit, window, cx)
                }),
            )
            .on_action(cx.listener(Self::dismiss_model_picker))
            .on_action(
                cx.listener(|this, _: &text_input::Up, _, cx| this.move_model_highlight(-1, cx)),
            )
            .on_action(
                cx.listener(|this, _: &text_input::Down, _, cx| this.move_model_highlight(1, cx)),
            )
            .on_mouse_down_out(
                cx.listener(|this, _, window, cx| this.close_model_picker(window, cx)),
            )
            .child(
                colors
                    .popup_block(h_flex().px(px(10.)).gap(px(6.)).h(px(38.)))
                    .child(
                        Icon::new(IconName::Search)
                            .size(IconSize::Small)
                            .color(Color::Muted),
                    )
                    .child(div().flex_1().min_w(px(0.)).child(picker.filter.clone()))
                    .child(
                        IconButton::new("picker-refresh", IconName::Refresh)
                            .size(ButtonSize::Compact)
                            .disabled(
                                !self.received_state
                                    || self.available_models.loading()
                                    || self.model_sync.pending
                                    || !self.can_refresh_model_profile(),
                            )
                            .tooltip(Tooltip::text(self.model_refresh_tip()))
                            .on_click(cx.listener(|this, _, _, cx| this.refresh_model_profile(cx))),
                    )
                    .child(
                        IconButton::new("picker-account-shortcut", IconName::Settings)
                            .size(ButtonSize::Compact)
                            .tooltip(Tooltip::text(t!("settings-sec-models")))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_model_picker(window, cx);
                                cx.emit(ChatEvent::Login { provider: None });
                            })),
                    ),
            )
            .child(colors.popup_block(div().overflow_hidden()).child(body))
            .when(
                !self.model_sync.pending
                    && self.thinking_levels.len() > 1
                    && !self.available_models.entries().is_empty(),
                |view| {
                    let toggle = h_flex()
                        .id("model-thinking")
                        .gap(px(6.))
                        .h(px(34.))
                        .px(px(12.))
                        .cursor_pointer()
                        .rounded(px(9.))
                        .hover(|style| style.bg(colors.ghost_element_hover))
                        .child(
                            Label::new(t!("chat-thinking-level"))
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        )
                        .child(div().flex_1())
                        .child(
                            Label::new(crate::pi::thinking_level_name(current_level))
                                .size(LabelSize::Small),
                        )
                        .child(
                            Icon::new(if picker.thinking_expanded {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                        )
                        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(picker) = &mut this.model_picker {
                                picker.thinking_expanded = !picker.thinking_expanded;
                                cx.notify();
                            }
                        }));
                    view.child(colors.popup_block(v_flex()).child(toggle).when(
                        picker.thinking_expanded,
                        |section| {
                            section.child(
                                h_flex()
                                    .flex_wrap()
                                    .gap(px(4.))
                                    .px(px(8.))
                                    .pb(px(8.))
                                    .children(self.thinking_levels.iter().enumerate().map(
                                        |(position, level)| {
                                            let level = level.clone();
                                            Button::new(
                                                ("thinking-level", position),
                                                crate::pi::thinking_level_name(&level),
                                            )
                                            .size(ButtonSize::Compact)
                                            .toggle_state(current_level == level.as_ref())
                                            .on_click(
                                                cx.listener(move |this, _, _, cx| {
                                                    this.select_thinking_level(level.clone(), cx)
                                                }),
                                            )
                                        },
                                    )),
                            )
                        },
                    ))
                },
            )
            .into_any_element()
    }

    pub(super) fn render_model_chip(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let open = self.model_picker.is_some();
        let name = self
            .model
            .as_ref()
            .map(|model| model.name.clone())
            .unwrap_or_else(|| t!("chat-change-model").into());
        let tip = match &self.thinking_level {
            Some(level) => format!("{} · {}", name, crate::pi::thinking_level_name(level)),
            None => name.to_string(),
        };
        let chip = h_flex()
            .id("model-chip")
            .gap(px(if self.narrow_composer { 2. } else { 4. }))
            .h(px(28.))
            .px(px(if self.narrow_composer { 2. } else { 5. }))
            .max_w(px(184.))
            .min_w(px(0.))
            .rounded(px(14.))
            .when(open, |this| this.bg(colors.ghost_element_selected))
            .cursor_pointer()
            .hover(|style| style.bg(colors.ghost_element_hover))
            .active(|style| style.bg(colors.ghost_element_active))
            // Keep focus in the composer; the picker focuses its own filter.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(cx.listener(|this, _, window, cx| {
                this.toggle_model_picker(&ToggleModelPicker, window, cx)
            }))
            .tooltip(Tooltip::with_keys(tip, "⌘⇧M"))
            .when(self.switching_model, |this| {
                this.child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
            })
            .child(
                div()
                    .min_w(px(0.))
                    .child(Label::new(name).size(LabelSize::Small).truncate()),
            )
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(IconSize::XSmall)
                    .color(Color::Placeholder),
            );

        div()
            .flex()
            .min_w(px(64.))
            .max_w(gpui::relative(if self.narrow_composer {
                0.38
            } else {
                0.32
            }))
            .child(chip)
            .into_any_element()
    }

    pub(super) fn render_model_popover(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let picker = self.render_model_picker(self.model_picker.as_ref()?, window, cx);
        // 以整条输入栏上沿定位。多行草稿仍可见。
        Some(
            div()
                .absolute()
                .top(px(-8.))
                .right_0()
                .child(
                    deferred(
                        anchored()
                            .anchor(Corner::BottomRight)
                            .snap_to_window_with_margin(px(8.))
                            .child(picker),
                    )
                    .with_priority(1),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loading() -> Catalog {
        Catalog::Loading {
            id: "picker".into(),
            _timeout: Task::ready(()),
        }
    }

    #[test]
    fn model_list_rejects_late_replies_and_malformed_results() {
        let mut list = loading();
        assert!(!list.complete(&json!({"id":"previous","success":true,"data":{"models":[]}})));
        assert!(list.loading());
        for bad in [
            json!({"success":false}),
            json!({"data":{}}),
            json!({"data":{"models":[{}]}}),
        ] {
            let mut list = loading();
            assert!(!list.complete(&bad));
            assert!(matches!(list, Catalog::Failed));
        }
        let reply = json!({"id":"picker","success":true,"data":{"models":[]}});
        assert!(list.complete(&reply));
        assert!(!list.complete(&reply));
        assert!(matches!(list,Catalog::Ready(models) if models.is_empty()));
    }

    #[test]
    fn model_list_groups_providers_and_searches_both_model_names_and_ids() {
        let mut list = loading();
        list.complete(&json!({"id":"picker","success":true,"data":{"models":[
            {"provider":"Z","id":"v1","name":"Example Model"},
            {"provider":"Z","id":"v1","name":"Duplicate"},
            {"provider":"A","id":"v3"},
            {"provider":"A","id":"v2"}
        ]}}));
        assert_eq!(
            list.entries()
                .iter()
                .map(|m| m.id.as_ref())
                .collect::<Vec<_>>(),
            ["v3", "v2", "v1"]
        );
        assert!(list.entries()[2].matches(&["example", "z", "v1"]));
        assert!(!list.entries()[2].matches(&["example", "v2"]));
    }
}
