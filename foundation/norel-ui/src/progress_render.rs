//! Linear bar and hybrid circular ring rendering helpers for [`crate::progress::NorelProgress`].
//!
//! Circular rings paint the full track (and any `100%` ring) as ONE analytical GPU SDF ring
//! quad, and partial arcs as ONE quantized Slug GPU Bézier stroke (`paint_path`), all snapped to
//! the same device-pixel grid so the arc sits exactly on the track with zero AA fringe bloat.

use std::f32::consts::PI;

use gpui_kit::{
    AnyElement, BorderStyle, Bounds, Corners, Edges, FontWeight, Hsla, IntoElement as _, LineCap,
    LineJoin, ParentElement as _, Path, PathBuilder, PathStyle, Pixels, Point, Refineable as _,
    SharedString, StrokeOptions, StyleRefinement, Styled as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px, quad, relative, size, transparent_black,
};
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfacePolicy};

use crate::progress::{
    NorelProgressTone, RingArc, compute_indeterminate_linear_span, plan_ring_arc,
};
use crate::stable_slot::NorelStableSlot;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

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

pub(crate) struct ProgressRenderArgs {
    pub value: f32,
    pub indeterminate: bool,
    pub tone: NorelProgressTone,
    pub label: Option<SharedString>,
    pub show_value: bool,
    pub thickness_px: Option<f32>,
    pub diameter_px: f32,
    pub scope: Option<NorelScope>,
    pub elapsed_secs: Option<f32>,
    pub value_text: SharedString,
    pub mono_font: SharedString,
    pub style: StyleRefinement,
}

const fn resolve_card_style(scope: Option<&NorelScope>, style: &StyleSpec) -> CardStyle {
    if let Some(sc) = scope {
        if let Some(cs) = sc.card_style {
            return cs;
        }
        if let Some(policy) = sc.surface_policy {
            return match policy {
                SurfacePolicy::Hairline => CardStyle::HairlineBox,
                SurfacePolicy::TonalElevation => CardStyle::BorderlessTonal,
                SurfacePolicy::TranslucentBackdrop => CardStyle::SpecularGlass,
            };
        }
    }
    style.card_style
}

fn resolve_tone_color(
    tone: NorelProgressTone,
    style: &StyleSpec,
    scope: Option<&NorelScope>,
) -> Hsla {
    let c = &style.colors;
    let accent = scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
    match tone {
        NorelProgressTone::Primary => rgba_to_hsla(accent),
        NorelProgressTone::Success => rgba_to_hsla(c.success),
        NorelProgressTone::Warning => rgba_to_hsla(c.warning),
        NorelProgressTone::Danger => rgba_to_hsla(c.danger),
        NorelProgressTone::Neutral => rgba_to_hsla(c.on_surface),
    }
}

fn render_linear_header(
    label: Option<SharedString>,
    show_value: bool,
    value_text: SharedString,
    mono_font: SharedString,
    style: &StyleSpec,
) -> AnyElement {
    let c = &style.colors;
    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .text_size(px(style.typography.caption_px.max(11.5)))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba_to_hsla(c.on_surface))
                .child(label.unwrap_or_default()),
        )
        .when(show_value, |row| {
            row.child(
                NorelStableSlot::label(value_text, ["100%"])
                    .end()
                    .font_family(mono_font)
                    .text_size(px(style.typography.caption_px.max(11.0)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba_to_hsla(c.on_surface_muted)),
            )
        })
        .into_any_element()
}

