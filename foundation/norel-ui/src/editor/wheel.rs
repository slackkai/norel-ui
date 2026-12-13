//! Smooth only discrete, vertical wheel notches. GPUI owns pixel gestures, selection
//! autoscroll, horizontal pan, scrollbar dragging and all actual offset clamping.
use super::{CodeEditorState, NorelCodeEditor};
use crate::{active_design_preset, smooth_scroll::SmoothScrollState};
use gpui_kit::{
    Context, DispatchPhase, HitboxBehavior, IntoElement, MouseDownEvent, ScrollDelta, ScrollEvent,
    Styled as _, Window, canvas,
};

use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Wheel {
    spring: Option<SmoothScrollState>,
    queued: bool,
    zoom_pixels: f32,
    last_zoom: Option<Instant>,
}

impl Wheel {
    // High-resolution trackpads produce many small events per gesture.
    fn pixel_steps(&mut self, dy: f32, now: Instant) -> i16 {
        const STEP: f32 = 48.;
        let paused = self
            .last_zoom
            .replace(now)
            .is_some_and(|last| now.saturating_duration_since(last) > Duration::from_millis(250));
        if paused || self.zoom_pixels.signum() != dy.signum() {
            self.zoom_pixels = 0.;
        }
        self.zoom_pixels += dy;
        let steps = (self.zoom_pixels / STEP).clamp(-3., 3.) as i16;
        self.zoom_pixels %= STEP;
        steps
    }
    pub(super) fn cancel(&mut self) {
        self.spring = None;
        self.last_zoom = None;
        self.zoom_pixels = 0.;
    }
}

// Keep large buffers on the native f64 path once an f32 no longer gives subpixel motion.
fn viewport(input: &CodeEditorState) -> Option<(f32, f32)> {
    let height = f32::from(input.input_bounds().size.height);
    let max = input.content_height_f64() - f64::from(height);
    (height > 0. && max > 0.5 && max < 4_194_304.)
        .then(|| (input.scroll_y_f64() as f32, max as f32))
}

impl NorelCodeEditor {
    /// Destination of an active wheel glide, in the same coordinates as scroll_y_f64().
    /// Native pixel scrolling and an idle editor have no pending destination.
    pub fn scroll_target_y(&self) -> Option<f64> {
        self.wheel.spring.as_ref()?.target_y().map(f64::from)
    }

    /// A passive hitbox under the editor. Floating menus and clipped parents take precedence.
    pub(super) fn wheel_layer(cx: &Context<Self>) -> impl IntoElement + use<> {
        let weak = cx.weak_entity();
        canvas(
            |bounds, w, _| w.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hit, w, _| {
                let editor = weak.clone();
                let id = hit.id;
                w.on_mouse_event::<MouseDownEvent>(move |_, phase, w, cx| {
                    if phase == DispatchPhase::Capture && id.should_handle_scroll(w) {
                        let _ = editor.update(cx, |this, _| this.wheel.cancel());
                    }
                });
                w.on_mouse_event::<ScrollEvent>(move |event, phase, w, cx| {
                    if phase == DispatchPhase::Capture && hit.should_handle_scroll(w) {
                        let _ = weak.update(cx, |this, cx| this.wheel_input(event, w, cx));
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }

    fn wheel_input(&mut self, event: &ScrollEvent, w: &mut Window, cx: &mut Context<Self>) {
        let s = self.input.read(cx);
        let m = event.modifiers;
        let delta = event.delta.pixel_delta(gpui_kit::px(1.));
        let dy = f32::from(delta.y);
        if !s.input_bounds().contains(&event.position)
            || f32::from(delta.x).abs() > dy.abs()
            || !dy.is_finite()
            || dy == 0.
            || m.shift
            || m.alt
            || s.is_composing()
        {
            self.wheel.cancel();
            return;
        }
        if m.control || m.platform {
            self.wheel.spring = None;
            let steps = match event.delta {
                ScrollDelta::Lines(_) => {
                    self.wheel.cancel();
                    dy.signum() as i16
                }
                ScrollDelta::Pixels(_) => {
                    self.wheel.pixel_steps(dy, cx.background_executor().now())
                }
            };
            if steps != 0 {
                let remainder = (self.wheel.zoom_pixels, self.wheel.last_zoom);
                self.adjust_zoom(steps, cx);
                (self.wheel.zoom_pixels, self.wheel.last_zoom) = remainder;
            }
            cx.stop_propagation();
            return;
        }
        self.wheel.zoom_pixels = 0.;
        self.wheel.last_zoom = None;
        let ScrollDelta::Lines(lines) = event.delta else {
            self.wheel.cancel();
            return;
        };
        if lines.x != 0. {
            self.wheel.cancel();
            return;
        }
        let (Some((y, limit)), Some(line)) = (viewport(s), s.line_height()) else {
            self.wheel.cancel();
            return;
        };
        if cx.reduce_motion() || !w.is_window_active() {
            self.wheel.cancel();
            return;
        }

        let now = cx.background_executor().now();
        let spring = self
            .wheel
            .spring
            .get_or_insert_with(|| SmoothScrollState::at(y, now));
        if spring.editor_wheel(y, limit, lines.y * f32::from(line), now) {
            cx.stop_propagation();
            if !self.wheel.queued {
                self.wheel.queued = true;
                let ms = active_design_preset(cx)
                    .motion
                    .spring_control
                    .response_ms
                    .clamp(120, 180);
                cx.on_next_frame(w, move |this, w, cx| this.glide(ms, w, cx));
            }
        }
    }

    fn glide(&mut self, ms: u32, w: &mut Window, cx: &mut Context<Self>) {
        self.wheel.queued = false;
        let Some(mut spring) = self.wheel.spring.take() else {
            return;
        };
        if !w.is_window_active() {
            return;
        }
        let Some((y, limit)) = viewport(self.input.read(cx)) else {
            return;
        };
        let now = cx.background_executor().now();
        if let Some((next, active)) = spring.step(y, limit, ms, !cx.reduce_motion(), now) {
            self.input.update(cx, |s, cx| {
                s.scroll_by_y_f64(f64::from(next) - s.scroll_y_f64(), cx)
            });
            if active {
                self.wheel.spring = Some(spring);
                self.wheel.queued = true;
                cx.on_next_frame(w, move |this, w, cx| this.glide(ms, w, cx));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trackpad_zoom_accumulates_and_resets_on_reversal() {
        let mut w = Wheel::default();
        let now = Instant::now();
        assert_eq!(w.pixel_steps(25., now), 0);
        assert_eq!(w.pixel_steps(25., now), 1);
        assert_eq!(w.pixel_steps(-47., now), 0);
        assert_eq!(w.pixel_steps(-2., now), -1);
        assert_eq!(w.pixel_steps(1000., now), 3);
        w.cancel();
        assert_eq!(w.pixel_steps(8., now), 0);
    }

    #[test]
    fn separate_zoom_gestures_do_not_share_partial_steps() {
        let mut w = Wheel::default();
        let now = Instant::now();
        assert_eq!(w.pixel_steps(45., now), 0);
        let next = now + Duration::from_millis(300);
        assert_eq!(w.pixel_steps(5., next), 0);
        assert_eq!(w.pixel_steps(43., next + Duration::from_millis(16)), 1);
    }
}
