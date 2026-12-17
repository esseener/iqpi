//! [INPUT]: 工具名、参数 JSON、结果详情、会话链接与主题色。
//! [OUTPUT]: 缓存工具参数解析，将工具调用分类为子智能体、文件修改、命令、MCP 等并绘制卡片。
//! [POS]: transcript 的 Tool 行唯一入口。子智能体卡片带状态色条，文件修改卡片带行内增删预览。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use crate::ui::toast;

const MAX_DIFF_LINES: usize = 36;
const MAX_SIDE_LINES: usize = 200;
const MAX_SUBAGENT_CHARS: usize = 8_000;

const EDIT_NAMES: &[&str] = &[
    "edit",
    "write",
    "patch",
    "apply_patch",
    "replace",
    "multi_edit",
    "str_replace",
    "str_replace_editor",
    "create_file",
    "write_file",
    "edit_file",
];
const COMMAND_NAMES: &[&str] = &[
    "bash",
    "bash (manual)",
    "shell",
    "run_command",
    "exec",
    "powershell",
    "cmd",
    "terminal",
];
const READ_NAMES: &[&str] = &["read", "ls", "view_file", "read_file", "cat", "list_dir"];
const SEARCH_NAMES: &[&str] = &[
    "grep",
    "find",
    "glob",
    "search",
    "web_search",
    "search_web",
    "rg",
    "ripgrep",
];
const WEB_NAMES: &[&str] = &[
    "fetch",
    "web_fetch",
    "browser",
    "curl",
    "http",
    "open_url",
    "fetch_url",
];
const ROLE_KEYS: &[&str] = &[
    "role",
    "agent",
    "agent_name",
    "agentName",
    "subagent_type",
    "persona",
    "name",
];
const BRIEF_KEYS: &[&str] = &[
    "prompt",
    "task",
    "description",
    "instruction",
    "message",
    "goal",
];
const PATH_KEYS: &[&str] = &["path", "file_path", "filePath", "file", "filename"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DiffKind {
    Add,
    Del,
    Ctx,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DiffLine {
    pub kind: DiffKind,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ToolKind {
    Subagent {
        role: String,
        model: Option<String>,
        brief: Option<String>,
        tokens: Option<u64>,
    },
    FileEdit {
        path: Option<String>,
        diff: Vec<DiffLine>,
        omitted: usize,
    },
    Command {
        command: String,
    },
    Mcp {
        server: String,
        method: String,
    },
    FileRead {
        path: Option<String>,
    },
    Search,
    Web,
    Generic,
}

fn mcp_parts(name: &str) -> Option<(String, String)> {
    let name = name.trim();
    let (server, method) = if let Some(rest) = name.strip_prefix("mcp__") {
        rest.split_once("__")?
    } else if let Some(rest) = name.strip_prefix("mcp_") {
        rest.split_once('_')?
    } else {
        return None;
    };
    (!server.is_empty() && !method.is_empty()).then(|| (server.to_string(), method.to_string()))
}

fn subagent_name(lower: &str) -> bool {
    matches!(
        lower,
        "task" | "agent" | "worker" | "subagent" | "delegate" | "dispatch_agent" | "spawn_agent"
    ) || [
        "subagent",
        "sub_agent",
        "sub-agent",
        "delegate",
        "swarm",
        "spawn_agent",
    ]
    .iter()
    .any(|key| lower.contains(key))
}

fn known_category(lower: &str) -> bool {
    [
        EDIT_NAMES,
        COMMAND_NAMES,
        READ_NAMES,
        SEARCH_NAMES,
        WEB_NAMES,
    ]
    .iter()
    .any(|names| names.contains(&lower))
}

fn parse_args(log: &ToolLog) -> Value {
    if log.arguments.is_empty() || log.arguments.len() > 200_000 {
        return Value::Null;
    }
    serde_json::from_str(&log.arguments).unwrap_or(Value::Null)
}

fn first_str<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| value[*key].as_str().filter(|text| !text.trim().is_empty()))
}

/// 链接到其他会话、名称属于委托类，或参数形如“任务简述 + 角色/模型”的调用都算子智能体。
pub(super) fn is_subagent_tool(name: &str, log: &ToolLog, links: &[LinkSpec]) -> bool {
    if !links.is_empty() {
        return true;
    }
    if mcp_parts(name).is_some() {
        return false;
    }
    let lower = name.trim().to_ascii_lowercase();
    if subagent_name(&lower) {
        return true;
    }
    if known_category(&lower) || log.arguments.len() > 20_000 {
        return false;
    }
    if !log.arguments.contains("\"prompt\"") && !log.arguments.contains("\"task\"") {
        return false;
    }
    let args = parse_args(log);
    first_str(&args, BRIEF_KEYS).is_some()
        && (first_str(&args, &ROLE_KEYS[..6]).is_some() || args["model"].is_string())
}

fn total_tokens(log: &ToolLog) -> Option<u64> {
    let details: Value = serde_json::from_str(&log.details).ok()?;
    [
        "/usage/totalTokens",
        "/usage/total_tokens",
        "/totalTokens",
        "/details/usage/totalTokens",
        "/details/totalTokens",
    ]
    .iter()
    .find_map(|pointer| details.pointer(pointer).and_then(Value::as_u64))
}

fn push_replace(diff: &mut Vec<DiffLine>, old: &str, new: &str) {
    diff.extend(old.lines().take(MAX_SIDE_LINES).map(|line| DiffLine {
        kind: DiffKind::Del,
        text: line.to_string(),
    }));
    diff.extend(new.lines().take(MAX_SIDE_LINES).map(|line| DiffLine {
        kind: DiffKind::Add,
        text: line.to_string(),
    }));
}

fn parse_unified(text: &str) -> Vec<DiffLine> {
    text.lines()
        .filter(|line| {
            !(line.starts_with("+++")
                || line.starts_with("---")
                || line.starts_with("@@")
                || line.starts_with("diff ")
                || line.starts_with("index "))
        })
        .filter_map(|line| {
            let mut chars = line.chars();
            let kind = match chars.next()? {
                '+' => DiffKind::Add,
                '-' => DiffKind::Del,
                ' ' => DiffKind::Ctx,
                _ => return None,
            };
            Some(DiffLine {
                kind,
                text: chars.as_str().to_string(),
            })
        })
        .collect()
}

fn file_edit(args: &Value, log: &ToolLog) -> ToolKind {
    let path = first_str(args, PATH_KEYS).map(str::to_owned);
    let mut diff = Vec::new();
    if let Ok(details) = serde_json::from_str::<Value>(&log.details)
        && let Some(unified) = details["diff"]
            .as_str()
            .or_else(|| details["details"]["diff"].as_str())
    {
        diff = parse_unified(unified);
    }
    if diff.is_empty() {
        const OLD: &[&str] = &["oldText", "old_string", "oldStr", "old_str", "Target"];
        const NEW: &[&str] = &["newText", "new_string", "newStr", "new_str", "Replacement"];
        if let Some(edits) = args["edits"].as_array() {
            for edit in edits {
                let old = first_str(edit, OLD).unwrap_or_default();
                let new = first_str(edit, NEW).unwrap_or_default();
                push_replace(&mut diff, old, new);
            }
        } else if first_str(args, OLD).is_some() || first_str(args, NEW).is_some() {
            push_replace(
                &mut diff,
                first_str(args, OLD).unwrap_or_default(),
                first_str(args, NEW).unwrap_or_default(),
            );
        }
    }
    if diff.is_empty()
        && let Some(content) = first_str(args, &["content", "file_text", "text"])
    {
        diff.extend(content.lines().take(MAX_SIDE_LINES).map(|line| DiffLine {
            kind: DiffKind::Add,
            text: line.to_string(),
        }));
    }
    let omitted = diff.len().saturating_sub(MAX_DIFF_LINES);
    diff.truncate(MAX_DIFF_LINES);
    ToolKind::FileEdit {
        path,
        diff,
        omitted,
    }
}

const MAX_TOOL_CLASSIFY_CACHE: usize = 256;

struct ToolClassifyCache {
    map: HashMap<u64, ToolKind>,
    order: std::collections::VecDeque<u64>,
}

impl ToolClassifyCache {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            order: std::collections::VecDeque::new(),
        }
    }

    fn key(name: &str, detail: &str, log: &ToolLog, links: &[LinkSpec]) -> u64 {
        use std::hash::{Hash as _, Hasher as _};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        name.hash(&mut h);
        detail.hash(&mut h);
        log.arguments.hash(&mut h);
        log.details.hash(&mut h);
        log.cancelled.hash(&mut h);
        log.exit_code.hash(&mut h);
        links.is_empty().hash(&mut h);
        h.finish()
    }
}

