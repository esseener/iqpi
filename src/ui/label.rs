//! [INPUT]: 语义颜色、系统文字布局和金箔纹理的字簇采样。
//! [OUTPUT]: 提供安全单行/多行截断排版（ClampedText）、Label 与加载提示。
//! [POS]: 品牌字沿用金箔逐簇着色，所有省略文本走自管重测以避开 gpui runs 残留崩溃。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementId, FontWeight, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, LineFragment, LineWrapper, Pixels, SharedString,
    Size, TextRun, TextStyle, Window, WrappedLine, div, prelude::*, pulsating_between, px,
};

use super::animation::phase;
use super::foil::Foil;
use super::theme::{ActiveTheme as _, Color};

const PULSE_PERIOD: Duration = Duration::from_millis(1600);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelSize {
    Large,
    #[default]
    Default,
    Small,
    XSmall,
}

impl LabelSize {
    pub fn pixels(self) -> Pixels {
        match self {
            LabelSize::Large => px(16.),
            LabelSize::Default => px(14.),
            LabelSize::Small => px(12.),
            LabelSize::XSmall => px(11.),
        }
    }

    pub(crate) fn line_height(self) -> Pixels {
        match self {
            LabelSize::Large => px(22.),
            LabelSize::Default => px(20.),
            LabelSize::Small => px(17.),
            LabelSize::XSmall => px(15.),
        }
    }
}

/// Text with a semantic size and color, like Zed's `ui::Label`.
#[derive(IntoElement)]
pub struct Label {
    text: SharedString,
    size: LabelSize,
    color: Color,
    weight: Option<FontWeight>,
    italic: bool,
    truncate: bool,
    monospace: bool,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            size: LabelSize::default(),
            color: Color::default(),
            weight: None,
            italic: false,
            truncate: false,
            monospace: false,
        }
    }

    pub fn size(mut self, size: LabelSize) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Single line with an ellipsis. The parent must allow shrinking (`min_w(px(0.))`).
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    pub fn monospace(mut self) -> Self {
        self.monospace = true;
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_size(self.size.pixels())
            .line_height(self.size.line_height())
            .text_color(self.color.text(cx))
            .when_some(self.weight, |this, weight| this.font_weight(weight))
            .when(self.italic, |this| this.italic())
            .when(self.monospace, |this| {
                this.font_family(
                    crate::settings::Settings::get(cx)
                        .buffer_font_family
                        .clone(),
                )
            })
            // 用自管 ClampedText 代替 gpui `.line_clamp(1).text_ellipsis()`：
            // 每次宽度重测重建 runs 并校准 UTF-8 边界，避免多字节中文混排截断崩溃。
            .when(self.truncate, |this| {
                let foil = (self.color == Color::Brand).then(|| Foil::on(&cx.theme().colors));
                this.min_w(px(0.)).overflow_hidden().child(ClampedText::new(
                    self.text.clone(),
                    1,
                    foil,
                ))
            })
            .when(!self.truncate, |label| {
                if self.color == Color::Brand {
                    label.child(Foil::on(&cx.theme().colors).text(self.text))
                } else {
                    label.child(self.text)
                }
            })
    }
}

/// A label that breathes while something is in progress. Like [`super::Spinner`],
/// it needs the owning view's [`super::AnimationTicker`] to move.
#[derive(IntoElement)]
pub struct LoadingLabel {
    label: Label,
}

impl LoadingLabel {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            label: Label::new(text).color(Color::Muted),
        }
    }

    pub fn size(mut self, size: LabelSize) -> Self {
        self.label = self.label.size(size);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.label = self.label.color(color);
        self
    }
}

impl RenderOnce for LoadingLabel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let opacity = pulsating_between(0.45, 1.)(phase(PULSE_PERIOD));
        div().opacity(opacity).child(self.label)
    }
}

/// 构造安全省略排版元素。每次重测重建 runs，规避 gpui 0.2.2 中文混排截断 panic。
pub fn clamped_text(text: impl Into<SharedString>, max_lines: usize) -> ClampedText {
    ClampedText::new(text.into(), max_lines, None)
}

#[derive(Clone)]
pub struct ClampedText {
    text: SharedString,
    max_lines: usize,
    foil: Option<Foil>,
}

#[doc(hidden)]
pub struct ClampedLayout {
    lines: Vec<WrappedLine>,
    line_height: Pixels,
    wrap_width: Option<Pixels>,
    size: Size<Pixels>,
}

