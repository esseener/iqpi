//! [INPUT]: 墙钟动画相位、语义颜色、`Foil` 金箔采样、工具名分类与多语言文案。
//! [OUTPUT]: 提供语义阶段枚举 `ActivityPhase`、工具中文短词映射 `humanize_tool_stage`、30×30 GPU 矢量鎏金星环 `ActivityBeacon`、极光玻璃幕与双轨液态金扫光 `ActivityCard`。
//! [POS]: `src/ui/` 的原生高定运行态视觉组件；锁 60 FPS VSync 渲染、零位图与零外部动图依赖，空闲时零帧绘制。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::f32::consts::TAU;
use std::time::Duration;

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Corners, FontWeight, Hsla, PathBuilder, Pixels, Point,
    SharedString, Window, canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*,
    px, size,
};

use super::animation::phase;
use super::prelude::*;

const THINKING_PERIOD: Duration = Duration::from_millis(1600);
const TOOL_PERIOD: Duration = Duration::from_millis(1250);
const WRITING_PERIOD: Duration = Duration::from_millis(1150);
const PULSE_PERIOD: Duration = Duration::from_millis(1800);
const AURORA_PERIOD: Duration = Duration::from_millis(3400);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityPhase {
    Preparing,
    Thinking,
    Tool,
    Writing,
    Retrying,
}

#[derive(Clone, Copy)]
struct GoldPalette {
    champagne: Hsla,
    gold: Hsla,
    amber: Hsla,
}

impl GoldPalette {
    fn for_phase(phase_kind: ActivityPhase, cx: &App) -> Self {
        let colors = &cx.theme().colors;
        let dark = colors.is_wallpaper_mode() || colors.editor_background.l < 0.5;
        if phase_kind == ActivityPhase::Retrying {
            return Self {
                champagne: Hsla {
                    h: 39. / 360.,
                    s: 0.96,
                    l: if dark { 0.84 } else { 0.52 },
                    a: 1.0,
                },
                gold: colors.warning,
                amber: colors.warning.opacity(0.65),
            };
        }
        let gold = colors.gold();
        Self {
            champagne: Hsla {
                h: 43. / 360.,
                s: 0.94,
                l: if dark { 0.88 } else { 0.54 },
                a: 1.0,
            },
            gold,
            amber: Hsla {
                h: 36. / 360.,
                s: 0.80,
                l: if dark { 0.46 } else { 0.34 },
                a: 1.0,
            },
        }
    }
}

fn is_mcp_tool(lower: &str) -> bool {
    lower.starts_with("mcp__") || lower.starts_with("mcp_")
}

/// 将繁杂英文工具名映射为面向用户的简明中文动作词；原始工具名仅留给「查看过程」明细。
pub fn humanize_tool_stage(name: &str, is_subagent: bool) -> String {
    if is_subagent {
        return t!("activity-tool-subagent");
    }
    let lower = name.trim().to_ascii_lowercase();
    if is_mcp_tool(&lower) {
        return t!("activity-tool-mcp");
    }
    match lower.as_str() {
        "read" | "ls" | "view_file" | "read_file" | "cat" | "list_dir" => {
            t!("activity-tool-read")
        }
        "edit" | "write" | "patch" | "apply_patch" | "replace" | "multi_edit" | "str_replace"
        | "str_replace_editor" | "create_file" | "write_file" | "edit_file" => {
            t!("activity-tool-edit")
        }
        "bash" | "bash (manual)" | "shell" | "run_command" | "exec" | "powershell" | "cmd"
        | "terminal" => t!("activity-tool-command"),
        "grep" | "find" | "glob" | "search" | "web_search" | "search_web" | "rg" | "ripgrep" => {
            t!("activity-tool-search")
        }
        "fetch" | "web_fetch" | "browser" | "curl" | "http" | "open_url" | "fetch_url" => {
            t!("activity-tool-web")
        }
        _ => t!("activity-tool-generic"),
    }
}

