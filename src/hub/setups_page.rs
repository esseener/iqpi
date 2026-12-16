//! [INPUT]: 项目路径、启动配置和提供方状态。
//! [OUTPUT]: 重载项目、切换或编辑启动配置。移除项目前核对未发送的会话内容。
//! [POS]: 项目菜单与模型设置共用同一配置源。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! pi setups in the interface: the menu of a project that picks its setup,
//! and the list of setups on the Settings page. See `crate::setups`.

use std::path::{Path, PathBuf};

use gpui::{
    AnyElement, App, Context, ElementId, Pixels, Point, SharedString, anchored, deferred, div, px,
};

use super::{HubView, InstallationState, SETTINGS_FIELD_CONTEXT, Section};
use crate::settings::{self, Settings};
use crate::setups::{self, PiSetup, SetupKey};
use crate::text_input::TextInput;
use crate::ui::prelude::*;

/// The fields of a setup that Settings edits; arbitrary extra `env` and
/// unknown `args` stay untouched in the file.
const FIELDS: [&str; 6] = [
    "name",
    "agent_dir",
    "executable",
    "tools",
    "exclude_tools",
    "append_system_prompt",
];

fn field_key(setup: &str, field: &str) -> String {
    format!("{setup}\n{field}")
}

/// The name of a setup in a small frame, as the sidebar and its footer show
/// a setup that is not the default one.
pub(super) fn setup_tag(name: SharedString, cx: &App) -> gpui::Div {
    div()
        .flex_none()
        .h(px(16.))
        .px(px(5.))
        .flex()
        .items_center()
        .rounded(px(4.))
        .border_1()
        .border_color(cx.theme().colors.border_variant)
        .child(
            Label::new(name)
                .size(LabelSize::XSmall)
                .color(Color::Muted)
                .truncate(),
        )
}

/// The menu of a project in the sidebar.
pub(super) struct ProjectMenu {
    pub project: PathBuf,
    pub position: Point<Pixels>,
}

impl HubView {
    /// Writes `pi_setups`. The settings observer then checks the pi of what
    /// changed and moves the open sessions over (`setups_changed`).
    fn write_setups(&mut self, setups: &[PiSetup], cx: &mut Context<Self>) {
        settings::set(cx, "pi_setups", setups::to_json(setups));
    }

    /// The name of a setup as the interface shows it.
    pub(super) fn setup_label(key: &SetupKey) -> SharedString {
        key.clone().unwrap_or_else(|| t!("setups-default").into())
    }

    pub(super) fn open_project_menu(
        &mut self,
        project: PathBuf,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.project_menu = Some(ProjectMenu { project, position });
        cx.notify();
    }

