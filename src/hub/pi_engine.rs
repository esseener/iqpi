//! [INPUT]: 设置字段、Pi 配置、Pi 内核更新状态与 iqpi 外壳更新状态。
//! [OUTPUT]: 直接提供 Pi 内核更新、iqpi 外壳更新、HTTPS 镜像设置与助理口吻，按需展开七组 Pi 选项。
//! [POS]: 复用设置页提交逻辑，按当前分组构造控件。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, div, px};
use serde_json::{Value, json};

use super::wallpaper_page::borderless_row;
use super::{HubView, SETTINGS_FIELD_CONTEXT, SettingsPage};
use crate::pi_config::{self, BUILTIN_TOOLS};
use crate::ui::prelude::*;

impl HubView {
    pub(super) fn render_pi_engine_section(
        &self,
        page: &SettingsPage,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let json = &page.pi.json;
        let sub_bg = if colors.is_wallpaper_mode() {
            gpui::rgba(0xffffff09).into()
        } else {
            colors.element_background
        };

        let mut elements = vec![
            self.render_pi_update_row(cx),
            self.render_app_update_row(cx),
            self.render_app_update_mirror_row(page, cx),
            self.render_voice_setting(page, cx),
        ];

        if let Some(err) = &page.pi.load_error {
            elements.push(
                h_flex()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .bg(colors.error_background)
                    .child(
                        Icon::new(IconName::Warning)
                            .size(IconSize::XSmall)
                            .color(Color::Error),
                    )
                    .child(Label::new(err.clone()).size(LabelSize::Small))
                    .into_any_element(),
            );
        }

        let expanded = page.engine_advanced;
        elements.push(
            h_flex()
                .id("pi-advanced")
                .flex_none()
                .w_full()
                .h(px(40.))
                .px(px(8.))
                .rounded(px(8.))
                .gap(px(8.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.ghost_element_hover))
                .child(
                    Icon::new(IconName::Settings)
                        .size(IconSize::Small)
                        .color(Color::Muted),
                )
                .child(Label::new(t!("pi-more-options")))
                .child(div().flex_1().min_w(px(0.)))
                .child(
                    Label::new(t!("pi-defaults-open"))
                        .color(Color::Muted)
                        .size(LabelSize::Small)
                        .truncate(),
                )
                .child(
                    Icon::new(if expanded {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .size(IconSize::Small)
                    .color(Color::Muted),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    if let Some(page) = &mut this.settings_page {
                        page.engine_advanced = !page.engine_advanced;
                        page.scroll.set_offset(gpui::point(px(0.), px(0.)));
                        window.focus(&page.focus_handle);
                        cx.notify();
                    }
                }))
                .into_any_element(),
        );
        if !expanded {
            return elements;
        }
        elements.push(self.render_scope_bar(page, "pi-cfg", true, cx));

        // Helpers for clean borderless controls.
        let toggle = |id: &'static str,
                      path: &'static [&'static str],
                      default_val: bool,
                      cx: &mut Context<Self>| {
            let current = pi_config::get_nested(json, path)
                .and_then(Value::as_bool)
                .unwrap_or(default_val);
            h_flex()
                .gap(px(4.))
                .child(
                    Button::new(
                        gpui::ElementId::Name(format!("pi-t-{id}-on").into()),
                        t!("wallpaper-on"),
                    )
                    .size(ButtonSize::Compact)
                    .style(if current {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(current)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(path, Some(Value::Bool(true)), cx);
                    })),
                )
                .child(
                    Button::new(
                        gpui::ElementId::Name(format!("pi-t-{id}-off").into()),
                        t!("wallpaper-off"),
                    )
                    .size(ButtonSize::Compact)
                    .style(if !current {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(!current)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(path, Some(Value::Bool(false)), cx);
                    })),
                )
                .into_any_element()
        };

        let choices = |id: &'static str,
                       path: &'static [&'static str],
                       default_key: &'static str,
                       options: &[(&'static str, String)],
                       cx: &mut Context<Self>| {
            let current = pi_config::get_nested(json, path)
                .and_then(Value::as_str)
                .unwrap_or(default_key);
            h_flex()
                .gap(px(4.))
                .max_w(px(392.))
                .flex_wrap()
                .justify_end()
                .children(options.iter().map(|(key, label)| {
                    let key = *key;
                    let active = current == key;
                    Button::new(
                        gpui::ElementId::Name(format!("pi-c-{id}-{key}").into()),
                        label.clone(),
                    )
                    .size(ButtonSize::Compact)
                    .style(if active {
                        ButtonStyle::Filled
                    } else {
                        ButtonStyle::Subtle
                    })
                    .toggle_state(active)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_pi_setting(path, Some(Value::String(key.to_string())), cx);
                    }))
                }))
                .into_any_element()
        };

        let text_box = |id: &'static str, width: f32, cx: &mut Context<Self>| {
            let input = page.pi.fields.get(id).cloned();
            div()
                .w(px(width))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border)
                .hover(|s| s.border_color(colors.border_focused))
                .bg(sub_bg)
                .key_context(SETTINGS_FIELD_CONTEXT)
                .on_action(cx.listener(move |this, _: &crate::chat::Submit, _, cx| {
                    this.commit_pi_text_field(id, cx);
                }))
                .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                    this.commit_pi_text_field(id, cx);
                }))
                .children(input)
                .into_any_element()
        };

        // Horizontal sub-category pill bar: jump directly to any Pi settings group without scrolling.
        let active_sub = page.pi.active_subgroup;
        let sub_tabs: [(&'static str, String); 7] = [
            ("model", t!("pi-sub-model")),
            ("tools", t!("pi-sub-tools")),
            ("sessions", t!("pi-sub-sessions")),
            ("terminal", t!("pi-sub-terminal")),
            ("network", t!("pi-sub-network")),
            ("shell", t!("pi-sub-shell")),
            ("extras", t!("pi-sub-extras")),
        ];
        elements.push(
            h_flex()
                .w_full()
                .gap(px(4.))
                .flex_wrap()
                .children(sub_tabs.into_iter().map(|(key, label)| {
                    let selected = active_sub == key;
                    Button::new(gpui::ElementId::Name(format!("pi-sub-{key}").into()), label)
                        .size(ButtonSize::Compact)
                        .style(if selected {
                            ButtonStyle::Filled
                        } else {
                            ButtonStyle::Subtle
                        })
                        .toggle_state(selected)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(p) = &mut this.settings_page {
                                p.pi.active_subgroup = key;
                                p.scroll.set_offset(gpui::point(px(0.), px(0.)));
                                cx.notify();
                            }
                        }))
                }))
                .into_any_element(),
        );

        let rows: Vec<AnyElement> = match active_sub {
            "extras" => self.render_pi_extras(page, text_box, cx),
            "tools" => {
                let active_tools = pi_config::resolved_tools(json);
                let tools_grid = h_flex()
                    .gap(px(4.))
                    .flex_wrap()
                    .max_w(px(340.))
                    .justify_end()
                    .children(BUILTIN_TOOLS.iter().map(|&tool| {
                        let active = active_tools.iter().any(|t| t == tool);
                        Button::new(
                            gpui::ElementId::Name(format!("pi-tool-{tool}").into()),
                            tool,
                        )
                        .size(ButtonSize::Compact)
                        .style(if active {
                            ButtonStyle::Filled
                        } else {
                            ButtonStyle::Subtle
                        })
                        .toggle_state(active)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_pi_tool(tool, cx);
                        }))
                    }))
                    .into_any_element();

                vec![
                    borderless_row(
                        t!("pi-s-default-tools"),
                        t!("pi-s-default-tools-desc"),
                        tools_grid,
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-steering-mode"),
                        t!("pi-s-steering-mode-desc"),
                        choices(
                            "steering",
                            &["steeringMode"],
                            "one-at-a-time",
                            &[
                                ("one-at-a-time", t!("pi-opt-one-at-a-time")),
                                ("all", t!("pi-opt-all")),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-followup-mode"),
                        t!("pi-s-followup-mode-desc"),
                        choices(
                            "followup",
                            &["followUpMode"],
                            "one-at-a-time",
                            &[
                                ("one-at-a-time", t!("pi-opt-one-at-a-time")),
                                ("all", t!("pi-opt-all")),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-project-trust"),
                        t!("pi-s-project-trust-desc"),
                        choices(
                            "trust",
                            &["defaultProjectTrust"],
                            "ask",
                            &[
                                ("ask", t!("pi-opt-ask")),
                                ("always", t!("pi-opt-always")),
                                ("never", t!("pi-opt-never")),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-double-esc"),
                        t!("pi-s-double-esc-desc"),
                        choices(
                            "double-esc",
                            &["doubleEscapeAction"],
                            "tree",
                            &[
                                ("tree", "tree".into()),
                                ("fork", "fork".into()),
                                ("none", "none".into()),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-codemode-mode"),
                        t!("pi-s-codemode-mode-desc"),
                        choices(
                            "codemode",
                            &["codemode", "mode"],
                            "on",
                            &[("on", "on".into()), ("only", "only".into())],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-codemode-budget"),
                        t!("pi-s-codemode-budget-desc"),
                        text_box("codemode.inlineBudget", 110., cx),
                    )
                    .into_any_element(),
                ]
            }
            "sessions" => vec![
                borderless_row(
                    t!("pi-s-compaction-enabled"),
                    t!("pi-s-compaction-enabled-desc"),
                    toggle("compaction-on", &["compaction", "enabled"], true, cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-compaction-reserve"),
                    t!("pi-s-compaction-reserve-desc"),
                    text_box("compaction.reserveTokens", 120., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-compaction-keep"),
                    t!("pi-s-compaction-keep-desc"),
                    text_box("compaction.keepRecentTokens", 120., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-branch-reserve"),
                    t!("pi-s-branch-reserve-desc"),
                    text_box("branchSummary.reserveTokens", 120., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-branch-skip"),
                    t!("pi-s-branch-skip-desc"),
                    toggle("branch-skip", &["branchSummary", "skipPrompt"], false, cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-share-dest"),
                    t!("pi-s-share-dest-desc"),
                    choices(
                        "share-dest",
                        &["sessionShareDestination"],
                        "auto",
                        &[
                            ("auto", "auto".into()),
                            ("gist", "gist".into()),
                            ("radius", "radius".into()),
                        ],
                        cx,
                    ),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-session-dir"),
                    t!("pi-s-session-dir-desc"),
                    text_box("sessionDir", 220., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-external-editor"),
                    t!("pi-s-external-editor-desc"),
                    text_box("externalEditor", 220., cx),
                )
                .into_any_element(),
            ],
            "terminal" => {
                let quiet_current = match pi_config::get_nested(json, &["quietStartup"]) {
                    Some(Value::Bool(true)) => "true",
                    Some(Value::String(s)) if s == "header" => "header",
                    _ => "false",
                };
                let quiet_control = h_flex()
                    .gap(px(4.))
                    .children(
                        [
                            ("false", t!("wallpaper-off"), json!(false)),
                            ("header", t!("pi-opt-header-only"), json!("header")),
                            ("true", t!("wallpaper-on"), json!(true)),
                        ]
                        .into_iter()
                        .map(|(key, label, val)| {
                            let active = quiet_current == key;
                            Button::new(
                                gpui::ElementId::Name(format!("pi-quiet-{key}").into()),
                                label,
                            )
                            .size(ButtonSize::Compact)
                            .style(if active {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .toggle_state(active)
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.set_pi_setting(&["quietStartup"], Some(val.clone()), cx);
                                },
                            ))
                        }),
                    )
                    .into_any_element();

                let output_pad = pi_config::get_nested(json, &["outputPad"])
                    .and_then(Value::as_u64)
                    .unwrap_or(1);
                let output_pad_control = h_flex()
                    .gap(px(4.))
                    .children([0u64, 1u64].into_iter().map(|n| {
                        let active = output_pad == n;
                        Button::new(
                            gpui::ElementId::Name(format!("pi-outpad-{n}").into()),
                            n.to_string(),
                        )
                        .size(ButtonSize::Compact)
                        .style(if active {
                            ButtonStyle::Filled
                        } else {
                            ButtonStyle::Subtle
                        })
                        .toggle_state(active)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_pi_setting(&["outputPad"], Some(json!(n)), cx);
                        }))
                    }))
                    .into_any_element();

                vec![
                    borderless_row(
                        t!("pi-s-tui-mode"),
                        t!("pi-s-tui-mode-desc"),
                        choices(
                            "tui-mode",
                            &["tuiMode"],
                            "fullscreen",
                            &[
                                ("fullscreen", "fullscreen".into()),
                                ("regular", "regular".into()),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-quiet-startup"),
                        t!("pi-s-quiet-startup-desc"),
                        quiet_control,
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-hw-cursor"),
                        t!("pi-s-hw-cursor-desc"),
                        toggle("hw-cursor", &["showHardwareCursor"], false, cx),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-fs-copy"),
                        t!("pi-s-fs-copy-desc"),
                        toggle("fs-copy", &["fullscreenCopyOnSelect"], true, cx),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-fs-scrollbar"),
                        t!("pi-s-fs-scrollbar-desc"),
                        choices(
                            "fs-scroll",
                            &["fullscreenScrollbar"],
                            "auto",
                            &[
                                ("auto", "auto".into()),
                                ("always", "always".into()),
                                ("hidden", "hidden".into()),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-fs-exit"),
                        t!("pi-s-fs-exit-desc"),
                        choices(
                            "fs-exit",
                            &["fullscreenExitOutput"],
                            "transcript",
                            &[
                                ("transcript", "transcript".into()),
                                ("resume-hint", "resume-hint".into()),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-autocomplete-max"),
                        t!("pi-s-autocomplete-max-desc"),
                        text_box("autocompleteMaxVisible", 90., cx),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-editor-pad-x"),
                        t!("pi-s-editor-pad-x-desc"),
                        text_box("editorPaddingX", 90., cx),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-output-pad"),
                        t!("pi-s-output-pad-desc"),
                        output_pad_control,
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-term-images"),
                        t!("pi-s-term-images-desc"),
                        toggle("term-images", &["terminal", "showImages"], true, cx),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-term-progress"),
                        t!("pi-s-term-progress-desc"),
                        toggle(
                            "term-progress",
                            &["terminal", "showTerminalProgress"],
                            false,
                            cx,
                        ),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-img-autoresize"),
                        t!("pi-s-img-autoresize-desc"),
                        toggle("img-resize", &["images", "autoResize"], true, cx),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-img-block"),
                        t!("pi-s-img-block-desc"),
                        toggle("img-block", &["images", "blockImages"], false, cx),
                    )
                    .into_any_element(),
                    borderless_row(
                        t!("pi-s-mermaid"),
                        t!("pi-s-mermaid-desc"),
                        choices(
                            "mermaid",
                            &["markdown", "mermaid"],
                            "streaming",
                            &[
                                ("off", t!("wallpaper-off")),
                                ("final", "final".into()),
                                ("streaming", t!("pi-opt-streaming")),
                            ],
                            cx,
                        ),
                    )
                    .into_any_element(),
                ]
            }
            "network" => vec![
                borderless_row(
                    t!("pi-s-transport"),
                    t!("pi-s-transport-desc"),
                    choices(
                        "transport",
                        &["transport"],
                        "auto",
                        &[
                            ("auto", "auto".into()),
                            ("sse", "sse".into()),
                            ("websocket", "ws".into()),
                            ("websocket-cached", "ws-cached".into()),
                        ],
                        cx,
                    ),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-http-proxy"),
                    t!("pi-s-http-proxy-desc"),
                    text_box("httpProxy", 220., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-http-timeout"),
                    t!("pi-s-http-timeout-desc"),
                    text_box("httpIdleTimeoutMs", 120., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-ws-timeout"),
                    t!("pi-s-ws-timeout-desc"),
                    text_box("websocketConnectTimeoutMs", 120., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-retry-enabled"),
                    t!("pi-s-retry-enabled-desc"),
                    toggle("retry-on", &["retry", "enabled"], true, cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-retry-max"),
                    t!("pi-s-retry-max-desc"),
                    text_box("retry.maxRetries", 90., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-retry-base"),
                    t!("pi-s-retry-base-desc"),
                    text_box("retry.baseDelayMs", 110., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-retry-cap"),
                    t!("pi-s-retry-cap-desc"),
                    text_box("retry.maxAgentDelayMs", 110., cx),
                )
                .into_any_element(),
            ],
            "shell" => vec![
                borderless_row(
                    t!("pi-s-shell-path"),
                    t!("pi-s-shell-path-desc"),
                    text_box("shellPath", 220., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-shell-prefix"),
                    t!("pi-s-shell-prefix-desc"),
                    text_box("shellCommandPrefix", 220., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-skill-commands"),
                    t!("pi-s-skill-commands-desc"),
                    toggle("skill-cmds", &["enableSkillCommands"], true, cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-collapse-changelog"),
                    t!("pi-s-collapse-changelog-desc"),
                    toggle("collapse-cl", &["collapseChangelog"], false, cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-warn-anthropic"),
                    t!("pi-s-warn-anthropic-desc"),
                    toggle("warn-anth", &["warnings", "anthropicExtraUsage"], true, cx),
                )
                .into_any_element(),
            ],
            _ => vec![
                borderless_row(
                    t!("pi-s-default-provider"),
                    t!("pi-s-default-provider-desc"),
                    text_box("defaultProvider", 220., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-default-model"),
                    t!("pi-s-default-model-desc"),
                    text_box("defaultModel", 220., cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-thinking-level"),
                    t!("pi-s-thinking-level-desc"),
                    choices(
                        "thinking",
                        &["defaultThinkingLevel"],
                        "medium",
                        &["off", "minimal", "low", "medium", "high", "xhigh", "max"]
                            .map(|level| (level, crate::pi::thinking_level_name(level))),
                        cx,
                    ),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-hide-thinking"),
                    t!("pi-s-hide-thinking-desc"),
                    toggle("hide-thinking", &["hideThinkingBlock"], false, cx),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-cache-warming"),
                    t!("pi-s-cache-warming-desc"),
                    choices(
                        "cache-warming",
                        &["cacheWarming"],
                        "idle",
                        &[
                            ("off", t!("wallpaper-off")),
                            ("streaming", t!("pi-opt-streaming")),
                            ("idle", t!("pi-opt-idle")),
                        ],
                        cx,
                    ),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-notice-cache-misses"),
                    t!("pi-s-notice-cache-misses-desc"),
                    toggle(
                        "notice-cache-misses",
                        &["notices", "cacheMisses"],
                        false,
                        cx,
                    ),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-notice-compaction"),
                    t!("pi-s-notice-compaction-desc"),
                    toggle(
                        "notice-compaction",
                        &["notices", "compactionCosts"],
                        false,
                        cx,
                    ),
                )
                .into_any_element(),
                borderless_row(
                    t!("pi-s-notice-reasoning-drops"),
                    t!("pi-s-notice-reasoning-drops-desc"),
                    toggle(
                        "notice-reasoning",
                        &["notices", "reasoningDrops"],
                        false,
                        cx,
                    ),
                )
                .into_any_element(),
            ],
        };
        if colors.is_wallpaper_mode() {
            elements.extend(rows);
        } else {
            elements.push(
                v_flex()
                    .w_full()
                    .p(px(8.))
                    .rounded(px(10.))
                    .bg(sub_bg)
                    .gap(px(2.))
                    .children(rows)
                    .into_any_element(),
            );
        }

        elements
    }
}
