//! Device-pixel-snapped SDF ring track and quantized Slug Bézier arc painting for
//! [`crate::progress::NorelProgress`].

use std::f32::consts::PI;

use gpui_kit::{
    AnyElement, BorderStyle, Bounds, Corners, Edges, Hsla, IntoElement as _, LineCap, LineJoin,
    Path, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, Styled as _, Window, canvas, point,
    px, quad, size, transparent_black,
};

use crate::progress::RingArc;

/// Device-pixel-aligned ring geometry shared by the SDF track quad and the Bézier arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RingGeometry {
    pub origin_x: f32,
    pub origin_y: f32,
    pub diameter: f32,
    pub thickness: f32,
}

impl RingGeometry {
    /// Snaps origin and diameter onto the device-pixel grid (`scale_factor`) so GPUI's quad
    /// `snap_bounds` leaves the SDF ring untouched and the arc midline matches it exactly.
    #[must_use]
    pub fn snapped(origin: Point<Pixels>, diameter: f32, thickness: f32, scale: f32) -> Self {
        let sf = if scale.is_finite() && scale > 0.25 {
            scale
        } else {
            1.0
        };
        let snap = |v: f32| (v * sf).round() / sf;
        let d = snap(diameter).max(4.0);
        Self {
            origin_x: snap(f32::from(origin.x)),
            origin_y: snap(f32::from(origin.y)),
            diameter: d,
            thickness: thickness.clamp(1.0, d * 0.45),
        }
    }

    fn bounds(&self) -> Bounds<Pixels> {
        Bounds::new(
            point(px(self.origin_x), px(self.origin_y)),
            size(px(self.diameter), px(self.diameter)),
        )
    }

    /// Point on the stroke midline (`R = (d - t) / 2`) at `angle_rad` (clockwise, y-down).
    #[must_use]
    pub fn midline_point(&self, angle_rad: f32) -> (f32, f32) {
        let r = (self.diameter - self.thickness) * 0.5;
        let c = self.diameter * 0.5;
        (
            self.origin_x + c + r * angle_rad.cos(),
            self.origin_y + c + r * angle_rad.sin(),
        )
    }
}

/// Builds the analytical stroke for a partial arc. Sweeps `>= PI` are split into two SVG arcs so
/// every `arc_to` has distinct endpoints and an unambiguous `large_arc = false` flag.
pub(crate) fn build_ring_arc_path(
    geom: RingGeometry,
    start_rad: f32,
    sweep_rad: f32,
    cap: LineCap,
) -> Option<Path> {
    let r = (geom.diameter - geom.thickness) * 0.5;
    if !(start_rad.is_finite() && sweep_rad.is_finite()) || r <= 0.5 || sweep_rad <= 1e-4 {
        return None;
    }
    let at = |angle: f32| {
        let (x, y) = geom.midline_point(angle);
        point(px(x), px(y))
    };
    let radii = point(px(r), px(r));
    let mut builder =
        PathBuilder::stroke(px(geom.thickness)).with_style(PathStyle::Stroke(StrokeOptions {
            line_width: geom.thickness,
            line_cap: cap,
            line_join: LineJoin::Round,
            miter_limit: 4.0,
        }));
    builder.move_to(at(start_rad));
    if sweep_rad >= PI {
        builder.arc_to(radii, px(0.0), false, true, at(start_rad + sweep_rad * 0.5));
    }
    builder.arc_to(radii, px(0.0), false, true, at(start_rad + sweep_rad));
    builder.build().ok()
}

fn paint_sdf_ring(window: &mut Window, geom: RingGeometry, color: Hsla) {
    window.paint_quad(quad(
        geom.bounds(),
        Corners::all(px(geom.diameter * 0.5)),
        transparent_black(),
        Edges::all(px(geom.thickness)),
        color,
        BorderStyle::Solid,
    ));
}

pub(super) fn render_ring_canvas(
    diameter: f32,
    thickness: f32,
    cap: LineCap,
    track_color: Hsla,
    fill_color: Hsla,
    arc: RingArc,
) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let geom =
                RingGeometry::snapped(bounds.origin, diameter, thickness, window.scale_factor());
            match arc {
                // Closed ring: a single fill-colored SDF quad (no track fringe underneath).
                RingArc::Full => paint_sdf_ring(window, geom, fill_color),
                RingArc::Empty => paint_sdf_ring(window, geom, track_color),
                RingArc::Partial {
                    start_rad,
                    sweep_rad,
                } => {
                    paint_sdf_ring(window, geom, track_color);
                    if let Some(path) = build_ring_arc_path(geom, start_rad, sweep_rad, cap) {
                        window.paint_path(path, fill_color);
                    }
                }
            }
        },
    )
    .size_full()
    .into_any_element()
}
