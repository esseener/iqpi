//! [INPUT]: 当前 Setup 的配置目录、models.json 读写模块与用户输入表单。
//! [OUTPUT]: 在模型设置页渲染自定义 Provider 与模型增删改表单，并在保存后刷新模型目录。
//! [POS]: 零终端维护 custom providers / local endpoints（vLLM、Ollama、OpenRouter、私有代理等）。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::PathBuf;

use gpui::{AnyElement, App, Context, ElementId, Entity, FontWeight, div, px};

use super::{HubView, InstallationState, SETTINGS_FIELD_CONTEXT, SettingsPage, open_in_editor};
use crate::pi::models_file::{self, API_PROTOCOLS, CustomProvider};
use crate::sessions;
use crate::settings::Settings;
use crate::text_input::TextInput;
use crate::ui::prelude::*;

pub(in crate::hub) struct CustomModelsState {
    pub providers: Result<Vec<CustomProvider>, String>,
    pub editing: bool,
    pub editing_original_id: Option<String>,
    pub api: String,
    pub reasoning: bool,
    pub supports_image: bool,
    pub auth_header: bool,
    pub show_api_key: bool,
    pub id_input: Entity<TextInput>,
    pub name_input: Entity<TextInput>,
    pub base_url_input: Entity<TextInput>,
    pub api_key_input: Entity<TextInput>,
    pub models_input: Entity<TextInput>,
    pub context_input: Entity<TextInput>,
    pub max_tokens_input: Entity<TextInput>,
    pub message: Option<(String, bool)>,
}

impl CustomModelsState {
    pub fn new(cx: &mut Context<HubView>) -> Self {
        Self {
            providers: Ok(Vec::new()),
            editing: false,
            editing_original_id: None,
            api: API_PROTOCOLS[0].to_owned(),
            reasoning: false,
            supports_image: false,
            auth_header: false,
            show_api_key: false,
            id_input: cx.new(|cx| TextInput::single_line("my-provider", cx)),
            name_input: cx.new(|cx| TextInput::single_line(t!("models-name-placeholder"), cx)),
            base_url_input: cx.new(|cx| TextInput::single_line("http://127.0.0.1:8000/v1", cx)),
            api_key_input: cx.new(|cx| {
                let mut input = TextInput::single_line("$OPENAI_API_KEY", cx);
                input.set_masked(true, cx);
                input
            }),
            models_input: cx.new(|cx| TextInput::single_line("qwen3-coder, deepseek-r1", cx)),
            context_input: cx.new(|cx| TextInput::single_line("128000", cx)),
            max_tokens_input: cx.new(|cx| TextInput::single_line("16384", cx)),
            message: None,
        }
    }
}

impl HubView {
    fn models_agent_dir(&self, cx: &App) -> Option<PathBuf> {
        Settings::get(cx)
            .launch(&self.providers_setup)
            .agent_directory()
    }

    pub(super) fn load_custom_models(&mut self, cx: &mut Context<Self>) {
        let result = match self.models_agent_dir(cx) {
            Some(dir) => models_file::load_providers(&dir),
            None => Err(t!("pi-cfg-no-path")),
        };
        if let Some(page) = &mut self.settings_page {
            page.custom_models.providers = result;
        }
        cx.notify();
    }