impl ClampedText {
    pub(crate) fn new(text: SharedString, max_lines: usize, foil: Option<Foil>) -> Self {
        Self {
            text,
            max_lines: max_lines.max(1),
            foil,
        }
    }
}

fn clamp_boundary(text: &str, mut idx: usize) -> usize {
    idx = idx.min(text.len());
    while idx > 0 && !text.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn build_runs(text: &str, style: &TextStyle, foil: Option<Foil>) -> Vec<TextRun> {
    let base = style.to_run(text.len());
    let Some(foil) = foil else {
        return vec![base];
    };
    let mut runs = Vec::new();
    let mut pos = 0usize;
    for (range, hl) in foil.highlights_for(text) {
        let start = clamp_boundary(text, range.start).max(pos);
        let end = clamp_boundary(text, range.end).max(start);
        if start > pos {
            runs.push(TextRun {
                len: start - pos,
                ..base.clone()
            });
        }
        if end > start {
            runs.push(TextRun {
                len: end - start,
                color: hl.color.unwrap_or(base.color),
                ..base.clone()
            });
        }
        pos = end;
    }
    if pos < text.len() {
        runs.push(TextRun {
            len: text.len() - pos,
            ..base.clone()
        });
    }
    if runs.is_empty() {
        runs.push(base);
    }
    runs
}

/// 保证 runs 长度与 `text` 总字节数完全一致且每段起止均为有效 UTF-8 字符边界。
fn sanitize_runs(text: &str, runs: &mut Vec<TextRun>, fallback: &TextRun) {
    let mut pos = 0usize;
    let mut kept = Vec::with_capacity(runs.len().max(1));
    for mut run in runs.drain(..) {
        if run.len == 0 || pos >= text.len() {
            continue;
        }
        let end = clamp_boundary(text, pos.saturating_add(run.len));
        if end > pos {
            run.len = end - pos;
            kept.push(run);
            pos = end;
        }
    }
    if pos < text.len() {
        kept.push(TextRun {
            len: text.len() - pos,
            ..fallback.clone()
        });
    }
    if kept.is_empty() {
        kept.push(TextRun {
            len: text.len(),
            ..fallback.clone()
        });
    }
    *runs = kept;
}

/// 提取字节区间 `[start, end)` 对应的 `TextRun` 切片，保留每段样式颜色。
fn slice_runs(runs: &[TextRun], start: usize, end: usize) -> Vec<TextRun> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    for run in runs {
        let run_start = pos;
        let run_end = pos.saturating_add(run.len);
        pos = run_end;
        let lo = run_start.max(start);
        let hi = run_end.min(end);
        if hi > lo {
            out.push(TextRun {
                len: hi - lo,
                ..run.clone()
            });
        }
    }
    out
}

