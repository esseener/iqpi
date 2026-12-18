//! [INPUT]: 工具行输出、参数、附加数据、Pi 临时日志与扩展状态。
//! [OUTPUT]: 按页隔离选区键并分页查看复制工具记录，规范化 Windows 临时日志路径，实时查看扩展文本与微信专用标签直连诊断。
//! [POS]: 预览行与弹层共用原始记录。切页时取消旧读取，防止回执覆盖其他页。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::relative;

use super::*;

pub(super) const LOG_CONTEXT: &str = "ToolLog";
const MAX_FILE_BYTES: u64 = tool_trace::MAX_LOG_BYTES as u64;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Output,
    Arguments,
    Details,
}

impl Page {
    fn label(self) -> String {
        match self {
            Self::Output => t!("log-output"),
            Self::Arguments => t!("log-arguments"),
            Self::Details => t!("log-details"),
        }
    }

    fn available(self, log: &ToolLog) -> bool {
        match self {
            Self::Output => log.has_output(),
            Self::Arguments => !log.arguments.is_empty(),
            Self::Details => !log.details.is_empty(),
        }
    }
}

pub(super) struct LogViewer {
    /// 扩展面板没有历史行。插入历史消息时只修正工具行号。
    pub row: Option<usize>,
    page: Page,
    lines: Vec<SharedString>,
    /// The row text the lines were split from; `None` once they come from
    /// the log file.
    source: Option<Arc<str>>,
    /// The whole text shown, for copying.
    text: Arc<str>,
    loading: bool,
    /// The file held more than the viewer reads.
    cut_bytes: u64,
    error: Option<String>,
    list: ListState,
    focus: FocusHandle,
    _load: Task<()>,
}

impl ChatView {
    pub(super) fn tool_fields(&self, row: usize, log: &ToolLog, cx: &Context<Self>) -> gpui::Div {
        let pages = [Page::Arguments, Page::Details]
            .into_iter()
            .filter(|page| page.available(log))
            .map(|page| {
                Button::new(
                    (
                        match page {
                            Page::Arguments => "tool-arguments",
                            _ => "tool-details",
                        },
                        row,
                    ),
                    page.label(),
                )
                .size(ButtonSize::Compact)
                .on_click(
                    cx.listener(move |this, _, window, cx| this.show_log(row, page, window, cx)),
                )
            });
        h_flex()
            .gap(px(4.))
            .children(pages)
            .when_some(log.outcome(), |bar, text| {
                bar.child(Label::new(text).size(LabelSize::XSmall).color(Color::Muted))
            })
    }

