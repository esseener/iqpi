//! [INPUT]: 通知与扩展输出的纯文本、TextSelection 实体与 GPUI 画布。
//! [OUTPUT]: 将 Unicode 半块二维码重绘为纯白底矢量像素块，对框线/字符画启用等宽防折行，并识别可点链接。
//! [POS]: 仅被 src/chat/transcript.rs 调用，彻底解决终端二维码和字符画在比例字体下错位不可扫的问题。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Entity, MouseButton, MouseDownEvent, SharedString, Window, canvas,
    div, fill, point, prelude::*, px, rgb, size,
};

use crate::selectable::{SelectableText, SpanStyle, TextSelection};
use crate::ui::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BlockArt {
    pub cols: usize,
    pub rows: usize,
    /// `true` 表示黑色模块，`false` 表示白色底。行优先，长度 `cols * rows`。
    pub dark: Vec<bool>,
    pub raw: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Segment {
    Text(String),
    BlockArt(BlockArt),
    MonoArt(String),
}

fn is_half_block_char(ch: char) -> bool {
    matches!(ch, '█' | '▀' | '▄')
}

fn is_half_block_line(line: &str) -> bool {
    let trimmed = line.trim_end_matches('\r');
    let mut has_block = false;
    for ch in trimmed.chars() {
        if is_half_block_char(ch) {
            has_block = true;
        } else if !matches!(ch, ' ' | '\u{00A0}' | '\t') {
            return false;
        }
    }
    has_block
}

fn is_blank_line(line: &str) -> bool {
    line.trim_matches(|c: char| matches!(c, ' ' | '\u{00A0}' | '\t' | '\r'))
        .is_empty()
}

fn has_terminal_graphic_char(line: &str) -> bool {
    line.chars().any(|ch| {
        matches!(
            ch as u32,
            0x2500..=0x257F // Box Drawing
                | 0x2580..=0x259F // Block Elements
                | 0x2800..=0x28FF // Braille Patterns
        )
    })
}

fn parse_block_art(lines: &[&str]) -> Option<BlockArt> {
    let non_blank = lines.iter().filter(|l| !is_blank_line(l)).count();
    if non_blank < 8 {
        return None;
    }
    let normalized: Vec<String> = lines
        .iter()
        .map(|line| line.trim_end_matches('\r').replace('\t', "  "))
        .collect();
    let indent = normalized
        .iter()
        .filter(|line| !is_blank_line(line))
        .map(|line| {
            line.chars()
                .take_while(|c| matches!(c, ' ' | '\u{00A0}'))
                .count()
        })
        .min()
        .unwrap_or(0);
    let trimmed: Vec<Vec<char>> = normalized
        .iter()
        .map(|line| {
            let mut chars: Vec<char> = line.chars().skip(indent).collect();
            while chars.last().is_some_and(|c| matches!(c, ' ' | '\u{00A0}')) {
                chars.pop();
            }
            chars
        })
        .collect();
    let cols = trimmed.iter().map(Vec::len).max().unwrap_or(0);
    if cols < 12 {
        return None;
    }

    let mut rows = trimmed.len() * 2;
    let mut bits = vec![false; cols * rows];
    for (line_idx, chars) in trimmed.iter().enumerate() {
        let top_row = line_idx * 2;
        let bot_row = top_row + 1;
        for (col, &ch) in chars.iter().enumerate() {
            let (top, bot) = match ch {
                '█' => (true, true),
                '▀' => (true, false),
                '▄' => (false, true),
                _ => (false, false),
            };
            bits[top_row * cols + col] = top;
            bits[bot_row * cols + col] = bot;
        }
    }

    // 终端深色背景打印的二维码（如微信插件）最顶行通常为全白实心静音区边框（1=白，0=黑）。
    let top_ones = (0..cols).filter(|&c| bits[c]).count();
    let inverted = top_ones * 10 >= cols * 8;
    if inverted {
        // 奇数高度二维码的最后一行常用 `▀` 补齐，其下半像素全为 0，反转前需裁掉该虚拟行。
        if rows > 2 && (0..cols).all(|c| !bits[(rows - 1) * cols + c]) {
            rows -= 1;
            bits.truncate(rows * cols);
        }
        for bit in &mut bits {
            *bit = !*bit;
        }
    }

    Some(BlockArt {
        cols,
        rows,
        dark: bits,
        raw: lines.join("\n"),
    })
}

/// 将纯文本拆分为普通文本段、Unicode 半块矢量矩阵段和等宽终端图形段。
pub(super) fn split_segments(text: &str) -> Vec<Segment> {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut text_buf: Vec<&str> = Vec::new();
    let mut i = 0;

    let flush_text = |buf: &mut Vec<&str>, out: &mut Vec<Segment>| {
        while buf.first().is_some_and(|l| is_blank_line(l)) {
            buf.remove(0);
        }
        while buf.last().is_some_and(|l| is_blank_line(l)) {
            buf.pop();
        }
        if !buf.is_empty() {
            out.push(Segment::Text(buf.join("\n")));
            buf.clear();
        }
    };

    while i < lines.len() {
        if is_half_block_line(lines[i]) {
            let start = i;
            let mut last_block = i;
            let mut j = i + 1;
            while j < lines.len() {
                if is_half_block_line(lines[j]) {
                    last_block = j;
                    j += 1;
                } else if is_blank_line(lines[j]) {
                    j += 1;
                } else {
                    break;
                }
            }
            if let Some(art) = parse_block_art(&lines[start..=last_block]) {
                flush_text(&mut text_buf, &mut out);
                out.push(Segment::BlockArt(art));
                i = last_block + 1;
                continue;
            }
        }

        if has_terminal_graphic_char(lines[i]) {
            let start = i;
            let mut j = i + 1;
            while j < lines.len() && has_terminal_graphic_char(lines[j]) {
                j += 1;
            }
            if j - start >= 2 {
                flush_text(&mut text_buf, &mut out);
                out.push(Segment::MonoArt(lines[start..j].join("\n")));
                i = j;
                continue;
            }
        }

        text_buf.push(lines[i]);
        i += 1;
    }
    flush_text(&mut text_buf, &mut out);
    out
}

fn url_spans(text: &str) -> Vec<(Range<usize>, SpanStyle)> {
    let mut spans = Vec::new();
    let mut pos = 0;
    while pos < text.len() {
        let rest = &text[pos..];
        let next = rest
            .find("https://")
            .into_iter()
            .chain(rest.find("http://"))
            .min();
        let Some(rel) = next else {
            break;
        };
        let start = pos + rel;
        let tail = &text[start..];
        let len = tail
            .find(|c: char| {
                c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '（' | '）' | '，' | '。')
            })
            .unwrap_or(tail.len());
        let mut end = start + len;
        while end > start
            && text[..end]
                .chars()
                .next_back()
                .is_some_and(|c| matches!(c, '.' | ',' | ';' | ':' | ')' | ']'))
        {
            end -= 1;
        }
        if end > start + 8 {
            let url = SharedString::from(text[start..end].to_string());
            spans.push((
                start..end,
                SpanStyle {
                    link: Some(url),
                    ..SpanStyle::default()
                },
            ));
        }
        pos = end.max(start + 1);
    }
    spans
}

