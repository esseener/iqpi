//! [INPUT]: 会话行号、回复文本、Markdown 解析器和实际字体度量。
//! [OUTPUT]: 缓存可见回复和短内容的自然宽度。文本、字体或缩放变化时重测。
//! [POS]: 每个会话独立限制行数和源文本量，不改变历史记录。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::{HashMap, HashSet};
use std::hash::{Hash as _, Hasher as _};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{Pixels, SharedString, px};

use crate::markdown::{self, Inline, Node};
use crate::settings::Settings;
use crate::ui::media::{self, MediaSource};

pub(super) const SHORT_MESSAGE_BYTES: usize = 512;

const MAX_ROWS: usize = 96;
const MAX_SOURCE_BYTES: usize = 2 * 1024 * 1024;

type CachedBareMedia = (Option<PathBuf>, Vec<(MediaSource, String)>);

struct Entry {
    hash: u64,
    bytes: usize,
    nodes: Rc<[Node]>,
    width: Option<Measured>,
    bare_media: Option<CachedBareMedia>,
}

struct Measured {
    ui: SharedString,
    code: SharedString,
    size: f32,
    scale: f32,
    pixels: Option<Pixels>,
}

fn short_width(nodes: &[Node], mut measure: impl FnMut(&Inline) -> Pixels) -> Option<Pixels> {
    if !(1..=4).contains(&nodes.len()) {
        return None;
    }
    let mut widest = px(0.);
    for node in nodes {
        match node {
            Node::Paragraph { inline, .. } => widest = widest.max(measure(inline)),
            Node::List { start, items } if (1..=8).contains(&items.len()) => {
                for (i, item) in items.iter().enumerate() {
                    let [Node::Paragraph { inline, .. }] = item.children.as_slice() else {
                        return None;
                    };
                    // 与 Markdown 列表共用 10 像素左缩进、4 像素间距及 20 像素复选框。
                    let marker = if item.task.is_some() {
                        px(20.)
                    } else {
                        let text =
                            start.map_or_else(|| "•".to_string(), |n| format!("{}.", n + i as u64));
                        measure(&Inline {
                            text,
                            ..Default::default()
                        })
                    };
                    widest = widest.max(px(14.) + marker + measure(inline));
                }
            }
            _ => return None,
        }
    }
    (widest > px(0.)).then_some(widest)
}

#[derive(Default)]
pub(super) struct MarkdownCache {
    entries: HashMap<usize, Entry>,
    bytes: usize,
}

impl MarkdownCache {
    pub(super) fn clear(&mut self) {
        self.entries.clear();
        self.bytes = 0;
    }

    pub(super) fn natural_width(
        &mut self,
        row: usize,
        settings: &Settings,
        scale: f32,
        measure: impl FnMut(&Inline) -> Pixels,
    ) -> Option<Pixels> {
        let entry = self.entries.get_mut(&row)?;
        if entry.bytes > SHORT_MESSAGE_BYTES {
            return None;
        }
        if let Some(width) = &entry.width
            && width.size == settings.agent_font_size
            && width.scale == scale
            && width.ui == settings.ui_font_family
            && width.code == settings.buffer_font_family
        {
            return width.pixels;
        }
        let pixels = short_width(&entry.nodes, measure);
        entry.width = Some(Measured {
            ui: settings.ui_font_family.clone(),
            code: settings.buffer_font_family.clone(),
            size: settings.agent_font_size,
            scale,
            pixels,
        });
        pixels
    }

    pub(super) fn parse(&mut self, row: usize, text: &str) -> Rc<[Node]> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        let hash = hasher.finish();
        if let Some(entry) = self.entries.get(&row)
            && entry.hash == hash
        {
            return entry.nodes.clone();
        }
        if let Some(old) = self.entries.remove(&row) {
            self.bytes -= old.bytes;
        }
        // 先淘汰离视口最远的回复。单条超长回复单独复用，避免每帧重解析。
        while self.entries.len() >= MAX_ROWS || self.bytes + text.len() > MAX_SOURCE_BYTES {
            let Some(&farthest) = self.entries.keys().max_by_key(|index| index.abs_diff(row))
            else {
                break;
            };
            self.bytes -= self.entries.remove(&farthest).unwrap().bytes;
        }

