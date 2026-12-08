//! State, physics, and zero-`paint_path` GPU-SDF rendering helpers for the six
//! [`norel_design::spec::InteractionSignature`] modes in [`crate::feedback::NorelFeedbackLayer`].

use std::time::Instant;

use gpui_kit::{
    BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, Point, SpringState, Window, fill, point, px,
    quad, size, transparent_black,
};
use norel_design::spec::SpringSpec;

use crate::feedback_geom::{CornerRadii, RippleQuad, compute_ripple_quad};
use crate::switch_physics::{spring_config_from_spec, step_switch_spring};

pub(crate) const SPOTLIGHT_MOVE_EPSILON_PX: f32 = 0.75;
/// Number of smooth Gaussian-falloff concentric SDF rings for `SpecularSpotlight`.
pub(crate) const SPOTLIGHT_RING_COUNT: usize = 18;
/// Radial Gaussian steepness (`exp(-2.6 * t^2)`) for `SpecularSpotlight` falloff.
const SPOTLIGHT_GAUSSIAN_K: f32 = 2.6;
pub(crate) const INK_REVEAL_DURATION_MS: f32 = 180.0;

const REST_SPRING: SpringState = SpringState {
    position: 0.0,
    velocity: 0.0,
};

fn clamped_dt(now: Instant, prev: Instant) -> f32 {
    now.saturating_duration_since(prev)
        .as_secs_f32()
        .clamp(0.0, 0.05)
}

fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn corners_from(r: CornerRadii) -> Corners<Pixels> {
    Corners {
        top_left: px(r.top_left),
        top_right: px(r.top_right),
        bottom_right: px(r.bottom_right),
        bottom_left: px(r.bottom_left),
    }
}

fn valid_spotlight(w: f32, h: f32, cx: f32, cy: f32, r: f32, a: f32) -> bool {
    [w, h, cx, cy, r, a].into_iter().all(f32::is_finite)
        && w > 2.0
        && h > 2.0
        && r > 2.0
        && a > 0.001
}

/// Keyed analytic spring store driving tactile press compression & rebound for `ElasticRipple`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PressSpringStore {
    pub spring: SpringState,
    pub target: f32,
    pub updated_at: Instant,
}

impl PressSpringStore {
    #[must_use]
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            spring: REST_SPRING,
            target: 0.0,
            updated_at: now,
        }
    }

    pub(crate) fn set_target(&mut self, target: f32, now: Instant) -> bool {
        let clamped = target.clamp(0.0, 1.0);
        if (self.target - clamped).abs() <= f32::EPSILON && self.is_settled() {
            return false;
        }
        if self.spring.velocity.abs() <= 0.02 {
            self.updated_at = now;
        }
        self.target = clamped;
        true
    }

    #[must_use]
    pub(crate) fn is_settled(&self) -> bool {
        (self.spring.position - self.target).abs() <= 0.002 && self.spring.velocity.abs() <= 0.02
    }

    pub(crate) fn step(&mut self, spec: SpringSpec, now: Instant) -> (f32, bool) {
        if self.is_settled() {
            self.spring = SpringState {
                position: self.target,
                velocity: 0.0,
            };
            return (self.spring.position, true);
        }
        let dt = clamped_dt(now, self.updated_at);
        self.updated_at = now;
        let (next, settled) =
            step_switch_spring(spring_config_from_spec(spec), self.spring, self.target, dt);
        self.spring = next;
        (next.position, settled)
    }
}

/// Keyed state for `InkCrossFade` centered `2px` bottom warm-ink underline.
#[derive(Clone, Copy, Debug)]
pub(crate) struct InkRevealState {
    pub hovered: bool,
    pub pressed: bool,
    pub progress: f32,
    pub target: f32,
    pub updated_at: Instant,
}

