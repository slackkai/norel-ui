//! Layout-driven stack & item renderers for [`NavStyle::EditorialNav`] (`Paper`) and
//! [`NavStyle::FloatingGlassRail`] (`Atmosphere`).

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, App, BoxShadow, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, SharedString, Styled as _, div, prelude::FluentBuilder as _, px,
};
use norel_design::color::RgbaColor;
use norel_design::spec::{InteractionSignature, NorelScope, ShadowElevation, SurfaceLevel};

use crate::feedback::NorelFeedbackLayer;
use crate::nav_rail::{NavItemMeta, NorelNavItem, nav_item_a11y, wire_nav_item};
use crate::nav_rail_items::{NavSelectHandler, NavStackCtx, render_caps_section};
use crate::nav_rail_motion::{
    NavBoundsBook, PRECISION_BAR_WIDTH, request_glide_frame, slot_bounds_observer,
    stack_bounds_observer,
};
use crate::theme_bridge::{
    active_backdrop_status, active_surface_bg, color_with_alpha, norel_serif_font, rgba_to_hsla,
    shadow_box_shadows,
};

const EDITORIAL_ROW_GAP: f32 = 2.0;
const GLASS_ROW_GAP: f32 = 4.0;

/// Natural height for the `2px` warm bookmark tick on `EditorialNav`.
#[inline]
#[must_use]
pub(crate) fn editorial_bookmark_height(row_height: f32) -> f32 {
    (row_height - 14.0).max(14.0)
}

#[derive(Clone)]
struct EditorialRowPalette {
    accent: Hsla,
    underline_ink: Hsla,
    fg: Hsla,
    muted: Hsla,
    hover_wash: Hsla,
    serif_font: SharedString,
    row_height: Pixels,
    bookmark_height: Pixels,
    body_px: Pixels,
    compact: bool,
    show_settled_bar: bool,
}

pub(crate) fn build_editorial_stack(
    ctx: NavStackCtx<'_>,
    items: Vec<NorelNavItem>,
    cx: &App,
) -> AnyElement {
    let style = &ctx.preset.style;
    let colors = &style.colors;
    let scope = ctx.raw_scope.unwrap_or_default();
    let accent_rgb = scope.accent_override.unwrap_or(colors.primary);
    let palette = EditorialRowPalette {
        accent: rgba_to_hsla(accent_rgb),
        underline_ink: color_with_alpha(accent_rgb, 0.72),
        fg: rgba_to_hsla(colors.on_surface),
        muted: rgba_to_hsla(colors.on_surface_muted),
        hover_wash: color_with_alpha(colors.on_surface, 0.035),
        serif_font: norel_serif_font(cx),
        row_height: px(ctx.row_height),
        bookmark_height: px(ctx.bar_height),
        body_px: px(style.typography.body_px.min(14.0)),
        compact: ctx.compact,
        show_settled_bar: ctx.gliding.is_none(),
    };

    let total = items.len();
    let mut rows = Vec::with_capacity(total + 4);
    let mut last_section: Option<SharedString> = None;
    for (ix, (item, handle)) in items.into_iter().zip(ctx.focus_handles).enumerate() {
        if !ctx.compact
            && let Some(sec) = &item.section
            && last_section.as_ref() != Some(sec)
        {
            rows.push(
                div()
                    .flex_shrink_0()
                    .pt(px(if ix == 0 { 4.0 } else { 14.0 }))
                    .pb(px(4.0))
                    .px(px(12.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_family(palette.serif_font.clone())
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.muted)
                    .child(sec.clone())
                    .into_any_element(),
            );
            last_section = Some(sec.clone());
        }
        let selected = item.id == *ctx.active_id;
        let meta = ctx.item_meta(ix, total, selected, handle);
        rows.push(
            render_editorial_item(ctx.rail_id, item, meta, &palette, &ctx.book, ctx.on_select)
                .into_any_element(),
        );
    }

    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(EDITORIAL_ROW_GAP))
        .child(stack_bounds_observer(ctx.book))
        .children(rows)
        .when_some(ctx.gliding, |this, slot| {
            this.child(
                div()
                    .absolute()
                    .left(px(slot.x))
                    .top(px(slot.y))
                    .w(px(slot.width))
                    .h(px(slot.height))
                    .rounded(px(1.0))
                    .bg(palette.accent)
                    .child(request_glide_frame()),
            )
        })
        .into_any_element()
}