struct ArcSpec {
    center: Point<Pixels>,
    radius: f32,
    from_turn: f32,
    to_turn: f32,
    width: f32,
    color: Hsla,
    closed: bool,
}

/// 零堆分配圆弧路径绘制（多边形近似弧段，适合高频 60 FPS 刷新）。
fn stroke_arc(spec: ArcSpec, window: &mut Window) {
    let mut pts = [Point::default(); 9];
    let steps = if spec.closed { 8 } else { 5 };
    for (idx, pt) in pts.iter_mut().take(steps + 1).enumerate() {
        let angle = (spec.from_turn + (spec.to_turn - spec.from_turn) * idx as f32 / steps as f32)
            * TAU
            - std::f32::consts::FRAC_PI_2;
        *pt = point(
            spec.center.x + px(spec.radius * angle.cos()),
            spec.center.y + px(spec.radius * angle.sin()),
        );
    }
    let mut builder = PathBuilder::stroke(px(spec.width));
    builder.add_polygon(&pts[..=steps], spec.closed);
    if let Ok(path) = builder.build() {
        window.paint_path(path, spec.color);
    }
}

struct GlowDot {
    center: Point<Pixels>,
    angle_turn: f32,
    orbit_radius: f32,
    dot_radius: f32,
    core: Hsla,
    glow: Hsla,
    blur: f32,
}

fn paint_glow_dot(dot: GlowDot, window: &mut Window) {
    let angle = dot.angle_turn * TAU - std::f32::consts::FRAC_PI_2;
    let cx = dot.center.x + px(dot.orbit_radius * angle.cos());
    let cy = dot.center.y + px(dot.orbit_radius * angle.sin());
    let rect = Bounds::new(
        point(cx - px(dot.dot_radius), cy - px(dot.dot_radius)),
        size(px(dot.dot_radius * 2.0), px(dot.dot_radius * 2.0)),
    );
    window.paint_shadows(
        rect,
        Corners::all(px(dot.dot_radius)),
        &[BoxShadow {
            color: dot.glow,
            offset: point(px(0.), px(0.)),
            blur_radius: px(dot.blur),
            spread_radius: px(0.5),
        }],
    );
    window.paint_quad(fill(rect, dot.core).corner_radii(px(dot.dot_radius)));
}

/// 30×30 原生 GPU 矢量「鎏金星环」动态徽章。
#[derive(IntoElement)]
pub struct ActivityBeacon {
    phase: ActivityPhase,
}

impl ActivityBeacon {
    pub fn new(phase: ActivityPhase) -> Self {
        Self { phase }
    }
}

impl RenderOnce for ActivityBeacon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let kind = self.phase;
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let pal = GoldPalette::for_phase(kind, cx);
                match kind {
                    ActivityPhase::Thinking => paint_thinking_halo(bounds, pal, window),
                    ActivityPhase::Tool => paint_tool_comets(bounds, pal, window),
                    ActivityPhase::Writing => paint_writing_silk_waves(bounds, pal, window),
                    ActivityPhase::Preparing | ActivityPhase::Retrying => {
                        paint_pulse_ripples(bounds, pal, window)
                    }
                }
            },
        )
        .flex_none()
        .size(px(30.))
    }
}