pub(crate) fn render_linear_progress(args: ProgressRenderArgs, style: &StyleSpec) -> AnyElement {
    let c = &style.colors;
    let card_style = resolve_card_style(args.scope.as_ref(), style);
    let fill_color = resolve_tone_color(args.tone, style, args.scope.as_ref());
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    let is_chassis = card_style == CardStyle::BeveledChassis;
    let thickness = args
        .thickness_px
        .unwrap_or(if is_swiss { 10.0 } else { 6.0 });
    let track_r = args
        .scope
        .and_then(|s| s.radius_override)
        .unwrap_or(if is_swiss {
            0.0
        } else if is_chassis {
            3.0
        } else {
            thickness * 0.5
        });
    let inner_r = (track_r - if is_swiss { 0.0 } else { 1.0 }).max(0.0);
    let track_bg = if is_swiss {
        rgba_to_hsla(c.surfaces.surface)
    } else if is_chassis {
        rgba_to_hsla(c.surfaces.surface_container_lowest)
    } else {
        rgba_to_hsla(c.surfaces.surface_container_highest)
    };
    let track_border = if is_swiss {
        Some((2.0, rgba_to_hsla(c.outline)))
    } else if is_chassis {
        Some((1.0, rgba_to_hsla(c.outline)))
    } else if matches!(
        card_style,
        CardStyle::HairlineBox | CardStyle::SpecularGlass
    ) {
        Some((1.0, color_with_alpha(c.outline_variant, 0.72)))
    } else {
        None
    };
    let (start, width) = if args.indeterminate {
        args.elapsed_secs
            .map_or((0.25, 0.35), compute_indeterminate_linear_span)
    } else {
        (0.0, args.value)
    };

    let mut root = div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(5.0))
        .when(args.label.is_some() || args.show_value, |d| {
            d.child(render_linear_header(
                args.label,
                args.show_value,
                args.value_text,
                args.mono_font,
                style,
            ))
        })
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .h(px(thickness))
                .rounded(px(track_r))
                .bg(track_bg)
                .when_some(track_border, |d, (w, col)| {
                    d.border(px(w)).border_color(col)
                })
                .child(div().relative().size_full().when(width > 0.001, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(relative(start))
                            .w(relative(width))
                            .rounded(px(inner_r))
                            .bg(fill_color),
                    )
                })),
        );

    root.style().refine(&args.style);
    root.into_any_element()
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

fn render_ring_canvas(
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

fn render_circular_meta(
    label: Option<SharedString>,
    show_side_value: bool,
    value_text: SharedString,
    mono_font: SharedString,
    style: &StyleSpec,
) -> AnyElement {
    let c = &style.colors;
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .when_some(label, |col, text| {
            col.child(
                div()
                    .text_size(px(style.typography.caption_px.max(11.5)))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba_to_hsla(c.on_surface))
                    .whitespace_nowrap()
                    .child(text),
            )
        })
        .when(show_side_value, |col| {
            col.child(
                NorelStableSlot::label(value_text, ["100%"])
                    .start()
                    .font_family(mono_font)
                    .text_size(px(style.typography.caption_px.max(11.0)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba_to_hsla(c.on_surface_muted)),
            )
        })
        .into_any_element()
}

pub(crate) fn render_circular_progress(args: ProgressRenderArgs, style: &StyleSpec) -> AnyElement {
    let c = &style.colors;
    let card_style = resolve_card_style(args.scope.as_ref(), style);
    let fill_color = resolve_tone_color(args.tone, style, args.scope.as_ref());
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    let d = args.diameter_px.max(16.0);
    let t = args
        .thickness_px
        .unwrap_or((d * 0.11).clamp(3.0, 6.0))
        .clamp(2.0, d * 0.42);
    let track_color = if is_swiss {
        color_with_alpha(c.outline, 0.24)
    } else {
        rgba_to_hsla(c.surfaces.surface_container_highest)
    };
    let arc = plan_ring_arc(args.value, args.indeterminate, args.elapsed_secs);
    // Swiss / zero-radius presets get crisp butt ends; every other preset gets soft round caps.
    let cap = if is_swiss || style.radius.sm <= 0.5 {
        LineCap::Butt
    } else {
        LineCap::Round
    };
    let inline_val = args.show_value && d >= 40.0 && args.label.is_none();
    let show_side_val = args.show_value && !inline_val;

    let ring = div()
        .relative()
        .flex_shrink_0()
        .w(px(d))
        .h(px(d))
        .child(render_ring_canvas(d, t, cap, track_color, fill_color, arc))
        .when(inline_val, |el| {
            el.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(args.mono_font.clone())
                    .text_size(px((d * 0.24).clamp(9.5, 13.0)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba_to_hsla(c.on_surface))
                    .child(args.value_text.clone()),
            )
        });

    let mut root = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .flex_shrink_0()
        .child(ring)
        .when(args.label.is_some() || show_side_val, |el| {
            el.child(render_circular_meta(
                args.label,
                show_side_val,
                args.value_text,
                args.mono_font,
                style,
            ))
        });

    root.style().refine(&args.style);
    root.into_any_element()
}
