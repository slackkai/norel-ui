//! Layout-driven stack & item renderers for [`NavStyle::HardwareRail`] (`Tactile`) and
//! [`NavStyle::GridIndex`] (`Swiss`) inside [`crate::nav_rail::NorelNavRail`].

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, App, BoxShadow, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, SharedString, Styled as _, div, point,
    prelude::FluentBuilder as _, px,
};
use norel_design::color::RgbaColor;
use norel_design::spec::SurfaceLevel;

use crate::nav_rail::NorelNavItem;
use crate::nav_rail_items::{NavSelectHandler, NavStackCtx, render_caps_section};
use crate::nav_rail_motion::{
    NavBoundsBook, request_glide_frame, slot_bounds_observer, stack_bounds_observer,
};
use crate::theme_bridge::{active_surface_bg, color_with_alpha, norel_mono_font, rgba_to_hsla};

const HARDWARE_ROW_GAP: f32 = 4.0;

#[derive(Clone)]
struct HardwareRowPalette {
    accent: Hsla,
    led_glow: BoxShadow,
    well_bg: Hsla,
    well_border: Hsla,
    well_top_shadow: Hsla,
    well_bottom_glint: Hsla,
    hover_bg: Hsla,
    fg: Hsla,
    muted: Hsla,
    row_radius: Pixels,
    row_height: Pixels,
    body_px: Pixels,
    compact: bool,
    show_settled_well: bool,
}

fn build_hardware_palette(ctx: &NavStackCtx<'_>, cx: &App) -> HardwareRowPalette {
    let style = &ctx.preset.style;
    let colors = &style.colors;
    let scope = ctx.raw_scope.unwrap_or_default();
    let accent_rgb = scope.accent_override.unwrap_or(colors.primary);
    let is_dark = style.mode.is_dark();
    let led_glow = BoxShadow {
        color: color_with_alpha(accent_rgb, 0.55),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(5.0),
        spread_radius: px(0.5),
        inset: false,
    };
    HardwareRowPalette {
        accent: rgba_to_hsla(accent_rgb),
        led_glow,
        well_bg: rgba_to_hsla(active_surface_bg(SurfaceLevel::Lowest, cx)),
        well_border: rgba_to_hsla(colors.outline),
        well_top_shadow: color_with_alpha(
            RgbaColor::from_hex(0x0B_0C_0F),
            if is_dark { 0.45 } else { 0.18 },
        ),
        well_bottom_glint: color_with_alpha(
            RgbaColor::from_hex(0xFF_FF_FF),
            if is_dark { 0.10 } else { 0.65 },
        ),
        hover_bg: color_with_alpha(colors.on_surface, ctx.preset.feedback.hover_opacity),
        fg: rgba_to_hsla(colors.on_surface),
        muted: rgba_to_hsla(colors.on_surface_muted),
        row_radius: px(scope.radius_override.unwrap_or(6.0)),
        row_height: px(ctx.row_height),
        body_px: px(style.typography.body_px),
        compact: ctx.compact,
        show_settled_well: ctx.gliding.is_none(),
    }
}

pub(crate) fn build_hardware_stack(
    ctx: NavStackCtx<'_>,
    items: Vec<NorelNavItem>,
    cx: &App,
) -> AnyElement {
    let palette = build_hardware_palette(&ctx, cx);
    let mut rows = Vec::with_capacity(items.len() + 4);
    let mut last_section: Option<SharedString> = None;
    for (ix, item) in items.into_iter().enumerate() {
        if !ctx.compact
            && let Some(sec) = &item.section
            && last_section.as_ref() != Some(sec)
        {
            rows.push(render_caps_section(sec, palette.muted, ix == 0));
            last_section = Some(sec.clone());
        }
        let selected = item.id == *ctx.active_id;
        rows.push(
            render_hardware_item(
                ctx.rail_id,
                item,
                selected,
                &palette,
                &ctx.book,
                ctx.on_select,
            )
            .into_any_element(),
        );
    }

    let inner_r = (f32::from(palette.row_radius) - 1.0).max(0.0);
    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(HARDWARE_ROW_GAP))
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
                    .bg(palette.well_bg)
                    .border_1()
                    .border_color(palette.well_border)
                    .child(recessed_well_edges(
                        inner_r,
                        palette.well_top_shadow,
                        palette.well_bottom_glint,
                    ))
                    .child(request_glide_frame()),
            )
        })
        .children(rows)
        .into_any_element()
}

