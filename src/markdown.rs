//! [INPUT]: Pi 回复文本、字体、语法色和选区。
//! [OUTPUT]: 解析 Markdown。段落随容器换行，宽代码和表格在块内横滚。
//! [POS]: 消息框限定外层宽度。代码和表格各自保留滚动位置。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! Markdown for assistant answers, styled after Zed's agent panel
//! (`MarkdownStyle::themed(MarkdownFont::Agent)` and the default renderer in
//! Zed's `markdown` crate). The source is parsed once per change into a small
//! tree; every text block renders as one selectable text element.

use std::cell::Cell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash as _, Hasher as _};
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Entity, FontWeight, Global, GlobalElementId, Hsla,
    LayoutId, Pixels, ScrollHandle, SharedString, TextRun, Window, div, px,
};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::markdown_ext::{self, CalloutKind, DetailsHtml};
use crate::selectable::{SelectableText, SpanStyle, TextSelection};
use crate::settings::Settings;
use crate::ui::code_block::{self, CodeBlockCard};
use crate::ui::lightbox::LightboxItem;
use crate::ui::media::{self, InlineMediaCard};
use crate::ui::prelude::*;
use crate::ui::toast;

/// Text plus styled byte ranges (sorted, not overlapping).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inline {
    pub text: String,
    pub spans: Vec<(Range<usize>, SpanStyle)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// `tight`: text of a tight list item, which has no paragraph around it.
    Paragraph {
        inline: Inline,
        tight: bool,
    },
    Heading {
        level: u8,
        inline: Inline,
    },
    Code {
        language: Option<String>,
        text: String,
    },
    Rule,
    Quote(Vec<Node>),
    /// `start` is the first number of an ordered list.
    List {
        start: Option<u64>,
        items: Vec<Item>,
    },
    /// Rows of cells; the first row is the header when `header` is set.
    Table {
        rows: Vec<Vec<Inline>>,
        header: bool,
    },
    Image {
        alt: String,
        url: SharedString,
    },
    /// GitHub 提示框：`> [!NOTE]`、`> [!WARNING]` 等。
    Callout {
        kind: CalloutKind,
        children: Vec<Node>,
    },
    /// `<details><summary>` 折叠块。`summary` 为空时显示默认标题。
    Details {
        summary: String,
        children: Vec<Node>,
    },
    /// 独立公式 `$$..$$`：保留 LaTeX 原文供复制，`display` 为排版后的文本。
    MathBlock {
        raw: String,
        display: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    /// `Some` for task list items: whether the box is checked.
    pub task: Option<bool>,
    pub children: Vec<Node>,
}

pub fn parse(source: &str) -> Vec<Node> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_MATH;
    let mut builder = Builder {
        stack: vec![Frame::Root(Vec::new())],
        ..Builder::default()
    };
    for event in Parser::new_ext(source, options) {
        builder.event(event);
    }
    builder.finish()
}

enum Frame {
    Root(Vec<Node>),
    Quote(Vec<Node>),
    /// 已读到 `<details>` 但还没读到 `</details>`，流式回答也会停在这里。
    Details(String, Vec<Node>),
    List(Option<u64>, Vec<Item>),
    Item(Item),
}

enum Open {
    Paragraph { tight: bool },
    Heading(u8),
    Code(Option<String>),
    Html,
}

#[derive(Default)]
struct Builder {
    stack: Vec<Frame>,
    inline: Inline,
    open: Option<Open>,
    bold: usize,
    italic: usize,
    strike: usize,
    links: Vec<SharedString>,
    image: Option<(String, SharedString)>,
    table: Option<(Vec<Vec<Inline>>, bool)>,
}

