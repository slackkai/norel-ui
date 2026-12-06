//! Pure GPU-SDF geometry and bounded ripple store for [`crate::feedback::NorelFeedbackLayer`].
//!
//! - Zero `paint_path` / `PathBuilder` calls in animated frames (avoids `gpui-fast`'s thread-local
//!   path cache accumulation).
//! - Supports arbitrary asymmetric [`Corners<Pixels>`] (`[tl, tr, br, bl]`).
//! - On `backend-gpui-fast`, [`compute_circle_quad`] paints an exact expanding circle clipped by
//!   native shader rounded-overflow clipping mounted ONLY while a ripple is active.
//! - On `backend-gpui-pre` (rectangular `ContentMask` only), [`compute_ripple_quad`] computes a
//!   strictly contained single-quad SDF fallback with zero corner protrusion or midline seams.

use std::time::{Duration, Instant};

use gpui_kit::{Bounds, Corners, Pixels};

/// Maximum simultaneous ripples tracked per [`crate::feedback::NorelFeedbackLayer`] instance.
pub const MAX_ACTIVE_RIPPLES: usize = 4;

/// Four independent logical-pixel corner radii (`top_left`, `top_right`, `bottom_right`,
/// `bottom_left`) clamped per CSS border-radius rules so adjacent corners never overlap.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct CornerRadii {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl CornerRadii {
    #[must_use]
    pub(crate) fn from_corners(c: Corners<Pixels>) -> Self {
        Self {
            top_left: f32::from(c.top_left).max(0.0),
            top_right: f32::from(c.top_right).max(0.0),
            bottom_right: f32::from(c.bottom_right).max(0.0),
            bottom_left: f32::from(c.bottom_left).max(0.0),
        }
    }

    #[must_use]
    pub(crate) const fn uniform(r: f32) -> Self {
        Self {
            top_left: r,
            top_right: r,
            bottom_right: r,
            bottom_left: r,
        }
    }

    #[must_use]
    pub(crate) fn has_rounding(self) -> bool {
        self.top_left > 0.5
            || self.top_right > 0.5
            || self.bottom_right > 0.5
            || self.bottom_left > 0.5
    }

    #[cfg(any(feature = "backend-gpui-pre", test))]
    #[must_use]
    pub(crate) fn inset(self, amount: f32) -> Self {
        Self {
            top_left: (self.top_left - amount).max(0.0),
            top_right: (self.top_right - amount).max(0.0),
            bottom_right: (self.bottom_right - amount).max(0.0),
            bottom_left: (self.bottom_left - amount).max(0.0),
        }
    }

    /// CSS border-radius proportional clamping against `(width, height)`.
    #[must_use]
    pub(crate) fn clamped(self, width: f32, height: f32) -> Self {
        let tl = self.top_left.max(0.0);
        let tr = self.top_right.max(0.0);
        let br = self.bottom_right.max(0.0);
        let bl = self.bottom_left.max(0.0);
        let mut scale = 1.0_f32;
        for (sum, limit) in [
            (tl + tr, width),
            (bl + br, width),
            (tl + bl, height),
            (tr + br, height),
        ] {
            if sum > limit && sum > 1e-4 {
                scale = scale.min(limit / sum);
            }
        }
        Self {
            top_left: tl * scale,
            top_right: tr * scale,
            bottom_right: br * scale,
            bottom_left: bl * scale,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ActiveRipple {
    pub origin_x: f32,
    pub origin_y: f32,
    pub started_at: Instant,
    pub duration_ms: u16,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RippleSnapshot {
    pub origin_x: f32,
    pub origin_y: f32,
    pub progress: f32,
}

#[derive(Default)]
pub(crate) struct RippleStore {
    pub bounds: Option<Bounds<Pixels>>,
    pub ripples: Vec<ActiveRipple>,
}

impl RippleStore {
    pub(crate) fn push_ripple(
        &mut self,
        origin_x: f32,
        origin_y: f32,
        now: Instant,
        duration_ms: u16,
    ) {
        self.prune_expired(now);
        while self.ripples.len() >= MAX_ACTIVE_RIPPLES {
            self.ripples.remove(0);
        }
        self.ripples.push(ActiveRipple {
            origin_x,
            origin_y,
            started_at: now,
            duration_ms: duration_ms.max(1),
        });
    }

    pub(crate) fn prune_expired(&mut self, now: Instant) {
        self.ripples.retain(|r| {
            let dur = Duration::from_millis(u64::from(r.duration_ms.max(1)));
            now.saturating_duration_since(r.started_at) < dur
        });
    }

    pub(crate) fn clear(&mut self) {
        self.ripples.clear();
    }

    pub(crate) fn snapshots(&self, now: Instant) -> Vec<RippleSnapshot> {
        self.ripples
            .iter()
            .map(|r| {
                let dur = f32::from(r.duration_ms.max(1)) / 1000.0;
                let elapsed = now.saturating_duration_since(r.started_at).as_secs_f32();
                RippleSnapshot {
                    origin_x: r.origin_x,
                    origin_y: r.origin_y,
                    progress: (elapsed / dur).clamp(0.0, 1.0),
                }
            })
            .collect()
    }
}

/// Element-local GPU SDF quad specification for a single expanding Ink Ripple frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RippleQuad {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

/// Exact circular quad `(ox - r, oy - r, 2r, 2r)` with uniform corner radius `r`, used when the
/// backend provides native shader rounded-overflow clipping (`backend-gpui-fast`).
#[cfg(any(feature = "backend-gpui-fast", test))]
pub(crate) fn compute_circle_quad(ox: f32, oy: f32, radius: f32) -> Option<RippleQuad> {
    if !ox.is_finite() || !oy.is_finite() || !radius.is_finite() || radius <= 0.5 {
        return None;
    }
    let diameter = radius * 2.0;
    Some(RippleQuad {
        x: ox - radius,
        y: oy - radius,
        width: diameter,
        height: diameter,
        top_left: radius,
        top_right: radius,
        bottom_right: radius,
        bottom_left: radius,
    })
}

/// Computes a single GPU SDF rounded quad strictly contained inside the asymmetric rounded rect
/// `([0, width] x [0, height], radii)` for backends with rectangular-only `ContentMask`
/// (`backend-gpui-pre`).
#[cfg(any(feature = "backend-gpui-pre", test))]
pub(crate) fn compute_ripple_quad(
    width: f32,
    height: f32,
    radii: CornerRadii,
    ox: f32,
    oy: f32,
    radius: f32,
) -> Option<RippleQuad> {
    if !width.is_finite()
        || !height.is_finite()
        || !radius.is_finite()
        || width <= 0.5
        || height <= 0.5
        || radius <= 0.5
    {
        return None;
    }

    let c = radii.clamped(width, height);
    let (ax, ay) = clamp_inside_rounded_rect(ox, oy, width, height, c);

    let max_dist = max_distance_to_rounded_rect(width, height, c, ax, ay);
    if radius >= max_dist {
        let mut tl = c.top_left;
        let mut tr = c.top_right;
        let mut br = c.bottom_right;
        let mut bl = c.bottom_left;
        sync_midline_radii(
            &mut tl,
            &mut tr,
            &mut br,
            &mut bl,
            width * 0.5,
            height * 0.5,
        );
        return Some(RippleQuad {
            x: 0.0,
            y: 0.0,
            width,
            height,
            top_left: tl,
            top_right: tr,
            bottom_right: br,
            bottom_left: bl,
        });
    }

    let x0 = (ax - radius).clamp(0.0, width);
    let y0 = (ay - radius).clamp(0.0, height);
    let x1 = (ax + radius).clamp(0.0, width);
    let y1 = (ay + radius).clamp(0.0, height);
    let qw = x1 - x0;
    let qh = y1 - y0;
    if qw <= 0.5 || qh <= 0.5 {
        return None;
    }

    let half_w = qw * 0.5;
    let half_h = qh * 0.5;
    let half_min = half_w.min(half_h);
    let dx_l = x0;
    let dx_r = (width - x1).max(0.0);
    let dy_t = y0;
    let dy_b = (height - y1).max(0.0);

    let mut tl = corner_ripple_radius(dx_l, dy_t, ax, ay, c.top_left, radius, half_min);
    let mut tr = corner_ripple_radius(dx_r, dy_t, width - ax, ay, c.top_right, radius, half_min);
    let mut br = corner_ripple_radius(
        dx_r,
        dy_b,
        width - ax,
        height - ay,
        c.bottom_right,
        radius,
        half_min,
    );
    let mut bl = corner_ripple_radius(dx_l, dy_b, ax, height - ay, c.bottom_left, radius, half_min);

    sync_midline_radii(&mut tl, &mut tr, &mut br, &mut bl, half_w, half_h);

    Some(RippleQuad {
        x: x0,
        y: y0,
        width: qw,
        height: qh,
        top_left: tl,
        top_right: tr,
        bottom_right: br,
        bottom_left: bl,
    })
}

/// Preserves exact C0 continuity across quadrant midlines in GPUI's `quad_sdf` shader
/// whenever a corner radius exceeds `half_w` or `half_h` (`max` only tightens containment).
#[cfg(any(feature = "backend-gpui-pre", test))]
fn sync_midline_radii(
    tl: &mut f32,
    tr: &mut f32,
    br: &mut f32,
    bl: &mut f32,
    half_w: f32,
    half_h: f32,
) {
    let sync = |a: &mut f32, b: &mut f32, limit: f32| {
        if *a > limit || *b > limit {
            let m = a.max(*b);
            *a = m;
            *b = m;
        }
    };
    for _ in 0..2 {
        sync(tl, tr, half_w);
        sync(bl, br, half_w);
        sync(tl, bl, half_h);
        sync(tr, br, half_h);
    }
}

/// Exact tight minimum corner radius so a quad corner inset `(dx, dy)` from the container's
/// outer corner stays 100% strictly inside the container's `container_r` corner arc.
#[cfg(any(feature = "backend-gpui-pre", test))]
fn min_corner_radius(dx: f32, dy: f32, container_r: f32) -> f32 {
    if container_r <= 0.0 || dx >= container_r || dy >= container_r {
        return 0.0;
    }
    let u = container_r - dx;
    let v = container_r - dy;
    if u * u + v * v <= container_r * container_r {
        return 0.0;
    }
    (container_r - dx - dy - (2.0 * dx * dy).sqrt()).max(0.0)
}

#[cfg(any(feature = "backend-gpui-pre", test))]
fn corner_ripple_radius(
    dx: f32,
    dy: f32,
    dist_x_edge: f32,
    dist_y_edge: f32,
    container_r: f32,
    ripple_r: f32,
    half_min: f32,
) -> f32 {
    let min_r = min_corner_radius(dx, dy, container_r);
    let natural = if dx > 0.0 || dy > 0.0 {
        ripple_r.min(half_min)
    } else {
        let d_touch = dist_x_edge.max(dist_y_edge);
        let d_cover = (dist_x_edge - container_r).hypot(dist_y_edge - container_r) + container_r;
        if ripple_r >= d_cover || d_cover <= d_touch + 1e-3 {
            container_r
        } else {
            let frac = ((ripple_r - d_touch) / (d_cover - d_touch)).clamp(0.0, 1.0);
            let smooth = frac * frac * (3.0 - 2.0 * frac);
            let start_r = ripple_r.min(half_min).max(container_r);
            start_r + (container_r - start_r) * smooth
        }
    };
    natural.max(min_r)
}

/// Exact furthest Euclidean distance from `(ox, oy)` to any point on the asymmetric rounded
/// rectangle `([0, w] x [0, h], radii)`.
pub(crate) fn max_distance_to_rounded_rect(
    w: f32,
    h: f32,
    radii: CornerRadii,
    ox: f32,
    oy: f32,
) -> f32 {
    let c = radii.clamped(w, h);
    let corners = [
        (c.top_left, c.top_left, c.top_left),
        (w - c.top_right, c.top_right, c.top_right),
        (w - c.bottom_right, h - c.bottom_right, c.bottom_right),
        (c.bottom_left, h - c.bottom_left, c.bottom_left),
    ];
    let mut best = 0.0_f32;
    for (cx, cy, r) in corners {
        let d = (cx - ox).hypot(cy - oy) + r;
        if d > best {
            best = d;
        }
    }
    best
}

#[cfg(any(feature = "backend-gpui-pre", test))]
fn clamp_inside_rounded_rect(x: f32, y: f32, w: f32, h: f32, c: CornerRadii) -> (f32, f32) {
    let margin = 0.25_f32.min(w * 0.25).min(h * 0.25);
    let mut px_x = x.clamp(margin, w - margin);
    let mut px_y = y.clamp(margin, h - margin);

    let corner = if c.top_left > margin && px_x < c.top_left && px_y < c.top_left {
        Some((c.top_left, c.top_left, c.top_left))
    } else if c.top_right > margin && px_x > w - c.top_right && px_y < c.top_right {
        Some((w - c.top_right, c.top_right, c.top_right))
    } else if c.bottom_right > margin && px_x > w - c.bottom_right && px_y > h - c.bottom_right {
        Some((w - c.bottom_right, h - c.bottom_right, c.bottom_right))
    } else if c.bottom_left > margin && px_x < c.bottom_left && px_y > h - c.bottom_left {
        Some((c.bottom_left, h - c.bottom_left, c.bottom_left))
    } else {
        None
    };

    if let Some((cx, cy, r)) = corner {
        let dx = px_x - cx;
        let dy = px_y - cy;
        let dist = dx.hypot(dy);
        let max_r = (r - margin).max(0.0);
        if dist > max_r && dist > 1e-5 {
            let scale = max_r / dist;
            px_x = cx + dx * scale;
            px_y = cy + dy * scale;
        }
    }

    (px_x, px_y)
}

#[cfg(test)]
#[path = "feedback_geom_tests.rs"]
mod tests;