thread_local! {
    static CLASSIFY_CACHE: std::cell::RefCell<ToolClassifyCache> =
        std::cell::RefCell::new(ToolClassifyCache::new());
}

pub(super) fn classify_tool(
    name: &str,
    detail: &str,
    log: &ToolLog,
    links: &[LinkSpec],
) -> ToolKind {
    let cache_key = ToolClassifyCache::key(name, detail, log, links);
    if let Some(cached) = CLASSIFY_CACHE.with(|c| c.borrow().map.get(&cache_key).cloned()) {
        return cached;
    }
    let kind = classify_tool_uncached(name, detail, log, links);
    CLASSIFY_CACHE.with(|c| {
        let mut cache = c.borrow_mut();
        if cache.map.len() >= MAX_TOOL_CLASSIFY_CACHE
            && let Some(oldest) = cache.order.pop_front()
        {
            cache.map.remove(&oldest);
        }
        cache.order.push_back(cache_key);
        cache.map.insert(cache_key, kind.clone());
    });
    kind
}

fn classify_tool_uncached(name: &str, detail: &str, log: &ToolLog, links: &[LinkSpec]) -> ToolKind {
    let lower = name.trim().to_ascii_lowercase();
    let args = parse_args(log);
    if is_subagent_tool(name, log, links) {
        return ToolKind::Subagent {
            role: first_str(&args, ROLE_KEYS).unwrap_or(name).to_string(),
            model: args["model"]
                .as_str()
                .filter(|model| !model.trim().is_empty())
                .map(str::to_string),
            brief: first_str(&args, BRIEF_KEYS).map(|text| sessions::one_line(text, 220)),
            tokens: total_tokens(log),
        };
    }
    if let Some((server, method)) = mcp_parts(name) {
        return ToolKind::Mcp { server, method };
    }
    let lower = lower.as_str();
    if EDIT_NAMES.contains(&lower) {
        return file_edit(&args, log);
    }
    if COMMAND_NAMES.contains(&lower) {
        return ToolKind::Command {
            command: first_str(&args, &["command", "cmd", "script"])
                .unwrap_or(detail)
                .to_string(),
        };
    }
    if READ_NAMES.contains(&lower) {
        return ToolKind::FileRead {
            path: first_str(&args, PATH_KEYS).map(str::to_owned),
        };
    }
    if SEARCH_NAMES.contains(&lower) {
        return ToolKind::Search;
    }
    if WEB_NAMES.contains(&lower) {
        return ToolKind::Web;
    }
    ToolKind::Generic
}