    pub(super) fn open_log(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Row::Tool { log, .. }) = self.rows.get(row) else {
            return;
        };
        let page = [Page::Output, Page::Arguments, Page::Details]
            .into_iter()
            .find(|page| page.available(log))
            .unwrap_or(Page::Output);
        self.show_log(row, page, window, cx);
    }

    fn show_log(&mut self, row: usize, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Row::Tool { status, log, .. }) = self.rows.get(row) else {
            return;
        };
        let load_file =
            page == Page::Output && *status != ToolStatus::Running && log.file.is_some();
        let alignment = if page == Page::Output && *status == ToolStatus::Running {
            ListAlignment::Bottom
        } else {
            ListAlignment::Top
        };
        self.start_viewer(Some(row), page, alignment, window, cx);
        if load_file {
            self.load_log_file(cx);
        }
    }

    pub(crate) fn show_extension_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.start_viewer(None, Page::Output, ListAlignment::Top, window, cx);
        if self.is_weixin_bridge_tab() {
            let text = self.weixin_mirror_diagnostic_text();
            if let Some(viewer) = self.log_viewer.as_mut() {
                viewer.set_content(Arc::from(text));
            }
            cx.notify();
        }
    }

    fn start_viewer(
        &mut self,
        row: Option<usize>,
        page: Page,
        alignment: ListAlignment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focus = cx.focus_handle();
        self.close_popovers(cx);
        if self.find_bar.is_some() {
            self.close_find(&CloseFind, window, cx);
        }
        window.focus(&focus);
        self.log_viewer = Some(LogViewer {
            row,
            page,
            lines: Vec::new(),
            source: None,
            text: Arc::from(""),
            loading: false,
            cut_bytes: 0,
            error: None,
            list: ListState::new(0, alignment, px(400.)),
            focus,
            _load: Task::ready(()),
        });
        self.sync_log_viewer();
        self.sync_composer_menu_passthrough(cx);
        cx.notify();
    }

    pub(super) fn close_log(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.log_viewer.take().is_some() {
            self.sync_composer_menu_passthrough(cx);
            window.focus(&self.composer.read(cx).focus_handle(cx));
            cx.notify();
        }
    }

    pub(super) fn log_close(&mut self, _: &LogClose, window: &mut Window, cx: &mut Context<Self>) {
        self.close_log(window, cx);
    }

    /// Takes the row's latest output, unless the full file is shown.
    fn sync_log_viewer(&mut self) {
        let Some(viewer) = &mut self.log_viewer else {
            return;
        };
        let Some(row) = viewer.row else {
            if viewer.source.is_none() {
                viewer.set_content(Arc::from(self.runtime.extension_text()));
            }
            return;
        };
        let Some(Row::Tool { log, .. }) = self.rows.get(row) else {
            return;
        };
        if viewer.loading || (viewer.source.is_none() && !viewer.lines.is_empty()) {
            return;
        }
        let text = match viewer.page {
            Page::Output if !log.live().is_empty() => {
                if viewer.text.len() == log.live().len() && viewer.cut_bytes == log.omitted as u64 {
                    return;
                }
                viewer.cut_bytes = log.omitted as u64;
                Arc::from(log.live())
            }
            Page::Output => {
                viewer.cut_bytes = log.omitted as u64;
                log.text.clone()
            }
            Page::Arguments => log.arguments.clone(),
            Page::Details => log.details.clone(),
        };
        if viewer
            .source
            .as_ref()
            .is_some_and(|source| Arc::ptr_eq(source, &text))
        {
            return;
        }
        viewer.set_content(text);
    }
}

impl LogViewer {
    pub(super) fn invalidate_extension(&mut self) {
        if self.row.is_none() {
            self.source = None;
        }
    }

    fn set_content(&mut self, text: Arc<str>) {
        let lines: Vec<SharedString> = text
            .lines()
            .map(|line| SharedString::from(line.to_string()))
            .collect();
        let previous = self.lines.len();
        // Appended lines keep the scroll position; a moved window (pi sends
        // only the newest lines of a long run) starts over at the bottom.
        let appended = lines.len() >= previous
            && previous > 0
            && lines[..previous - 1] == self.lines[..previous - 1];
        if appended {
            self.list
                .splice(previous - 1..previous, lines.len() - previous + 1);
        } else {
            self.list.reset(lines.len());
        }
        self.lines = lines;
        self.text = text.clone();
        self.source = Some(text);
    }
}

impl ChatView {
    /// Reads the complete output pi saved, in the background.
    pub(super) fn load_log_file(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = &mut self.log_viewer else {
            return;
        };
        let Some(Row::Tool { log, .. }) = viewer.row.and_then(|row| self.rows.get(row)) else {
            return;
        };
        let Some(file) = log.file.clone() else {
            return;
        };
        if viewer.page != Page::Output || viewer.loading {
            return;
        }
        if !pi_log_path(&file) {
            viewer.error = Some(t!("log-untrusted-path"));
            return;
        }
        viewer.loading = true;
        let row = viewer.row;
        let read = cx.background_spawn(async move { read_tail(&file) });
        viewer._load = cx.spawn(async move |this, cx| {
            let result = read.await;
            this.update(cx, |this, cx| {
                let Some(viewer) = this
                    .log_viewer
                    .as_mut()
                    .filter(|viewer| viewer.row == row && viewer.page == Page::Output)
                else {
                    return;
                };
                viewer.loading = false;
                match result {
                    Ok((text, cut_bytes)) => {
                        viewer.lines = text
                            .lines()
                            .map(|line| SharedString::from(line.to_string()))
                            .collect();
                        viewer.list.reset(viewer.lines.len());
                        viewer.text = Arc::from(text);
                        viewer.source = None;
                        viewer.cut_bytes = cut_bytes;
                    }
                    // Cleaned up temp files: the row's own output stays.
                    Err(error) => viewer.error = Some(error),
                }
                cx.notify();
            })
            .ok();
        });
    }