impl InkRevealState {
    #[must_use]
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            hovered: false,
            pressed: false,
            progress: 0.0,
            target: 0.0,
            updated_at: now,
        }
    }

    pub(crate) fn set_state(&mut self, hovered: bool, pressed: bool, now: Instant) -> bool {
        let next_pressed = hovered && pressed;
        let next_target = if hovered { 1.0 } else { 0.0 };
        if (self.hovered, self.pressed, self.target) == (hovered, next_pressed, next_target) {
            return false;
        }
        self.hovered = hovered;
        self.pressed = next_pressed;
        self.target = next_target;
        self.updated_at = now;
        true
    }

    pub(crate) fn step(&mut self, now: Instant, instant: bool) -> (f32, bool, bool) {
        if instant || (self.progress - self.target).abs() <= 0.002 {
            self.progress = self.target;
            self.updated_at = now;
            return (smoothstep(self.progress), self.pressed, true);
        }
        let dt = clamped_dt(now, self.updated_at);
        self.updated_at = now;
        let step = (dt * 1000.0) / INK_REVEAL_DURATION_MS;
        let p = if self.progress.is_finite() {
            self.progress
        } else {
            0.0
        }
        .clamp(0.0, 1.0);
        let next = if p < self.target {
            (p + step).min(self.target)
        } else {
            (p - step).max(self.target)
        };
        let settled = (next - self.target).abs() <= 0.002;
        self.progress = if settled { self.target } else { next };
        (smoothstep(self.progress), self.pressed, settled)
    }
}

/// Keyed event-driven cursor state for `SpecularSpotlight` (NEVER requests animation frames).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpotlightState {
    pub bounds: Option<Bounds<Pixels>>,
    pub hovered: bool,
    pub cursor_local: Option<(f32, f32)>,
}

impl SpotlightState {
    pub(crate) fn set_hovered(&mut self, hovered: bool) -> bool {
        let prev = (self.hovered, self.cursor_local);
        self.hovered = hovered;
        if !hovered {
            self.cursor_local = None;
        }
        (self.hovered, self.cursor_local) != prev
    }

