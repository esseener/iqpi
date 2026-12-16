//! [INPUT]: llama.cpp Router 客户端与模型设置页输入状态。
//! [OUTPUT]: 在模型设置页及 /llama 命令入口提供本地模型列举、热加载/卸载、Hugging Face GGUF 搜索与拉取。
//! [POS]: 零终端替代内置 /llama 扩展命令，网络操作全部在后台线程完成。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, ElementId, Entity, FontWeight, Task, Window, div, px};

use super::{HubView, SETTINGS_FIELD_CONTEXT, Section, SettingsPage};
use crate::pi::llama::{self, HfModel, LlamaModel};
use crate::text_input::TextInput;
use crate::ui::prelude::*;

pub(in crate::hub) struct LlamaPageState {
    pub expanded: bool,
    pub loading: bool,
    pub searching: bool,
    pub busy_model: Option<String>,
    pub models: Option<Result<Vec<LlamaModel>, String>>,
    pub hf_results: Vec<HfModel>,
    pub message: Option<(String, bool)>,
    pub url_input: Entity<TextInput>,
    pub download_input: Entity<TextInput>,
    pub hf_search_input: Entity<TextInput>,
    pub _models_task: Task<()>,
    pub _action_task: Task<()>,
    pub _hf_task: Task<()>,
}

impl LlamaPageState {
    pub fn new(cx: &mut Context<HubView>) -> Self {
        let initial_url = llama::default_base_url();
        Self {
            expanded: false,
            loading: false,
            searching: false,
            busy_model: None,
            models: None,
            hf_results: Vec::new(),
            message: None,
            url_input: cx.new(|cx| {
                let mut input = TextInput::single_line(llama::DEFAULT_BASE_URL, cx);
                input.set_text(initial_url, cx);
                input
            }),
            download_input: cx.new(|cx| TextInput::single_line("unsloth/Qwen3-8B-GGUF:Q4_K_M", cx)),
            hf_search_input: cx.new(|cx| TextInput::single_line("Qwen3 GGUF", cx)),
            _models_task: Task::ready(()),
            _action_task: Task::ready(()),
            _hf_task: Task::ready(()),
        }
    }
}

