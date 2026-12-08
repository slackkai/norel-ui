//! Linear and zero-path GPU-SDF circular ring rendering helpers for [`crate::progress::NorelProgress`].

use std::f32::consts::{FRAC_PI_2, TAU};

use gpui_kit::{
    AnyElement, BorderStyle, Bounds, Corners, Edges, FontWeight, Hsla, IntoElement as _,
    ParentElement as _, Refineable as _, SharedString, StyleRefinement, Styled as _, canvas, div,
    fill, point, prelude::FluentBuilder as _, px, quad, relative, size, transparent_black,
};
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfacePolicy};

use crate::progress::{
    NorelProgressTone, RingArcPoint, compute_indeterminate_linear_span, compute_ring_arc_points,
};
use crate::stable_slot::NorelStableSlot;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

const CIRCULAR_INDETERMINATE_PERIOD_SECS: f32 = 1.15;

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

fn render_ring_canvas(
    diameter: f32,
    thickness: f32,
    dot_radius: f32,
    track_color: Hsla,
    fill_color: Hsla,
    points: Vec<RingArcPoint>,
) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            window.paint_quad(quad(
                Bounds::new(bounds.origin, size(px(diameter), px(diameter))),
                Corners::all(px(diameter * 0.5)),
                transparent_black(),
                Edges::all(px(thickness)),
                track_color,
                BorderStyle::Solid,
            ));
            for pt in &points {
                let mut dot = fill(
                    Bounds::new(
                        point(bounds.origin.x + px(pt.x), bounds.origin.y + px(pt.y)),
                        size(px(thickness), px(thickness)),
                    ),
                    fill_color,
                );
                dot.corner_radii = Corners::all(px(dot_radius));
                window.paint_quad(dot);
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
    let (start_rad, sweep_rad) = if args.indeterminate {
        match args.elapsed_secs {
            Some(secs) => {
                let phase = secs.rem_euclid(CIRCULAR_INDETERMINATE_PERIOD_SECS)
                    / CIRCULAR_INDETERMINATE_PERIOD_SECS;
                (-FRAC_PI_2 + phase * TAU, 0.30 * TAU)
            }
            None => (-FRAC_PI_2, 0.28 * TAU),
        }
    } else {
        (-FRAC_PI_2, args.value * TAU)
    };
    let points = compute_ring_arc_points(d, t, start_rad, sweep_rad);
    let dot_radius = if is_swiss { 0.0 } else { t * 0.5 };
    let inline_val = args.show_value && d >= 40.0 && args.label.is_none();
    let show_side_val = args.show_value && !inline_val;

    let ring = div()
        .relative()
        .flex_shrink_0()
        .w(px(d))
        .h(px(d))
        .child(render_ring_canvas(
            d,
            t,
            dot_radius,
            track_color,
            fill_color,
            points,
        ))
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