    pub(crate) fn update_cursor(&mut self, window_pos: Point<Pixels>) -> bool {
        let Some(bounds) = self.bounds else {
            return false;
        };
        let (lx, ly) = (
            f32::from(window_pos.x - bounds.origin.x),
            f32::from(window_pos.y - bounds.origin.y),
        );
        if !lx.is_finite() || !ly.is_finite() {
            return false;
        }
        let moved = self
            .cursor_local
            .is_none_or(|(px_x, px_y)| (lx - px_x).hypot(ly - px_y) >= SPOTLIGHT_MOVE_EPSILON_PX);
        if moved || !self.hovered {
            self.hovered = true;
            self.cursor_local = Some((lx, ly));
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpotlightRing {
    pub quad: RippleQuad,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RimHighlight {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub alpha: f32,
}

/// Computes 18 smooth Gaussian-falloff (`exp(-2.6 * t^2)`) strictly-contained GPU SDF quads
/// for `SpecularSpotlight` with equal incremental composite steps and zero `FastRoundedClip`.
#[must_use]
pub(crate) fn compute_spotlight_rings(
    w: f32,
    h: f32,
    radii: CornerRadii,
    cx: f32,
    cy: f32,
    radius: f32,
    spotlight_alpha: f32,
) -> Vec<SpotlightRing> {
    if !valid_spotlight(w, h, cx, cy, radius, spotlight_alpha) {
        return Vec::new();
    }
    let inset = if radii.has_rounding() && w > 4.0 && h > 4.0 {
        0.5_f32
    } else {
        0.0
    };
    let (dw, dh) = ((w - inset * 2.0).max(1.0), (h - inset * 2.0).max(1.0));
    let dr = radii.inset(inset).clamped(dw, dh);
    let (lx, ly) = ((cx - inset).clamp(0.0, dw), (cy - inset).clamp(0.0, dh));
    let peak = spotlight_alpha.clamp(0.0, 0.45);
    let tail = (-SPOTLIGHT_GAUSSIAN_K).exp();
    let span = 1.0 - tail;
    let count = SPOTLIGHT_RING_COUNT as f32;
    let mut rings = Vec::with_capacity(SPOTLIGHT_RING_COUNT);
    let mut prev_composite = 0.0_f32;
    for i in 0..SPOTLIGHT_RING_COUNT {
        let g = tail + span * (i as f32 / count);
        let scale = (-g.ln() / SPOTLIGHT_GAUSSIAN_K).max(0.0).sqrt();
        let target = peak * (i + 1) as f32 / count;
        let alpha = ((target - prev_composite) / (1.0 - prev_composite)).clamp(0.0, 0.45);
        if alpha > 0.0
            && let Some(mut rq) = compute_ripple_quad(dw, dh, dr, lx, ly, radius * scale)
        {
            rq.x += inset;
            rq.y += inset;
            prev_composite = 1.0 - (1.0 - prev_composite) * (1.0 - alpha);
            rings.push(SpotlightRing { quad: rq, alpha });
        }
    }
    rings
}

/// Computes near-cursor `1px` edge highlight segments strictly clipped between corner arcs,
/// attenuated by `exp(-dist_edge / (0.65 * r))`.
#[must_use]
pub(crate) fn compute_rim_highlights(
    w: f32,
    h: f32,
    radii: CornerRadii,
    cx: f32,
    cy: f32,
    radius: f32,
    peak_alpha: f32,
) -> Vec<RimHighlight> {
    if !valid_spotlight(w, h, cx, cy, radius, peak_alpha) || peak_alpha <= 0.01 {
        return Vec::new();
    }
    let c = radii.clamped(w, h);
    let (decay, span) = ((0.65 * radius).max(8.0), (0.75 * radius).max(16.0));
    let mut out = Vec::with_capacity(4);
    let edges = [
        (true, 0.0, cy, cx, c.top_left, w - c.top_right),
        (true, h - 1.0, h - cy, cx, c.bottom_left, w - c.bottom_right),
        (false, 0.0, cx, cy, c.top_left, h - c.bottom_left),
        (false, w - 1.0, w - cx, cy, c.top_right, h - c.bottom_right),
    ];
    for (horiz, fixed, dist, coord, min_c, max_c) in edges {
        let (a, b) = ((coord - span).max(min_c), (coord + span).min(max_c));
        let alpha = (peak_alpha * (-dist.max(0.0) / decay).exp()).clamp(0.0, 0.85);
        if b - a >= 2.0 && alpha >= 0.015 {
            let (x, y, width, height) = if horiz {
                (a, fixed.max(0.0), b - a, 1.0)
            } else {
                (fixed.max(0.0), a, 1.0, b - a)
            };
            out.push(RimHighlight {
                x,
                y,
                width,
                height,
                alpha,
            });
        }
    }
    out
}

/// Computes the centered `2px` bottom warm-ink underline quad expanding `28% -> 100%`.
#[must_use]
pub(crate) fn compute_ink_underline_quad(
    w: f32,
    h: f32,
    radii: CornerRadii,
    eased: f32,
    pressed: bool,
) -> Option<(RippleQuad, f32)> {
    if ![w, h, eased].into_iter().all(f32::is_finite) || w <= 4.0 || h <= 2.0 || eased <= 0.005 {
        return None;
    }
    let c = radii.clamped(w, h);
    let pad_l = (c.bottom_left * 0.6).min(w * 0.2);
    let pad_r = (c.bottom_right * 0.6).min(w * 0.2);
    let usable_w = (w - pad_l - pad_r).max(2.0);
    let bar_w = usable_w * (0.28 + 0.72 * eased.clamp(0.0, 1.0));
    let alpha = (0.78 * eased + if pressed { 0.17 * eased } else { 0.0 }).clamp(0.0, 0.95);
    let rq = RippleQuad {
        x: pad_l + (usable_w - bar_w) * 0.5,
        y: (h - 2.0).max(0.0),
        width: bar_w,
        height: 2.0,
        top_left: 1.0,
        top_right: 1.0,
        bottom_right: 1.0,
        bottom_left: 1.0,
    };
    Some((rq, alpha))
}

/// Emits a single filled GPU SDF quad in element-local coordinates offset by `origin`.
pub(crate) fn emit_sdf_quad(
    origin: Point<Pixels>,
    rq: RippleQuad,
    tint: Hsla,
    alpha: f32,
    window: &mut Window,
) {
    let mut q = fill(
        Bounds::new(
            point(origin.x + px(rq.x), origin.y + px(rq.y)),
            size(px(rq.width), px(rq.height)),
        ),
        tint.alpha(alpha.clamp(0.0, 1.0)),
    );
    q.corner_radii = Corners {
        top_left: px(rq.top_left),
        top_right: px(rq.top_right),
        bottom_right: px(rq.bottom_right),
        bottom_left: px(rq.bottom_left),
    };
    window.paint_quad(q);
}

/// Paints the GPU SDF inset press-compression well & rebound ring with zero Taffy layout shift.
pub(crate) fn paint_press_compression(
    bounds: Bounds<Pixels>,
    radii: CornerRadii,
    press: f32,
    tint: Hsla,
    window: &mut Window,
) {
    let amount = press.clamp(0.0, 1.15);
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if amount <= 0.005 || w <= 4.0 || h <= 4.0 {
        return;
    }
    let inset = (1.5 * amount).clamp(0.25, 2.5);
    let (iw, ih) = ((w - inset * 2.0).max(1.0), (h - inset * 2.0).max(1.0));
    let inner = Bounds::new(
        point(bounds.origin.x + px(inset), bounds.origin.y + px(inset)),
        size(px(iw), px(ih)),
    );
    window.paint_quad(quad(
        inner,
        corners_from(radii.inset(inset).clamped(iw, ih)),
        tint.alpha((0.055 * amount).clamp(0.0, 0.09)),
        Edges::all(px((1.0 + 0.65 * amount).clamp(1.0, 1.8))),
        tint.alpha((0.28 * amount).clamp(0.0, 0.36)),
        BorderStyle::Solid,
    ));
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SpotlightPaint {
    pub cursor: Option<(f32, f32)>,
    pub hovered: bool,
    pub reduce_motion: bool,
    pub radius: f32,
    pub spotlight_alpha: f32,
    pub glow_color: Hsla,
}

/// Paints `SpecularSpotlight`: concentric SDF rings + perimeter glow + near-cursor `1px` rim segments.
pub(crate) fn paint_spotlight_effects(
    bounds: Bounds<Pixels>,
    radii: CornerRadii,
    p: SpotlightPaint,
    window: &mut Window,
) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if !p.hovered || w <= 2.0 || h <= 2.0 {
        return;
    }
    let border_alpha = if p.reduce_motion {
        (p.spotlight_alpha * 0.85).clamp(0.10, 0.26)
    } else {
        (p.spotlight_alpha * 0.55).clamp(0.06, 0.18)
    };
    if let Some((cx, cy)) = p.cursor.filter(|_| !p.reduce_motion) {
        for ring in compute_spotlight_rings(w, h, radii, cx, cy, p.radius, p.spotlight_alpha) {
            emit_sdf_quad(bounds.origin, ring.quad, p.glow_color, ring.alpha, window);
        }
        let rim_peak = (p.spotlight_alpha * 2.6).clamp(0.28, 0.72);
        for rim in compute_rim_highlights(w, h, radii, cx, cy, p.radius, rim_peak) {
            let b = Bounds::new(
                point(bounds.origin.x + px(rim.x), bounds.origin.y + px(rim.y)),
                size(px(rim.width), px(rim.height)),
            );
            window.paint_quad(fill(b, p.glow_color.alpha(rim.alpha)));
        }
    }
    window.paint_quad(quad(
        bounds,
        corners_from(radii.clamped(w, h)),
        transparent_black(),
        Edges::all(px(1.0)),
        p.glow_color.alpha(border_alpha),
        BorderStyle::Solid,
    ));
}