fn render_block_art(
    art: BlockArt,
    key: SharedString,
    selection: &Entity<TextSelection>,
) -> AnyElement {
    let cols = art.cols.max(1);
    let rows = art.rows.max(1);
    // 按目标总宽 ~210px 选整数像素模块，兼顾 v1(21x21) 到 v10(57x57) 二维码。
    let cell = (210.0 / cols as f32).floor().clamp(3.0, 6.0);
    let pad = (cell * 3.0).max(12.0);
    let width = cols as f32 * cell + pad * 2.0;
    let height = rows as f32 * cell + pad * 2.0;
    let dark = Rc::new(art.dark);
    let raw = SharedString::from(art.raw);
    let selection = selection.clone();

    div()
        .flex_none()
        .my(px(4.))
        .w(px(width))
        .h(px(height))
        .rounded(px(10.))
        .bg(rgb(0xffffff))
        .overflow_hidden()
        .on_mouse_down(
            MouseButton::Right,
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                let focus = selection.update(cx, |sel, cx| {
                    sel.open_menu(key.clone(), raw.clone(), event.position, cx)
                });
                window.focus(&focus);
                cx.stop_propagation();
            },
        )
        .child(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<gpui::Pixels>, _, window: &mut Window, _| {
                    let origin_x = f32::from(bounds.origin.x) + pad;
                    let origin_y = f32::from(bounds.origin.y) + pad;
                    let black = rgb(0x000000);
                    // 按行合并相邻黑色像素块，消除相邻模块接缝并大幅减少绘制图元数量。
                    for r in 0..rows {
                        let row_start = r * cols;
                        let mut c = 0;
                        while c < cols {
                            if !dark[row_start + c] {
                                c += 1;
                                continue;
                            }
                            let run_start = c;
                            while c < cols && dark[row_start + c] {
                                c += 1;
                            }
                            let quad_bounds = Bounds::new(
                                point(
                                    px(origin_x + run_start as f32 * cell),
                                    px(origin_y + r as f32 * cell),
                                ),
                                size(px((c - run_start) as f32 * cell), px(cell)),
                            );
                            window.paint_quad(fill(quad_bounds, black));
                        }
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

/// 渲染通知或扩展正文：自动升级半块二维码与终端字符画，普通段落保留链接与右键复制。
pub(super) fn render_rich_text(
    base_key: String,
    text: &str,
    selection: &Entity<TextSelection>,
    color: Option<Color>,
) -> AnyElement {
    let segments = split_segments(text);
    if segments.is_empty() {
        return div().into_any_element();
    }
    if segments.len() == 1
        && let Segment::Text(plain) = &segments[0]
    {
        let spans = url_spans(plain);
        let mut el = SelectableText::new(base_key, SharedString::from(plain.clone()), selection)
            .size(LabelSize::Small)
            .spans(spans);
        if let Some(color) = color {
            el = el.color(color);
        }
        return el.into_any_element();
    }

    let mut stack = v_flex().w_full().min_w(px(0.)).gap(px(6.));
    for (idx, seg) in segments.into_iter().enumerate() {
        let key = SharedString::from(format!("{base_key}:seg:{idx}"));
        match seg {
            Segment::Text(plain) => {
                let spans = url_spans(&plain);
                let mut el = SelectableText::new(key, SharedString::from(plain), selection)
                    .size(LabelSize::Small)
                    .spans(spans);
                if let Some(color) = color {
                    el = el.color(color);
                }
                stack = stack.child(el);
            }
            Segment::BlockArt(art) => {
                stack = stack.child(render_block_art(art, key, selection));
            }
            Segment::MonoArt(mono) => {
                let mut el = SelectableText::new(key, SharedString::from(mono), selection)
                    .monospace()
                    .no_wrap()
                    .text_size(px(12.), px(14.));
                if let Some(color) = color {
                    el = el.color(color);
                }
                stack = stack.child(
                    div()
                        .id(("mono-art", idx))
                        .w_full()
                        .overflow_x_scroll()
                        .child(el),
                );
            }
        }
    }
    stack.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_wechat_inverted_half_block_qr_and_preserves_link() {
        // 模拟微信插件发出的反色半块二维码（顶行全白，末行用 `▀` 补齐奇数高度）。
        let mut lines = vec!["请用微信扫码登录:", ""];
        let border = "████████████████";
        let middle = "██  ██    ██  ██";
        let bottom = "▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀";
        lines.push(border);
        lines.extend(std::iter::repeat_n(middle, 7));
        lines.push(bottom);
        lines.push("");
        lines.push("二维码链接: https://liteapp.weixin.qq.com/q/test?a=1");
        let full = lines.join("\n");

        let segs = split_segments(&full);
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[0], Segment::Text("请用微信扫码登录:".into()));
        let Segment::BlockArt(art) = &segs[1] else {
            panic!("expected BlockArt");
        };
        assert_eq!(art.cols, 16);
        // 9 行原本为 18 像素高，末尾 `▀` 下半行全 0 被裁掉，精确还原为 17 像素高。
        assert_eq!(art.rows, 17);
        // 反色后顶行静音区全为白色（dark = false）。
        assert!((0..art.cols).all(|c| !art.dark[c]));
        // 内部空格像素反色后为黑色模块（dark = true）。
        assert!(art.dark[2 * art.cols + 2]);
        assert!(art.dark[2 * art.cols + 3]);
        // 末行（row 16）原本是 `▀` 上半为 1，反色后全白（dark = false），不会出现黑底线。
        assert!((0..art.cols).all(|c| !art.dark[16 * art.cols + c]));

        assert_eq!(
            segs[2],
            Segment::Text("二维码链接: https://liteapp.weixin.qq.com/q/test?a=1".into())
        );
        let spans = url_spans("二维码链接: https://liteapp.weixin.qq.com/q/test?a=1");
        assert_eq!(spans.len(), 1);
        assert_eq!(
            spans[0].1.link.as_ref().map(|s| s.as_ref()),
            Some("https://liteapp.weixin.qq.com/q/test?a=1")
        );
    }

    #[test]
    fn box_drawing_diagrams_become_mono_art_not_qr() {
        let text = "结果：\n┌───┬───┐\n│ A │ B │\n└───┴───┘\n完成";
        let segs = split_segments(text);
        assert_eq!(segs.len(), 3);
        assert!(matches!(segs[0], Segment::Text(_)));
        assert!(matches!(segs[1], Segment::MonoArt(_)));
        assert!(matches!(segs[2], Segment::Text(_)));
    }
}