/// 按显式 `\n` 与折行边界步进至第 `max_lines` 行，仅在末行末尾执行省略截断，避免多行与换行符丢失省略号。
fn clamp_multiline_text(
    text: &SharedString,
    max_lines: usize,
    wrap_width: Option<Pixels>,
    line_wrapper: Option<&mut LineWrapper>,
    mut runs: Vec<TextRun>,
    fallback: &TextRun,
) -> (SharedString, Vec<TextRun>) {
    if text.is_empty() {
        return (text.clone(), runs);
    }
    let Some(w) = wrap_width else {
        let mut line_num = 1usize;
        let mut offset = 0usize;
        for para in text.split('\n') {
            let para_end = offset + para.len();
            if line_num == max_lines {
                if para_end < text.len() {
                    let out = SharedString::from(format!("{}…", &text[..para_end]));
                    let mut clipped = slice_runs(&runs, 0, para_end);
                    clipped.push(TextRun {
                        len: "…".len(),
                        ..fallback.clone()
                    });
                    sanitize_runs(&out, &mut clipped, fallback);
                    return (out, clipped);
                }
                break;
            }
            line_num += 1;
            offset = para_end.saturating_add(1);
        }
        return (text.clone(), runs);
    };
    let Some(wrapper) = line_wrapper else {
        return (text.clone(), runs);
    };

    let mut line_num = 1usize;
    let mut offset = 0usize;
    let mut target_start = None;
    let mut tail_slice = "";
    let mut has_following_nl = false;

    for para in text.split('\n') {
        let para_start = offset;
        let para_end = para_start + para.len();
        let next_nl = para_end < text.len();
        offset = para_end.saturating_add(1);

        let mut breaks: Vec<usize> = wrapper
            .wrap_line(&[LineFragment::text(para)], w)
            .map(|b| b.ix)
            .filter(|&ix| ix > 0 && ix < para.len())
            .collect();
        breaks.push(para.len());

        let mut sub_start = 0usize;
        for (idx, &sub_end) in breaks.iter().enumerate() {
            let more_in_para = idx + 1 < breaks.len();
            if line_num == max_lines {
                if more_in_para || next_nl {
                    target_start = Some(para_start + sub_start);
                    tail_slice = &para[sub_start..];
                    has_following_nl = next_nl;
                }
                break;
            }
            line_num += 1;
            sub_start = sub_end;
        }
        if target_start.is_some() || line_num > max_lines {
            break;
        }
    }

    let Some(abs_start) = target_start else {
        sanitize_runs(text, &mut runs, fallback);
        return (text.clone(), runs);
    };

    let mut combined = slice_runs(&runs, 0, abs_start);
    let mut tail_runs = slice_runs(&runs, abs_start, abs_start + tail_slice.len());
    let mut tail_truncated = if has_following_nl && tail_slice.is_empty() {
        "…".into()
    } else if has_following_nl {
        // 先按实际尾段尝试宽度截断；若未超宽则强制追加省略号并裁齐当前行宽。
        let owned = SharedString::from(tail_slice.to_owned());
        let first = wrapper.truncate_line(owned, w, "…", &mut tail_runs);
        if first.as_ref() != tail_slice {
            first
        } else {
            let candidate = SharedString::from(format!("{tail_slice}…"));
            let mut ext_runs = tail_runs.clone();
            ext_runs.push(TextRun {
                len: "…".len(),
                ..tail_runs
                    .last()
                    .cloned()
                    .unwrap_or_else(|| fallback.clone())
            });
            let bounded = wrapper.truncate_line(candidate, w, "…", &mut ext_runs);
            tail_runs = ext_runs;
            bounded
        }
    } else {
        wrapper.truncate_line(
            SharedString::from(tail_slice.to_owned()),
            w,
            "…",
            &mut tail_runs,
        )
    };
    if !tail_truncated.is_empty()
        && wrapper
            .wrap_line(&[LineFragment::text(tail_truncated.as_ref())], w)
            .next()
            .is_some()
    {
        // `truncate_line` 以 `floor() > w` 判溢，若亚像素精度下仍触发折行则收紧 1px 保住省略号。
        let tight = (w - px(1.)).max(px(0.));
        tail_truncated = wrapper.truncate_line(tail_truncated, tight, "…", &mut tail_runs);
    }
    combined.extend(tail_runs);
    let out = SharedString::from(format!("{}{}", &text[..abs_start], tail_truncated));
    sanitize_runs(&out, &mut combined, fallback);
    (out, combined)
}

impl Element for ClampedText {
    type RequestLayoutState = Rc<RefCell<Option<ClampedLayout>>>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let line_height = text_style
            .line_height
            .to_pixels(font_size.into(), window.rem_size());
        let text = self.text.clone();
        let max_lines = self.max_lines;
        let foil = self.foil;
        // 每次布局独立分配状态，保证 clone() 后的多处实例互不覆盖且不向 paint 泄漏旧 bounds。
        let layout_state: Rc<RefCell<Option<ClampedLayout>>> = Rc::new(RefCell::new(None));