fn recessed_well_edges(inner_r: f32, top_shadow: Hsla, bottom_glint: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .rounded(px(inner_r))
        .border_t_1()
        .border_color(top_shadow)
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(inner_r))
                .border_b_1()
                .border_color(bottom_glint),
        )
}

fn render_hardware_item(
    rail_id: &ElementId,
    item: NorelNavItem,
    selected: bool,
    p: &HardwareRowPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> impl IntoElement + use<> {
    let (item_id, obs_id, handler) = (item.id.clone(), item.id.clone(), on_select.clone());
    let (fg, hover_bg) = (p.fg, p.hover_bg);
    let inner_r = (f32::from(p.row_radius) - 1.0).max(0.0);

    div()
        .id((rail_id.clone(), item.id.clone()))
        .relative()
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(p.compact, |this| this.justify_center().gap(px(4.0)))
        .when(!p.compact, |this| this.gap(px(8.0)))
        .min_h(p.row_height)
        .py(px(4.0))
        .px(if p.compact { px(0.0) } else { px(10.0) })
        .rounded(p.row_radius)
        .cursor_pointer()
        .text_size(p.body_px)
        .text_color(if selected { p.fg } else { p.muted })
        .when(selected, |this| this.font_weight(FontWeight::SEMIBOLD))
        .when(selected && p.show_settled_well, |this| {
            this.bg(p.well_bg).border_1().border_color(p.well_border)
        })
        .when(!selected, |this| {
            this.hover(move |s| s.bg(hover_bg).text_color(fg))
        })
        .child(slot_bounds_observer(Rc::clone(book), obs_id))
        .when(selected && p.show_settled_well, |this| {
            this.child(recessed_well_edges(
                inner_r,
                p.well_top_shadow,
                p.well_bottom_glint,
            ))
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
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(item.label),
            )
        })
        .when(selected, |this| {
            this.child(
                div()
                    .flex_shrink_0()
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded(px(999.0))
                    .bg(p.accent)
                    .shadow(vec![p.led_glow.clone()]),
            )
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            if let Some(cb) = &handler {
                cb(&item_id, window, cx);
            }
        })
}

#[derive(Clone)]
struct GridIndexPalette {
    accent: Hsla,
    active_bg: Hsla,
    active_fg: Hsla,
    section_bg: Hsla,
    hover_bg: Hsla,
    rule_color: Hsla,
    strong_rule: Hsla,
    fg: Hsla,
    muted: Hsla,
    mono_font: SharedString,
    row_height: Pixels,
    body_px: Pixels,
    compact: bool,
    show_settled_block: bool,
}