fn kind_icon(kind: &ToolKind, name: &str) -> IconName {
    match name {
        "ask_user_question" => return IconName::Message,
        "request_secret" => return IconName::EyeOff,
        _ => {}
    }
    match kind {
        ToolKind::Subagent { .. } => IconName::Sparkle,
        ToolKind::FileEdit { .. } => IconName::Diff,
        ToolKind::Command { .. } => IconName::Terminal,
        ToolKind::FileRead { .. } => IconName::File,
        ToolKind::Search => IconName::Search,
        ToolKind::Web => IconName::Eye,
        ToolKind::Mcp { .. } | ToolKind::Generic => IconName::Tool,
    }
}

fn pill(text: impl Into<SharedString>, color: Color, colors: &crate::ui::ThemeColors) -> gpui::Div {
    h_flex()
        .flex_none()
        .h(px(18.))
        .px(px(6.))
        .rounded(px(9.))
        .border_1()
        .border_color(colors.border_variant)
        .bg(colors.element_background)
        .child(Label::new(text.into()).size(LabelSize::XSmall).color(color))
}

fn status_icon(status: ToolStatus) -> AnyElement {
    match status {
        ToolStatus::Running => Spinner::new()
            .size(IconSize::XSmall)
            .color(Color::Accent)
            .into_any_element(),
        ToolStatus::Done => Icon::new(IconName::Check)
            .size(IconSize::XSmall)
            .color(Color::Success)
            .into_any_element(),
        ToolStatus::Failed => Icon::new(IconName::Close)
            .size(IconSize::XSmall)
            .color(Color::Error)
            .into_any_element(),
    }
}

