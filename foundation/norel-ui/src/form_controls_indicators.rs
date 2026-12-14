//! Animated indicator rendering and color interpolation helpers shared by
//! [`crate::form_controls::NorelCheckbox`] and [`crate::form_controls::NorelRadioGroup`].

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    BoxShadow, Div, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Rgba,
    SharedString, Styled as _, div, prelude::FluentBuilder as _, px,
};

use super::{CheckboxVisual, RadioVisual};

/// Renders the animated 6-style checkbox indicator box.
pub(crate) fn render_checkbox_box(
    off: &CheckboxVisual,
    on: &CheckboxVisual,
    progress: f32,
    glyph: Option<IconName>,
    interactive: bool,
    group_name: SharedString,
    focus_ring: Vec<BoxShadow>,
) -> impl IntoElement {
    let t = progress.clamp(0.0, 1.0);
    let bg = lerp_hsla(off.bg, on.bg, t);
    let hover_bg = lerp_hsla(off.hover_bg, on.hover_bg, t);
    let border_color = lerp_hsla(off.border_color, on.border_color, t);
    let hover_border = lerp_hsla(off.hover_border_color, on.hover_border_color, t);
    let border_px = if t >= 0.999 {
        on.border_px
    } else {
        off.border_px
    };
    let inner_r = (on.radius_px - border_px).max(0.0);
    let top_overlay = lerp_opt_hsla(off.top_overlay, on.top_overlay, t);
    let bottom_lip = lerp_opt_hsla(off.bottom_lip, on.bottom_lip, t);
    let glyph_scale = (0.55 + 0.45 * progress).clamp(0.4, 1.12);
    let glyph_size = (on.glyph_px * glyph_scale)
        .min((on.box_px - border_px * 2.0 - 1.0).max(4.0))
        .max(4.0);
    let mut shadows = on.shadows.clone();
    shadows.extend(focus_ring);

    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .mt(px(1.0))
        .w(px(on.box_px))
        .h(px(on.box_px))
        .rounded(px(on.radius_px))
        .bg(bg)
        .when(border_px > 0.0, |this| {
            this.border(px(border_px)).border_color(border_color)
        })
        .when(!shadows.is_empty(), |this| this.shadow(shadows))
        .when(interactive, move |this| {
            this.group_hover(group_name, move |s| {
                s.bg(hover_bg).border_color(hover_border)
            })
        })
        .when_some(glyph, |this, icon| {
            this.child(
                Icon::new(icon)
                    .size(px(glyph_size))
                    .text_color(on.glyph_color.opacity(t)),
            )
        })
        .when_some(top_overlay, |this, color| {
            this.child(indicator_edge_overlay(inner_r, color, false))
        })
        .when_some(bottom_lip, |this, color| {
            this.child(indicator_edge_overlay(inner_r, color, true))
        })
}

/// Renders the animated 6-style radio indicator ring and center dot.
pub(crate) fn render_radio_indicator(
    (off, on): &(RadioVisual, RadioVisual),
    progress: f32,
    group_name: Option<SharedString>,
    focus_ring: Vec<BoxShadow>,
) -> impl IntoElement {
    let t = progress.clamp(0.0, 1.0);
    let (bg, border_color) = (
        lerp_hsla(off.bg, on.bg, t),
        lerp_hsla(off.border_color, on.border_color, t),
    );
    let (hover_bg, hover_border) = (
        lerp_hsla(off.hover_bg, on.hover_bg, t),
        lerp_hsla(off.hover_border_color, on.hover_border_color, t),
    );
    let border_px = off.border_px + (on.border_px - off.border_px) * t;
    let inner_r = (on.radius_px - border_px).max(0.0);
    let max_dot = (on.outer_px - border_px * 2.0 - 2.0).max(2.0);
    let dot_size = (on.dot_px * progress.clamp(0.0, 1.15))
        .min(max_dot)
        .max(1.0);
    let top_overlay = lerp_opt_hsla(off.top_overlay, on.top_overlay, t);
    let mut shadows = on.shadows.clone();
    shadows.extend(focus_ring);

    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .mt(px(1.0))
        .size(px(on.outer_px))
        .rounded(px(on.radius_px))
        .bg(bg)
        .border(px(border_px))
        .border_color(border_color)
        .when(!shadows.is_empty(), |d| d.shadow(shadows))
        .when_some(group_name, move |d, group| {
            d.group_hover(group, move |s| s.bg(hover_bg).border_color(hover_border))
        })
        .when(progress > 0.02, |d| {
            d.child(
                div()
                    .size(px(dot_size))
                    .rounded(px(on.dot_radius_px))
                    .bg(on.dot_color.opacity(t)),
            )
        })
        .when_some(top_overlay, |d, c| {
            d.child(indicator_edge_overlay(inner_r, c, false))
        })
}

fn indicator_edge_overlay(inner_r: f32, color: Hsla, bottom: bool) -> Div {
    let el = div()
        .absolute()
        .inset_0()
        .rounded(px(inner_r))
        .border_color(color);
    if bottom {
        el.border_b_2()
    } else {
        el.border_t_1()
    }
}

/// Smooth sRGB linear interpolation between two [`Hsla`] colors with clean transparent endpoints.
pub(crate) fn lerp_hsla(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    if a.a <= 1e-4 {
        return b.alpha(b.a * t);
    }
    if b.a <= 1e-4 {
        return a.alpha(a.a * (1.0 - t));
    }
    let (ca, cb) = (Rgba::from(a), Rgba::from(b));
    let m = |x: f32, y: f32| x + (y - x) * t;
    Hsla::from(Rgba {
        r: m(ca.r, cb.r),
        g: m(ca.g, cb.g),
        b: m(ca.b, cb.b),
        a: m(ca.a, cb.a),
    })
}

pub(crate) fn lerp_opt_hsla(a: Option<Hsla>, b: Option<Hsla>, t: f32) -> Option<Hsla> {
    match (a, b) {
        (Some(ca), Some(cb)) => Some(lerp_hsla(ca, cb, t)),
        (None, Some(cb)) => (t > 0.01).then(|| cb.opacity(t)),
        (Some(ca), None) => (t < 0.99).then(|| ca.opacity(1.0 - t)),
        (None, None) => None,
    }
}