    pub(super) fn render_log_viewer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(row) = self.log_finished.take()
            && self
                .log_viewer
                .as_ref()
                .is_some_and(|viewer| viewer.row == Some(row))
        {
            self.load_log_file(cx);
        }
        self.sync_log_viewer();
        let viewer = self.log_viewer.as_ref()?;
        let empty = ToolLog::default();
        let (name, detail, status, log) = match viewer.row {
            Some(row) => {
                let Row::Tool {
                    name,
                    detail,
                    status,
                    log,
                    ..
                } = self.rows.get(row)?
                else {
                    return None;
                };
                (name.clone(), detail.as_str(), *status, log.as_ref())
            }
            None => (t!("log-extension"), "", ToolStatus::Done, &empty),
        };
        let colors = cx.theme().colors.clone();
        let running = status == ToolStatus::Running;
        let row = viewer.row;
        let page_id = viewer.page as u8;

        let mut facts = Vec::new();
        if row.is_some() {
            facts.push(match status {
                ToolStatus::Running => t!("titlebar-working"),
                ToolStatus::Done => t!("log-done"),
                ToolStatus::Failed => t!("log-failed"),
            });
        }
        facts.extend(log.outcome());
        match (running, log.started, log.duration_ms) {
            (true, Some(started), _) => {
                facts.push(t!("duration-s", seconds = started.elapsed().as_secs()))
            }
            (false, _, Some(ms)) => facts.push(format_duration(ms)),
            _ => {}
        }
        facts.push(t!("log-lines", count = viewer.lines.len()));

        // Where the text shown comes from, when it is not everything.
        let note = if viewer.page != Page::Output {
            None
        } else if viewer.loading {
            Some(t!("log-loading"))
        } else if let Some(error) = &viewer.error {
            Some(t!("log-file-gone", error = error))
        } else if viewer.cut_bytes > 0 && viewer.source.is_some() {
            Some(t!(
                "log-skipped-bytes",
                count = viewer.cut_bytes.to_string()
            ))
        } else if viewer.cut_bytes > 0 {
            if viewer.cut_bytes < (1 << 20) {
                Some(t!(
                    "log-skipped-bytes",
                    count = viewer.cut_bytes.to_string()
                ))
            } else {
                Some(t!(
                    "log-showing-the-end",
                    megabytes = viewer.cut_bytes.div_ceil(1 << 20)
                ))
            }
        } else if running && log.file.is_some() {
            Some(t!("log-live").to_string())
        } else if !running && viewer.source.is_some() && log.text.contains("Full output: ") {
            Some(t!("log-cut-and-gone"))
        } else {
            None
        };

        let body = if viewer.lines.is_empty() {
            h_flex()
                .flex_1()
                .justify_center()
                .py(px(40.))
                .child(
                    Label::new(if running {
                        t!("log-no-output-yet")
                    } else {
                        t!("log-no-output")
                    })
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
                )
                .into_any_element()
        } else {
            let font = crate::settings::Settings::get(cx)
                .buffer_font_family
                .clone();
            list(
                viewer.list.clone(),
                cx.processor(move |this, index: usize, _, _| {
                    let Some(line) = this
                        .log_viewer
                        .as_ref()
                        .and_then(|viewer| viewer.lines.get(index))
                    else {
                        return div().into_any_element();
                    };
                    div()
                        .px(px(14.))
                        .child(
                            SelectableText::new(
                                SharedString::from(format!("log:{row:?}:{page_id}:{index}")),
                                if line.is_empty() {
                                    SharedString::new_static(" ")
                                } else {
                                    line.clone()
                                },
                                &this.selection,
                            )
                            .size(LabelSize::XSmall)
                            .monospace(),
                        )
                        .into_any_element()
                }),
            )
            .font_family(font)
            .flex_1()
            .py(px(8.))
            .into_any_element()
        };

