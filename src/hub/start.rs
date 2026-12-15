//! [INPUT]: 工作区、Pi 探测结果与主窗口操作。
//! [OUTPUT]: 首页显示项目、Pi 模型状态及刷新入口。未选项目时引导打开目录。
//! [POS]: 没有活动会话时引导打开目录、配置账户或修复 Pi。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::{AnyElement, Context, FontWeight, div, px};

use super::{AddWorkspace, HubView, NewChat, Section};
use crate::pi;
use crate::ui::prelude::*;

impl HubView {
    pub(super) fn render_placeholder(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let project = self
            .viewed_project(cx)
            .and_then(|path| self.workspaces.iter().find(|entry| entry.path == path))
            .or_else(|| self.workspaces.first());
        let description = if project.is_some() {
            t!("hub-empty-no-session")
        } else {
            t!("hub-empty-no-projects")
        };
        let (primary, shortcut) = if project.is_some() {
            (
                Button::new("placeholder-new-session", t!("hub-new-session"))
                    .icon(IconName::Plus)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.new_chat(&NewChat, window, cx)),
                    ),
                "⌘N",
            )
        } else {
            (
                Button::new("placeholder-add-workspace", t!("hub-add-project"))
                    .icon(IconName::FolderOpen)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.prompt_add_workspace(&AddWorkspace, window, cx)
                    })),
                "⌘O",
            )
        };
        v_flex()
            .flex_1()
            .min_w(px(0.))
            .items_center()
            .justify_center()
            .p(px(16.))
            .child(
                v_flex()
                    .max_w_full()
                    .items_center()
                    .gap(px(12.))
                    .p(px(16.))
                    .map(|el| cx.theme().colors.wallpaper_block(el))
                    .child(
                        h_flex()
                            .max_w_full()
                            .gap(px(8.))
                            .child(assistant_avatar(
                                if project.is_some() { 44. } else { 64. },
                                cx,
                            ))
                            .when_some(project, |row, project| {
                                row.child(
                                    div()
                                        .min_w(px(0.))
                                        .truncate()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(px(22.))
                                        .line_height(px(28.))
                                        .child(project.name.to_string()),
                                )
                            }),
                    )
                    .child(Label::new(description).color(Color::Muted))
                    .children(self.render_home_profile(cx))
                    .child(
                        h_flex()
                            .flex_wrap()
                            .justify_center()
                            .mt(px(4.))
                            .gap(px(12.))
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .child(
                                        primary
                                            .style(ButtonStyle::Tinted(TintColor::Accent))
                                            .size(ButtonSize::Medium),
                                    )
                                    .child(KeyHint::new(shortcut)),
                            )
                            .child(
                                Button::new(
                                    "placeholder-model-settings",
                                    t!("settings-sec-models"),
                                )
                                .icon(IconName::Settings)
                                .size(ButtonSize::Medium)
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.open_settings_at(Section::Models, window, cx)
                                    },
                                )),
                            ),
                    ),
            )
    }

    /// Shown instead of the main area while pi cannot be used: what is wrong
    /// and the exact next step, with commands ready to copy.
    pub(super) fn render_pi_setup(
        &self,
        error: &pi::CheckError,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        if matches!(error, pi::CheckError::NotFound) {
            return self.render_pi_installer(cx);
        }
        let colors = cx.theme().colors.clone();
        let (icon, icon_color, title, text): (IconName, Color, String, String) = match error {
            pi::CheckError::NotFound => (
                IconName::Terminal,
                Color::Muted,
                t!("setup-install-title"),
                t!("setup-install-about"),
            ),
            pi::CheckError::Unsupported { installation } if installation.version < pi::MIN_PI => (
                IconName::Warning,
                Color::Warning,
                t!("setup-update-title"),
                t!(
                    "setup-update-about",
                    version = installation.version,
                    needed = pi::MIN_PI
                ),
            ),
            pi::CheckError::Unsupported { installation } => (
                IconName::Refresh,
                Color::Accent,
                t!(
                    "setup-newer-title",
                    major = installation.version.major,
                    minor = installation.version.minor
                ),
                t!(
                    "setup-newer-about",
                    major = pi::MIN_PI.major,
                    installed = installation.version.major
                ),
            ),
            pi::CheckError::VersionUnreadable { .. } => (
                IconName::Warning,
                Color::Error,
                t!("setup-failed-title"),
                t!("setup-failed-about"),
            ),
        };

        let command = |id: &'static str, label: String, command: String| {
            let copy = command.clone();
            v_flex()
                .gap(px(6.))
                .child(
                    Label::new(label)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .child(
                    h_flex()
                        .gap(px(8.))
                        .pl(px(12.))
                        .pr(px(6.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .bg(colors.code_block_background)
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .font_family(
                                    crate::settings::Settings::get(cx)
                                        .buffer_font_family
                                        .clone(),
                                )
                                .text_size(px(12.5))
                                .text_color(colors.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(command),
                        )
                        .child(
                            Button::new(id, t!("setup-copy"))
                                .style(ButtonStyle::Filled)
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        copy.clone(),
                                    ))
                                }),
                        ),
                )
                .into_any_element()
        };
        let hint = |text: String| {
            Label::new(text)
                .size(LabelSize::Small)
                .color(Color::Placeholder)
                .into_any_element()
        };
        let check_again = Button::new("setup-check-again", t!("setup-check-again"))
            .icon(IconName::Refresh)
            .style(ButtonStyle::Tinted(TintColor::Accent))
            .on_click(cx.listener(|this, _, _, cx| this.check_installation(cx)));
        let auto_check = h_flex()
            .gap(px(6.))
            .child(
                Icon::new(IconName::Refresh)
                    .size(IconSize::XSmall)
                    .color(Color::Placeholder),
            )
            .child(hint(t!("setup-checks-on-return")));

        let mut body: Vec<AnyElement> = Vec::new();
        let mut actions = h_flex().flex_wrap().gap(px(12.)).mt(px(8.));
        let details: Option<String>;
        match error {
            pi::CheckError::NotFound => {
                #[cfg(not(target_os = "windows"))]
                body.push(command(
                    "copy-installer",
                    t!("setup-installer"),
                    "curl -fsSL https://pi.dev/install.sh | sh".to_string(),
                ));
                body.push(command(
                    "copy-npm",
                    t!("setup-npm"),
                    "npm install -g --ignore-scripts @earendil-works/pi-coding-agent".to_string(),
                ));
                actions = actions.child(check_again).child(
                    Button::new("setup-docs", t!("setup-pi-documentation"))
                        .on_click(|_, _, cx| cx.open_url("https://docs.pi.dev/latest/quickstart")),
                );
                details = Some(t!("setup-unusual-place").to_string());
            }
            pi::CheckError::Unsupported { installation } if installation.version < pi::MIN_PI => {
                body.push(command(
                    "copy-update",
                    t!("setup-run-in-a-terminal"),
                    "pi update --self".to_string(),
                ));
                body.push(hint(t!("setup-update-with-npm")));
                actions = actions
                    .when(installation.version.major == pi::MIN_PI.major, |actions| {
                        actions.child(
                            Button::new("setup-core-update", t!("hub-check-for-updates"))
                                .icon(IconName::Refresh)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_pi_updates(&crate::CheckForUpdates, window, cx)
                                })),
                        )
                    })
                    .child(check_again);
                details = Some(t!(
                    "setup-found",
                    program = installation.executable.display()
                ));
            }
            pi::CheckError::Unsupported { installation } => {
                actions = actions.child(
                    Button::new("setup-check-pi", t!("setup-check-pi-again"))
                        .on_click(cx.listener(|this, _, _, cx| this.check_installation(cx))),
                );
                details = Some(t!(
                    "setup-found-version",
                    version = installation.version,
                    program = installation.executable.display()
                ));
            }
            pi::CheckError::VersionUnreadable {
                executable,
                details: error,
            } => {
                body.push(command("copy-error", t!("setup-error"), error.clone()));
                body.push(hint(t!("setup-needs-node")));
                actions = actions.child(check_again);
                details = Some(t!("setup-found", program = executable.display()));
            }
        }
        // A setup's pi is set in Settings, not installed anew.
        if self.viewed_setup(cx).is_some() {
            actions = actions.child(
                Button::new("setup-manage-setups", t!("setups-manage"))
                    .icon(IconName::Settings)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_settings_at(Section::Setups, window, cx)
                    })),
            );
        }
        let shows_auto_check = !matches!(
            error,
            pi::CheckError::Unsupported { installation } if installation.version >= pi::MIN_PI
        );

        v_flex()
            .id("pi-setup-scroll")
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_y_scroll()
            .items_center()
            .p(px(20.))
            .child(
                v_flex()
                    .my_auto()
                    .flex_none()
                    .w_full()
                    .max_w(px(520.))
                    .gap(px(14.))
                    .child(
                        div()
                            .size(px(44.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(12.))
                            .border_1()
                            .border_color(colors.border_variant)
                            .bg(colors.elevated_surface_background)
                            .child(Icon::new(icon).size(IconSize::Medium).color(icon_color)),
                    )
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .line_height(px(28.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(Label::new(text).color(Color::Muted)),
                    )
                    .children(body)
                    .child(actions)
                    .when(shows_auto_check, |this| this.child(auto_check))
                    .when_some(details, |this, details| {
                        this.child(
                            div()
                                .pt(px(12.))
                                .border_t_1()
                                .border_color(colors.border_variant)
                                .child(hint(details)),
                        )
                    }),
            )
            .into_any_element()
    }
}