fn copy_button(id: impl Into<ElementId>, label: String, text: String) -> Button {
    Button::new(id, label)
        .icon(IconName::Copy)
        .size(ButtonSize::Compact)
        .style(ButtonStyle::Subtle)
        .on_click(move |_, _, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
            toast::success(t!("tool-copied"), cx);
            cx.stop_propagation();
        })
}

impl ChatView {
    fn render_diff(
        &self,
        diff: &[DiffLine],
        omitted: usize,
        colors: &crate::ui::ThemeColors,
    ) -> AnyElement {
        v_flex()
            .rounded(px(4.))
            .border_1()
            .border_color(colors.border_variant)
            .overflow_hidden()
            .children(diff.iter().map(|line| {
                let (sign, background, color) = match line.kind {
                    DiffKind::Add => ("+", Some(colors.success_background), Color::Success),
                    DiffKind::Del => ("-", Some(colors.error_background), Color::Error),
                    DiffKind::Ctx => (" ", None, Color::Muted),
                };
                h_flex()
                    .gap(px(6.))
                    .px(px(6.))
                    .when_some(background, |row, bg| row.bg(bg))
                    .child(
                        Label::new(sign)
                            .size(LabelSize::XSmall)
                            .color(color)
                            .monospace(),
                    )
                    .child(
                        div().flex_1().min_w(px(0.)).child(
                            Label::new(line.text.clone())
                                .size(LabelSize::XSmall)
                                .color(color)
                                .monospace()
                                .truncate(),
                        ),
                    )
            }))
            .when(omitted > 0, |block| {
                block.child(
                    div().px(px(6.)).py(px(2.)).child(
                        Label::new(t!("tool-diff-omitted", count = omitted))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    ),
                )
            })
            .into_any_element()
    }

