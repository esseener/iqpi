//! [INPUT]: Markdown 代码块文本、语言标签、语法高亮区间、表格行与选中实体。
//! [OUTPUT]: 提供带顶栏（语言/行数/换行/折叠/另存/预览/复制反馈）的 CodeBlockCard、SVG 内联预览及表格 Markdown/TSV 导出。
//! [POS]: 仅由 src/markdown.rs 渲染调用，复用了其 HorizontalScroll 与应用内 Lightbox、Toast 组件。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::{HashMap, VecDeque};
use std::hash::{Hash as _, Hasher as _};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyElement, App, ClipboardItem, ElementId, Entity, Global, ImageFormat, SharedString, Window,
    div, px,
};

use crate::markdown::{HorizontalScroll, Inline};
use crate::selectable::{SelectableText, SpanStyle, TextSelection};
use crate::ui::lightbox::{self, LightboxItem};
use crate::ui::media::MediaSource;
use crate::ui::prelude::*;
use crate::ui::toast;

const COLLAPSE_THRESHOLD_LINES: usize = 24;
const COLLAPSED_PREVIEW_LINES: usize = 6;

pub fn extension_for_language(lang: Option<&str>) -> &'static str {
    let Some(lang) = lang.map(str::trim) else {
        return "txt";
    };
    match lang.to_ascii_lowercase().as_str() {
        "rust" | "rs" => "rs",
        "python" | "py" => "py",
        "javascript" | "js" => "js",
        "typescript" | "ts" => "ts",
        "tsx" => "tsx",
        "jsx" => "jsx",
        "json" => "json",
        "toml" => "toml",
        "yaml" | "yml" => "yml",
        "html" | "htm" => "html",
        "css" => "css",
        "sql" => "sql",
        "sh" | "bash" | "zsh" => "sh",
        "powershell" | "ps1" | "pwsh" => "ps1",
        "md" | "markdown" => "md",
        "svg" => "svg",
        "mermaid" | "mmd" => "mmd",
        "go" => "go",
        "c" => "c",
        "cpp" | "cc" | "cxx" => "cpp",
        "java" => "java",
        "xml" => "xml",
        _ => "txt",
    }
}

pub fn supports_browser_preview(lang: Option<&str>) -> bool {
    let Some(lang) = lang.map(str::trim) else {
        return false;
    };
    matches!(
        lang.to_ascii_lowercase().as_str(),
        "html" | "htm" | "svg" | "mermaid" | "mmd"
    )
}

pub fn is_svg_block(lang: Option<&str>, code: &str) -> bool {
    let lang_match = lang.is_some_and(|l| {
        let low = l.trim().to_ascii_lowercase();
        low == "svg" || low == "xml"
    });
    if !lang_match {
        return false;
    }
    let trimmed = code.trim();
    let lower = trimmed.to_ascii_lowercase();
    lower.contains("<svg") && lower.contains("</svg>")
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn build_mermaid_preview_html(diagram: &str, dark: bool) -> String {
    let (bg, fg, card, theme_name) = if dark {
        ("#14151a", "#e6e8ef", "#1c1e26", "dark")
    } else {
        ("#f7f8fa", "#1b1d24", "#ffffff", "default")
    };
    let escaped = escape_html(diagram);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>iqpi Mermaid Preview</title>
<style>
  body {{ margin: 0; padding: 24px; background: {bg}; color: {fg}; font-family: system-ui, -apple-system, sans-serif; }}
  .card {{ max-width: 1200px; margin: 0 auto; padding: 24px; background: {card}; border-radius: 12px; overflow-x: auto; }}
  pre.fallback {{ display: none; white-space: pre-wrap; opacity: 0.75; font-size: 13px; }}
</style>
</head>
<body>
<div class="card">
  <pre class="mermaid">{escaped}</pre>
  <pre class="fallback" id="fallback">{escaped}</pre>
</div>
<script type="module">
  try {{
    const mod = await import('https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs');
    mod.default.initialize({{ startOnLoad: true, theme: '{theme_name}' }});
  }} catch (e) {{
    document.getElementById('fallback').style.display = 'block';
  }}
</script>
</body>
</html>
"#
    )
}