        let copy_text = viewer.text.clone();
        let file = log.file.clone().filter(|_| viewer.source.is_none());
        let editor_text = viewer.text.clone();
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.45))
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| this.close_log(window, cx)),
                )
                .child(
                    v_flex()
                        .key_context(LOG_CONTEXT)
                        .track_focus(&viewer.focus)
                        .w(px(980.))
                        .max_w(relative(0.94))
                        .h(relative(0.86))
                        .map(|el| colors.popup_with_radius(el, 18.))
                        .shadow_lg()
                        .overflow_hidden()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            h_flex()
                                .flex_none()
                                .gap(px(8.))
                                .px(px(14.))
                                .py(px(8.))
                                .border_b_1()
                                .border_color(colors.border_variant)
                                .when(!colors.is_wallpaper_mode(), |el| {
                                    el.bg(colors.panel_background)
                                })
                                .child(match status {
                                    _ if row.is_none() => Icon::new(IconName::Info)
                                        .size(IconSize::XSmall)
                                        .color(Color::Brand)
                                        .into_any_element(),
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
                                })
                                .child(Label::new(name).weight(FontWeight::MEDIUM))
                                .child(
                                    div().flex_1().min_w(px(0.)).child(
                                        Label::new(attachments::display_text(detail))
                                            .size(LabelSize::Small)
                                            .color(Color::Muted)
                                            .monospace()
                                            .truncate(),
                                    ),
                                )
                                .child(
                                    Label::new(facts.join(" · "))
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder),
                                )
                                .child(
                                    IconButton::new("log-copy", IconName::Copy)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::text(t!("log-copy-the-log")))
                                        .on_click(move |_, _, cx| {
                                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                                copy_text.to_string(),
                                            ))
                                        }),
                                )
                                .child(
                                    IconButton::new("log-open", IconName::File)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::text(t!("log-open-in-editor")))
                                        .on_click(move |_, _, _| {
                                            open_log_in_editor(file.as_deref(), &editor_text)
                                        }),
                                )
                                .child(
                                    IconButton::new("log-close", IconName::Close)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::with_keys(t!("log-close"), "Esc"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.close_log(window, cx)
                                        })),
                                ),
                        )
                        .children(note.map(|note| {
                            h_flex()
                                .flex_none()
                                .gap(px(6.))
                                .px(px(14.))
                                .py(px(5.))
                                .border_b_1()
                                .border_color(colors.border_variant)
                                .child(
                                    Icon::new(IconName::Info)
                                        .size(IconSize::XSmall)
                                        .color(Color::Muted),
                                )
                                .child(Label::new(note).size(LabelSize::XSmall).color(Color::Muted))
                        }))
                        .when_some(
                            row.filter(|_| !log.arguments.is_empty() || !log.details.is_empty()),
                            |panel, row| {
                                panel.child(
                                    h_flex()
                                        .flex_none()
                                        .px(px(10.))
                                        .py(px(4.))
                                        .gap(px(5.))
                                        .children(
                                            [Page::Output, Page::Arguments, Page::Details]
                                                .into_iter()
                                                .filter(|page| {
                                                    *page == Page::Output || page.available(log)
                                                })
                                                .map(|page| {
                                                    Button::new(
                                                        ("log-page", page as usize),
                                                        page.label(),
                                                    )
                                                    .size(ButtonSize::Compact)
                                                    .toggle_state(viewer.page == page)
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.show_log(row, page, window, cx)
                                                        },
                                                    ))
                                                }),
                                        ),
                                )
                            },
                        )
                        .child(body),
                )
                .into_any_element(),
        )
    }
}