fn paint_thinking_halo(bounds: Bounds<Pixels>, pal: GoldPalette, window: &mut Window) {
    let center = bounds.center();
    let head = phase(THINKING_PERIOD);
    stroke_arc(
        ArcSpec {
            center,
            radius: 11.4,
            from_turn: 0.0,
            to_turn: 1.0,
            width: 1.1,
            color: pal.amber.opacity(0.24),
            closed: true,
        },
        window,
    );

    // 外圈顺时针鎏金彗星弧（5 段渐亮增粗）
    let segs = 5;
    let span = 0.42_f32;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32;
        let t1 = (i + 1) as f32 / segs as f32;
        let tint = if i >= 3 { pal.champagne } else { pal.gold };
        stroke_arc(
            ArcSpec {
                center,
                radius: 11.4,
                from_turn: head - span * (1.0 - t0),
                to_turn: head - span * (1.0 - t1),
                width: 1.2 + t1 * 1.1,
                color: tint.opacity(0.22 + t1 * 0.72),
                closed: false,
            },
            window,
        );
    }
    paint_glow_dot(
        GlowDot {
            center,
            angle_turn: head,
            orbit_radius: 11.4,
            dot_radius: 1.7,
            core: pal.champagne,
            glow: pal.gold.opacity(0.65),
            blur: 6.0,
        },
        window,
    );

    // 内圈逆时针细金弧
    let inner_head = (-head * 1.35).rem_euclid(1.0);
    for i in 0..4 {
        let t0 = i as f32 / 4.0;
        let t1 = (i + 1) as f32 / 4.0;
        stroke_arc(
            ArcSpec {
                center,
                radius: 7.0,
                from_turn: inner_head + 0.34 * (1.0 - t1),
                to_turn: inner_head + 0.34 * (1.0 - t0),
                width: 1.15,
                color: pal.gold.opacity(0.22 + t1 * 0.56),
                closed: false,
            },
            window,
        );
    }

    // 中心呼吸白金星核
    let breath = (head * TAU).sin() * 0.5 + 0.5;
    let core_r = 2.0 + breath * 1.0;
    let rect = Bounds::new(
        point(center.x - px(core_r), center.y - px(core_r)),
        size(px(core_r * 2.0), px(core_r * 2.0)),
    );
    window.paint_shadows(
        rect,
        Corners::all(px(core_r)),
        &[BoxShadow {
            color: pal.gold.opacity(0.35 + breath * 0.35),
            offset: point(px(0.), px(0.)),
            blur_radius: px(6.5),
            spread_radius: px(0.5),
        }],
    );
    window.paint_quad(
        fill(rect, pal.champagne.opacity(0.82 + breath * 0.16)).corner_radii(px(core_r)),
    );
}

fn paint_tool_comets(bounds: Bounds<Pixels>, pal: GoldPalette, window: &mut Window) {
    let center = bounds.center();
    let t = phase(TOOL_PERIOD);
    stroke_arc(
        ArcSpec {
            center,
            radius: 11.4,
            from_turn: 0.0,
            to_turn: 1.0,
            width: 1.1,
            color: pal.amber.opacity(0.22),
            closed: true,
        },
        window,
    );
    stroke_arc(
        ArcSpec {
            center,
            radius: 6.2,
            from_turn: 0.0,
            to_turn: 1.0,
            width: 0.9,
            color: pal.gold.opacity(0.16),
            closed: true,
        },
        window,
    );

    for offset in [0.0_f32, 0.5_f32] {
        let head = (t + offset).fract();
        for i in 0..4 {
            let k0 = i as f32 / 4.0;
            let k1 = (i + 1) as f32 / 4.0;
            stroke_arc(
                ArcSpec {
                    center,
                    radius: 11.4,
                    from_turn: head - 0.25 * (1.0 - k0),
                    to_turn: head - 0.25 * (1.0 - k1),
                    width: 1.2 + k1 * 1.0,
                    color: pal.gold.opacity(0.20 + k1 * 0.72),
                    closed: false,
                },
                window,
            );
        }
        paint_glow_dot(
            GlowDot {
                center,
                angle_turn: head,
                orbit_radius: 11.4,
                dot_radius: 1.8,
                core: pal.champagne,
                glow: pal.gold.opacity(0.68),
                blur: 6.5,
            },
            window,
        );
    }

    let core_r = 2.0 + (t * TAU).cos().abs() * 0.6;
    let core = Bounds::new(
        point(center.x - px(core_r), center.y - px(core_r)),
        size(px(core_r * 2.0), px(core_r * 2.0)),
    );
    window.paint_quad(fill(core, pal.gold.opacity(0.9)).corner_radii(px(core_r)));
}

