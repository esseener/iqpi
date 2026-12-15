//! [INPUT]: Pi 设置快照、共用输入框、本机版本可识别的显示选项。
//! [OUTPUT]: 展示新增开关和固定选项。提交思考预算、模型、终端和重试偏好。
//! [POS]: 只有当前配置和随包选项仍匹配时才写入。未选择时沿用 Pi 默认值。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::{HubView, SettingsPage, wallpaper_page::borderless_row};
use crate::{pi_config, ui::prelude::*};
use gpui::{AnyElement, Context, ElementId, px};
use serde_json::{Value, json};

impl HubView {
    pub(super) fn render_pi_extras(
        &self,
        page: &SettingsPage,
        field: impl Fn(&'static str, f32, &mut Context<Self>) -> AnyElement,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut rows = self.discovered_rows(page, cx);
        let mut select = |title: String,
                          path: &'static [&'static str],
                          default: Value,
                          options: Vec<(Value, String)>| {
            let current = pi_config::get_nested(&page.pi.json, path).unwrap_or(&default);
            let id = path.join(".");
            let controls = h_flex()
                .flex_wrap()
                .gap(px(4.))
                .max_w(px(356.))
                .justify_end()
                .children(
                    options
                        .into_iter()
                        .enumerate()
                        .map(|(index, (value, label))| {
                            let selected = *current == value;
                            Button::new(
                                ElementId::Name(format!("pi-extra-{id}-{index}").into()),
                                label,
                            )
                            .size(ButtonSize::Compact)
                            .toggle_state(selected)
                            .style(if selected {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.set_pi_setting(path, Some(value.clone()), cx)
                                },
                            ))
                        }),
                );
            rows.push(borderless_row(title, id, controls.into_any_element()).into_any_element());
        };
        let auto = || (json!("auto"), t!("pi-extra-auto"));
        let on = || (json!(true), t!("wallpaper-on"));
        let off = || (json!(false), t!("wallpaper-off"));
        select(
            t!("pi-extra-notice"),
            &["notices", "cacheWarming"],
            json!(false),
            vec![on(), off()],
        );
        select(
            t!("pi-extra-tree"),
            &["treeFilterMode"],
            json!("default"),
            vec![
                (json!("default"), t!("pi-extra-default")),
                (json!("no-tools"), t!("pi-extra-tree-tools")),
                (json!("user-only"), t!("pi-extra-tree-user")),
                (json!("labeled-only"), t!("pi-extra-tree-label")),
                (json!("all"), t!("pi-opt-all")),
            ],
        );
        select(
            t!("pi-extra-shrink"),
            &["terminal", "clearOnShrink"],
            json!(false),
            vec![on(), off()],
        );
        select(
            t!("pi-extra-links"),
            &["terminal", "hyperlinks"],
            json!("auto"),
            vec![auto(), on(), off()],
        );
        select(
            t!("pi-extra-color"),
            &["terminal", "trueColor"],
            json!("auto"),
            vec![auto(), on(), off()],
        );
        select(
            t!("pi-extra-protocol"),
            &["terminal", "images"],
            json!("auto"),
            vec![
                auto(),
                (json!("kitty"), "Kitty".into()),
                (json!("iterm2"), "iTerm2".into()),
                off(),
            ],
        );
        select(
            t!("pi-extra-indent"),
            &["markdown", "codeBlockIndent"],
            json!("  "),
            [0, 2, 4]
                .map(|n| (json!(" ".repeat(n)), n.to_string()))
                .into(),
        );
        for (title, key, width) in [
            (t!("pi-extra-models"), "enabledModels", 260.),
            (
                t!(
                    "pi-extra-budget",
                    level = crate::pi::thinking_level_name("minimal")
                ),
                "thinkingBudgets.minimal",
                104.,
            ),
            (
                t!(
                    "pi-extra-budget",
                    level = crate::pi::thinking_level_name("low")
                ),
                "thinkingBudgets.low",
                104.,
            ),
            (
                t!(
                    "pi-extra-budget",
                    level = crate::pi::thinking_level_name("medium")
                ),
                "thinkingBudgets.medium",
                104.,
            ),
            (
                t!(
                    "pi-extra-budget",
                    level = crate::pi::thinking_level_name("high")
                ),
                "thinkingBudgets.high",
                104.,
            ),
            (t!("pi-extra-theme"), "theme", 168.),
            (t!("pi-extra-images"), "terminal.imageWidthCells", 104.),
            (t!("pi-extra-scroll"), "fullscreenWheelScrollLines", 104.),
            (t!("pi-extra-timeout"), "retry.provider.timeoutMs", 104.),
            (t!("pi-extra-retries"), "retry.provider.maxRetries", 104.),
            (t!("pi-extra-delay"), "retry.provider.maxRetryDelayMs", 104.),
        ] {
            rows.push(borderless_row(title, key, field(key, width, cx)).into_any_element());
        }
        rows
    }

    fn discovered_rows(&self, page: &SettingsPage, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        let super::InstallationState::Ready(pi) = self.installation(cx) else {
            return rows;
        };
        if page.pi.scope != page.pi.project_scope {
            return rows;
        }
        for (index, spec) in pi.capabilities.display.iter().enumerate() {
            let current = pi_config::get_nested(&page.pi.json, &[spec.group, &spec.name]);
            let controls = h_flex()
                .flex_wrap()
                .gap(px(4.))
                .max_w(px(356.))
                .justify_end()
                .children(
                    std::iter::once(None)
                        .chain(spec.choices.iter().map(Some))
                        .enumerate()
                        .map(|(choice, value)| {
                            let label = match value {
                                None => t!("pi-extra-default"),
                                Some(Value::Bool(true)) => t!("wallpaper-on"),
                                Some(Value::Bool(false)) => t!("wallpaper-off"),
                                Some(other) => other.as_str().unwrap_or_default().to_owned(),
                            };
                            let caps = pi.capabilities.clone();
                            let scope = page.pi.scope.clone();
                            Button::new(
                                ElementId::Name(format!("pi-discovered-{index}-{choice}").into()),
                                label,
                            )
                            .size(ButtonSize::Compact)
                            .toggle_state(current == value)
                            .style(if current == value {
                                ButtonStyle::Filled
                            } else {
                                ButtonStyle::Subtle
                            })
                            .disabled(
                                page.pi.load_error.is_some()
                                    || current.is_some_and(|v| !spec.choices.contains(v)),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let super::InstallationState::Ready(pi) =
                                        this.installation(cx)
                                        && std::sync::Arc::ptr_eq(&pi.capabilities, &caps)
                                        && scope == this.current_pi_scope(cx)
                                    {
                                        this.choose_discovered(index, choice, cx);
                                    }
                                },
                            ))
                        }),
                );
            rows.push(
                borderless_row(
                    format!("{}.{}", spec.group, spec.name),
                    t!("piup-from-schema", version = pi.version),
                    controls.into_any_element(),
                )
                .into_any_element(),
            );
        }
        rows
    }

    pub(super) fn choose_discovered(
        &mut self,
        index: usize,
        choice: usize,
        cx: &mut Context<Self>,
    ) {
        let super::InstallationState::Ready(pi) = self.installation(cx) else {
            return;
        };
        let caps = pi.capabilities.clone();
        let Some(spec) = caps.display.get(index) else {
            return;
        };
        let Some(page) = &self.settings_page else {
            return;
        };
        let path = [spec.group, spec.name.as_str()];
        if page.pi.scope != page.pi.project_scope
            || page.pi.load_error.is_some()
            || choice > spec.choices.len()
            || pi_config::get_nested(&page.pi.json, &path)
                .is_some_and(|v| !spec.choices.contains(v))
        {
            return;
        }
        let value = choice.checked_sub(1).map(|i| spec.choices[i].clone());
        self.set_pi_setting(&path, value, cx);
    }
}
