//! [INPUT]: 工作区文件树索引、输入栏文本与光标偏移。
//! [OUTPUT]: 解析 `@` 文件提及候选、排序匹配结果并绘制磨砂候选菜单。
//! [POS]: 与 slash 菜单共用键盘导航上下文，按需在后台刷新项目相对路径缓存。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ops::Range;
use std::path::Path;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Context, Focusable, MouseButton, ScrollHandle, SharedString, div, px};

use super::ChatView;
use super::overlays::hint;
use crate::ui::prelude::*;

const MAX_SCAN_DEPTH: usize = 8;
const MAX_SCAN_FILES: usize = 4000;
const MAX_VISIBLE_MATCHES: usize = 30;
const CACHE_TTL: Duration = Duration::from_secs(15);
const IGNORED_DIRS: [&str; 8] = [
    ".git",
    "node_modules",
    "target",
    "dist",
    ".venv",
    "__pycache__",
    ".next",
    "build",
];

pub(super) struct MentionState {
    pub files: Vec<String>,
    pub scanned_at: Option<Instant>,
    pub scanning: bool,
    pub highlight: usize,
    pub dismissed: Option<String>,
    pub scroll: ScrollHandle,
    pub generation: u64,
    cache: RefCell<Option<(u64, String, Vec<usize>)>>,
}

impl Default for MentionState {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            scanned_at: None,
            scanning: false,
            highlight: 0,
            dismissed: None,
            scroll: ScrollHandle::new(),
            generation: 0,
            cache: RefCell::new(None),
        }
    }
}

/// 仅当 `@` 位于开头或空白/左括号/标点后才识别为文件提及，邮箱 `a@b.com` 不误触发；光标在词中时不弹出。
pub(super) fn typed_mention(text: &str, cursor: usize) -> Option<(Range<usize>, &str)> {
    let cursor = cursor.min(text.len());
    let before = text.get(..cursor)?;
    let after = text.get(cursor..)?;
    if after.chars().next().is_some_and(|ch| !ch.is_whitespace()) {
        return None;
    }
    let mut at_pos = None;
    for (idx, ch) in before.char_indices().rev() {
        if ch == '@' {
            at_pos = Some(idx);
            break;
        }
        if ch.is_whitespace() {
            return None;
        }
    }
    let at = at_pos?;
    let prev_ok = before[..at].chars().next_back().is_none_or(|ch| {
        ch.is_whitespace() || matches!(ch, '(' | '[' | '{' | '（' | '【' | ',' | '，' | ':' | '：')
    });
    prev_ok.then_some((at..cursor, &before[at + 1..]))
}

pub(super) fn rank_files(files: &[String], query: &str, limit: usize) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return (0..files.len().min(limit)).collect();
    }
    let mut scored: Vec<(u8, usize, usize)> = files
        .iter()
        .enumerate()
        .filter_map(|(idx, path)| {
            let lower = path.to_ascii_lowercase();
            let file_name = lower.rsplit('/').next().unwrap_or(&lower);
            let tier = if file_name.starts_with(&q) {
                0
            } else if file_name.contains(&q) {
                1
            } else if lower.contains(&q) {
                2
            } else if is_subsequence(&q, &lower) {
                3
            } else {
                return None;
            };
            Some((tier, path.len(), idx))
        })
        .collect();
    scored.sort_unstable();
    scored
        .into_iter()
        .take(limit)
        .map(|(_, _, idx)| idx)
        .collect()
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = needle.chars();
    let Some(mut target) = chars.next() else {
        return true;
    };
    for ch in haystack.chars() {
        if ch == target {
            match chars.next() {
                Some(next) => target = next,
                None => return true,
            }
        }
    }
    false
}

pub(super) fn scan_workspace_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back((root.to_path_buf(), 0usize));
    while let Some((dir, depth)) = queue.pop_front() {
        if depth > MAX_SCAN_DEPTH || out.len() >= MAX_SCAN_FILES {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_dir() {
                if !IGNORED_DIRS.contains(&name_str.as_ref()) && !name_str.starts_with('.') {
                    queue.push_back((path, depth + 1));
                }
            } else if ft.is_file()
                && let Ok(rel) = path.strip_prefix(root)
            {
                let norm = rel.to_string_lossy().replace('\\', "/");
                out.push(norm);
                if out.len() >= MAX_SCAN_FILES {
                    break;
                }
            }
        }
    }
    out.sort();
    out
}

impl ChatView {
    pub(super) fn mention_typed(&self, cx: &App) -> Option<(Range<usize>, String)> {
        if self.is_external_mirror()
            || self.tree.is_some()
            || self.model_picker.is_some()
            || self.dialog.is_some()
            || self.editing.is_some()
            || self.snippets_popover.is_some()
            || self.usage_open
            || self.find_bar.is_some()
            || self.log_viewer.is_some()
            || !self.slash_matches(cx).is_empty()
        {
            return None;
        }
        let composer = self.composer.read(cx);
        let text = composer.text();
        if self.mentions.dismissed.as_deref() == Some(text.as_ref()) {
            return None;
        }
        let cursor = composer.cursor()?;
        let (range, query) = typed_mention(&text, cursor)?;
        Some((range, query.to_string()))
    }

    pub(super) fn mention_matches(&self, cx: &App) -> Vec<usize> {
        let Some((_, query)) = self.mention_typed(cx) else {
            return Vec::new();
        };
        if let Some((epoch, cached_q, cached)) = self.mentions.cache.borrow().as_ref()
            && *epoch == self.mentions.generation
            && cached_q == &query
        {
            return cached.clone();
        }
        let ranked = rank_files(&self.mentions.files, &query, MAX_VISIBLE_MATCHES);
        *self.mentions.cache.borrow_mut() = Some((self.mentions.generation, query, ranked.clone()));
        ranked
    }