    /// After the name of a project that is not on the default setup: the
    /// name of its setup. A click opens the project menu.
    pub(super) fn render_setup_tag(
        &self,
        project: &Path,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let name = self.setup_key(project, cx)?;
        let hover = cx.theme().colors.element_hover;
        let project = project.to_path_buf();
        Some(
            setup_tag(name, cx)
                .id(ElementId::Name(
                    format!("setup-tag:{}", project.display()).into(),
                ))
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, window, cx| {
                    // The row under the tag would fold the project.
                    cx.stop_propagation();
                    this.open_project_menu(project.clone(), window.mouse_position(), cx);
                }))
                .into_any_element(),
        )
    }

    fn assign_setup(&mut self, project: &Path, key: SetupKey, cx: &mut Context<Self>) {
        let current = Settings::get(cx).pi_setups.clone();
        if setups::of_project(&current, project).map(|setup| setup.name.clone()) == key {
            return;
        }
        self.write_setups(&setups::assign(&current, project, &key), cx);
    }

    /// 侧栏的更多按钮与右键共用此菜单。移除前再次核对项目是否在运行。
    pub(super) fn render_project_menu(
        &self,
        menu: &ProjectMenu,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let current = self.setup_key(&menu.project, cx);
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(
            Settings::get(cx)
                .pi_setups
                .iter()
                .map(|setup| Some(setup.name.clone())),
        );
        let items = keys.into_iter().enumerate().map(|(index, key)| {
            let selected = key == current;
            let project = menu.project.clone();
            h_flex()
                .id(("project-setup", index))
                .h(px(28.))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .child(
                    // Keeps the names in one column.
                    div().w(px(12.)).when(selected, |this| {
                        this.child(Icon::new(IconName::Check).size(IconSize::XSmall))
                    }),
                )
                .child(
                    Label::new(Self::setup_label(&key))
                        .size(LabelSize::Small)
                        .truncate(),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.project_menu = None;
                    this.assign_setup(&project, key.clone(), cx);
                    cx.notify();
                }))
        });
        let entry = self
            .workspaces
            .iter()
            .find(|item| item.path == menu.project);
        let running = entry.is_some_and(|item| item.has_running_chat(cx));
        let can_reload = entry.is_some_and(|item| !item.chats.is_empty())
            && !self.reloading.contains(&menu.project)
            && self.pi_updating.is_none();
        let action = |id: &'static str, icon: IconName, title: String, enabled: bool| {
            h_flex()
                .id(id)
                .h(px(28.))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .when(enabled, |this| {
                    this.cursor_pointer()
                        .hover(|style| style.bg(colors.element_hover))
                })
                .when(!enabled, |this| this.opacity(0.5))
                .child(Icon::new(icon).size(IconSize::XSmall))
                .child(Label::new(title).size(LabelSize::Small).truncate())
        };
        let reload = action(
            "project-reload",
            IconName::Refresh,
            t!("hub-reload-project"),
            can_reload,
        )
        .when(can_reload, |item| {
            item.on_click(cx.listener({
                let project = menu.project.clone();
                move |this, _, window, cx| {
                    this.project_menu = None;
                    this.reload_project_sessions(Some(project.clone()), window, cx);
                    cx.notify();
                }
            }))
        });
        let remove = action(
            "project-remove",
            IconName::Close,
            t!("hub-remove-project"),
            !running,
        )
        .when(running, |item| {
            item.tooltip(Tooltip::text(t!("hub-remove-while-running")))
        })
        .when(!running, |item| {
            item.on_click(cx.listener({
                let project = menu.project.clone();
                move |this, _, window, cx| {
                    this.project_menu = None;
                    this.confirm_remove(project.clone(), window, cx);
                    cx.notify();
                }
            }))
        });
        let divider = || div().my(px(4.)).h(px(1.)).bg(colors.border);
        deferred(
            anchored()
                .position(menu.position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    colors
                        .popup_block(v_flex())
                        .id("project-menu")
                        .w(px(236.))
                        .p(px(4.))
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.project_menu = None;
                            cx.notify();
                        }))
                        .child(reload)
                        .child(divider())
                        .child(
                            div().px(px(8.)).py(px(4.)).child(
                                Label::new(t!("setups-menu-title"))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder),
                            ),
                        )
                        .child(
                            div()
                                .id("project-setup-list")
                                .max_h(px(168.))
                                .overflow_y_scroll()
                                .children(items),
                        )
                        .child(
                            action(
                                "project-setups-manage",
                                IconName::Settings,
                                t!("setups-manage"),
                                true,
                            )
                            .on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.project_menu = None;
                                    this.open_settings_at(Section::Setups, window, cx);
                                },
                            )),
                        )
                        .child(divider())
                        .child(remove),
                ),
        )
        .with_priority(1)
        .into_any_element()
    }

    // The Settings page.

    /// A text field for each editable field of each setup; fields of setups
    /// that are gone are dropped, and the others show what the file says.
    pub(super) fn ensure_setup_fields(&mut self, cx: &mut Context<Self>) {
        let setups = Settings::get(cx).pi_setups.clone();
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let wanted: Vec<String> = setups
            .iter()
            .flat_map(|setup| FIELDS.map(|field| field_key(&setup.name, field)))
            .collect();
        page.setup_fields.retain(|key, _| wanted.contains(key));
        for setup in &setups {
            for field in FIELDS {
                let value = match field {
                    "name" => setup.name.to_string(),
                    "agent_dir" => setup
                        .launch
                        .agent_dir
                        .as_deref()
                        .map(crate::sessions::display_path)
                        .unwrap_or_default(),
                    "tools" => {
                        setups::flag_value(&setup.launch.args, "--tools").unwrap_or_default()
                    }
                    "exclude_tools" => setups::flag_value(&setup.launch.args, "--exclude-tools")
                        .unwrap_or_default(),
                    "append_system_prompt" => {
                        setups::flag_value(&setup.launch.args, "--append-system-prompt")
                            .unwrap_or_default()
                    }
                    _ => setup
                        .launch
                        .executable
                        .as_deref()
                        .map(crate::sessions::display_path)
                        .unwrap_or_default(),
                };
                let placeholder = match field {
                    "name" => t!("setups-field-name"),
                    "agent_dir" => "~/.pi/agent".to_string(),
                    "tools" => "read,bash,edit,write".to_string(),
                    "exclude_tools" => "bash".to_string(),
                    "append_system_prompt" => t!("setups-append-prompt-placeholder"),
                    _ => t!("setups-field-pi-placeholder"),
                };
                let input = page
                    .setup_fields
                    .entry(field_key(&setup.name, field))
                    .or_insert_with(|| cx.new(|cx| TextInput::single_line(placeholder, cx)))
                    .clone();
                input.update(cx, |input, cx| {
                    if input.text() != value {
                        input.set_text(value, cx);
                    }
                });
            }
        }
    }

    /// Saves a field of a setup when it is confirmed or loses focus. A name
    /// that is empty or taken goes back to what it was.
    fn commit_setup_field(
        &mut self,
        setup: &SharedString,
        field: &'static str,
        cx: &mut Context<Self>,
    ) {
        let Some(input) = self
            .settings_page
            .as_ref()
            .and_then(|page| page.setup_fields.get(&field_key(setup, field)))
            .cloned()
        else {
            return;
        };
        let text = input.read(cx).text().trim().to_string();
        let mut setups = Settings::get(cx).pi_setups.clone();
        let taken = setups
            .iter()
            .any(|other| other.name != *setup && other.name.eq_ignore_ascii_case(&text));
        let Some(edited) = setups.iter_mut().find(|other| other.name == *setup) else {
            return;
        };
        let before = edited.clone();
        let path = (!text.is_empty()).then(|| setups::expand(&text));
        match field {
            "name" if text.is_empty() || taken => {}
            "name" => edited.name = text.into(),
            "agent_dir" => edited.launch.agent_dir = path,
            "tools" => setups::set_flag_value(&mut edited.launch.args, "--tools", Some(&text)),
            "exclude_tools" => {
                setups::set_flag_value(&mut edited.launch.args, "--exclude-tools", Some(&text))
            }
            "append_system_prompt" => setups::set_flag_value(
                &mut edited.launch.args,
                "--append-system-prompt",
                Some(&text),
            ),
            _ => edited.launch.executable = path,
        }
        if *edited == before {
            // Nothing to save: show the saved value again.
            self.ensure_setup_fields(cx);
            return;
        }
        if self.providers_setup.as_ref() == Some(setup) {
            self.providers_setup = Some(edited.name.clone());
        }
        self.write_setups(&setups, cx);
    }

    fn toggle_setup_flag(
        &mut self,
        setup: &SharedString,
        flag: &'static str,
        cx: &mut Context<Self>,
    ) {
        let mut setups = Settings::get(cx).pi_setups.clone();
        let Some(edited) = setups.iter_mut().find(|other| other.name == *setup) else {
            return;
        };
        let next = !setups::has_flag(&edited.launch.args, flag);
        setups::set_flag(&mut edited.launch.args, flag, next);
        self.write_setups(&setups, cx);
    }

    fn add_setup(&mut self, cx: &mut Context<Self>) {
        let mut setups = Settings::get(cx).pi_setups.clone();
        // "Setup 2" with its own folder `~/.pi/setup-2`: a separate set of
        // accounts is what a setup is mostly for.
        let number = (1..)
            .find(|number| {
                let name = t!("setups-new-name", number = *number);
                !setups
                    .iter()
                    .any(|setup| setup.name.eq_ignore_ascii_case(&name))
            })
            .unwrap_or(1);
        let mut setup = PiSetup {
            name: t!("setups-new-name", number = number).into(),
            ..PiSetup::default()
        };
        setup.launch.agent_dir = Some(setups::expand(&format!("~/.pi/setup-{number}")));
        setups.push(setup);
        self.write_setups(&setups, cx);
    }

    fn remove_setup(&mut self, name: &SharedString, cx: &mut Context<Self>) {
        let mut setups = Settings::get(cx).pi_setups.clone();
        setups.retain(|setup| setup.name != *name);
        self.write_setups(&setups, cx);
    }

    /// Which setup the Model providers section is about.
    pub(super) fn show_providers_of(&mut self, key: SetupKey, cx: &mut Context<Self>) {
        if self.providers_setup == key {
            return;
        }
        self.providers_setup = key;
        self.providers = None;
        self.ensure_providers(cx);
        self.load_custom_models(cx);
        cx.notify();
    }

    /// The setups section of the Settings page.
    pub(super) fn render_setups(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let settings = Settings::get(cx);
        let setups = settings.pi_setups.clone();
        let problems = settings.pi_setup_problems.clone();
        let mut rows: Vec<AnyElement> = Vec::new();
        rows.push(
            div()
                .pb(px(10.))
                .child(
                    Label::new(t!("setups-about"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .into_any_element(),
        );

        // The default setup is always there and has nothing to edit.
        let status = |key: &SetupKey, projects: usize| -> (String, Color) {
            let count = t!("setups-projects", count = projects);
            match self.installation_of(key) {
                InstallationState::Checking => (t!("setup-checking-pi"), Color::Muted),
                InstallationState::Ready(installation) => (
                    format!("pi {} · {count}", installation.version),
                    Color::Muted,
                ),
                InstallationState::Failed(error) => (error.to_string(), Color::Warning),
            }
        };
        let default_projects = self.projects_on(&None, cx).len();
        let (text, color) = status(&None, default_projects);
        rows.push(
            h_flex()
                .py(px(10.))
                .gap(px(12.))
                .border_b_1()
                .border_color(colors.border_variant)
                .child(Label::new(t!("setups-default")))
                .child(Label::new(text).size(LabelSize::Small).color(color))
                .into_any_element(),
        );

        let Some(page) = &self.settings_page else {
            return rows;
        };
        for (index, setup) in setups.iter().enumerate() {
            let key = Some(setup.name.clone());
            let (text, color) = status(&key, setup.projects.len());
            // A field `width` wide, or as wide as there is room for.
            let field = |name: &'static str, width: Option<f32>, cx: &mut Context<Self>| {
                let setup_name = setup.name.clone();
                let input = page
                    .setup_fields
                    .get(&field_key(&setup.name, name))
                    .cloned();
                div()
                    .map(|this| match width {
                        Some(width) => this.w(px(width)),
                        None => this.w_full(),
                    })
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.editor_background)
                    .key_context(SETTINGS_FIELD_CONTEXT)
                    .on_action(cx.listener({
                        let setup_name = setup_name.clone();
                        move |this, _: &crate::chat::Submit, _, cx| {
                            this.commit_setup_field(&setup_name, name, cx)
                        }
                    }))
                    .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                        this.commit_setup_field(&setup_name, name, cx)
                    }))
                    .children(input)
            };
            let labeled = |label: String, control: gpui::Div| {
                v_flex()
                    .gap(px(3.))
                    .child(
                        Label::new(label)
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .child(control)
            };
            let extras =
                (!setup.launch.env.is_empty() || !setup.launch.args.is_empty()).then(|| {
                    t!(
                        "setups-extras",
                        variables = setup.launch.env.len(),
                        arguments = setup.launch.args.len()
                    )
                });
            rows.push(
                v_flex()
                    .py(px(12.))
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(colors.border_variant)
                    .child(
                        h_flex()
                            .items_end()
                            .gap(px(8.))
                            .child(labeled(
                                t!("setups-field-name"),
                                field("name", Some(140.), cx),
                            ))
                            .child(
                                labeled(t!("setups-field-agent-dir"), field("agent_dir", None, cx))
                                    .flex_1(),
                            )
                            .child(
                                IconButton::new(("remove-setup", index), IconName::Trash)
                                    .icon_size(IconSize::XSmall)
                                    .tooltip(Tooltip::text(t!("setups-remove")))
                                    .on_click(cx.listener({
                                        let name = setup.name.clone();
                                        move |this, _, _, cx| this.remove_setup(&name, cx)
                                    })),
                            ),
                    )
                    .child(labeled(
                        t!("setups-field-pi"),
                        field("executable", None, cx),
                    ))
                    .child(h_flex().flex_wrap().gap(px(4.)).children(
                        setups::BOOL_FLAGS.iter().enumerate().map(|(f_idx, &flag)| {
                            let active = setups::has_flag(&setup.launch.args, flag);
                            let setup_name = setup.name.clone();
                            Button::new(("setup-flag", index * 10 + f_idx), flag)
                                .size(ButtonSize::Compact)
                                .style(if active {
                                    ButtonStyle::Filled
                                } else {
                                    ButtonStyle::Subtle
                                })
                                .toggle_state(active)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_setup_flag(&setup_name, flag, cx);
                                }))
                        }),
                    ))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(
                                labeled(t!("setups-field-tools"), field("tools", None, cx))
                                    .flex_1(),
                            )
                            .child(
                                labeled(
                                    t!("setups-field-exclude-tools"),
                                    field("exclude_tools", None, cx),
                                )
                                .flex_1(),
                            ),
                    )
                    .child(labeled(
                        t!("setups-field-append-prompt"),
                        field("append_system_prompt", None, cx),
                    ))
                    .child(
                        h_flex()
                            .gap(px(12.))
                            .child(Label::new(text).size(LabelSize::Small).color(color))
                            .children(extras.map(|extras| {
                                Label::new(extras)
                                    .size(LabelSize::Small)
                                    .color(Color::Placeholder)
                            })),
                    )
                    .into_any_element(),
            );
        }
        rows.push(
            h_flex()
                .pt(px(12.))
                .child(
                    Button::new("new-setup", t!("setups-new"))
                        .icon(IconName::Plus)
                        .on_click(cx.listener(|this, _, _, cx| this.add_setup(cx))),
                )
                .into_any_element(),
        );
        if !problems.is_empty() {
            rows.push(
                v_flex()
                    .mt(px(8.))
                    .gap(px(4.))
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(6.))
                    .bg(colors.warning_background)
                    .children(problems.into_iter().map(|problem| {
                        h_flex()
                            .gap(px(8.))
                            .child(
                                Icon::new(IconName::Warning)
                                    .size(IconSize::XSmall)
                                    .color(Color::Warning),
                            )
                            .child(Label::new(problem).size(LabelSize::Small))
                    }))
                    .into_any_element(),
            );
        }
        rows
    }

    /// Above the providers: which setup's accounts they are, when there is
    /// more than the default one.
    pub(super) fn render_providers_setup(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = cx.theme().colors.clone();
        let setups = Settings::get(cx).pi_setups.clone();
        if setups.is_empty() {
            return None;
        }
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(setups.iter().map(|setup| Some(setup.name.clone())));
        Some(
            h_flex()
                .pb(px(10.))
                .gap(px(10.))
                .child(
                    Label::new(t!("setups-providers-of"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .p(px(2.))
                        .gap(px(2.))
                        .rounded(px(7.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .bg(colors.element_background)
                        .children(keys.into_iter().enumerate().map(|(index, key)| {
                            let selected = key == self.providers_setup;
                            div()
                                .id(("providers-setup", index))
                                .h(px(24.))
                                .px(px(10.))
                                .flex()
                                .items_center()
                                .rounded(px(5.))
                                .border_1()
                                .cursor_pointer()
                                .when(selected, |this| {
                                    this.bg(colors.elevated_surface_background)
                                        .border_color(colors.border)
                                })
                                .when(!selected, |this| {
                                    this.border_color(gpui::transparent_black())
                                        .hover(|style| style.bg(colors.ghost_element_hover))
                                })
                                .child(
                                    Label::new(Self::setup_label(&key))
                                        .size(LabelSize::Small)
                                        .color(if selected {
                                            Color::Default
                                        } else {
                                            Color::Muted
                                        }),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_providers_of(key.clone(), cx)
                                }))
                        })),
                )
                .into_any_element(),
        )
    }
}
