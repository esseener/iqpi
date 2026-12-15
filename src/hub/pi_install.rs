//! [INPUT]: Windows x64 缺少 Pi 的探测结果、用户选定的下载源或离线包。
//! [OUTPUT]: 在首页引导安装并显示阶段或重试方式。成功后重查安装和模型。
//! [POS]: 主窗口持有唯一安装任务。离开首页再返回时沿用同一任务。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use futures::{StreamExt, channel::mpsc};
use gpui::{AnyElement, Context, FontWeight, PathPromptOptions, div, px};

use super::{HubView, InstallationState, Settings};
use crate::pi::{
    CheckError,
    installer::{self, PI_VERSION, Phase, Source},
};
use crate::ui::prelude::*;

#[derive(Default)]
pub(super) struct Installer {
    phase: Option<Phase>,
    cancel: Arc<AtomicBool>,
    mirror: bool,
    error: Option<String>,
}

impl Installer {
    pub(super) fn busy(&self) -> bool {
        self.phase.is_some()
    }
}

impl HubView {
    fn local_only(&self, cx: &gpui::App) -> bool {
        let launch = Settings::get(cx).launch(&self.viewed_setup(cx));
        launch
            .variable("PI_OFFLINE")
            .is_some_and(|value| !value.is_empty())
            || launch
                .args
                .iter()
                .take_while(|s| *s != "--")
                .any(|s| s == "--offline")
    }