fn render_editorial_item(
    rail_id: &ElementId,
    item: NorelNavItem,
    meta: NavItemMeta<'_>,
    p: &EditorialRowPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> impl IntoElement + use<> {
    let (item_id, obs_id, label) = (item.id.clone(), item.id.clone(), item.label.clone());
    let (fg, hover_wash, underline_ink) = (p.fg, p.hover_wash, p.underline_ink);
    let (serif_font, selected) = (p.serif_font.clone(), meta.selected);

    let row = div()
        .id((rail_id.clone(), item.id))
        .relative()
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(p.compact, |this| this.justify_center())
        .gap(px(9.0))
        .min_h(p.row_height)
        .py(px(4.0))
        .px(if p.compact { px(0.0) } else { px(12.0) })
        .rounded(px(2.0))
        .cursor_pointer()
        .text_size(p.body_px)
        .text_color(if selected { p.fg } else { p.muted })
        .when(selected, |this| {
            this.font_family(serif_font)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!selected, |this| {
            this.hover(move |s| s.text_color(fg).bg(hover_wash))
        })
        .child(slot_bounds_observer(Rc::clone(book), obs_id))
        .when(selected && p.show_settled_bar, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w(px(PRECISION_BAR_WIDTH))
                            .h(p.bookmark_height)
                            .rounded(px(1.0))
                            .bg(p.accent),
                    ),
            )
        })
        .child(Icon::new(item.icon).size(px(15.0)).text_color(if selected {
            p.accent
        } else {
            p.muted
        }))
        .when(!p.compact, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .child(
                        div()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .when(selected, |l| {
                                l.border_b_1().border_color(underline_ink).pb(px(1.0))
                            })
                            .child(item.label),
                    ),
            )
        });
    wire_nav_item(row, item_id, label, meta, Vec::new(), on_select)
}

#[derive(Clone)]
struct GlassRowPalette {
    accent: Hsla,
    active_pill_bg: Hsla,
    active_pill_border: Hsla,
    specular_rim: Hsla,
    active_shadows: Vec<BoxShadow>,
    fg: Hsla,
    muted: Hsla,
    row_radius: Pixels,
    row_height: Pixels,
    body_px: Pixels,
    compact: bool,
    show_settled_pill: bool,
    spotlight_signature: InteractionSignature,
    scope: Option<NorelScope>,
}

fn build_glass_palette(ctx: &NavStackCtx<'_>, cx: &App) -> GlassRowPalette {
    let style = &ctx.preset.style;
    let colors = &style.colors;
    let scope = ctx.raw_scope.unwrap_or_default();
    let border_alpha = if active_backdrop_status(cx).0.is_translucent() {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let (rim_rgb, rim_alpha) = if style.specular_rim_alpha > 0.0 {
        (style.specular_rim_color, style.specular_rim_alpha)
    } else if style.mode.is_dark() {
        (RgbaColor::from_hex(0xE6_EE_FF), 0.18)
    } else {
        (RgbaColor::from_hex(0xFF_FF_FF), 0.78)
    };
    GlassRowPalette {
        accent: rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary)),
        active_pill_bg: rgba_to_hsla(active_surface_bg(SurfaceLevel::High, cx)),
        active_pill_border: color_with_alpha(colors.outline_variant, border_alpha),
        specular_rim: color_with_alpha(rim_rgb, rim_alpha),
        active_shadows: shadow_box_shadows(ShadowElevation::Subtle, style.mode.is_dark()),
        fg: rgba_to_hsla(colors.on_surface),
        muted: rgba_to_hsla(colors.on_surface_muted),
        row_radius: px(scope.radius_override.unwrap_or(10.0)),
        row_height: px(ctx.row_height),
        body_px: px(style.typography.body_px),
        compact: ctx.compact,
        show_settled_pill: ctx.gliding.is_none(),
        spotlight_signature: scope
            .interaction_signature
            .unwrap_or(InteractionSignature::SpecularSpotlight),
        scope: ctx.raw_scope,
    }
}