fn paint_writing_silk_waves(bounds: Bounds<Pixels>, pal: GoldPalette, window: &mut Window) {
    let t = phase(WRITING_PERIOD) * TAU;
    let count = 7usize;
    let bar_w = 2.2_f32;
    let gap = 1.6_f32;
    let total_w = count as f32 * bar_w + (count - 1) as f32 * gap;
    let start_x = f32::from(bounds.left()) + (f32::from(bounds.size.width) - total_w) * 0.5;
    let center_y = f32::from(bounds.top()) + f32::from(bounds.size.height) * 0.5;

    for i in 0..count {
        let norm = (i as f32 - 3.0) / 3.0;
        let envelope = 1.0 - norm * norm * 0.52;
        let wave = ((t + i as f32 * 0.72).sin() * 0.65 + (t * 1.6 - i as f32 * 0.45).sin() * 0.35)
            * 0.5
            + 0.5;
        let h = (4.0 + wave * 14.0) * envelope;
        let x = start_x + i as f32 * (bar_w + gap);
        let rect = Bounds::new(point(px(x), px(center_y - h * 0.5)), size(px(bar_w), px(h)));
        let color = if wave > 0.62 {
            pal.champagne.opacity(0.75 + wave * 0.23)
        } else {
            pal.gold.opacity(0.45 + wave * 0.45)
        };
        if i == 3 {
            window.paint_shadows(
                rect,
                Corners::all(px(1.1)),
                &[BoxShadow {
                    color: pal.gold.opacity(0.38),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(5.0),
                    spread_radius: px(0.),
                }],
            );
        }
        window.paint_quad(fill(rect, color).corner_radii(px(1.1)));
    }
}

fn paint_pulse_ripples(bounds: Bounds<Pixels>, pal: GoldPalette, window: &mut Window) {
    let center = bounds.center();
    let p = phase(PULSE_PERIOD);
    for shift in [0.0_f32, 0.5_f32] {
        let k = (p + shift).fract();
        let eased = 1.0 - (1.0 - k).powi(3);
        let r = 3.5 + eased * 9.5;
        let alpha = (1.0 - k).powi(2) * 0.68;
        if alpha > 0.02 {
            stroke_arc(
                ArcSpec {
                    center,
                    radius: r,
                    from_turn: 0.0,
                    to_turn: 1.0,
                    width: 1.4,
                    color: pal.gold.opacity(alpha),
                    closed: true,
                },
                window,
            );
        }
    }
    let core_r = 2.6 + (p * TAU).sin() * 0.5;
    let rect = Bounds::new(
        point(center.x - px(core_r), center.y - px(core_r)),
        size(px(core_r * 2.0), px(core_r * 2.0)),
    );
    window.paint_shadows(
        rect,
        Corners::all(px(core_r)),
        &[BoxShadow {
            color: pal.gold.opacity(0.55),
            offset: point(px(0.), px(0.)),
            blur_radius: px(6.0),
            spread_radius: px(0.5),
        }],
    );
    window.paint_quad(fill(rect, pal.champagne.opacity(0.95)).corner_radii(px(core_r)));
}

struct SlidingBeam {
    track_left: f32,
    track_width: f32,
    y: f32,
    height: f32,
    center_norm: f32,
    half_width_norm: f32,
    edge_color: Hsla,
    peak_color: Hsla,
    glow_color: Option<Hsla>,
}