        let nodes: Rc<[Node]> = markdown::parse(text).into();
        self.bytes += text.len();
        self.entries.insert(
            row,
            Entry {
                hash,
                bytes: text.len(),
                nodes: nodes.clone(),
                width: None,
                bare_media: None,
            },
        );
        nodes
    }

    pub(super) fn bare_media(
        &mut self,
        row: usize,
        text: &str,
        base: Option<&Path>,
        nodes: &[Node],
    ) -> Vec<(MediaSource, String)> {
        let Some(entry) = self.entries.get_mut(&row) else {
            return Vec::new();
        };
        let target_base = base.map(Path::to_path_buf);
        if let Some((cached_base, items)) = &entry.bare_media
            && *cached_base == target_base
        {
            return items.clone();
        }
        let mut excluded = HashSet::new();
        markdown::collect_image_urls(nodes, &mut excluded);
        let found = media::extract_bare_media_refs(text, base, &excluded);
        entry.bare_media = Some((target_base, found.clone()));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_simple_lists_but_keeps_code_tables_and_nested_content_at_column_width() {
        let fit = |text: &str| {
            short_width(&markdown::parse(text), |inline| {
                px(inline.text.chars().count() as f32 * 10.)
            })
        };
        assert_eq!(fit("好。\n\n下午 **三点**。"), Some(px(60.)));
        assert_eq!(fit("日程\n\n- **一**\n- 第二项"), Some(px(54.)));
        assert_eq!(fit("1. 今天\n2. 明天"), Some(px(54.)));
        assert_eq!(fit("- [x] 完成"), Some(px(54.)));
        for text in [
            "```rust\nfn main() {}\n```",
            "| a | b |\n|---|---|\n| 1 | 2 |",
            "> 引用",
            "- 外层\n  - 内层",
            "![pic](https://x.dev/a.png)",
        ] {
            assert_eq!(fit(text), None);
        }
    }

    #[test]
    fn measurement_is_cached_until_text_font_or_scale_changes() {
        let mut cache = MarkdownCache::default();
        let mut settings = Settings::default();
        cache.parse(0, "早上好");
        assert_eq!(
            cache.natural_width(0, &settings, 1., |_| px(41.)),
            Some(px(41.))
        );
        assert_eq!(
            cache.natural_width(0, &settings, 1., |_| panic!("重复测量")),
            Some(px(41.))
        );
        settings.agent_font_size += 2.;
        assert_eq!(
            cache.natural_width(0, &settings, 1., |_| px(47.)),
            Some(px(47.))
        );
        assert_eq!(
            cache.natural_width(0, &settings, 1.5, |_| px(48.)),
            Some(px(48.))
        );
        cache.parse(0, "下午好");
        assert_eq!(
            cache.natural_width(0, &settings, 1.5, |_| px(52.)),
            Some(px(52.))
        );
        cache.parse(0, &"x".repeat(SHORT_MESSAGE_BYTES + 1));
        assert_eq!(
            cache.natural_width(0, &settings, 1., |_| panic!("长消息不测宽")),
            None
        );
    }

    #[test]
    fn reuses_only_unchanged_rows_and_reclaims_previous_text() {
        let mut cache = MarkdownCache::default();
        let old = cache.parse(0, "第一段");
        assert!(Rc::ptr_eq(&old, &cache.parse(0, "第一段")));
        let changed = cache.parse(0, "第一段完成");
        assert!(!Rc::ptr_eq(&old, &changed));
        assert_eq!(cache.bytes, "第一段完成".len());
        cache.clear();
        assert!(cache.entries.is_empty());
        assert_eq!(cache.bytes, 0);
    }

    #[test]
    fn scrolling_keeps_nearby_rows_and_limits_source_bytes() {
        let mut cache = MarkdownCache::default();
        for row in 0..MAX_ROWS * 3 {
            cache.parse(row, "message");
        }
        assert_eq!(cache.entries.len(), MAX_ROWS);
        assert!(!cache.entries.contains_key(&0));
        assert!(cache.entries.contains_key(&(MAX_ROWS * 3 - 2)));
        let long = "x".repeat(MAX_SOURCE_BYTES / 2 + 1);
        cache.parse(0, &long);
        cache.parse(1, &long);
        assert!(cache.bytes <= MAX_SOURCE_BYTES);
        assert!(cache.entries.contains_key(&1));
    }
}