fn hash_bytes(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

pub fn open_browser_preview(lang: Option<&str>, code: &str, dark: bool, cx: &mut App) {
    let ext = lang
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let (file_ext, content) = match ext.as_str() {
        "svg" => ("svg", code.to_string()),
        "mermaid" | "mmd" => ("html", build_mermaid_preview_html(code, dark)),
        _ => ("html", code.to_string()),
    };
    let dir = std::env::temp_dir().join("iqpi-preview");
    if let Err(err) = std::fs::create_dir_all(&dir) {
        toast::error(t!("toast-file-save-failed", error = err.to_string()), cx);
        return;
    }
    let path = dir.join(format!("preview-{:016x}.{file_ext}", hash_bytes(&content)));
    if let Err(err) = std::fs::write(&path, content.as_bytes()) {
        toast::error(t!("toast-file-save-failed", error = err.to_string()), cx);
        return;
    }
    cx.open_with_system(&path);
    toast::info(t!("toast-preview-opened"), cx);
}

pub fn save_code_snippet(lang: Option<&str>, code: String, cx: &mut App) {
    let directory = crate::sessions::home_directory().unwrap_or_else(|| PathBuf::from("."));
    let suggested = format!("snippet.{}", extension_for_language(lang));
    let picker = cx.prompt_for_new_path(&directory, Some(&suggested));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(dest))) = picker.await else {
            return;
        };
        let written = cx
            .background_spawn(async move { std::fs::write(&dest, code.as_bytes()) })
            .await;
        let _ = cx.update(|cx| match written {
            Ok(()) => toast::success(t!("toast-file-saved"), cx),
            Err(err) => toast::error(t!("toast-file-save-failed", error = err.to_string()), cx),
        });
    })
    .detach();
}

pub fn table_as_markdown(rows: &[Vec<Inline>], header: bool) -> String {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    if columns == 0 {
        return String::new();
    }
    let mut out = String::new();
    for (row_index, row) in rows.iter().enumerate() {
        out.push('|');
        for col in 0..columns {
            let cell = row.get(col).map(|c| c.text.as_str()).unwrap_or("");
            let escaped = cell.replace('|', "\\|").replace(['\r', '\n'], "<br>");
            out.push(' ');
            out.push_str(escaped.trim());
            out.push_str(" |");
        }
        out.push('\n');
        if header && row_index == 0 {
            out.push('|');
            for _ in 0..columns {
                out.push_str(" --- |");
            }
            out.push('\n');
        }
    }
    out.trim_end_matches('\n').to_string()
}

pub fn table_as_tsv(rows: &[Vec<Inline>]) -> String {
    rows.iter()
        .map(|row| {
            row.iter()
                .map(|cell| {
                    cell.text
                        .replace(['\t', '\r', '\n'], " ")
                        .trim()
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const MAX_CODE_UI_STATES: usize = 512;

#[derive(Clone, Copy, Default)]
struct CodeBlockUi {
    wrapped: bool,
    collapsed: bool,
    copied: bool,
    copy_seq: u64,
}

#[derive(Default)]
struct CodeBlockStore {
    entries: HashMap<u64, CodeBlockUi>,
    order: VecDeque<u64>,
}

impl Global for CodeBlockStore {}

impl CodeBlockStore {
    fn hash_key(key: &str, text: &str) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut h);
        text.len().hash(&mut h);
        text.as_bytes()[..text.len().min(128)].hash(&mut h);
        h.finish()
    }

    fn get(&self, id: u64) -> CodeBlockUi {
        self.entries.get(&id).copied().unwrap_or_default()
    }

    fn update(&mut self, id: u64, f: impl FnOnce(&mut CodeBlockUi)) {
        if !self.entries.contains_key(&id) {
            if self.entries.len() >= MAX_CODE_UI_STATES
                && let Some(oldest) = self.order.pop_front()
            {
                self.entries.remove(&oldest);
            }
            self.order.push_back(id);
        }
        let entry = self.entries.entry(id).or_default();
        f(entry);
    }
}

fn mark_copied_global(id: u64, cx: &mut App) {
    let seq = {
        let store = cx.default_global::<CodeBlockStore>();
        let mut next = 0u64;
        store.update(id, |s| {
            s.copied = true;
            s.copy_seq = s.copy_seq.wrapping_add(1);
            next = s.copy_seq;
        });
        next
    };
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(1500))
            .await;
        let _ = cx.update(|cx| {
            let store = cx.default_global::<CodeBlockStore>();
            if let Some(entry) = store.entries.get_mut(&id)
                && entry.copy_seq == seq
            {
                entry.copied = false;
                cx.refresh_windows();
            }
        });
    })
    .detach();
}

fn preview_first_lines(text: &str, count: usize) -> String {
    let mut end = 0;
    for (idx, _) in text.match_indices('\n').take(count) {
        end = idx;
    }
    if end == 0 {
        text.to_string()
    } else {
        text[..end].to_string()
    }
}