    fn install_pi(&mut self, source: Source, cx: &mut Context<Self>) {
        if self.installer.busy()
            || !matches!(
                self.installation(cx),
                InstallationState::Failed(CheckError::NotFound)
            )
            || self.local_only(cx) && !matches!(source, Source::Offline(_))
        {
            return;
        }
        self.installer.error = None;
        self.installer.phase = Some(if matches!(source, Source::Offline(_)) {
            Phase::Check
        } else {
            Phase::Download(0)
        });
        self.installer.cancel = Arc::default();
        let cancel = self.installer.cancel.clone();
        let (tx, mut rx) = mpsc::unbounded();
        let job = cx.background_spawn(async move {
            installer::install(source, &cancel, |phase| {
                let _ = tx.unbounded_send(phase);
            })
        });
        cx.spawn(async move |this, cx| {
            while let Some(phase) = rx.next().await {
                if this
                    .update(cx, |this, cx| {
                        this.installer.phase = Some(phase);
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            let result = job.await;
            this.update(cx, |this, cx| {
                this.installer.phase = None;
                if this.installer.cancel.load(Ordering::Relaxed) {
                    cx.notify();
                    return;
                }
                match result {
                    Ok(warning) => {
                        if let Some(text) = warning {
                            this.notice = Some((text, Color::Warning));
                        }
                        this.check_installation(cx);
                    }
                    Err(message) => this.installer.error = Some(message),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn choose_pi_kit(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            directories: false,
            files: true,
            multiple: false,
            prompt: Some(t!("setup-offline-kit").into()),
        });
        self._prompt_task = cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = paths.await
                && let Some(path) = paths.into_iter().next()
            {
                this.update(cx, |this, cx| this.install_pi(Source::Offline(path), cx))
                    .ok();
            }
        });
    }

    pub(super) fn render_pi_installer(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.installer.busy();
        let offline = self.local_only(cx);
        let mirror = self.installer.mirror;
        let source = |id: &'static str, label: String, use_mirror: bool| {
            Button::new(id, label)
                .size(ButtonSize::Compact)
                .toggle_state(mirror == use_mirror)
                .style(if mirror == use_mirror {
                    ButtonStyle::Filled
                } else {
                    ButtonStyle::Subtle
                })
                .disabled(busy)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.installer.mirror = use_mirror;
                    this.installer.error = None;
                    cx.notify();
                }))
        };
        let progress = self.installer.phase.map(|phase| match phase {
            Phase::Download(percent) => t!("setup-download-step", percent = percent),
            Phase::Check => t!("setup-check-step"),
            Phase::Install => t!("setup-install-step"),
            Phase::Verify => t!("setup-verify-step"),
        });
        let card = v_flex()
            .w_full().max_w(px(454.)).my_auto().flex_none().gap(px(14.)).p(px(22.))
            .map(|panel| cx.theme().colors.wallpaper_block(panel))
            .child(
                h_flex().w_full().gap(px(12.))
                    .child(assistant_avatar(46., cx))
                    .child(v_flex().flex_1().min_w(px(0.)).gap(px(4.))
                        .child(div().text_size(px(20.)).line_height(px(26.)).font_weight(FontWeight::SEMIBOLD)
                            .child(t!("setup-missing")))
                        .child(Label::new(t!("setup-one-pi")).size(LabelSize::Small).color(Color::Muted)))
            )
            .when(!offline, |card| card.child(
                h_flex().w_full().gap(px(5.)).flex_wrap()
                    .child(Label::new(t!("setup-download-source")).size(LabelSize::Small).color(Color::Muted))
                    .child(source("pi-official",t!("setup-official"),false))
                    .child(source("pi-mirror",t!("setup-mirror"),true)
                        .tooltip(Tooltip::text(t!("setup-mirror-tip"))))
                    .when(mirror,|bar| bar.child(Label::new("npmmirror").size(LabelSize::XSmall).color(Color::Muted)))
            ))
            .child(Label::new(t!("setup-user-install")).size(LabelSize::Small).color(Color::Muted))
            .when_some(self.installer.error.clone(), |card, text| {
                card.child(Label::new(text).size(LabelSize::Small).color(Color::Warning))
            })
            .when_some(progress, |card, label| card.child(
                h_flex().w_full().gap(px(6.)).child(Spinner::new().size(IconSize::Small))
                    .child(Label::new(label).size(LabelSize::Small))
                    .child(div().flex_1())
                    .when(matches!(self.installer.phase, Some(Phase::Download(_) | Phase::Install)), |row| {
                        row.child(Button::new("setup-cancel", t!("hub-cancel"))
                            .size(ButtonSize::Compact)
                            .disabled(self.installer.cancel.load(Ordering::Relaxed))
                            .on_click(cx.listener(|this,_,_,cx| {
                                this.installer.cancel.store(true, Ordering::Relaxed);
                                cx.notify();
                            })))
                    })
            ))
            .when(!busy, |card| card.child(
                h_flex().w_full().gap(px(6.)).flex_wrap()
                    .when(!offline, |bar| bar.child(
                        Button::new("pi-install",t!("setup-one-click",version=PI_VERSION))
                            .style(ButtonStyle::Tinted(TintColor::Accent))
                            .size(ButtonSize::Medium)
                            .on_click(cx.listener(|this,_,_,cx| {
                                this.install_pi(if this.installer.mirror { Source::Mirror } else { Source::Official },cx);
                            }))
                    ))
                    .child(Button::new("pi-offline",t!("setup-offline-kit"))
                        .when(offline,|button| button.style(ButtonStyle::Tinted(TintColor::Accent)))
                        .icon(IconName::Archive).size(ButtonSize::Medium)
                        .tooltip(Tooltip::text(t!("setup-kit-hint",version=PI_VERSION)))
                        .on_click(cx.listener(|this,_,_,cx| this.choose_pi_kit(cx))))
                    .child(Button::new("setup-check-again",t!("setup-check-again"))
                        .icon(IconName::Refresh).size(ButtonSize::Medium)
                        .on_click(cx.listener(|this,_,_,cx| {
                            this.installer.error = None;
                            this.check_installation(cx);
                        })))
            ))
            .when(!busy, |card| card.child(
                h_flex().w_full().gap(px(6.)).flex_wrap()
                    .child(Button::new("pi-help",t!("setup-pi-documentation"))
                        .size(ButtonSize::Compact).style(ButtonStyle::Subtle)
                        .on_click(|_,_,cx| cx.open_url("https://docs.earendil.com/pi/latest/quickstart")))
                    .child(IconButton::new("copy-npm",IconName::Copy)
                        .size(ButtonSize::Compact)
                        .tooltip(Tooltip::text(t!("setup-npm")))
                        .on_click(|_,_,cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                            "npm install -g --ignore-scripts @earendil-works/pi-coding-agent".to_owned()
                        ))))
            ));
        v_flex()
            .id("pi-install-scroll")
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_y_scroll()
            .items_center()
            .p(px(16.))
            .child(card)
            .into_any_element()
    }
}