fn paint_sliding_beam(beam: SlidingBeam, window: &mut Window) {
    let track_right = beam.track_left + beam.track_width;
    let beam_center = beam.track_left + beam.center_norm * beam.track_width;
    let half_px = beam.track_width * beam.half_width_norm;
    let left_start = (beam_center - half_px).max(beam.track_left);
    let mid = beam_center.clamp(beam.track_left, track_right);
    let right_end = (beam_center + half_px).min(track_right);

    if mid - left_start > 1.0 {
        let rect = Bounds::new(
            point(px(left_start), px(beam.y)),
            size(px(mid - left_start), px(beam.height)),
        );
        window.paint_quad(fill(
            rect,
            linear_gradient(
                90.,
                linear_color_stop(beam.edge_color, 0.),
                linear_color_stop(beam.peak_color, 1.),
            ),
        ));
    }
    if right_end - mid > 1.0 {
        let rect = Bounds::new(
            point(px(mid), px(beam.y)),
            size(px(right_end - mid), px(beam.height)),
        );
        window.paint_quad(fill(
            rect,
            linear_gradient(
                90.,
                linear_color_stop(beam.peak_color, 0.),
                linear_color_stop(beam.edge_color, 1.),
            ),
        ));
    }
    if let Some(glow) = beam.glow_color {
        let glow_l = (beam_center - 16.0).max(beam.track_left);
        let glow_r = (beam_center + 16.0).min(track_right);
        if glow_r - glow_l > 2.0 {
            let glow_rect = Bounds::new(
                point(px(glow_l), px(beam.y)),
                size(px(glow_r - glow_l), px(beam.height)),
            );
            window.paint_shadows(
                glow_rect,
                Corners::all(px(beam.height * 0.5)),
                &[BoxShadow {
                    color: glow,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(8.0),
                    spread_radius: px(1.0),
                }],
            );
        }
    }
}