pub(crate) fn build_grid_index_stack(
    ctx: NavStackCtx<'_>,
    items: Vec<NorelNavItem>,
    cx: &App,
) -> AnyElement {
    let style = &ctx.preset.style;
    let colors = &style.colors;
    let scope = ctx.raw_scope.unwrap_or_default();
    let palette = GridIndexPalette {
        accent: rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary)),
        active_bg: rgba_to_hsla(colors.inverse_surface),
        active_fg: rgba_to_hsla(colors.inverse_on_surface),
        section_bg: rgba_to_hsla(colors.surfaces.surface_container_low),
        hover_bg: rgba_to_hsla(colors.surfaces.surface_container_high),
        rule_color: rgba_to_hsla(colors.outline_variant),
        strong_rule: rgba_to_hsla(colors.outline),
        fg: rgba_to_hsla(colors.on_surface),
        muted: rgba_to_hsla(colors.on_surface_muted),
        mono_font: norel_mono_font(cx),
        row_height: px(ctx.row_height),
        body_px: px(style.typography.body_px),
        compact: ctx.compact,
        show_settled_block: ctx.gliding.is_none(),
    };

    let mut rows = Vec::with_capacity(items.len() + 4);
    let mut last_section: Option<SharedString> = None;
    for (ix, item) in items.into_iter().enumerate() {
        if !ctx.compact
            && let Some(sec) = &item.section
            && last_section.as_ref() != Some(sec)
        {
            rows.push(render_grid_section(sec, &palette, ix == 0));
            last_section = Some(sec.clone());
        }
        let selected = item.id == *ctx.active_id;
        rows.push(
            render_grid_index_item(
                ctx.rail_id,
                ix + 1,
                item,
                selected,
                &palette,
                &ctx.book,
                ctx.on_select,
            )
            .into_any_element(),
        );
    }

    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(0.0))
        .child(stack_bounds_observer(ctx.book))
        .when_some(ctx.gliding, |this, slot| {
            this.child(
                div()
                    .absolute()
                    .left(px(slot.x))
                    .top(px(slot.y))
                    .w(px(slot.width))
                    .h(px(slot.height))
                    .bg(palette.active_bg)
                    .child(request_glide_frame()),
            )
        })
        .children(rows)
        .into_any_element()
}

fn render_grid_section(label: &SharedString, p: &GridIndexPalette, first: bool) -> AnyElement {
    div()
        .flex_shrink_0()
        .when(!first, |this| this.border_t_1().border_color(p.strong_rule))
        .border_b_2()
        .border_color(p.strong_rule)
        .bg(p.section_bg)
        .px(px(12.0))
        .py(px(5.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(10.5))
        .font_weight(FontWeight::BOLD)
        .text_color(p.fg)
        .child(label.to_uppercase())
        .into_any_element()
}

fn render_grid_index_item(
    rail_id: &ElementId,
    index: usize,
    item: NorelNavItem,
    selected: bool,
    p: &GridIndexPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> impl IntoElement + use<> {
    let (item_id, obs_id, handler) = (item.id.clone(), item.id.clone(), on_select.clone());
    let (fg, hover_bg) = (p.fg, p.hover_bg);
    let idx_label = SharedString::from(format!("{index:02}"));
    let text_color = if selected { p.active_fg } else { p.fg };
    let idx_color = if selected { p.active_fg } else { p.muted };

    div()
        .id((rail_id.clone(), item.id.clone()))
        .relative()
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(p.compact, |this| this.justify_center().gap(px(4.0)))
        .when(!p.compact, |this| this.gap(px(8.0)))
        .min_h(p.row_height)
        .py(px(4.0))
        .px(if p.compact { px(4.0) } else { px(12.0) })
        .border_b_1()
        .border_color(p.rule_color)
        .cursor_pointer()
        .text_size(p.body_px)
        .text_color(text_color)
        .font_weight(if selected {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .when(selected && p.show_settled_block, |this| {
            this.bg(p.active_bg)
        })
        .when(!selected, |this| {
            this.hover(move |s| s.bg(hover_bg).text_color(fg))
        })
        .child(slot_bounds_observer(Rc::clone(book), obs_id))
        .when(selected, |this| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(px(4.0))
                    .bg(p.accent),
            )
        })
        .child(
            div()
                .flex_shrink_0()
                .font_family(p.mono_font.clone())
                .text_size(px(if p.compact { 10.5 } else { 11.0 }))
                .font_weight(FontWeight::BOLD)
                .text_color(idx_color)
                .child(idx_label),
        )
        .child(Icon::new(item.icon).size(px(14.0)).text_color(if selected {
            p.active_fg
        } else {
            p.muted
        }))
        .when(!p.compact, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(item.label),
            )
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            if let Some(cb) = &handler {
                cb(&item_id, window, cx);
            }
        })
}