    fn start_edit_custom_model(
        &mut self,
        provider: Option<CustomProvider>,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let cm = &mut page.custom_models;
        cm.editing = true;
        cm.message = None;
        cm.show_api_key = false;
        if let Some(p) = provider {
            let first = p.models.first();
            cm.editing_original_id = Some(p.id.clone());
            cm.api = p.api.clone();
            cm.reasoning = first.is_some_and(|m| m.reasoning);
            cm.supports_image = first.is_some_and(|m| m.supports_image);
            cm.auth_header = p.auth_header;
            cm.id_input.update(cx, |i, cx| i.set_text(p.id.clone(), cx));
            cm.name_input.update(cx, |i, cx| {
                i.set_text(p.name.clone().unwrap_or_default(), cx)
            });
            cm.base_url_input
                .update(cx, |i, cx| i.set_text(p.base_url.clone(), cx));
            cm.api_key_input.update(cx, |i, cx| {
                i.set_masked(true, cx);
                i.set_text(p.api_key.clone().unwrap_or_default(), cx);
            });
            let csv = models_file::format_models_csv(&p.models);
            cm.models_input.update(cx, |i, cx| i.set_text(csv, cx));
            cm.context_input.update(cx, |i, cx| {
                i.set_text(
                    first
                        .and_then(|m| m.context_window)
                        .map(|n| n.to_string())
                        .unwrap_or_default(),
                    cx,
                )
            });
            cm.max_tokens_input.update(cx, |i, cx| {
                i.set_text(
                    first
                        .and_then(|m| m.max_tokens)
                        .map(|n| n.to_string())
                        .unwrap_or_default(),
                    cx,
                )
            });
        } else {
            cm.editing_original_id = None;
            cm.api = API_PROTOCOLS[0].to_owned();
            cm.reasoning = false;
            cm.supports_image = false;
            cm.auth_header = false;
            for input in [
                &cm.id_input,
                &cm.name_input,
                &cm.base_url_input,
                &cm.api_key_input,
                &cm.models_input,
                &cm.context_input,
                &cm.max_tokens_input,
            ] {
                input.update(cx, |i, cx| i.clear(cx));
            }
            cm.api_key_input.update(cx, |i, cx| i.set_masked(true, cx));
        }
        cx.notify();
    }

    fn save_custom_model(&mut self, cx: &mut Context<Self>) {
        let Some(agent_dir) = self.models_agent_dir(cx) else {
            if let Some(page) = &mut self.settings_page {
                page.custom_models.message = Some((t!("pi-cfg-no-path"), true));
            }
            cx.notify();
            return;
        };
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let cm = &page.custom_models;
        let id = cm.id_input.read(cx).text().trim().to_string();
        let name = {
            let text = cm.name_input.read(cx).text().trim().to_string();
            (!text.is_empty()).then_some(text)
        };
        let base_url = cm.base_url_input.read(cx).text().trim().to_string();
        let api_key = {
            let text = cm.api_key_input.read(cx).text().trim().to_string();
            (!text.is_empty()).then_some(text)
        };
        let ctx_text = cm.context_input.read(cx).text().trim().to_string();
        let context_window = if ctx_text.is_empty() {
            None
        } else if let Ok(v) = ctx_text.parse::<u64>() {
            Some(v)
        } else {
            page.custom_models.message = Some((t!("models-invalid-number"), true));
            cx.notify();
            return;
        };
        let max_text = cm.max_tokens_input.read(cx).text().trim().to_string();
        let max_tokens = if max_text.is_empty() {
            None
        } else if let Ok(v) = max_text.parse::<u64>() {
            Some(v)
        } else {
            page.custom_models.message = Some((t!("models-invalid-number"), true));
            cx.notify();
            return;
        };
        let models_raw = cm.models_input.read(cx).text().to_string();
        let models = models_file::parse_models_csv(
            &models_raw,
            cm.reasoning,
            cm.supports_image,
            context_window,
            max_tokens,
        );
        let provider = CustomProvider {
            id: id.clone(),
            name,
            base_url,
            api_key,
            api: cm.api.clone(),
            auth_header: cm.auth_header,
            models,
        };
        let prev = cm.editing_original_id.clone();
        match models_file::upsert_provider(&agent_dir, prev.as_deref(), &provider) {
            Ok(()) => {
                page.custom_models.editing = false;
                page.custom_models.editing_original_id = None;
                page.custom_models.message = Some((t!("models-saved", id = id), false));
                self.reload_after_custom_models_change(cx);
            }
            Err(err) => {
                page.custom_models.message = Some((err, true));
                cx.notify();
            }
        }
    }

    fn reload_after_custom_models_change(&mut self, cx: &mut Context<Self>) {
        self.load_custom_models(cx);
        let setup = self.providers_setup.clone();
        if let InstallationState::Ready(installation) = self.installation_of(&setup) {
            let installation = installation.clone();
            self.reload_idle(&setup, &installation, cx);
        }
        self.refresh_providers(cx);
    }

    fn remove_custom_model(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(agent_dir) = self.models_agent_dir(cx) else {
            return;
        };
        let outcome = models_file::remove_provider(&agent_dir, &id);
        if let Some(page) = &mut self.settings_page {
            page.custom_models.message = Some(match &outcome {
                Ok(()) => (t!("models-removed", id = id), false),
                Err(err) => (err.clone(), true),
            });
        }
        if outcome.is_ok() {
            self.reload_after_custom_models_change(cx);
        } else {
            cx.notify();
        }
    }