impl Builder {
    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => self.push_text(&text, false),
            Event::Code(text) => self.push_text(&text, true),
            Event::InlineMath(raw) => self.push_math(&raw),
            Event::DisplayMath(raw) => {
                // `$$..$$` 独占一段时，解析器先开了一个空段落。丢掉它，避免多出空行。
                if matches!(self.open, Some(Open::Paragraph { .. })) && self.inline.text.is_empty()
                {
                    self.open = None;
                } else {
                    self.flush();
                }
                self.push_node(Node::MathBlock {
                    display: crate::ui::math::format_latex(&raw),
                    raw: raw.trim().to_string(),
                });
            }
            Event::Html(text) | Event::InlineHtml(text) => self.push_text(&text, false),
            Event::FootnoteReference(name) => self.push_text(&format!("[{name}]"), false),
            // Like Zed's agent panel: a single newline in an answer is a line break.
            Event::SoftBreak | Event::HardBreak => self.push_text("\n", false),
            Event::Rule => {
                self.flush();
                self.push_node(Node::Rule);
            }
            Event::TaskListMarker(checked) => {
                if let Some(Frame::Item(item)) = self.stack.last_mut() {
                    item.task = Some(checked);
                }
            }
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Paragraph => {
                self.flush();
                self.open = Some(Open::Paragraph { tight: false });
            }
            Tag::Heading { level, .. } => {
                self.flush();
                self.open = Some(Open::Heading(heading_level(level)));
            }
            Tag::CodeBlock(kind) => {
                self.flush();
                let language = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .map(str::to_string)
                        .filter(|language| !language.is_empty()),
                    CodeBlockKind::Indented => None,
                };
                self.open = Some(Open::Code(language));
            }
            Tag::HtmlBlock => {
                self.flush();
                self.open = Some(Open::Html);
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.stack.push(Frame::Quote(Vec::new()));
            }
            Tag::List(start) => {
                self.flush();
                self.stack.push(Frame::List(start, Vec::new()));
            }
            Tag::Item => {
                self.flush();
                self.stack.push(Frame::Item(Item::default()));
            }
            Tag::Table(_) => {
                self.flush();
                self.table = Some((Vec::new(), false));
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some((rows, _)) = &mut self.table {
                    rows.push(Vec::new());
                }
            }
            Tag::TableCell => self.inline = Inline::default(),
            Tag::Emphasis => self.italic += 1,
            Tag::Strong => self.bold += 1,
            Tag::Strikethrough => self.strike += 1,
            Tag::Link { dest_url, .. } => self.links.push(SharedString::from(dest_url.to_string())),
            Tag::Image { dest_url, .. } => {
                let url = SharedString::from(dest_url.to_string());
                if self.table.is_some() {
                    self.links.push(url);
                } else {
                    if !self.inline.text.is_empty() {
                        self.flush();
                    }
                    self.image = Some((String::new(), url));
                }
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::HtmlBlock => {
                self.flush()
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.close_details();
                if let Some(Frame::Quote(children)) = self.stack.pop() {
                    self.push_node(quote_or_callout(children));
                }
            }
            TagEnd::List(_) => {
                self.flush();
                self.close_details();
                if let Some(Frame::List(start, items)) = self.stack.pop() {
                    self.push_node(Node::List { start, items });
                }
            }
            TagEnd::Item => {
                self.flush();
                self.close_details();
                if let Some(Frame::Item(item)) = self.stack.pop()
                    && let Some(Frame::List(_, items)) = self.stack.last_mut()
                {
                    items.push(item);
                }
            }
            TagEnd::TableHead => {
                if let Some((_, header)) = &mut self.table {
                    *header = true;
                }
            }
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.inline);
                if let Some((rows, _)) = &mut self.table
                    && let Some(row) = rows.last_mut()
                {
                    row.push(cell);
                }
            }
            TagEnd::Table => {
                if let Some((rows, header)) = self.table.take() {
                    self.push_node(Node::Table { rows, header });
                }
            }
            TagEnd::Emphasis => self.italic = self.italic.saturating_sub(1),
            TagEnd::Strong => self.bold = self.bold.saturating_sub(1),
            TagEnd::Strikethrough => self.strike = self.strike.saturating_sub(1),
            TagEnd::Link => {
                self.links.pop();
            }
            TagEnd::Image => {
                if self.table.is_some() {
                    self.links.pop();
                } else if let Some((alt, url)) = self.image.take() {
                    self.push_node(Node::Image { alt, url });
                }
            }
            _ => {}
        }
    }

    fn push_span(&mut self, text: &str, style: SpanStyle) {
        if text.is_empty() {
            return;
        }
        let start = self.inline.text.len();
        self.inline.text.push_str(text);
        let end = self.inline.text.len();
        if style == SpanStyle::default() {
            return;
        }
        match self.inline.spans.last_mut() {
            Some((range, last)) if range.end == start && *last == style => range.end = end,
            _ => self.inline.spans.push((start..end, style)),
        }
    }

    fn push_text(&mut self, text: &str, code: bool) {
        if text.is_empty() {
            return;
        }
        if let Some((alt, _)) = &mut self.image {
            alt.push_str(text);
            return;
        }
        if self.open.is_none() && self.table.is_none() {
            // Tight list items have text without a paragraph around it.
            self.open = Some(Open::Paragraph { tight: true });
        }
        let style = if self.raw_open() {
            SpanStyle::default()
        } else {
            SpanStyle {
                bold: self.bold > 0,
                italic: self.italic > 0,
                code,
                strike: self.strike > 0,
                color: None,
                link: self.links.last().cloned(),
            }
        };
        if !code && style.link.is_none() && !self.raw_open() {
            let ranges = crate::selectable::bare_url_ranges(text);
            if !ranges.is_empty() {
                let mut pos = 0;
                for range in ranges {
                    if range.start > pos {
                        self.push_span(&text[pos..range.start], style.clone());
                    }
                    let mut link_style = style.clone();
                    link_style.link = Some(SharedString::from(text[range.clone()].to_string()));
                    self.push_span(&text[range.clone()], link_style);
                    pos = range.end;
                }
                if pos < text.len() {
                    self.push_span(&text[pos..], style);
                }
                return;
            }
        }
        self.push_span(text, style);
    }

    fn raw_open(&self) -> bool {
        matches!(self.open, Some(Open::Code(_) | Open::Html))
    }

    /// 行内公式排版后以斜体显示，保持在段落里。
    fn push_math(&mut self, raw: &str) {
        if self.open.is_none() && self.table.is_none() {
            self.open = Some(Open::Paragraph { tight: true });
        }
        let style = SpanStyle {
            italic: true,
            ..SpanStyle::default()
        };
        self.push_span(&crate::ui::math::format_latex(raw), style);
    }

    /// 连续读到不同层级的结束标记前，先把没有关闭的 `<details>` 收口。
    fn close_details(&mut self) {
        while matches!(self.stack.last(), Some(Frame::Details(..))) {
            if let Some(Frame::Details(summary, children)) = self.stack.pop() {
                self.push_node(Node::Details { summary, children });
            }
        }
    }

    fn flush_html(&mut self, text: String) {
        match markdown_ext::classify_details_html(&text) {
            Some(DetailsHtml::Open {
                summary,
                body,
                closed: true,
            }) => self.push_node(Node::Details {
                summary,
                children: parse(&body),
            }),
            Some(DetailsHtml::Open {
                summary,
                body,
                closed: false,
            }) => {
                self.stack.push(Frame::Details(summary, Vec::new()));
                for node in parse(&body) {
                    self.push_node(node);
                }
            }
            Some(DetailsHtml::Close) => {
                if matches!(self.stack.last(), Some(Frame::Details(..)))
                    && let Some(Frame::Details(summary, children)) = self.stack.pop()
                {
                    self.push_node(Node::Details { summary, children });
                }
            }
            None => self.push_node(Node::Code {
                language: None,
                text: text.trim_end_matches('\n').to_string(),
            }),
        }
    }

    /// Ends the open text block, if any.
    fn flush(&mut self) {
        let Some(open) = self.open.take() else {
            return;
        };
        let inline = std::mem::take(&mut self.inline);
        let node = match open {
            Open::Paragraph { tight } => Node::Paragraph { inline, tight },
            Open::Heading(level) => Node::Heading { level, inline },
            Open::Code(language) => Node::Code {
                language,
                text: inline.text.trim_end_matches('\n').to_string(),
            },
            Open::Html => {
                self.flush_html(inline.text);
                return;
            }
        };
        self.push_node(node);
    }

    fn push_node(&mut self, node: Node) {
        match self.stack.last_mut() {
            Some(Frame::Root(children) | Frame::Quote(children) | Frame::Details(_, children)) => {
                children.push(node)
            }
            Some(Frame::Item(item)) => item.children.push(node),
            // Lists hold items only; anything else is malformed and dropped.
            Some(Frame::List(..)) | None => {}
        }
    }

    /// Closes whatever is still open: a streaming answer often ends mid-block.
    fn finish(mut self) -> Vec<Node> {
        self.flush();
        if let Some((rows, header)) = self.table.take() {
            self.push_node(Node::Table { rows, header });
        }
        while self.stack.len() > 1 {
            match self.stack.pop() {
                Some(Frame::Quote(children)) => self.push_node(quote_or_callout(children)),
                Some(Frame::Details(summary, children)) => {
                    self.push_node(Node::Details { summary, children })
                }
                Some(Frame::List(start, items)) => self.push_node(Node::List { start, items }),
                Some(Frame::Item(item)) => {
                    if let Some(Frame::List(_, items)) = self.stack.last_mut() {
                        items.push(item);
                    }
                }
                _ => {}
            }
        }
        match self.stack.pop() {
            Some(Frame::Root(children)) => children,
            _ => Vec::new(),
        }
    }
}