pub(crate) fn build_glass_stack(
    ctx: NavStackCtx<'_>,
    items: Vec<NorelNavItem>,
    cx: &App,
) -> AnyElement {
    let palette = build_glass_palette(&ctx, cx);
    let total = items.len();
    let mut rows = Vec::with_capacity(total + 4);
    let mut last_section: Option<SharedString> = None;
    for (ix, (item, handle)) in items.into_iter().zip(ctx.focus_handles).enumerate() {
        if !ctx.compact
            && let Some(sec) = &item.section
            && last_section.as_ref() != Some(sec)
        {
            rows.push(render_caps_section(sec, palette.muted, ix == 0));
            last_section = Some(sec.clone());
        }
        let selected = item.id == *ctx.active_id;
        let meta = ctx.item_meta(ix, total, selected, handle);
        rows.push(if selected {
            render_glass_selected(ctx.rail_id, item, meta, &palette, &ctx.book, ctx.on_select)
        } else {
            render_glass_unselected(ctx.rail_id, item, meta, &palette, &ctx.book, ctx.on_select)
        });
    }

    let inner_r = (f32::from(palette.row_radius) - 1.0).max(0.0);
    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(GLASS_ROW_GAP))
        .child(stack_bounds_observer(ctx.book))
        .when_some(ctx.gliding, |this, slot| {
            this.child(
                div()
                    .absolute()
                    .left(px(slot.x))
                    .top(px(slot.y))
                    .w(px(slot.width))
                    .h(px(slot.height))
                    .rounded(palette.row_radius)
                    .bg(palette.active_pill_bg)
                    .border_1()
                    .border_color(palette.active_pill_border)
                    .shadow(palette.active_shadows.clone())
                    .child(specular_rim_overlay(inner_r, palette.specular_rim))
                    .child(request_glide_frame()),
            )
        })
        .children(rows)
        .into_any_element()
}

fn specular_rim_overlay(inner_r: f32, color: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .rounded(px(inner_r))
        .border_t_1()
        .border_color(color)
}

fn truncated_label(label: SharedString) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(label)
}

fn render_glass_selected(
    rail_id: &ElementId,
    item: NorelNavItem,
    meta: NavItemMeta<'_>,
    p: &GlassRowPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> AnyElement {
    let (item_id, obs_id, label) = (item.id.clone(), item.id.clone(), item.label.clone());
    let inner_r = (f32::from(p.row_radius) - 1.0).max(0.0);
    let base_shadows = if p.show_settled_pill {
        p.active_shadows.clone()
    } else {
        Vec::new()
    };
    let row = div()
        .id((rail_id.clone(), item.id))
        .relative()
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(p.compact, |this| this.justify_center())
        .gap(px(8.0))
        .min_h(p.row_height)
        .py(px(4.0))
        .px(if p.compact { px(0.0) } else { px(10.0) })
        .rounded(p.row_radius)
        .cursor_pointer()
        .text_size(p.body_px)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.fg)
        .when(p.show_settled_pill, |this| {
            this.bg(p.active_pill_bg)
                .border_1()
                .border_color(p.active_pill_border)
                .shadow(p.active_shadows.clone())
        })
        .child(slot_bounds_observer(Rc::clone(book), obs_id))
        .child(Icon::new(item.icon).size(px(15.0)).text_color(p.accent))
        .when(!p.compact, |this| this.child(truncated_label(item.label)))
        .when(p.show_settled_pill, |this| {
            this.child(specular_rim_overlay(inner_r, p.specular_rim))
        });
    wire_nav_item(row, item_id, label, meta, base_shadows, on_select).into_any_element()
}

fn render_glass_unselected(
    rail_id: &ElementId,
    item: NorelNavItem,
    meta: NavItemMeta<'_>,
    p: &GlassRowPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> AnyElement {
    let (item_id, obs_id, label) = (item.id.clone(), item.id.clone(), item.label.clone());
    let mut layer = NorelFeedbackLayer::new((rail_id.clone(), item.id))
        .signature(p.spotlight_signature)
        .corner_radius(p.row_radius)
        .track_focus_handle(meta.handle.clone(), meta.is_stop)
        .focus_ring(meta.ring.to_vec())
        .a11y(nav_item_a11y(label, false, meta.ix, meta.total))
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(p.compact, |this| this.justify_center())
        .gap(px(8.0))
        .min_h(p.row_height)
        .py(px(4.0))
        .px(if p.compact { px(0.0) } else { px(10.0) })
        .rounded(p.row_radius)
        .text_size(p.body_px)
        .text_color(p.muted)
        .child(slot_bounds_observer(Rc::clone(book), obs_id))
        .child(Icon::new(item.icon).size(px(15.0)).text_color(p.muted))
        .when(!p.compact, |this| this.child(truncated_label(item.label)));
    if let Some(sc) = p.scope {
        layer = layer.scope(sc);
    }
    if let Some(cb) = on_select.clone() {
        layer = layer.on_click(move |_, window, cx| cb(&item_id, window, cx));
    }
    layer.into_any_element()
}