    pub(super) fn render_custom_models_section(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let sub_bg = colors.editor_background;
        let cm = &page.custom_models;
        let models_file_path = self
            .models_agent_dir(cx)
            .map(|dir| models_file::models_path(&dir));

        let header = h_flex()
            .w_full()
            .flex_wrap()
            .gap(px(8.))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(2.))
                    .child(
                        Label::new(t!("models-custom-title"))
                            .size(LabelSize::Small)
                            .weight(FontWeight::MEDIUM)
                            .color(Color::Muted),
                    )
                    .child(
                        Label::new(t!("models-custom-about"))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    ),
            )
            .when_some(models_file_path, |row, path| {
                let tip = sessions::display_path(&path);
                row.child(
                    Button::new("custom-models-open-file", t!("models-open-file"))
                        .icon(IconName::File)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .tooltip(Tooltip::text(tip))
                        .on_click(move |_, _, _| {
                            if !path.exists() {
                                if let Some(parent) = path.parent() {
                                    let _ = std::fs::create_dir_all(parent);
                                }
                                let _ = std::fs::write(&path, "{}\n");
                            }
                            open_in_editor(&path);
                        }),
                )
            })
            .child(
                Button::new("custom-models-add", t!("models-add-provider"))
                    .icon(IconName::Plus)
                    .size(ButtonSize::Compact)
                    .style(if cm.editing {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        let open = this
                            .settings_page
                            .as_ref()
                            .is_some_and(|p| p.custom_models.editing);
                        if open {
                            if let Some(p) = &mut this.settings_page {
                                p.custom_models.editing = false;
                            }
                            cx.notify();
                        } else {
                            this.start_edit_custom_model(None, cx);
                        }
                    })),
            );

        let mut card = v_flex()
            .w_full()
            .mt(px(8.))
            .gap(px(8.))
            .pt(px(10.))
            .border_t_1()
            .border_color(colors.border_variant)
            .child(header);

        if let Some((msg, is_err)) = &cm.message {
            card = card.child(
                Label::new(msg.clone())
                    .size(LabelSize::Small)
                    .color(if *is_err {
                        Color::Error
                    } else {
                        Color::Success
                    }),
            );
        }

        if cm.editing {
            let field_box = |label: String, input: Entity<TextInput>, flex: bool| {
                v_flex()
                    .when(flex, |c| c.flex_1().min_w(px(0.)))
                    .gap(px(3.))
                    .child(
                        Label::new(label)
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .child(
                        div()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(sub_bg)
                            .key_context(SETTINGS_FIELD_CONTEXT)
                            .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                                this.save_custom_model(cx)
                            }))
                            .child(input),
                    )
            };

            let api_pills =
                h_flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .children(API_PROTOCOLS.iter().enumerate().map(|(idx, proto)| {
                        let selected = cm.api == *proto;
                        let proto_owned = (*proto).to_owned();
                        Button::new(("cm-api", idx), *proto)
                            .size(ButtonSize::Compact)
                            .style(if selected {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .toggle_state(selected)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(page) = &mut this.settings_page {
                                    page.custom_models.api = proto_owned.clone();
                                    cx.notify();
                                }
                            }))
                    }));

            let toggle_btn = |id: &'static str,
                              label: String,
                              active: bool,
                              apply: fn(&mut CustomModelsState)| {
                Button::new(id, label)
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(page) = &mut this.settings_page {
                            apply(&mut page.custom_models);
                            cx.notify();
                        }
                    }))
            };

            let form = v_flex()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border)
                .bg(colors.elevated_surface_background)
                .child(
                    h_flex()
                        .gap(px(8.))
                        .child(field_box(t!("models-field-id"), cm.id_input.clone(), true))
                        .child(field_box(
                            t!("models-field-name"),
                            cm.name_input.clone(),
                            true,
                        )),
                )
                .child(
                    v_flex()
                        .gap(px(3.))
                        .child(
                            Label::new(t!("models-field-api"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                        .child(api_pills),
                )
                .child(field_box(
                    t!("models-field-base-url"),
                    cm.base_url_input.clone(),
                    false,
                ))
                .child(
                    h_flex()
                        .items_end()
                        .gap(px(6.))
                        .child(field_box(
                            t!("models-field-api-key"),
                            cm.api_key_input.clone(),
                            true,
                        ))
                        .child(
                            IconButton::new(
                                "cm-toggle-key",
                                if cm.show_api_key {
                                    IconName::EyeOff
                                } else {
                                    IconName::Eye
                                },
                            )
                            .size(ButtonSize::Compact)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(page) = &mut this.settings_page {
                                    let next = !page.custom_models.show_api_key;
                                    page.custom_models.show_api_key = next;
                                    page.custom_models
                                        .api_key_input
                                        .update(cx, |i, cx| i.set_masked(!next, cx));
                                    cx.notify();
                                }
                            })),
                        ),
                )
                .child(field_box(
                    t!("models-field-models"),
                    cm.models_input.clone(),
                    false,
                ))
                .child(
                    h_flex()
                        .gap(px(8.))
                        .child(field_box(
                            t!("models-field-context"),
                            cm.context_input.clone(),
                            true,
                        ))
                        .child(field_box(
                            t!("models-field-max-tokens"),
                            cm.max_tokens_input.clone(),
                            true,
                        )),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(toggle_btn(
                            "cm-reasoning",
                            t!("models-flag-reasoning"),
                            cm.reasoning,
                            |s| s.reasoning = !s.reasoning,
                        ))
                        .child(toggle_btn(
                            "cm-image",
                            t!("models-flag-image"),
                            cm.supports_image,
                            |s| s.supports_image = !s.supports_image,
                        ))
                        .child(toggle_btn(
                            "cm-auth-header",
                            t!("models-flag-auth-header"),
                            cm.auth_header,
                            |s| s.auth_header = !s.auth_header,
                        )),
                )
                .child(
                    h_flex()
                        .justify_end()
                        .gap(px(6.))
                        .child(
                            Button::new("cm-cancel", t!("plugin-cancel"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(page) = &mut this.settings_page {
                                        page.custom_models.editing = false;
                                        cx.notify();
                                    }
                                })),
                        )
                        .child(
                            Button::new("cm-save", t!("mcp-save"))
                                .icon(IconName::Check)
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Filled)
                                .on_click(cx.listener(|this, _, _, cx| this.save_custom_model(cx))),
                        ),
                );
            card = card.child(form);
        }

        match &cm.providers {
            Err(err) => {
                card = card.child(
                    Label::new(err.clone())
                        .size(LabelSize::Small)
                        .color(Color::Error),
                );
            }
            Ok(list) if list.is_empty() => {
                card = card.child(
                    Label::new(t!("models-custom-empty"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                );
            }
            Ok(list) => {
                for (idx, provider) in list.iter().enumerate() {
                    let edit_item = provider.clone();
                    let rm_id = provider.id.clone();
                    let models_summary = if provider.models.is_empty() {
                        provider.api.clone()
                    } else {
                        format!(
                            "{} · {}",
                            provider.api,
                            models_file::format_models_csv(&provider.models)
                        )
                    };
                    card = card.child(
                        h_flex()
                            .id(ElementId::Name(format!("cm-row:{idx}").into()))
                            .w_full()
                            .gap(px(8.))
                            .px(px(10.))
                            .py(px(8.))
                            .rounded(px(8.))
                            .bg(colors.element_background)
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .gap(px(2.))
                                    .child(
                                        h_flex()
                                            .gap(px(6.))
                                            .child(
                                                Label::new(provider.id.clone())
                                                    .size(LabelSize::Small)
                                                    .weight(FontWeight::MEDIUM),
                                            )
                                            .when_some(provider.name.clone(), |row, title| {
                                                row.child(
                                                    Label::new(title)
                                                        .size(LabelSize::XSmall)
                                                        .color(Color::Muted),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(colors.text_muted)
                                            .truncate()
                                            .child(format!(
                                                "{} · {}",
                                                provider.base_url, models_summary
                                            )),
                                    ),
                            )
                            .child(
                                IconButton::new(("cm-edit", idx), IconName::Pencil)
                                    .size(ButtonSize::Compact)
                                    .icon_size(IconSize::XSmall)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.start_edit_custom_model(Some(edit_item.clone()), cx);
                                    })),
                            )
                            .child(
                                IconButton::new(("cm-del", idx), IconName::Trash)
                                    .size(ButtonSize::Compact)
                                    .icon_size(IconSize::XSmall)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove_custom_model(rm_id.clone(), cx);
                                    })),
                            ),
                    );
                }
            }
        }

        card.into_any_element()
    }
}