        let layout_id = window.request_measured_layout(Default::default(), {
            let layout_state = layout_state.clone();
            move |known_dimensions, available_space, window, cx| {
                let wrap_width = known_dimensions.width.or(match available_space.width {
                    AvailableSpace::Definite(x) => Some(x),
                    _ => None,
                });

                if let Some(cached) = layout_state.borrow().as_ref()
                    && wrap_width == cached.wrap_width
                {
                    return cached.size;
                }

                // 每次测量重新构造 runs，绝不把上次截断的结果带进下一轮。
                let runs = build_runs(&text, &text_style, foil);
                let base_run = text_style.to_run(0);
                let mut wrapper =
                    wrap_width.map(|_| cx.text_system().line_wrapper(text_style.font(), font_size));
                let (truncated, runs) = clamp_multiline_text(
                    &text,
                    max_lines,
                    wrap_width,
                    wrapper.as_deref_mut(),
                    runs,
                    &base_run,
                );

                let Ok(lines) = window.text_system().shape_text(
                    truncated,
                    font_size,
                    &runs,
                    wrap_width,
                    Some(max_lines),
                ) else {
                    *layout_state.borrow_mut() = Some(ClampedLayout {
                        lines: Vec::new(),
                        line_height,
                        wrap_width,
                        size: Size::default(),
                    });
                    return Size::default();
                };

                let mut size: Size<Pixels> = Size::default();
                for line in &lines {
                    let line_size = line.size(line_height);
                    size.height += line_size.height;
                    size.width = size.width.max(line_size.width).ceil();
                }

                *layout_state.borrow_mut() = Some(ClampedLayout {
                    lines: lines.into_vec(),
                    line_height,
                    wrap_width,
                    size,
                });
                size
            }
        });
        (layout_id, layout_state)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _layout_state: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout_state: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = layout_state.borrow();
        let Some(state) = state.as_ref() else {
            return;
        };
        let text_style = window.text_style();
        let mut line_origin = bounds.origin;
        for line in &state.lines {
            let _ = line.paint_background(
                line_origin,
                state.line_height,
                text_style.text_align,
                Some(bounds),
                window,
                cx,
            );
            let _ = line.paint(
                line_origin,
                state.line_height,
                text_style.text_align,
                Some(bounds),
                window,
                cx,
            );
            line_origin.y += line.size(state.line_height).height;
        }
    }
}

impl IntoElement for ClampedText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_runs_keeps_utf8_boundaries_on_mixed_cjk_after_truncation() {
        let style = TextStyle::default();
        let fallback = style.to_run(0);
        // 典型诱因："AI搜问：…" 先被窄宽度截断到 "…" (len=3)，随后重测原中文串时 byte 3 落在 '搜' 内部。
        let mixed = "AI搜问：人员语义搜索、跨源主题检索与行为回溯";
        let mut runs = vec![style.to_run(3), style.to_run(mixed.len())];
        sanitize_runs(mixed, &mut runs, &fallback);

        let mut offset = 0usize;
        for run in &runs {
            assert!(mixed.is_char_boundary(offset));
            offset += run.len;
            assert!(mixed.is_char_boundary(offset));
        }
        assert_eq!(offset, mixed.len());

        // 空串、已截断、超长 emoji 组合同样保证字节对齐。
        for text in ["", "…", "AI…", "👩‍💻开发\n第二行"] {
            let mut r = vec![style.to_run(1), style.to_run(999)];
            sanitize_runs(text, &mut r, &fallback);
            let sum: usize = r.iter().map(|run| run.len).sum();
            assert_eq!(sum, text.len());
            let mut pos = 0;
            for run in &r {
                pos += run.len;
                assert!(text.is_char_boundary(pos));
            }
        }
    }

    #[test]
    fn build_runs_and_multiline_newline_clamping_preserve_boundaries() {
        let style = TextStyle::default();
        let fallback = style.to_run(0);
        // 超出 96 字簇上限（Foil 采样上限）时尾部回退基础颜色，且总字节长度精确对齐。
        let long_cjk: String = "中文测试".repeat(30);
        let runs = build_runs(&long_cjk, &style, Some(Foil::Natural));
        assert_eq!(runs.iter().map(|r| r.len).sum::<usize>(), long_cjk.len());
        let mut offset = 0usize;
        for run in &runs {
            offset += run.len;
            assert!(long_cjk.is_char_boundary(offset));
        }

        // 含显式 `\n` 时即使用无约束宽度测量也按 max_lines 截断并追加省略号。
        let multi = SharedString::from("第一行内容\n第二行内容\n第三行");
        let base_runs = build_runs(&multi, &style, None);
        let (out1, out1_runs) = clamp_multiline_text(&multi, 1, None, None, base_runs, &fallback);
        assert_eq!(out1.as_ref(), "第一行内容…");
        assert_eq!(out1_runs.iter().map(|r| r.len).sum::<usize>(), out1.len());

        let foil_runs = build_runs(&multi, &style, Some(Foil::Natural));
        let (out2, out2_runs) = clamp_multiline_text(&multi, 2, None, None, foil_runs, &fallback);
        assert_eq!(out2.as_ref(), "第一行内容\n第二行内容…");
        assert_eq!(out2_runs.iter().map(|r| r.len).sum::<usize>(), out2.len());
    }
}