    pub(super) fn render_tool_row(
        &self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(Row::Tool {
            name,
            detail,
            status,
            output,
            images,
            expanded,
            view,
            log,
            links,
            ..
        }) = self.rows.get(index)
        else {
            return div().into_any_element();
        };
        let colors = cx.theme().colors.clone();
        let kind = classify_tool(name, detail, log, links);
        let default_open = self.details_open(index, cx);
        let running = *status == ToolStatus::Running;
        let session_links = self.render_session_links(index, links, cx);
        let plugin_view = view
            .as_ref()
            .map(|call_id| self.render_plugin_view(call_id, name, cx));
        let plugin_prompt = self.render_plugin_prompt(index, window, cx);
        let subagent = matches!(kind, ToolKind::Subagent { .. });
        let diff_present = matches!(&kind, ToolKind::FileEdit { diff, .. } if !diff.is_empty());
        let has_details = !output.is_empty()
            || !images.is_empty()
            || log.has_fields()
            || diff_present
            || (subagent && !log.text.is_empty());
        let open = expanded.unwrap_or(default_open) && has_details;
        let timing = match (running, log.started, log.duration_ms) {
            (true, Some(started), _) => Some(format!("{} s", started.elapsed().as_secs())),
            (false, _, Some(ms)) => Some(format_duration(ms)),
            _ => None,
        };
        let log_button = (log.has_output() || log.has_fields()).then(|| {
            IconButton::new(("tool-log", index), IconName::Terminal)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::text(if running {
                    t!("chat-live-log")
                } else {
                    t!("chat-full-log")
                }))
                .on_click(cx.listener(move |this, _, window, cx| this.open_log(index, window, cx)))
        });

