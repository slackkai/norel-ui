//! GPU-SDF ripple quad painting shared by [`super::feedback_layers`].

use gpui_kit::{Bounds, ContentMask, Hsla, Pixels, Window, point, px};

use crate::feedback_effects::emit_sdf_quad;
use crate::feedback_geom::{
    CornerRadii, RippleSnapshot, compute_circle_quad, compute_ripple_quad,
    max_distance_to_rounded_rect,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_ripple_snapshots(
    bounds: Bounds<Pixels>,
    width: f32,
    height: f32,
    radii: CornerRadii,
    snapshots: &[RippleSnapshot],
    tint: Hsla,
    base_alpha: f32,
    window: &mut Window,
) {
    let sample = |max_r: f32, snap: RippleSnapshot| -> Option<(f32, f32)> {
        let t = snap.progress.clamp(0.0, 1.0);
        let radius = max_r * (0.12 + 0.88 * (1.0 - (1.0 - t).powi(3)));
        let alpha = (base_alpha * (1.0 - t * t)).clamp(0.0, 1.0);
        (alpha > 0.002 && radius.is_finite()).then_some((radius, alpha))
    };
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        if crate::backend::caps().shader_rounded_clip {
            for &snap in snapshots {
                let ox = snap.origin_x.clamp(0.0, width);
                let oy = snap.origin_y.clamp(0.0, height);
                let max_r = max_distance_to_rounded_rect(width, height, radii, ox, oy).max(12.0);
                if let Some((r, a)) = sample(max_r, snap)
                    && let Some(rq) = compute_circle_quad(ox, oy, r)
                {
                    emit_sdf_quad(bounds.origin, rq, tint, a, window);
                }
            }
            return;
        }
        let inset = if radii.has_rounding() && width > 4.0 && height > 4.0 {
            0.5_f32
        } else {
            0.0
        };
        let (dw, dh) = (
            (width - inset * 2.0).max(1.0),
            (height - inset * 2.0).max(1.0),
        );
        let origin = point(bounds.origin.x + px(inset), bounds.origin.y + px(inset));
        let dr = radii.inset(inset).clamped(dw, dh);
        for &snap in snapshots {
            let (ox, oy) = (
                (snap.origin_x - inset).clamp(0.0, dw),
                (snap.origin_y - inset).clamp(0.0, dh),
            );
            let max_r = max_distance_to_rounded_rect(dw, dh, dr, ox, oy).max(12.0);
            if let Some((r, a)) = sample(max_r, snap)
                && let Some(rq) = compute_ripple_quad(dw, dh, dr, ox, oy, r)
            {
                emit_sdf_quad(origin, rq, tint, a, window);
            }
        }
    });
}