impl HubView {
    pub(super) fn open_llama_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings_at(Section::Models, window, cx);
        if let Some(page) = &mut self.settings_page {
            page.llama.expanded = true;
        }
        self.load_llama_models(cx);
    }

    pub(super) fn load_llama_models(&mut self, cx: &mut Context<Self>) {
        let base_url = self
            .settings_page
            .as_ref()
            .map(|p| p.llama.url_input.read(cx).text().to_string())
            .unwrap_or_else(llama::default_base_url);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        page.llama.loading = true;
        let task = cx.background_spawn(async move {
            let key = llama::default_api_key();
            llama::list_models(&base_url, key.as_deref())
        });
        page.llama._models_task = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.llama.loading = false;
                    page.llama.models = Some(result);
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    fn toggle_llama_model(&mut self, id: String, load: bool, cx: &mut Context<Self>) {
        let base_url = self
            .settings_page
            .as_ref()
            .map(|p| p.llama.url_input.read(cx).text().to_string())
            .unwrap_or_else(llama::default_base_url);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        if page.llama.busy_model.is_some() {
            return;
        }
        page.llama.busy_model = Some(id.clone());
        page.llama.message = None;
        let model_id = id.clone();
        let task = cx.background_spawn(async move {
            let key = llama::default_api_key();
            if load {
                llama::load_model(&base_url, key.as_deref(), &model_id)?;
                Ok(t!("llama-loaded", id = model_id))
            } else {
                llama::unload_model(&base_url, key.as_deref(), &model_id)?;
                Ok(t!("llama-unloaded", id = model_id))
            }
        });
        page.llama._action_task = cx.spawn(async move |this, cx| {
            let outcome = task.await;
            this.update(cx, |this, cx| {
                let refresh = outcome.is_ok();
                if let Some(page) = &mut this.settings_page {
                    page.llama.busy_model = None;
                    page.llama.message = Some(match outcome {
                        Ok(msg) => (msg, false),
                        Err(err) => (err, true),
                    });
                }
                if refresh {
                    this.load_llama_models(cx);
                } else {
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    fn download_llama_model(&mut self, spec: String, cx: &mut Context<Self>) {
        let base_url = self
            .settings_page
            .as_ref()
            .map(|p| p.llama.url_input.read(cx).text().to_string())
            .unwrap_or_else(llama::default_base_url);
        let Some(page) = &mut self.settings_page else {
            return;
        };
        if page.llama.busy_model.is_some() {
            return;
        }
        let trimmed = spec.trim().to_owned();
        if trimmed.is_empty() {
            page.llama.message = Some((t!("llama-invalid-repo"), true));
            cx.notify();
            return;
        }
        page.llama.busy_model = Some(trimmed.clone());
        page.llama.message = None;
        let task = cx.background_spawn(async move {
            let key = llama::default_api_key();
            llama::download_model(&base_url, key.as_deref(), &trimmed)?;
            Ok(t!("llama-download-started", repo = trimmed))
        });
        page.llama._action_task = cx.spawn(async move |this, cx| {
            let outcome = task.await;
            this.update(cx, |this, cx| {
                let refresh = outcome.is_ok();
                if let Some(page) = &mut this.settings_page {
                    page.llama.busy_model = None;
                    page.llama.message = Some(match outcome {
                        Ok(msg) => (msg, false),
                        Err(err) => (err, true),
                    });
                }
                if refresh {
                    this.load_llama_models(cx);
                } else {
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    fn search_llama_hf(&mut self, cx: &mut Context<Self>) {
        let query = self
            .settings_page
            .as_ref()
            .map(|p| p.llama.hf_search_input.read(cx).text().to_string())
            .unwrap_or_default();
        let Some(page) = &mut self.settings_page else {
            return;
        };
        page.llama.searching = true;
        page.llama.message = None;
        let task = cx.background_spawn(async move { llama::search_huggingface(&query) });
        page.llama._hf_task = cx.spawn(async move |this, cx| {
            let outcome = task.await;
            this.update(cx, |this, cx| {
                if let Some(page) = &mut this.settings_page {
                    page.llama.searching = false;
                    match outcome {
                        Ok(list) => page.llama.hf_results = list,
                        Err(err) => page.llama.message = Some((err, true)),
                    }
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn render_llama_section(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let lp = &page.llama;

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
                        Label::new(t!("llama-title"))
                            .size(LabelSize::Small)
                            .weight(FontWeight::MEDIUM)
                            .color(Color::Muted),
                    )
                    .child(
                        Label::new(t!("llama-about"))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    ),
            )
            .child(
                Button::new(
                    "llama-toggle-expand",
                    if lp.expanded {
                        t!("llama-collapse")
                    } else {
                        t!("llama-open")
                    },
                )
                .size(ButtonSize::Compact)
                .style(if lp.expanded {
                    ButtonStyle::Filled
                } else {
                    ButtonStyle::Subtle
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    let expanded = if let Some(page) = &mut this.settings_page {
                        page.llama.expanded = !page.llama.expanded;
                        page.llama.expanded
                    } else {
                        false
                    };
                    if expanded {
                        this.load_llama_models(cx);
                    } else {
                        cx.notify();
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

        if !lp.expanded {
            return card.into_any_element();
        }

        card = card.child(
            h_flex()
                .w_full()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.editor_background)
                        .key_context(SETTINGS_FIELD_CONTEXT)
                        .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                            this.load_llama_models(cx)
                        }))
                        .child(lp.url_input.clone()),
                )
                .child(
                    Button::new("llama-refresh", t!("login-refresh"))
                        .icon(IconName::Refresh)
                        .size(ButtonSize::Compact)
                        .loading(lp.loading)
                        .disabled(lp.loading)
                        .on_click(cx.listener(|this, _, _, cx| this.load_llama_models(cx))),
                ),
        );

        if let Some((msg, is_err)) = &lp.message {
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

        match &lp.models {
            None if lp.loading => {
                card = card.child(
                    h_flex()
                        .gap(px(6.))
                        .child(Spinner::new().size(IconSize::XSmall))
                        .child(Label::new(t!("llama-loading")).size(LabelSize::Small)),
                );
            }
            Some(Err(err)) => {
                card = card.child(
                    Label::new(err.clone())
                        .size(LabelSize::Small)
                        .color(Color::Warning),
                );
            }
            Some(Ok(list)) if list.is_empty() => {
                card = card.child(
                    Label::new(t!("llama-empty"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                );
            }
            Some(Ok(list)) => {
                for (idx, model) in list.iter().enumerate() {
                    let loaded = model.is_loaded();
                    let busy = lp.busy_model.as_deref() == Some(model.id.as_str());
                    let id = model.id.clone();
                    card = card.child(
                        h_flex()
                            .id(ElementId::Name(format!("llama-model:{idx}").into()))
                            .w_full()
                            .gap(px(8.))
                            .px(px(10.))
                            .py(px(7.))
                            .rounded(px(8.))
                            .bg(colors.element_background)
                            .child(Indicator::dot(if loaded {
                                Color::Success
                            } else if model.is_loading() {
                                Color::Accent
                            } else {
                                Color::Muted
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(12.))
                                    .truncate()
                                    .child(model.id.clone()),
                            )
                            .child(
                                Label::new(model.status.clone())
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder),
                            )
                            .child(
                                Button::new(
                                    ("llama-act", idx),
                                    if loaded {
                                        t!("llama-unload")
                                    } else {
                                        t!("llama-load")
                                    },
                                )
                                .size(ButtonSize::Compact)
                                .style(if loaded {
                                    ButtonStyle::Subtle
                                } else {
                                    ButtonStyle::Filled
                                })
                                .loading(busy)
                                .disabled(lp.busy_model.is_some())
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.toggle_llama_model(id.clone(), !loaded, cx);
                                    },
                                )),
                            ),
                    );
                }
            }
            None => {}
        }

        // Direct download + Hugging Face GGUF search
        card = card
            .child(
                h_flex()
                    .w_full()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.editor_background)
                            .key_context(SETTINGS_FIELD_CONTEXT)
                            .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                                let spec = this
                                    .settings_page
                                    .as_ref()
                                    .map(|p| p.llama.download_input.read(cx).text().to_string())
                                    .unwrap_or_default();
                                this.download_llama_model(spec, cx);
                            }))
                            .child(lp.download_input.clone()),
                    )
                    .child(
                        Button::new("llama-dl", t!("llama-download"))
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Filled)
                            .disabled(lp.busy_model.is_some())
                            .on_click(cx.listener(|this, _, _, cx| {
                                let spec = this
                                    .settings_page
                                    .as_ref()
                                    .map(|p| p.llama.download_input.read(cx).text().to_string())
                                    .unwrap_or_default();
                                this.download_llama_model(spec, cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.editor_background)
                            .key_context(SETTINGS_FIELD_CONTEXT)
                            .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                                this.search_llama_hf(cx)
                            }))
                            .child(lp.hf_search_input.clone()),
                    )
                    .child(
                        Button::new("llama-hf-search", t!("pi-pkg-search"))
                            .icon(IconName::Search)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .loading(lp.searching)
                            .disabled(lp.searching)
                            .on_click(cx.listener(|this, _, _, cx| this.search_llama_hf(cx))),
                    ),
            );

        for (idx, repo) in lp.hf_results.iter().enumerate() {
            let repo_id = repo.id.clone();
            let dl_id = repo.id.clone();
            let meta = if repo.gated {
                format!("{} · {}", repo.downloads, t!("llama-gated"))
            } else {
                format!("{}", repo.downloads)
            };
            card = card.child(
                h_flex()
                    .id(ElementId::Name(format!("llama-hf:{idx}").into()))
                    .w_full()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(8.))
                    .bg(colors.element_background)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(12.))
                            .truncate()
                            .child(repo_id),
                    )
                    .child(
                        Label::new(meta)
                            .size(LabelSize::XSmall)
                            .color(if repo.gated {
                                Color::Warning
                            } else {
                                Color::Placeholder
                            }),
                    )
                    .child(
                        Button::new(("llama-hf-dl", idx), t!("llama-download"))
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .disabled(lp.busy_model.is_some())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.download_llama_model(dl_id.clone(), cx);
                            })),
                    ),
            );
        }

        card.into_any_element()
    }
}