        // 标题区：按类别给出名称、徽章与可点路径。
        let mut title: Vec<AnyElement> = Vec::new();
        let mut detail_text: Option<String> = Some(attachments::display_text(detail));
        let mut path_chip: Option<String> = None;
        let mut command_copy: Option<String> = None;
        match &kind {
            ToolKind::Subagent {
                role,
                model,
                tokens,
                ..
            } => {
                detail_text = None;
                title.push(pill(role.clone(), Color::Brand, &colors).into_any_element());
                if let Some(model) = model {
                    title.push(pill(model.clone(), Color::Muted, &colors).into_any_element());
                }
                if let Some(tokens) = tokens {
                    title.push(
                        pill(
                            t!("tool-tokens", tokens = format_tokens(*tokens)),
                            Color::Muted,
                            &colors,
                        )
                        .into_any_element(),
                    );
                }
            }
            ToolKind::Mcp { server, method } => {
                title.push(
                    Label::new(method.clone())
                        .size(LabelSize::Small)
                        .weight(FontWeight::MEDIUM)
                        .truncate()
                        .into_any_element(),
                );
                title.push(
                    pill(format!("MCP · {server}"), Color::Accent, &colors).into_any_element(),
                );
            }
            other => {
                title.push(
                    div()
                        .min_w(px(0.))
                        .max_w(gpui::relative(0.4))
                        .child(
                            Label::new(name.clone())
                                .size(LabelSize::Small)
                                .weight(FontWeight::MEDIUM)
                                .truncate(),
                        )
                        .into_any_element(),
                );
                match other {
                    ToolKind::FileEdit { path, .. } | ToolKind::FileRead { path } => {
                        if path.is_some() {
                            detail_text = None;
                            path_chip = path.clone();
                        }
                    }
                    ToolKind::Command { command } => {
                        detail_text = Some(sessions::one_line(command, 200));
                        command_copy = Some(command.clone());
                        match (running, log.cancelled, log.exit_code) {
                            (false, true, _) => title.push(
                                pill(t!("log-cancelled"), Color::Warning, &colors)
                                    .into_any_element(),
                            ),
                            (false, false, Some(code)) => title.push(
                                pill(
                                    format!("exit {code}"),
                                    if code == 0 {
                                        Color::Success
                                    } else {
                                        Color::Error
                                    },
                                    &colors,
                                )
                                .into_any_element(),
                            ),
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }

        let workspace = self.workspace.clone();
        let path_element = path_chip.map(|path| {
            let short = Path::new(&path)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.clone());
            let target = {
                let raw = PathBuf::from(&path);
                if raw.is_absolute() {
                    raw
                } else {
                    workspace.join(raw)
                }
            };
            div()
                .id(("tool-path", index))
                .flex_none()
                .max_w(gpui::relative(0.5))
                .cursor_pointer()
                .tooltip(Tooltip::text(path.clone()))
                .on_click(move |_, _, cx| {
                    if target.exists() {
                        crate::platform::reveal_in_file_manager(&target);
                    } else {
                        toast::error(
                            t!(
                                "toast-link-not-found",
                                target = target.display().to_string()
                            ),
                            cx,
                        );
                    }
                    cx.stop_propagation();
                })
                .child(
                    Label::new(short)
                        .size(LabelSize::Small)
                        .color(Color::Accent)
                        .truncate(),
                )
        });

        let header = h_flex()
            .gap(px(6.))
            .h(px(28.))
            .pl(px(8.))
            .pr(px(4.))
            .when(!colors.is_wallpaper_mode(), |header| {
                header.bg(colors.panel_background)
            })
            .child(status_icon(*status))
            .child(
                Icon::new(kind_icon(&kind, name))
                    .size(IconSize::XSmall)
                    .color(if subagent { Color::Brand } else { Color::Muted }),
            )
            .children(title)
            .children(path_element)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .when_some(detail_text, |slot, text| {
                        slot.child(
                            Label::new(text)
                                .size(LabelSize::Small)
                                .color(Color::Muted)
                                .monospace()
                                .truncate(),
                        )
                    }),
            )
            .when_some(timing, |header, timing| {
                header.child(
                    Label::new(timing)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
            })
            .when_some(command_copy, |header, command| {
                header.child(
                    IconButton::new(("tool-copy-command", index), IconName::Copy)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("tool-copy-command")))
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(command.clone()));
                            toast::success(t!("tool-copied"), cx);
                            cx.stop_propagation();
                        }),
                )
            })
            .children(log_button)
            .when(has_details, |header| {
                header.child(disclosure_button(
                    ("tool-disclosure", index),
                    open,
                    Disclosed::Output,
                    cx.listener(move |this, _, _, cx| this.toggle_tool(index, cx)),
                ))
            });

        let brief = match &kind {
            ToolKind::Subagent { brief, .. } => brief.clone(),
            _ => None,
        };

        let mut body = v_flex()
            .px(px(8.))
            .py(px(6.))
            .border_t_1()
            .border_color(colors.border_variant)
            .gap(px(6.));
        if open {
            if let ToolKind::FileEdit { diff, omitted, .. } = &kind
                && !diff.is_empty()
            {
                body = body.child(self.render_diff(diff, *omitted, &colors));
            }
            if subagent {
                let full: &str = if log.text.is_empty() {
                    output.as_str()
                } else {
                    &log.text
                };
                if !full.trim().is_empty() {
                    let clipped: String = full.chars().take(MAX_SUBAGENT_CHARS).collect();
                    let nodes = markdown::parse(&clipped);
                    body = body
                        .child(markdown::render(
                            &format!("{index}:subagent"),
                            &nodes,
                            &self.selection,
                            window,
                            cx,
                        ))
                        .child(copy_button(
                            ("tool-copy-result", index),
                            t!("tool-copy-result"),
                            full.to_string(),
                        ));
                }
            } else if !output.is_empty() {
                body = body
                    .child(
                        SelectableText::new(
                            SharedString::from(format!("{index}:output")),
                            SharedString::from(output.clone()),
                            &self.selection,
                        )
                        .size(LabelSize::XSmall)
                        .color(Color::Muted)
                        .monospace(),
                    )
                    .child(copy_button(
                        ("tool-copy-output", index),
                        t!("tool-copy-output"),
                        if log.text.is_empty() {
                            output.clone()
                        } else {
                            log.text.to_string()
                        },
                    ));
            }
            if log.has_fields() {
                body = body.child(self.tool_fields(index, log, cx));
            }
            if !images.is_empty() {
                body = body.child(div().pt(px(6.)).child(thumbnails(index, images, &colors)));
            }
        }

        let accent = match status {
            ToolStatus::Running => colors.border_focused,
            ToolStatus::Done => colors.success,
            ToolStatus::Failed => colors.error,
        };
        let card = v_flex()
            .min_w(px(0.))
            .when(subagent, |card| card.border_l_4().border_color(accent))
            .child(header)
            .when_some(brief, |card, brief| {
                card.child(
                    div().px(px(10.)).pb(px(6.)).child(
                        Label::new(brief)
                            .size(LabelSize::Small)
                            .color(Color::Muted)
                            .truncate(),
                    ),
                )
            })
            .when(open, |card| card.child(body))
            .children(session_links)
            .children(plugin_prompt)
            .children(plugin_view);

        div()
            .rounded(px(6.))
            .border_1()
            .border_color(colors.border_variant)
            .map(|outer| colors.wallpaper_block(outer))
            .min_w(px(0.))
            .overflow_hidden()
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log_with(args: Value) -> ToolLog {
        ToolLog::replay(&args)
    }

    #[test]
    fn subagent_is_recognized_by_name_links_and_brief_arguments() {
        let log = log_with(json!({"prompt": "审查登录流程", "role": "reviewer", "model": "x-1"}));
        assert!(is_subagent_tool("subagent", &log, &[]));
        assert!(is_subagent_tool("custom_tool", &log, &[]));
        let link = LinkSpec {
            file: PathBuf::from("a.jsonl"),
            label: None,
        };
        assert!(is_subagent_tool("anything", &ToolLog::default(), &[link]));
        assert!(!is_subagent_tool("bash", &log, &[]));
        assert!(!is_subagent_tool(
            "mcp__srv__task",
            &ToolLog::default(),
            &[]
        ));
        match classify_tool("subagent", "", &log, &[]) {
            ToolKind::Subagent {
                role, model, brief, ..
            } => {
                assert_eq!(role, "reviewer");
                assert_eq!(model.as_deref(), Some("x-1"));
                assert_eq!(brief.as_deref(), Some("审查登录流程"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn mcp_names_split_into_server_and_method() {
        let log = ToolLog::default();
        assert_eq!(
            classify_tool("mcp__github__list_issues", "", &log, &[]),
            ToolKind::Mcp {
                server: "github".into(),
                method: "list_issues".into()
            }
        );
        assert_eq!(
            classify_tool("mcp_fs_read", "", &log, &[]),
            ToolKind::Mcp {
                server: "fs".into(),
                method: "read".into()
            }
        );
        assert_eq!(classify_tool("mcp__only", "", &log, &[]), ToolKind::Generic);
    }

    #[test]
    fn edit_arguments_become_a_capped_inline_diff() {
        let log = log_with(json!({"path": "src/a.rs", "oldText": "a\nb", "newText": "c"}));
        match classify_tool("edit", "", &log, &[]) {
            ToolKind::FileEdit {
                path,
                diff,
                omitted,
            } => {
                assert_eq!(path.as_deref(), Some("src/a.rs"));
                assert_eq!(omitted, 0);
                let kinds: Vec<_> = diff.iter().map(|line| line.kind).collect();
                assert_eq!(kinds, [DiffKind::Del, DiffKind::Del, DiffKind::Add]);
            }
            other => panic!("unexpected {other:?}"),
        }
        let long = "x\n".repeat(80);
        let log = log_with(json!({"path": "n.txt", "content": long}));
        match classify_tool("write", "", &log, &[]) {
            ToolKind::FileEdit { diff, omitted, .. } => {
                assert_eq!(diff.len(), MAX_DIFF_LINES);
                assert_eq!(omitted, 80 - MAX_DIFF_LINES);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn unified_diffs_skip_headers_and_commands_keep_their_text() {
        let lines = parse_unified("--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n same");
        let kinds: Vec<_> = lines.iter().map(|line| line.kind).collect();
        assert_eq!(kinds, [DiffKind::Del, DiffKind::Add, DiffKind::Ctx]);
        let log = log_with(json!({"command": "cargo test"}));
        assert_eq!(
            classify_tool("bash", "", &log, &[]),
            ToolKind::Command {
                command: "cargo test".into()
            }
        );
    }
}