    pub(super) fn maybe_refresh_mentions(&mut self, cx: &mut Context<Self>) {
        if self.is_external_mirror() || self.mention_typed(cx).is_none() || self.mentions.scanning {
            return;
        }
        let stale = self
            .mentions
            .scanned_at
            .is_none_or(|t| t.elapsed() >= CACHE_TTL);
        if !stale {
            return;
        }
        self.mentions.scanning = true;
        let root = self.workspace.clone();
        let job = cx.background_spawn(async move { scan_workspace_files(&root) });
        cx.spawn(async move |this, cx| {
            let files = job.await;
            let _ = this.update(cx, |chat, cx| {
                chat.mentions.scanning = false;
                chat.mentions.scanned_at = Some(Instant::now());
                chat.mentions.files = files;
                chat.mentions.generation = chat.mentions.generation.wrapping_add(1);
                chat.mentions.highlight = 0;
                *chat.mentions.cache.borrow_mut() = None;
                let menu_open =
                    !chat.slash_matches(cx).is_empty() || !chat.mention_matches(cx).is_empty();
                chat.composer
                    .update(cx, |c, _| c.set_vertical_passthrough(menu_open));
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn accept_mention(&mut self, file_index: usize, cx: &mut Context<Self>) {
        let Some(rel) = self.mentions.files.get(file_index).cloned() else {
            return;
        };
        let Some((range, _)) = self.mention_typed(cx) else {
            return;
        };
        let inserted = format!("{rel} ");
        self.composer.update(cx, |composer, cx| {
            composer.replace_range(range, &inserted, cx);
        });
        self.mentions.highlight = 0;
        self.mentions.dismissed = None;
        cx.notify();
    }

    pub(super) fn render_mention_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let _typed = self.mention_typed(cx)?;
        let matches = self.mention_matches(cx);
        let colors = cx.theme().colors.clone();
        let body: AnyElement = if self.mentions.scanning && self.mentions.files.is_empty() {
            h_flex()
                .justify_center()
                .py(px(14.))
                .gap(px(6.))
                .child(Spinner::new().size(IconSize::XSmall).color(Color::Muted))
                .child(
                    Label::new(t!("mention-scanning"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .into_any_element()
        } else if matches.is_empty() {
            h_flex()
                .justify_center()
                .py(px(14.))
                .child(
                    Label::new(t!("mention-empty"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
                .into_any_element()
        } else {
            let highlighted = self.mentions.highlight.min(matches.len().saturating_sub(1));
            let rows = matches.iter().enumerate().map(|(pos, &file_idx)| {
                let rel = &self.mentions.files[file_idx];
                let active = pos == highlighted;
                h_flex()
                    .id(("mention-file", file_idx))
                    .h(px(28.))
                    .px(px(10.))
                    .gap(px(8.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(active, |s| s.bg(colors.element_active))
                    .hover(|s| s.bg(colors.element_hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.accept_mention(file_idx, cx);
                        window.focus(&this.composer.read(cx).focus_handle(cx));
                    }))
                    .child(
                        Icon::new(IconName::File)
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                    )
                    .child(
                        div().flex_1().min_w(px(0.)).child(
                            Label::new(SharedString::from(rel.clone()))
                                .size(LabelSize::Small)
                                .monospace()
                                .truncate(),
                        ),
                    )
            });
            div()
                .id("mention-files")
                .max_h(px(260.))
                .overflow_y_scroll()
                .track_scroll(&self.mentions.scroll)
                .p(px(4.))
                .children(rows)
                .into_any_element()
        };

        Some(
            colors
                .popup_block(v_flex())
                .absolute()
                .left_0()
                .right_0()
                .bottom_full()
                .mb(px(6.))
                .occlude()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.mentions.dismissed = Some(this.composer.read(cx).text().to_string());
                    this.composer
                        .update(cx, |c, _| c.set_vertical_passthrough(false));
                    cx.notify();
                }))
                .child(body)
                .child(
                    h_flex()
                        .gap(px(12.))
                        .px(px(12.))
                        .py(px(6.))
                        .border_t_1()
                        .border_color(colors.border_variant)
                        .child(hint("↑↓", t!("chat-select")))
                        .child(hint("Tab / Enter", t!("mention-insert")))
                        .child(hint("Esc", t!("chat-close"))),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mentions_only_at_word_boundaries() {
        let text = "看看 @src/ma";
        assert_eq!(typed_mention(text, text.len()), Some((7..14, "src/ma")));
        assert_eq!(typed_mention("@", 1), Some((0..1, "")));
        assert_eq!(typed_mention("user@example.com", 16), None);
        assert_eq!(typed_mention("看看 @foo bar", 11), Some((7..11, "foo")));
        assert_eq!(typed_mention("看看 @foo bar", "看看 @foo bar".len()), None);
        assert_eq!(typed_mention("看看 @foobar", 9), None);
    }

    #[test]
    fn ranks_filename_prefix_before_subsequence() {
        let files = vec![
            "docs/my_guide.md".to_string(),
            "src/ui/media.rs".to_string(),
            "src/markdown.rs".to_string(),
        ];
        let ranked = rank_files(&files, "ma", 10);
        assert_eq!(ranked[0], 2);
        assert!(ranked.contains(&1));
    }
}
