//! Linear bar and hybrid circular ring rendering helpers for [`crate::progress::NorelProgress`].
//!
//! Circular rings paint the full track (and any `100%` ring) as ONE analytical GPU SDF ring
//! quad, and partial arcs as ONE quantized Slug GPU Bézier stroke (`paint_path`), all snapped to
//! the same device-pixel grid so the arc sits exactly on the track with zero AA fringe bloat.

use gpui_kit::{
    AnyElement, Div, FontWeight, Hsla, IntoElement as _, LineCap, ParentElement as _,
    Refineable as _, SharedString, StyleRefinement, Styled as _, div, prelude::FluentBuilder as _,
    px, relative,
};
use norel_design::spec::{CardStyle, NorelScope, StyleSpec};

use crate::progress::{NorelProgressTone, compute_indeterminate_linear_span, plan_ring_arc};
use crate::stable_slot::NorelStableSlot;
use crate::surface_style::resolve_scoped_card_style;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

#[path = "progress_ring.rs"]
mod ring;

use ring::render_ring_canvas;
#[cfg(test)]
pub(crate) use ring::{RingGeometry, build_ring_arc_path};

/// Pre-formatted value readout + monospace font materialized only when `show_value` is enabled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProgressValueReadout {
    pub text: SharedString,
    pub mono_font: SharedString,
}

/// Small `Copy` snapshot of scoped theme tokens for linear and circular
/// [`crate::progress::NorelProgress`], avoiding repeated scope resolution and preset clones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ProgressTheme {
    pub card_style: CardStyle,
    pub fill_color: Hsla,
    pub label_color: Hsla,
    pub value_color: Hsla,
    pub linear_track_bg: Hsla,
    pub linear_track_border: Option<(f32, Hsla)>,
    pub circular_track_color: Hsla,
    pub ring_butt_cap: bool,
    pub label_font_px: f32,
    pub value_font_px: f32,
    pub radius_override: Option<f32>,
}

pub(crate) struct ProgressRenderArgs {
    pub value: f32,
    pub indeterminate: bool,
    pub label: Option<SharedString>,
    pub thickness_px: Option<f32>,
    pub diameter_px: f32,
    pub elapsed_secs: Option<f32>,
    pub value_readout: Option<ProgressValueReadout>,
    pub style: StyleRefinement,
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

/// Resolves the compact [`ProgressTheme`] from an already-scoped [`StyleSpec`].
#[must_use]
pub(crate) fn resolve_progress_theme(
    style: &StyleSpec,
    scope: Option<&NorelScope>,
    tone: NorelProgressTone,
) -> ProgressTheme {
    let c = &style.colors;
    let card_style = resolve_scoped_card_style(scope, style);
    let fill_color = resolve_tone_color(tone, style, scope);
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    let is_chassis = card_style == CardStyle::BeveledChassis;
    let linear_track_bg = if is_swiss {
        rgba_to_hsla(c.surfaces.surface)
    } else if is_chassis {
        rgba_to_hsla(c.surfaces.surface_container_lowest)
    } else {
        rgba_to_hsla(c.surfaces.surface_container_highest)
    };
    let linear_track_border = if is_swiss {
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
    let circular_track_color = if is_swiss {
        color_with_alpha(c.outline, 0.24)
    } else {
        rgba_to_hsla(c.surfaces.surface_container_highest)
    };
    ProgressTheme {
        card_style,
        fill_color,
        label_color: rgba_to_hsla(c.on_surface),
        value_color: rgba_to_hsla(c.on_surface_muted),
        linear_track_bg,
        linear_track_border,
        circular_track_color,
        ring_butt_cap: is_swiss || style.radius.sm <= 0.5,
        label_font_px: style.typography.caption_px.max(11.5),
        value_font_px: style.typography.caption_px.max(11.0),
        radius_override: scope.and_then(|s| s.radius_override),
    }
}

pub(crate) fn build_linear_header_label(label: Option<SharedString>, theme: &ProgressTheme) -> Div {
    div()
        .flex_1()
        .min_w(px(0.0))
        .truncate()
        .text_size(px(theme.label_font_px))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.label_color)
        .child(label.unwrap_or_default())
}

fn render_linear_header(
    label: Option<SharedString>,
    value_readout: Option<ProgressValueReadout>,
    theme: &ProgressTheme,
) -> AnyElement {
    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(build_linear_header_label(label, theme))
        .when_some(value_readout, |row, readout| {
            row.child(
                NorelStableSlot::label(readout.text, ["100%"])
                    .end()
                    .font_family(readout.mono_font)
                    .text_size(px(theme.value_font_px))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.value_color),
            )
        })
        .into_any_element()
}