/// 引用块首段带 `[!KIND]` 标记时改成提示框，并把标记从正文里剥掉。
fn quote_or_callout(mut children: Vec<Node>) -> Node {
    let marker = match children.first() {
        Some(Node::Paragraph { inline, .. }) => markdown_ext::callout_marker(&inline.text),
        _ => None,
    };
    let Some((kind, strip)) = marker else {
        return Node::Quote(children);
    };
    if let Some(Node::Paragraph { inline, .. }) = children.first_mut() {
        strip_inline_prefix(inline, strip);
        if inline.text.is_empty() {
            children.remove(0);
        }
    }
    Node::Callout { kind, children }
}

fn strip_inline_prefix(inline: &mut Inline, bytes: usize) {
    let bytes = bytes.min(inline.text.len());
    inline.text.drain(..bytes);
    inline.spans = std::mem::take(&mut inline.spans)
        .into_iter()
        .filter(|(range, _)| range.end > bytes)
        .map(|(range, style)| (range.start.saturating_sub(bytes)..range.end - bytes, style))
        .collect();
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

// Spacing from Zed's agent markdown style. Text sizes come from the
// settings (`agent_font_size`, `buffer_font_*`), with Zed's proportions.
const PARAGRAPH_SPACING: f32 = 8.;

pub fn collect_image_urls(nodes: &[Node], out: &mut HashSet<String>) {
    for node in nodes {
        match node {
            Node::Image { url, .. } => {
                out.insert(url.to_string());
            }
            Node::Quote(children) => collect_image_urls(children, out),
            Node::Callout { children, .. } | Node::Details { children, .. } => {
                collect_image_urls(children, out)
            }
            Node::List { items, .. } => {
                for item in items {
                    collect_image_urls(&item.children, out);
                }
            }
            _ => {}
        }
    }
}

fn collect_gallery_images(nodes: &[Node], base: Option<&Path>, out: &mut Vec<LightboxItem>) {
    for node in nodes {
        match node {
            Node::Image { alt, url } => {
                if let Some(source) = media::resolve_media_source(url.as_ref(), base) {
                    let label = if alt.trim().is_empty() {
                        SharedString::from(source.label())
                    } else {
                        SharedString::from(alt.clone())
                    };
                    out.push(LightboxItem { source, label });
                }
            }
            Node::Quote(children) => collect_gallery_images(children, base, out),
            Node::Callout { children, .. } | Node::Details { children, .. } => {
                collect_gallery_images(children, base, out)
            }
            Node::List { items, .. } => {
                for item in items {
                    collect_gallery_images(&item.children, base, out);
                }
            }
            _ => {}
        }
    }
}

/// Renders parsed markdown. `key` must be unique and stable per message: it
/// identifies text blocks for selection and element ids.
pub fn render(
    key: &str,
    nodes: &[Node],
    selection: &Entity<TextSelection>,
    window: &mut Window,
    cx: &App,
) -> AnyElement {
    let settings = Settings::get(cx);
    let link_base = selection.read(cx).link_base().map(Path::to_path_buf);
    let mut gallery_items = Vec::new();
    collect_gallery_images(nodes, link_base.as_deref(), &mut gallery_items);
    let renderer = Renderer {
        selection,
        cx,
        body: settings.agent_font_size,
        body_line: settings.agent_line_height(),
        code: settings.buffer_font_size,
        code_line: settings.buffer_line_height(),
        code_font: settings.buffer_font_family.clone(),
        link_base,
        gallery: Arc::new(gallery_items),
        next_image: Cell::new(0),
    };
    let last = nodes.len().saturating_sub(1);
    v_flex()
        .w_full()
        .min_w(px(0.))
        .text_size(px(renderer.body))
        .line_height(px(renderer.body_line))
        .children(nodes.iter().enumerate().map(|(index, node)| {
            // The message row has its own spacing: drop the outer margins.
            let edge = Edges {
                first: index == 0,
                last: index == last,
            };
            renderer.node(&format!("{key}:{index}"), node, edge, window)
        }))
        .into_any_element()
}

#[derive(Clone, Copy, Default)]
struct Edges {
    first: bool,
    last: bool,
}

struct Renderer<'a> {
    selection: &'a Entity<TextSelection>,
    cx: &'a App,
    body: f32,
    body_line: f32,
    code: f32,
    code_line: f32,
    code_font: SharedString,
    link_base: Option<std::path::PathBuf>,
    gallery: Arc<Vec<LightboxItem>>,
    next_image: Cell<usize>,
}