#[derive(gpui::IntoElement)]
pub struct CodeBlockCard {
    key: SharedString,
    text: String,
    language: Option<String>,
    spans: Vec<(Range<usize>, SpanStyle)>,
    selection: Entity<TextSelection>,
    code_size: f32,
    code_line: f32,
    code_font: SharedString,
    mt: f32,
    mb: f32,
}

impl CodeBlockCard {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key: impl Into<SharedString>,
        text: String,
        language: Option<String>,
        spans: Vec<(Range<usize>, SpanStyle)>,
        selection: Entity<TextSelection>,
        code_size: f32,
        code_line: f32,
        code_font: SharedString,
        mt: f32,
        mb: f32,
    ) -> Self {
        Self {
            key: key.into(),
            text,
            language,
            spans,
            selection,
            code_size,
            code_line,
            code_font,
            mt,
            mb,
        }
    }
}

impl gpui::RenderOnce for CodeBlockCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl gpui::IntoElement {
        let colors = cx.theme().colors.clone();
        let dark = cx.theme().is_dark();
        let line_count = self.text.lines().count().max(1);
        let collapsible = line_count >= COLLAPSE_THRESHOLD_LINES;

        let ui_id = CodeBlockStore::hash_key(&self.key, &self.text);
        let state = cx
            .try_global::<CodeBlockStore>()
            .map(|store| store.get(ui_id))
            .unwrap_or_default();
        let wrapped = state.wrapped;
        let collapsed = collapsible && state.collapsed;
        let copied = state.copied;

        let (visible_text, visible_spans) = if collapsed {
            let cut = preview_first_lines(&self.text, COLLAPSED_PREVIEW_LINES);
            let cut_len = cut.len();
            let trimmed_spans = self
                .spans
                .iter()
                .filter_map(|(r, s)| {
                    if r.start >= cut_len {
                        None
                    } else {
                        Some((r.start..r.end.min(cut_len), s.clone()))
                    }
                })
                .collect();
            (cut, trimmed_spans)
        } else {
            (self.text.clone(), self.spans)
        };

        let lang_label = self
            .language
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("text")
            .to_string();
        let can_preview = supports_browser_preview(self.language.as_deref());
        let has_svg = is_svg_block(self.language.as_deref(), &self.text);

        let text_el = SelectableText::new(self.key.clone(), visible_text, &self.selection)
            .spans(visible_spans)
            .text_size(px(self.code_size), px(self.code_line))
            .font_family(self.code_font);
        let body: AnyElement = if wrapped {
            text_el.into_any_element()
        } else {
            HorizontalScroll::new(
                ElementId::Name(format!("{}:scroll", self.key).into()),
                text_el.no_wrap(),
                colors.text.opacity(0.3),
            )
            .into_any_element()
        };

        let copy_code = self.text.clone();
        let save_code = self.text.clone();
        let save_lang = self.language.clone();
        let preview_code = self.text.clone();
        let preview_lang = self.language.clone();