/// 整卡极光玻璃幕 + 上下双轨液态鎏金扫光背景层。
fn card_aurora_backdrop(phase_kind: ActivityPhase) -> AnyElement {
    let rail_period = match phase_kind {
        ActivityPhase::Thinking => Duration::from_millis(2400),
        ActivityPhase::Tool => Duration::from_millis(1650),
        _ => Duration::from_millis(2000),
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w < 24. || h < 12. {
                return;
            }
            let pal = GoldPalette::for_phase(phase_kind, cx);
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());

            // 1. 底层漫反射极光玻璃幕（平滑往返，无硬边）
            let aurora_t = (phase(AURORA_PERIOD) * TAU).sin() * -0.5 + 0.5;
            let aurora_center = 0.14 + aurora_t * 0.72;
            paint_sliding_beam(
                SlidingBeam {
                    track_left: left,
                    track_width: w,
                    y: top,
                    height: h,
                    center_norm: aurora_center,
                    half_width_norm: 0.26,
                    edge_color: pal.gold.opacity(0.0),
                    peak_color: pal.gold.opacity(0.09),
                    glow_color: None,
                },
                window,
            );

            // 2. 底部主液态金扫光轨（2px）
            let rail_l = left + 14.0;
            let rail_w = (w - 28.0).max(8.0);
            let bot_y = top + h - 2.0;
            let track = Bounds::new(point(px(rail_l), px(bot_y)), size(px(rail_w), px(2.0)));
            window.paint_quad(fill(track, pal.amber.opacity(0.16)).corner_radii(px(1.0)));

            let p_bot = phase(rail_period);
            let c_bot = -0.18 + p_bot * 1.36;
            let fade_bot = (c_bot * (1.0 - c_bot) * 4.0).clamp(0.25, 1.0);
            paint_sliding_beam(
                SlidingBeam {
                    track_left: rail_l,
                    track_width: rail_w,
                    y: bot_y,
                    height: 2.0,
                    center_norm: c_bot,
                    half_width_norm: 0.22,
                    edge_color: pal.amber.opacity(0.0),
                    peak_color: pal.champagne.opacity(0.92 * fade_bot),
                    glow_color: Some(pal.gold.opacity(0.45 * fade_bot)),
                },
                window,
            );

            // 3. 顶部反向微光金轨（1px）
            let top_l = left + 18.0;
            let top_w = (w - 36.0).max(8.0);
            let p_top = (p_bot + 0.5).fract();
            let c_top = 1.18 - p_top * 1.36;
            let fade_top = (c_top * (1.0 - c_top) * 4.0).clamp(0.20, 1.0);
            paint_sliding_beam(
                SlidingBeam {
                    track_left: top_l,
                    track_width: top_w,
                    y: top,
                    height: 1.0,
                    center_norm: c_top,
                    half_width_norm: 0.18,
                    edge_color: pal.gold.opacity(0.0),
                    peak_color: pal.champagne.opacity(0.48 * fade_top),
                    glow_color: None,
                },
                window,
            );
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 普通会话与微信专用标签共用的黑曜石鎏金高定运行态胶囊卡。
pub struct ActivityCard {
    phase: ActivityPhase,
    label: SharedString,
    elapsed: Option<String>,
    tool_count: usize,
    trailing: Option<AnyElement>,
    extra_body: Option<AnyElement>,
    max_width: Option<Pixels>,
}

impl ActivityCard {
    pub fn new(phase: ActivityPhase, label: impl Into<SharedString>) -> Self {
        Self {
            phase,
            label: label.into(),
            elapsed: None,
            tool_count: 0,
            trailing: None,
            extra_body: None,
            max_width: None,
        }
    }

    pub fn elapsed(mut self, elapsed: Option<String>) -> Self {
        self.elapsed = elapsed;
        self
    }

    pub fn tool_count(mut self, count: usize) -> Self {
        self.tool_count = count;
        self
    }

    pub fn trailing(mut self, trailing: Option<AnyElement>) -> Self {
        self.trailing = trailing;
        self
    }

    pub fn extra_body(mut self, body: Option<AnyElement>) -> Self {
        self.extra_body = body;
        self
    }

    pub fn max_width(mut self, width: Option<Pixels>) -> Self {
        self.max_width = width;
        self
    }

    pub fn render(self, cx: &App) -> AnyElement {
        let colors = &cx.theme().colors;
        let phase_kind = self.phase;
        let header = h_flex()
            .w_full()
            .min_w(px(0.))
            .gap(px(10.))
            .pl(px(12.))
            .pr(px(10.))
            .min_h(px(42.))
            .child(ActivityBeacon::new(phase_kind))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(self.label)
                        .size(LabelSize::Small)
                        .weight(FontWeight::MEDIUM)
                        .truncate(),
                ),
            )
            .when_some(self.elapsed, |bar, time| {
                bar.child(Label::new(time).size(LabelSize::XSmall).color(Color::Muted))
            })
            .when(self.tool_count > 0, |bar| {
                bar.child(
                    Label::new(t!("chat-process-tools", count = self.tool_count))
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                )
            })
            .children(self.trailing);

        v_flex()
            .relative()
            .min_w(px(0.))
            .w_full()
            .overflow_hidden()
            .when_some(self.max_width, |card, width| card.max_w(width))
            .map(|bar| colors.reply_with_radius(bar, 15.))
            .child(card_aurora_backdrop(phase_kind))
            .child(header)
            .when_some(self.extra_body, |card, body| {
                card.child(
                    div()
                        .w_full()
                        .min_w(px(0.))
                        .px(px(12.))
                        .pb(px(10.))
                        .child(body),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn humanize_tool_stage_maps_categories_case_insensitively() {
        assert_eq!(
            humanize_tool_stage("Read_File", false),
            t!("activity-tool-read")
        );
        assert_eq!(
            humanize_tool_stage("EDIT_FILE", false),
            t!("activity-tool-edit")
        );
        assert_eq!(
            humanize_tool_stage("bash", false),
            t!("activity-tool-command")
        );
        assert_eq!(
            humanize_tool_stage("ripgrep", false),
            t!("activity-tool-search")
        );
        assert_eq!(
            humanize_tool_stage("web_fetch", false),
            t!("activity-tool-web")
        );
        assert_eq!(
            humanize_tool_stage("mcp__dingtalk__send", false),
            t!("activity-tool-mcp")
        );
        assert_eq!(
            humanize_tool_stage("bash", true),
            t!("activity-tool-subagent")
        );
        assert_eq!(
            humanize_tool_stage("custom_unknown_xyz", false),
            t!("activity-tool-generic")
        );
    }
}