impl Renderer<'_> {
    fn text(&self, key: String, inline: &Inline) -> SelectableText {
        SelectableText::new(key, inline.text.clone(), self.selection)
            .spans(inline.spans.clone())
            .text_size(px(self.body), px(self.body_line))
    }

    fn children(&self, key: &str, nodes: &[Node], window: &mut Window) -> Vec<AnyElement> {
        nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                self.node(&format!("{key}.{index}"), node, Edges::default(), window)
            })
            .collect()
    }

    fn node(&self, key: &str, node: &Node, edges: Edges, window: &mut Window) -> AnyElement {
        let colors = &self.cx.theme().colors;
        let top = |margin: f32| if edges.first { px(0.) } else { px(margin) };
        let bottom = |margin: f32| if edges.last { px(0.) } else { px(margin) };
        match node {
            Node::Paragraph { inline, tight } => div()
                .when(!tight, |this| this.mb(bottom(PARAGRAPH_SPACING)))
                .child(self.text(key.to_string(), inline))
                .into_any_element(),
            Node::Heading { level, inline } => {
                // Zed's agent heading sizes: 1.15, 1.1, 1.05, 1, 0.95, 0.875 of the body.
                let scale = [1.15, 1.1, 1.05, 1., 0.95, 0.875][usize::from(level - 1).min(5)];
                let size = self.body * scale;
                div()
                    .mt(top(if *level == 1 { 16. } else { 24. }))
                    .mb(bottom(8.))
                    .child(
                        self.text(key.to_string(), inline)
                            .text_size(px(size), px(self.body_line.max(size * 1.3))),
                    )
                    .into_any_element()
            }
            Node::Code { language, text } => self.code_block(key, text, language.as_deref(), edges),
            Node::Rule => div()
                .mt(top(PARAGRAPH_SPACING))
                .mb(bottom(PARAGRAPH_SPACING))
                .border_b_1()
                .border_color(colors.border)
                .into_any_element(),
            Node::Quote(children) => div()
                .pl(px(16.))
                .mb(bottom(PARAGRAPH_SPACING))
                .border_l_4()
                .border_color(colors.border)
                .children(self.children(key, children, window))
                .into_any_element(),
            Node::List { start, items } => div()
                .pl(px(10.))
                .children(items.iter().enumerate().map(|(index, item)| {
                    let item_key = format!("{key}.{index}");
                    let bullet = match (item.task, start) {
                        (Some(checked), _) => self.checkbox(checked),
                        (None, Some(start)) => div()
                            .child(format!("{}.", start + index as u64))
                            .into_any_element(),
                        (None, None) => div().child("•").into_any_element(),
                    };
                    h_flex()
                        .items_start()
                        .gap(px(4.))
                        .mb(px(4.))
                        .child(bullet)
                        .child(div().flex_1().min_w(px(0.)).children(self.children(
                            &item_key,
                            &item.children,
                            window,
                        )))
                }))
                .into_any_element(),
            Node::Callout { kind, children } => {
                let (icon, color, tint, accent, title) = match kind {
                    CalloutKind::Note => (
                        IconName::Info,
                        Color::Accent,
                        colors.info_background,
                        colors.info,
                        t!("callout-note"),
                    ),
                    CalloutKind::Tip => (
                        IconName::Sparkle,
                        Color::Success,
                        colors.success_background,
                        colors.success,
                        t!("callout-tip"),
                    ),
                    CalloutKind::Important => (
                        IconName::Info,
                        Color::Brand,
                        colors.element_background,
                        colors.border_focused,
                        t!("callout-important"),
                    ),
                    CalloutKind::Warning => (
                        IconName::Warning,
                        Color::Warning,
                        colors.warning_background,
                        colors.warning,
                        t!("callout-warning"),
                    ),
                    CalloutKind::Caution => (
                        IconName::Warning,
                        Color::Error,
                        colors.error_background,
                        colors.error,
                        t!("callout-caution"),
                    ),
                };
                v_flex()
                    .mb(bottom(PARAGRAPH_SPACING))
                    .px(px(12.))
                    .py(px(8.))
                    .gap(px(4.))
                    .rounded(px(6.))
                    .border_l_4()
                    .border_color(accent)
                    .bg(tint)
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .child(Icon::new(icon).size(IconSize::Small).color(color))
                            .child(
                                Label::new(title)
                                    .size(LabelSize::Small)
                                    .color(color)
                                    .weight(FontWeight::MEDIUM),
                            ),
                    )
                    .children(self.children(key, children, window))
                    .into_any_element()
            }
            Node::Details { summary, children } => {
                let summary_text = if summary.trim().is_empty() {
                    SharedString::from(t!("md-details"))
                } else {
                    SharedString::from(summary.clone())
                };
                let state_id = DetailsStore::hash_key(key, summary_text.as_ref());
                let open = self
                    .cx
                    .try_global::<DetailsStore>()
                    .is_some_and(|s| s.is_open(state_id));
                DetailsCard {
                    key: SharedString::from(key.to_string()),
                    state_id,
                    open,
                    summary: summary_text,
                    body: if open {
                        self.children(key, children, window)
                    } else {
                        Vec::new()
                    },
                }
                .into_any_element()
            }
            Node::MathBlock { raw, display } => {
                let copy = raw.clone();
                let inline = Inline {
                    text: display.clone(),
                    spans: vec![(
                        0..display.len(),
                        SpanStyle {
                            italic: true,
                            ..SpanStyle::default()
                        },
                    )],
                };
                div()
                    .mb(bottom(PARAGRAPH_SPACING))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .px(px(12.))
                            .py(px(8.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border_variant)
                            .bg(colors.code_block_background)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .flex()
                                    .justify_center()
                                    .child(self.text(key.to_string(), &inline)),
                            )
                            .child(
                                IconButton::new(
                                    SharedString::from(format!("{key}:copy-latex")),
                                    IconName::Copy,
                                )
                                .size(ButtonSize::Compact)
                                .icon_size(IconSize::XSmall)
                                .tooltip(Tooltip::text(t!("md-copy-latex")))
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        copy.clone(),
                                    ));
                                    toast::success(t!("toast-latex-copied"), cx);
                                    cx.stop_propagation();
                                }),
                            ),
                    )
                    .into_any_element()
            }
            Node::Table { rows, header } => self.table(key, rows, *header, edges, window),
            Node::Image { alt, url } => {
                if let Some(source) =
                    media::resolve_media_source(url.as_ref(), self.link_base.as_deref())
                {
                    let index = self.next_image.get();
                    self.next_image.set(index + 1);
                    div()
                        .mt(top(4.))
                        .mb(bottom(PARAGRAPH_SPACING))
                        .child(InlineMediaCard::new(
                            key.to_string(),
                            source,
                            alt.clone(),
                            self.gallery.clone(),
                            index,
                        ))
                        .into_any_element()
                } else {
                    let display = if alt.trim().is_empty() {
                        url.to_string()
                    } else {
                        format!("{alt} ({url})")
                    };
                    let span = SpanStyle {
                        link: Some(url.clone()),
                        ..SpanStyle::default()
                    };
                    div()
                        .mb(bottom(PARAGRAPH_SPACING))
                        .child(
                            SelectableText::new(key.to_string(), display.clone(), self.selection)
                                .spans(vec![(0..display.len(), span)])
                                .text_size(px(self.body), px(self.body_line)),
                        )
                        .into_any_element()
                }
            }
        }
    }

    /// 代码块卡片：带语言与行数顶栏、换行/折叠/另存/预览开关，及 SVG 原地预览。
    fn code_block(
        &self,
        key: &str,
        text: &str,
        language: Option<&str>,
        edges: Edges,
    ) -> AnyElement {
        let colors = &self.cx.theme().colors;
        let spans: Vec<(Range<usize>, SpanStyle)> =
            crate::highlight::highlight(text, language, &colors.syntax)
                .map(|highlights| {
                    highlights
                        .iter()
                        .map(|(range, color)| {
                            (
                                range.clone(),
                                SpanStyle {
                                    color: Some(*color),
                                    ..SpanStyle::default()
                                },
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
        CodeBlockCard::new(
            key.to_string(),
            text.to_string(),
            language.map(str::to_string),
            spans,
            self.selection.clone(),
            self.code,
            self.code_line,
            self.code_font.clone(),
            if edges.first { 0. } else { 8. },
            if edges.last { 0. } else { 12. },
        )
        .into_any_element()
    }

    /// Zed's visualization-only checkbox: a 16 px box in a 20 px slot,
    /// centered on the first text line.
    fn checkbox(&self, checked: bool) -> AnyElement {
        let colors = &self.cx.theme().colors;
        div()
            .h(px(self.body_line))
            .flex()
            .items_center()
            .child(
                div()
                    .size(px(16.))
                    .m(px(2.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.element_background)
                    .when(checked, |this| {
                        this.child(
                            Icon::new(IconName::Check)
                                .size(IconSize::XSmall)
                                .color(Color::Accent),
                        )
                    }),
            )
            .into_any_element()
    }

    /// Zed's markdown table (1 px borders, title bar colored header, striped
    /// rows) with a browser's column widths: columns are as wide as their
    /// content while the table fits, and wrap their text when it does not.
    /// Only a table whose columns cannot get any narrower scrolls sideways.
    fn table(
        &self,
        key: &str,
        rows: &[Vec<Inline>],
        header: bool,
        edges: Edges,
        window: &mut Window,
    ) -> AnyElement {
        let colors = &self.cx.theme().colors;
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let cell_text = |row_index: usize, column: usize, cell: &Inline| {
            self.text(format!("{key}.{row_index}.{column}"), cell)
                .wrap_when_wider()
                .when(header && row_index == 0, |this| {
                    this.weight(FontWeight::SEMIBOLD)
                })
        };
        // Per column: the width of its widest cell, and its longest word.
        let mut natural = vec![px(0.); columns];
        let mut longest_word = vec![""; columns];
        for (row_index, row) in rows.iter().enumerate() {
            for (column, cell) in row.iter().enumerate() {
                natural[column] = natural[column]
                    .max(cell_text(row_index, column, cell).natural_width(window, self.cx));
                for word in cell.text.split_whitespace() {
                    if word.len() > longest_word[column].len() {
                        longest_word[column] = word;
                    }
                }
            }
        }
        // Padding and the left border, plus a pixel so that rounding never
        // wraps a cell that fits.
        let chrome = px(CELL_PADDING * 2. + 1. + 1.);
        let widths: Vec<(Pixels, Pixels)> = (0..columns)
            .map(|column| {
                // In the wider of the two fonts a cell can use.
                let word =
                    text_width(longest_word[column], None, self.body, window).max(text_width(
                        longest_word[column],
                        Some(&self.code_font),
                        self.body,
                        window,
                    ));
                let natural = natural[column].ceil();
                (
                    natural + chrome,
                    narrowest_column(natural, word, self.body) + chrome,
                )
            })
            .collect();
        // The table's own width and its lower limit, borders included. They
        // are set rather than left to the layout, which would take the widest
        // single row for the table's width instead of the sum of the columns.
        let (table_width, narrowest_table) = widths
            .iter()
            .fold((px(2.), px(2.)), |(width, limit), (natural, narrowest)| {
                (width + *natural, limit + *narrowest)
            });
        let border = colors.border;
        let header_background = colors.title_bar_background;
        let stripe = colors.panel_background;

        let table = v_flex()
            .w(table_width)
            .flex_shrink()
            .min_w(narrowest_table)
            .border_1()
            .border_color(border)
            .rounded(px(2.))
            .overflow_hidden()
            .children(rows.iter().enumerate().map(|(row_index, row)| {
                let is_header = header && row_index == 0;
                let background: Option<Hsla> = if is_header {
                    Some(header_background)
                } else if row_index % 2 == 1 {
                    Some(stripe)
                } else {
                    None
                };
                let mut row_element = h_flex();
                // Cells fill the row height so their borders line up.
                row_element.style().align_items = Some(gpui::AlignItems::Stretch);
                row_element
                    .when_some(background, |this, background| this.bg(background))
                    .when(row_index > 0, |this| this.border_t_1().border_color(border))
                    .children((0..columns).map(|column| {
                        let cell = row.get(column).cloned().unwrap_or_default();
                        let (natural, narrowest) = widths[column];
                        // Every row shrinks its cells by the same rule, so
                        // the columns line up without measuring the table.
                        div()
                            .flex_basis(natural)
                            .flex_shrink()
                            .min_w(narrowest)
                            .px(px(CELL_PADDING))
                            .py(px(2.))
                            .when(column > 0, |this| this.border_l_1().border_color(border))
                            .child(cell_text(row_index, column, &cell))
                    }))
            }));

        let table_group = SharedString::from(format!("{key}:tbl-group"));
        let md_table = code_block::table_as_markdown(rows, header);
        let tsv_table = code_block::table_as_tsv(rows);

        div()
            .id(ElementId::Name(format!("{key}:tbl-wrap").into()))
            .group(table_group.clone())
            .relative()
            .mb(if edges.last { px(0.) } else { px(8.) })
            .child(HorizontalScroll::new(
                ElementId::Name(format!("{key}:table").into()),
                table,
                colors.text.opacity(0.3),
            ))
            .when(!md_table.is_empty(), |box_el| {
                box_el.child(
                    h_flex()
                        .absolute()
                        .top(px(4.))
                        .right(px(4.))
                        .gap(px(2.))
                        .px(px(4.))
                        .py(px(2.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .bg(colors.elevated_surface_background.opacity(0.94))
                        .opacity(0.)
                        .group_hover(table_group, |s| s.opacity(1.))
                        .child(
                            Button::new(
                                SharedString::from(format!("{key}:tbl-md")),
                                t!("table-copy-md"),
                            )
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    md_table.clone(),
                                ));
                                toast::success(t!("toast-copied"), cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(
                            Button::new(
                                SharedString::from(format!("{key}:tbl-tsv")),
                                t!("table-copy-tsv"),
                            )
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    tsv_table.clone(),
                                ));
                                toast::success(t!("toast-copied"), cx);
                                cx.stop_propagation();
                            }),
                        ),
                )
            })
            .into_any_element()
    }
}

const CELL_PADDING: f32 = 4.;

/// How narrow a table column may get before the table scrolls instead: its
/// longest word still fits, within limits that keep a column readable and a
/// long path or URL from holding the whole table wide.
fn narrowest_column(natural: Pixels, longest_word: Pixels, font_size: f32) -> Pixels {
    let floor = px(font_size * 5.);
    let cap = px(font_size * 16.);
    natural.min(longest_word.min(cap).max(floor))
}

/// A box that scrolls its content sideways and shows a thumb under it while
/// the content is wider than the box, so cut-off content is never a guess.
pub(crate) struct HorizontalScroll {
    id: ElementId,
    content: Option<AnyElement>,
    thumb: Hsla,
}

impl HorizontalScroll {
    pub(crate) fn new(id: ElementId, content: impl IntoElement, thumb: Hsla) -> Self {
        Self {
            id,
            content: Some(content.into_any_element()),
            thumb,
        }
    }
}

impl IntoElement for HorizontalScroll {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for HorizontalScroll {
    type RequestLayoutState = (AnyElement, ScrollHandle);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let handle = match id {
            Some(id) => window.with_element_state::<ScrollHandle, _>(id, |handle, _| {
                let handle = handle.unwrap_or_default();
                (handle.clone(), handle)
            }),
            None => ScrollHandle::new(),
        };
        let mut scroller = div()
            .id("scroller")
            .w_full()
            .min_w(px(0.))
            .flex()
            .overflow_x_scroll()
            .track_scroll(&handle)
            .children(self.content.take());
        // Vertical wheel scrolling must keep moving the transcript.
        scroller.style().restrict_scroll_to_axis = Some(true);
        let mut scroller = scroller.into_any_element();
        let layout_id = scroller.request_layout(window, cx);
        (layout_id, (scroller, handle))
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        (scroller, _): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        scroller.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        (scroller, handle): &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        scroller.paint(window, cx);
        let hidden = handle.max_offset().width;
        if hidden < px(1.) {
            return;
        }
        // In the gap under the box, which every caller leaves.
        let visible = bounds.size.width;
        let thumb = (visible * (visible / (visible + hidden)))
            .max(px(24.))
            .min(visible);
        let progress = (-handle.offset().x / hidden).clamp(0., 1.);
        window.paint_quad(
            gpui::fill(
                Bounds::new(
                    gpui::point(
                        bounds.left() + (visible - thumb) * progress,
                        bounds.bottom() + px(2.),
                    ),
                    gpui::size(thumb, px(3.)),
                ),
                self.thumb,
            )
            .corner_radii(px(1.5)),
        );
    }
}

/// Unwrapped width of the widest line of `text` in semibold, in the body
/// font or in `family`.
fn text_width(text: &str, family: Option<&SharedString>, size: f32, window: &mut Window) -> Pixels {
    let mut font = window.text_style().font();
    font.weight = FontWeight::SEMIBOLD;
    if let Some(family) = family {
        font.family = family.clone();
    }
    text.split('\n')
        .map(|line| {
            let run = TextRun {
                len: line.len(),
                font: font.clone(),
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .shape_line(SharedString::from(line.to_string()), px(size), &[run], None)
                .width
        })
        .fold(px(0.), Pixels::max)
}

const MAX_DETAILS_STATES: usize = 512;

#[derive(Default)]
struct DetailsStore {
    open: HashMap<u64, bool>,
    order: VecDeque<u64>,
}

impl Global for DetailsStore {}

impl DetailsStore {
    fn hash_key(key: &str, summary: &str) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut h);
        summary.hash(&mut h);
        h.finish()
    }

    fn is_open(&self, id: u64) -> bool {
        self.open.get(&id).copied().unwrap_or(false)
    }

    fn toggle(&mut self, id: u64) {
        if let Some(v) = self.open.get_mut(&id) {
            *v = !*v;
            return;
        }
        if self.open.len() >= MAX_DETAILS_STATES
            && let Some(oldest) = self.order.pop_front()
        {
            self.open.remove(&oldest);
        }
        self.order.push_back(id);
        self.open.insert(id, true);
    }
}

/// `<details>` 折叠块。展开状态按稳定内容键保存在全局受限表中，跨虚拟列表滚出恢复仍保持一致。
#[derive(gpui::IntoElement)]
struct DetailsCard {
    key: SharedString,
    state_id: u64,
    open: bool,
    summary: SharedString,
    body: Vec<AnyElement>,
}

impl gpui::RenderOnce for DetailsCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl gpui::IntoElement {
        let colors = cx.theme().colors.clone();
        let open = self.open;
        let state_id = self.state_id;
        v_flex()
            .mb(px(PARAGRAPH_SPACING))
            .rounded(px(6.))
            .border_1()
            .border_color(colors.border_variant)
            .child(
                h_flex()
                    .id(SharedString::from(format!("md-details-head:{}", self.key)))
                    .gap(px(6.))
                    .px(px(10.))
                    .py(px(6.))
                    .cursor_pointer()
                    .hover(|style| style.bg(colors.ghost_element_hover))
                    .on_click(move |_, _, cx| {
                        cx.default_global::<DetailsStore>().toggle(state_id);
                        cx.refresh_windows();
                        cx.stop_propagation();
                    })
                    .child(
                        Icon::new(if open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                    )
                    .child(
                        Label::new(self.summary)
                            .size(LabelSize::Small)
                            .weight(FontWeight::MEDIUM),
                    ),
            )
            .when(open, |card| {
                card.child(div().px(px(12.)).pb(px(8.)).children(self.body))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_of(node: &Node) -> &str {
        match node {
            Node::Paragraph { inline, .. } | Node::Heading { inline, .. } => &inline.text,
            Node::Code { text, .. } => text,
            _ => "",
        }
    }

    #[test]
    fn inline_styles_become_spans() {
        let nodes = parse("Use **bold**, *it*, `code` and [a link](https://x.dev).");
        let Node::Paragraph { inline, tight } = &nodes[0] else {
            panic!("expected a paragraph, got {:?}", nodes[0]);
        };
        assert!(!tight);
        assert_eq!(inline.text, "Use bold, it, code and a link.");
        let styled: Vec<&str> = inline
            .spans
            .iter()
            .map(|(range, _)| &inline.text[range.clone()])
            .collect();
        assert_eq!(styled, ["bold", "it", "code", "a link"]);
        assert!(inline.spans[0].1.bold);
        assert!(inline.spans[2].1.code);
        assert_eq!(
            inline.spans[3].1.link.as_ref().map(|url| url.as_ref()),
            Some("https://x.dev")
        );
    }

    #[test]
    fn blocks_keep_structure() {
        let source = "# Title\n\nText\nmore.\n\n- one\n- [x] two\n  1. nested\n\n```rust\nfn main() {}\n```\n\n> quoted\n\n---\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
        let nodes = parse(source);
        assert!(matches!(nodes[0], Node::Heading { level: 1, .. }));
        // Soft breaks are line breaks, as in Zed's agent panel.
        assert_eq!(text_of(&nodes[1]), "Text\nmore.");
        let Node::List { start: None, items } = &nodes[2] else {
            panic!("expected a bullet list, got {:?}", nodes[2]);
        };
        assert_eq!(items.len(), 2);
        assert!(matches!(
            &items[0].children[0],
            Node::Paragraph { tight: true, .. }
        ));
        assert_eq!(items[1].task, Some(true));
        assert!(matches!(
            &items[1].children[1],
            Node::List { start: Some(1), .. }
        ));
        assert_eq!(text_of(&nodes[3]), "fn main() {}");
        assert!(matches!(&nodes[4], Node::Quote(children) if text_of(&children[0]) == "quoted"));
        assert_eq!(nodes[5], Node::Rule);
        let Node::Table { rows, header } = &nodes[6] else {
            panic!("expected a table, got {:?}", nodes[6]);
        };
        assert!(header);
        assert_eq!(rows[1][1].text, "2");
    }

    #[test]
    fn table_columns_keep_their_longest_word_within_limits() {
        // Short content is never squeezed.
        assert_eq!(narrowest_column(px(40.), px(40.), 14.), px(40.));
        // A sentence may wrap down to its longest word, but not below 5 em.
        assert_eq!(narrowest_column(px(900.), px(120.), 14.), px(120.));
        assert_eq!(narrowest_column(px(900.), px(20.), 14.), px(70.));
        // A long URL does not hold its column wide.
        assert_eq!(narrowest_column(px(900.), px(600.), 14.), px(224.));
    }

    #[test]
    fn unfinished_streaming_markdown_still_parses() {
        let nodes = parse("Intro\n\n- item\n  ```py\n  print(1)");
        let Node::List { items, .. } = &nodes[1] else {
            panic!("expected a list, got {:?}", nodes[1]);
        };
        assert_eq!(text_of(&items[0].children[1]), "print(1)");
    }

    #[test]
    fn parses_markdown_images_and_bare_urls_preserving_trailing_cjk() {
        let nodes = parse("看这里 https://example.com/a.png。\n\n![图表](out/chart.png)");
        let Node::Paragraph { inline, .. } = &nodes[0] else {
            panic!("expected paragraph");
        };
        assert_eq!(inline.text, "看这里 https://example.com/a.png。");
        assert_eq!(inline.spans.len(), 1);
        assert_eq!(
            inline.spans[0].1.link.as_ref().map(|s| s.as_ref()),
            Some("https://example.com/a.png")
        );
        assert!(matches!(
            &nodes[1],
            Node::Image { alt, url } if alt == "图表" && url.as_ref() == "out/chart.png"
        ));
    }

    #[test]
    fn github_callouts_lose_their_marker_and_keep_the_body() {
        let nodes = parse("> [!WARNING]\n> 小心误删\n\n> 普通引用");
        let Node::Callout { kind, children } = &nodes[0] else {
            panic!("expected a callout, got {:?}", nodes[0]);
        };
        assert_eq!(*kind, CalloutKind::Warning);
        assert_eq!(text_of(&children[0]), "小心误删");
        assert!(matches!(&nodes[1], Node::Quote(_)));
    }

    #[test]
    fn details_blocks_nest_their_markdown_body() {
        let nodes =
            parse("<details>\n<summary>更多</summary>\n\n正文 **重点**\n\n</details>\n\n后续");
        let Node::Details { summary, children } = &nodes[0] else {
            panic!("expected details, got {:?}", nodes[0]);
        };
        assert_eq!(summary, "更多");
        assert_eq!(text_of(&children[0]), "正文 重点");
        assert_eq!(text_of(&nodes[1]), "后续");

        let single = parse("<details><summary>一行</summary>\n内部\n</details>");
        assert!(matches!(
            &single[0],
            Node::Details { summary, children } if summary == "一行" && children.len() == 1
        ));
        // 流式回答停在中途时，已读到的内容仍进入折叠块。
        let open = parse("<details>\n<summary>未完</summary>\n\n已输出");
        assert!(matches!(&open[0], Node::Details { children, .. } if children.len() == 1));
    }

    #[test]
    fn math_becomes_readable_text_and_prices_stay_plain() {
        let nodes = parse("能量 $E = mc^2$ 守恒\n\n$$\\frac{a}{b}$$");
        assert_eq!(text_of(&nodes[0]), "能量 E = mc² 守恒");
        assert!(matches!(
            &nodes[1],
            Node::MathBlock { raw, display } if raw == "\\frac{a}{b}" && display == "a/b"
        ));
        assert_eq!(text_of(&parse("价格 $5 和 $10")[0]), "价格 $5 和 $10");
    }
}
