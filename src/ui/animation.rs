//! Cheap loading animations and VSync 60 FPS run-state driver.
//!
//! Ordinary spinners tick at 80ms; when the obsidian-gold live activity strip
//! is visible we switch to `AnimationMode::Smooth60` using GPUI's native
//! `window.request_animation_frame()` capped at ~60 FPS on >60Hz panels, and drop
//! back to 0% CPU immediately when idle.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gpui::{Context, Task, Window};

/// 12.5 frames per second: smooth enough for background spinners, a fraction
/// of the cost of display-rate animation. Idle views do not tick at all.
pub const ANIMATION_TICK: Duration = Duration::from_millis(80);
const SMOOTH_MIN_STEP: Duration = Duration::from_millis(14);
const SMOOTH_TARGET: Duration = Duration::from_millis(16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationMode {
    Idle,
    LowPower,
    Smooth60,
}

/// Fraction (0..1) of a cycle of `period`, shared by all components so that
/// every spinner on screen turns in sync.
pub fn phase(period: Duration) -> f32 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    let elapsed = EPOCH.get_or_init(Instant::now).elapsed();
    (elapsed.as_secs_f32() / period.as_secs_f32()).fract()
}

/// Keeps a view re-rendering while it shows loading indicators.
#[derive(Default)]
pub struct AnimationTicker {
    task: Option<Task<()>>,
    low_power: bool,
    last_smooth: Option<Instant>,
}

impl AnimationTicker {
    pub fn set_active<V: 'static>(&mut self, active: bool, cx: &mut Context<V>) {
        if !active {
            self.task = None;
            self.low_power = false;
            self.last_smooth = None;
            return;
        }
        self.last_smooth = None;
        if self.low_power && self.task.is_some() {
            return;
        }
        self.low_power = true;
        self.task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(ANIMATION_TICK).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        }));
    }

    pub fn set_mode<V: 'static>(
        &mut self,
        mode: AnimationMode,
        window: &Window,
        cx: &mut Context<V>,
    ) {
        match mode {
            AnimationMode::Idle => self.set_active(false, cx),
            AnimationMode::LowPower => self.set_active(true, cx),
            AnimationMode::Smooth60 => {
                self.low_power = false;
                let elapsed = self.last_smooth.map(|t| t.elapsed());
                if elapsed.is_none_or(|d| d >= SMOOTH_MIN_STEP) {
                    self.task = None;
                    self.last_smooth = Some(Instant::now());
                    window.request_animation_frame();
                } else if self.task.is_none() {
                    let wait = SMOOTH_TARGET.saturating_sub(elapsed.unwrap_or_default());
                    self.task = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(wait).await;
                        let _ = this.update(cx, |_, cx| cx.notify());
                    }));
                }
            }
        }
    }
}