        let header = h_flex()
            .w_full()
            .min_w(px(0.))
            .gap(px(6.))
            .px(px(10.))
            .py(px(4.))
            .border_b_1()
            .border_color(colors.border_variant)
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(8.))
                    .child(
                        Label::new(lang_label)
                            .size(LabelSize::XSmall)
                            .color(Color::Muted)
                            .monospace(),
                    )
                    .child(
                        Label::new(t!("code-lines", count = line_count))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    ),
            )
            .when(can_preview, |bar| {
                bar.child(
                    Button::new(
                        SharedString::from(format!("{}:preview", self.key)),
                        t!("code-preview"),
                    )
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .on_click(move |_, _, cx| {
                        open_browser_preview(preview_lang.as_deref(), &preview_code, dark, cx);
                        cx.stop_propagation();
                    }),
                )
            })
            .child(
                Button::new(
                    SharedString::from(format!("{}:wrap", self.key)),
                    if wrapped {
                        t!("code-scroll")
                    } else {
                        t!("code-wrap")
                    },
                )
                .size(ButtonSize::Compact)
                .style(ButtonStyle::Subtle)
                .on_click(move |_, _, cx| {
                    cx.default_global::<CodeBlockStore>().update(ui_id, |s| {
                        s.wrapped = !s.wrapped;
                    });
                    cx.refresh_windows();
                    cx.stop_propagation();
                }),
            )
            .when(collapsible, |bar| {
                bar.child(
                    Button::new(
                        SharedString::from(format!("{}:collapse", self.key)),
                        if collapsed {
                            t!("code-expand")
                        } else {
                            t!("code-collapse")
                        },
                    )
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .on_click(move |_, _, cx| {
                        cx.default_global::<CodeBlockStore>().update(ui_id, |s| {
                            s.collapsed = !s.collapsed;
                        });
                        cx.refresh_windows();
                        cx.stop_propagation();
                    }),
                )
            })
            .child(
                IconButton::new(
                    ElementId::Name(format!("{}:save", self.key).into()),
                    IconName::FolderOpen,
                )
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::text(t!("code-save")))
                .on_click(move |_, _, cx| {
                    save_code_snippet(save_lang.as_deref(), save_code.clone(), cx);
                    cx.stop_propagation();
                }),
            )
            .child(
                IconButton::new(
                    ElementId::Name(format!("{}:copy", self.key).into()),
                    if copied {
                        IconName::Check
                    } else {
                        IconName::Copy
                    },
                )
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .icon_color(if copied { Color::Success } else { Color::Muted })
                .tooltip(Tooltip::text(t!("chat-copy-code")))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copy_code.clone()));
                    mark_copied_global(ui_id, cx);
                    toast::success(t!("toast-copied"), cx);
                    cx.stop_propagation();
                }),
            );

        let svg_preview = has_svg.then(|| {
            let bytes = self.text.as_bytes().to_vec();
            let img = Arc::new(gpui::Image::from_bytes(ImageFormat::Svg, bytes.clone()));
            let item = LightboxItem {
                source: MediaSource::Inline {
                    format: ImageFormat::Svg,
                    bytes: Arc::from(bytes),
                },
                label: "preview.svg".into(),
            };
            div()
                .id(SharedString::from(format!("{}:svg-preview", self.key)))
                .mt(px(8.))
                .w(px(340.))
                .max_w_full()
                .h(px(220.))
                .p(px(10.))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .cursor_pointer()
                .on_click(move |_, _, cx| {
                    lightbox::open(vec![item.clone()], 0, cx);
                    cx.stop_propagation();
                })
                .child(
                    gpui::img(img)
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain),
                )
        });

        v_flex()
            .w_full()
            .min_w(px(0.))
            .mt(px(self.mt))
            .mb(px(self.mb))
            .child(
                v_flex()
                    .w_full()
                    .min_w(px(0.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .bg(colors.code_block_background)
                    .overflow_hidden()
                    .child(header)
                    .child(div().p(px(8.)).child(body))
                    .when(collapsed, |box_el| {
                        let rest = line_count.saturating_sub(COLLAPSED_PREVIEW_LINES);
                        box_el.child(
                            h_flex()
                                .id(SharedString::from(format!("{}:expand-more", self.key)))
                                .justify_center()
                                .py(px(5.))
                                .border_t_1()
                                .border_color(colors.border_variant)
                                .cursor_pointer()
                                .hover(|s| s.bg(colors.element_hover))
                                .on_click(move |_, _, cx| {
                                    cx.default_global::<CodeBlockStore>().update(ui_id, |s| {
                                        s.collapsed = false;
                                    });
                                    cx.refresh_windows();
                                    cx.stop_propagation();
                                })
                                .child(
                                    Label::new(t!("code-expand-more", count = rest))
                                        .size(LabelSize::XSmall)
                                        .color(Color::Accent),
                                ),
                        )
                    }),
            )
            .children(svg_preview)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_extensions_and_preview_languages() {
        assert_eq!(extension_for_language(Some("rs")), "rs");
        assert_eq!(extension_for_language(Some("TypeScript")), "ts");
        assert_eq!(extension_for_language(Some("pwsh")), "ps1");
        assert_eq!(extension_for_language(None), "txt");
        assert!(supports_browser_preview(Some("html")));
        assert!(supports_browser_preview(Some("Mermaid")));
        assert!(!supports_browser_preview(Some("rust")));
        assert!(is_svg_block(Some("svg"), "<svg><circle/></svg>"));
        assert!(!is_svg_block(Some("rust"), "<svg><circle/></svg>"));
    }

    #[test]
    fn exports_tables_as_markdown_and_tsv() {
        let cell = |s: &str| Inline {
            text: s.to_string(),
            spans: Vec::new(),
        };
        let rows = vec![
            vec![cell("Name"), cell("Note")],
            vec![cell("A|B"), cell("line1\nline2")],
        ];
        assert_eq!(
            table_as_markdown(&rows, true),
            "| Name | Note |\n| --- | --- |\n| A\\|B | line1<br>line2 |"
        );
        assert_eq!(table_as_tsv(&rows), "Name\tNote\nA|B\tline1 line2");
    }

    #[test]
    fn mermaid_preview_html_escapes_diagram_and_sets_theme() {
        let html = build_mermaid_preview_html("graph TD; A-->B & C<D", true);
        assert!(html.contains("A--&gt;B &amp; C&lt;D"));
        assert!(html.contains("theme: 'dark'"));
    }
}