pub(crate) fn render_linear_progress(
    args: ProgressRenderArgs,
    theme: &ProgressTheme,
) -> AnyElement {
    let is_swiss = theme.card_style == CardStyle::HardOffsetCard;
    let is_chassis = theme.card_style == CardStyle::BeveledChassis;
    let thickness = args
        .thickness_px
        .unwrap_or(if is_swiss { 10.0 } else { 6.0 });
    let track_r = theme.radius_override.unwrap_or(if is_swiss {
        0.0
    } else if is_chassis {
        3.0
    } else {
        thickness * 0.5
    });
    let inner_r = (track_r - if is_swiss { 0.0 } else { 1.0 }).max(0.0);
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
        .when(args.label.is_some() || args.value_readout.is_some(), |d| {
            d.child(render_linear_header(args.label, args.value_readout, theme))
        })
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .h(px(thickness))
                .rounded(px(track_r))
                .bg(theme.linear_track_bg)
                .when_some(theme.linear_track_border, |d, (w, col)| {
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
                            .bg(theme.fill_color),
                    )
                })),
        );

    root.style().refine(&args.style);
    root.into_any_element()
}

pub(crate) fn build_circular_meta_label(text: SharedString, theme: &ProgressTheme) -> Div {
    div()
        .min_w(px(0.0))
        .max_w_full()
        .truncate()
        .text_size(px(theme.label_font_px))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.label_color)
        .child(text)
}

fn render_circular_meta(
    label: Option<SharedString>,
    side_readout: Option<ProgressValueReadout>,
    theme: &ProgressTheme,
) -> AnyElement {
    div()
        .min_w(px(0.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .when_some(label, |col, text| {
            col.child(build_circular_meta_label(text, theme))
        })
        .when_some(side_readout, |col, readout| {
            col.child(
                NorelStableSlot::label(readout.text, ["100%"])
                    .start()
                    .font_family(readout.mono_font)
                    .text_size(px(theme.value_font_px))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.value_color),
            )
        })
        .into_any_element()
}

pub(crate) fn render_circular_progress(
    args: ProgressRenderArgs,
    theme: &ProgressTheme,
) -> AnyElement {
    let d = args.diameter_px.max(16.0);
    let t = args
        .thickness_px
        .unwrap_or((d * 0.11).clamp(3.0, 6.0))
        .clamp(2.0, d * 0.42);
    let arc = plan_ring_arc(args.value, args.indeterminate, args.elapsed_secs);
    // Swiss / zero-radius presets get crisp butt ends; every other preset gets soft round caps.
    let cap = if theme.ring_butt_cap {
        LineCap::Butt
    } else {
        LineCap::Round
    };
    let (inline_readout, side_readout) = if d >= 40.0 && args.label.is_none() {
        (args.value_readout, None)
    } else {
        (None, args.value_readout)
    };
    let has_label = args.label.is_some();

    let ring = div()
        .relative()
        .flex_shrink_0()
        .w(px(d))
        .h(px(d))
        .child(render_ring_canvas(
            d,
            t,
            cap,
            theme.circular_track_color,
            theme.fill_color,
            arc,
        ))
        .when_some(inline_readout, |el, readout| {
            el.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(readout.mono_font)
                    .text_size(px((d * 0.24).clamp(9.5, 13.0)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.label_color)
                    .child(readout.text),
            )
        });

    let mut root = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .min_w(px(0.0))
        .max_w_full()
        .when(!has_label, |el| el.flex_shrink_0())
        .child(ring)
        .when(has_label || side_readout.is_some(), |el| {
            el.child(render_circular_meta(args.label, side_readout, theme))
        });

    root.style().refine(&args.style);
    root.into_any_element()
}