// 历史可由外部导入。只允许 Pi 在系统临时目录直接创建的命令日志。
fn normalize_log_dir(dir: &Path) -> String {
    let s = dir.to_string_lossy();
    let raw = s.strip_prefix(r"\\?\").unwrap_or(&s);
    if cfg!(windows) {
        let normalized = raw.replace('/', "\\");
        let trimmed = normalized.trim_end_matches('\\');
        if trimmed.is_empty() && normalized.starts_with('\\') {
            "\\".to_string()
        } else if trimmed.len() == 2 && trimmed.as_bytes().get(1) == Some(&b':') {
            format!("{trimmed}\\")
        } else {
            trimmed.to_string()
        }
    } else {
        let trimmed = raw.trim_end_matches('/');
        if trimmed.is_empty() && raw.starts_with('/') {
            "/".to_string()
        } else {
            trimmed.to_string()
        }
    }
}

fn pi_log_path(path: &Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    let local = std::env::temp_dir();
    let parent_norm = normalize_log_dir(parent);
    let local_norm = normalize_log_dir(&local);
    let same_dir = if cfg!(windows) {
        parent_norm.eq_ignore_ascii_case(&local_norm)
    } else {
        parent_norm == local_norm
    };
    if !same_dir {
        return false;
    }
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    name.strip_prefix("pi-bash-")
        .or_else(|| name.strip_prefix("pi-powershell-"))
        .and_then(|s| s.strip_suffix(".log"))
        .is_some_and(|id| {
            (8..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
        })
}

/// 读取最后一段日志，保留已跳过的字节数。
fn read_tail(path: &Path) -> Result<(String, u64), String> {
    use std::io::{Read as _, Seek as _, SeekFrom};

    if !pi_log_path(path) || !path.symlink_metadata().is_ok_and(|info| info.is_file()) {
        return Err(t!("log-untrusted-path"));
    }
    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let size = file.metadata().map_err(|error| error.to_string())?.len();
    let skip = size.saturating_sub(MAX_FILE_BYTES);
    file.seek(SeekFrom::Start(skip))
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    // Start at a whole line when the head was skipped.
    if skip > 0
        && let Some(newline) = text.find('\n')
    {
        text.drain(..=newline);
    }
    Ok((text, skip))
}

/// The log file itself, or the text in a temporary file.
fn open_log_in_editor(file: Option<&Path>, text: &str) {
    if let Some(file) = file {
        crate::platform::open_in_editor(file);
        return;
    }
    let path = std::env::temp_dir().join(format!(
        "pi-gpui-log-{}.log",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|age| age.as_millis())
            .unwrap_or_default()
    ));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options
        .open(&path)
        .and_then(|mut file| std::io::Write::write_all(&mut file, text.as_bytes()))
    {
        Ok(()) => crate::platform::open_in_editor(&path),
        Err(error) => eprintln!("iqpi: could not write {}: {error}", path.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imported_tool_results_cannot_select_arbitrary_log_files() {
        let temp = std::env::temp_dir();
        let name = "pi-bash-abcdef0123456789.log";
        assert!(pi_log_path(&temp.join(name)));
        assert!(pi_log_path(
            &temp.join("pi-powershell-abcdef0123456789.log")
        ));
        for path in [
            temp.join("notes.txt"),
            temp.join("pi-bash-file.log"),
            temp.join("..").join(name),
            temp.join("other").join(name),
            PathBuf::from(name),
            PathBuf::from("pi-bash-12345678.log"),
        ] {
            assert!(!pi_log_path(&path));
        }
        #[cfg(windows)]
        {
            let base = temp
                .display()
                .to_string()
                .trim_end_matches(['\\', '/'])
                .to_string();
            let slash = PathBuf::from(format!("{}/{}", base.replace('\\', "/"), name));
            assert!(pi_log_path(&slash));
            let upper = PathBuf::from(base.to_ascii_uppercase()).join(name);
            assert!(pi_log_path(&upper));
            let verbatim = PathBuf::from(format!(r"\\?\{}\{}", base, name));
            assert!(pi_log_path(&verbatim));
        }
    }
}
