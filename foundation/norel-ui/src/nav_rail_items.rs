//! Layout-driven item renderers for [`NavStyle::ExpandedSidebar`] (`Precision`) and
//! [`NavStyle::TonalNavRail`] (`Tonal`) inside [`crate::nav_rail::NorelNavRail`].

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, App, BoxShadow, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::{NavStyle, NorelScope, StyleSpec, SurfaceLevel};

use crate::nav_rail::{NavItemMeta, NorelNavItem, wire_nav_item};
use crate::nav_rail_motion::{
    NavBoundsBook, PRECISION_BAR_WIDTH, RelativeSlot, request_glide_frame, slot_bounds_observer,
    stack_bounds_observer,
};
use crate::theme_bridge::{
    active_backdrop_status, active_surface_bg, color_with_alpha, rgba_to_hsla,
};

const SIDEBAR_ROW_GAP: f32 = 3.0;
const TONAL_ITEM_GAP: f32 = 5.0;
const TONAL_PILL_HEIGHT: f32 = 32.0;
const TONAL_PILL_WIDTH: f32 = 56.0;

pub(crate) type NavSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy)]
pub(crate) struct RailPadding {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
    pub center_slots: bool,
}

impl RailPadding {
    const fn new(top: f32, bottom: f32, left: f32, right: f32, center_slots: bool) -> Self {
        Self {
            top,
            bottom,
            left,
            right,
            center_slots,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct RailChrome {
    pub bg: Hsla,
    pub border: Hsla,
    pub border_w: f32,
}

pub(crate) fn rail_padding(nav_style: NavStyle, compact: bool, style: &StyleSpec) -> RailPadding {
    let side = if compact { 6.0 } else { 8.0 };
    match nav_style {
        NavStyle::ExpandedSidebar => RailPadding::new(8.0, 8.0, 8.0, 8.0, false),
        NavStyle::TonalNavRail => RailPadding::new(2.0, 10.0, 8.0, 8.0, true),
        NavStyle::EditorialNav => {
            let x = if compact { 6.0 } else { 10.0 };
            RailPadding::new(10.0, 10.0, x, x, false)
        }
        NavStyle::FloatingGlassRail => {
            let inset = style.spacing.island_gap_px.max(8.0);
            RailPadding::new(
                inset,
                inset,
                if compact { 6.0 } else { inset },
                if compact { 6.0 } else { 4.0 },
                false,
            )
        }
        NavStyle::HardwareRail => RailPadding::new(10.0, 10.0, side, side, false),
        NavStyle::GridIndex => RailPadding::new(0.0, 8.0, 0.0, 0.0, false),
    }
}

pub(crate) fn resolve_rail_chrome(
    nav_style: NavStyle,
    style: &StyleSpec,
    scope: NorelScope,
    cx: &App,
) -> RailChrome {
    let border_alpha = if active_backdrop_status(cx).0.is_translucent() {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let (level, default_border, border_px, strong, scale) = match nav_style {
        NavStyle::ExpandedSidebar => (SurfaceLevel::Low, true, 1.0, false, 1.0),
        NavStyle::TonalNavRail | NavStyle::FloatingGlassRail => {
            (SurfaceLevel::Low, false, 1.0, false, 1.0)
        }
        NavStyle::EditorialNav => (SurfaceLevel::Canvas, true, 1.0, false, 0.72),
        NavStyle::HardwareRail => (SurfaceLevel::Low, true, 1.0, true, 1.0),
        NavStyle::GridIndex => (SurfaceLevel::Canvas, true, 2.0, true, 1.0),
    };
    let base_border = if strong {
        style.colors.outline
    } else {
        style.colors.outline_variant
    };
    let show = scope.show_border.unwrap_or(default_border);
    RailChrome {
        bg: rgba_to_hsla(active_surface_bg(level, cx)),
        border: color_with_alpha(base_border, border_alpha * scale),
        border_w: if show { border_px } else { 0.0 },
    }
}

/// Shared context passed from [`crate::nav_rail::NorelNavRail`] to all six style stack builders.
pub(crate) struct NavStackCtx<'a> {
    pub rail_id: &'a ElementId,
    pub active_id: &'a SharedString,
    pub preset: &'a DesignPreset,
    pub raw_scope: Option<NorelScope>,
    pub row_height: f32,
    pub bar_height: f32,
    pub compact: bool,
    pub book: Rc<RefCell<NavBoundsBook>>,
    pub gliding: Option<RelativeSlot>,
    pub focus_handles: &'a [FocusHandle],
    pub focus_ring: &'a [BoxShadow],
    pub tab_stop: Option<usize>,
    pub on_select: &'a Option<NavSelectHandler>,
}

impl<'a> NavStackCtx<'a> {
    pub(crate) const fn item_meta(
        &self,
        ix: usize,
        total: usize,
        selected: bool,
        handle: &'a FocusHandle,
    ) -> NavItemMeta<'a> {
        NavItemMeta {
            ix,
            total,
            selected,
            is_stop: matches!(self.tab_stop, Some(s) if s == ix),
            handle,
            ring: self.focus_ring,
        }
    }
}

#[derive(Clone, Copy)]
struct SidebarRowPalette {
    accent: Hsla,
    active_bg: Hsla,
    hover_bg: Hsla,
    fg: Hsla,
    muted: Hsla,
    row_radius: Pixels,
    row_height: Pixels,
    bar_height: Pixels,
    body_px: Pixels,
    compact: bool,
    show_settled_bar: bool,
}

#[derive(Clone, Copy)]
struct TonalItemPalette {
    active_pill_bg: Hsla,
    active_fg: Hsla,
    muted: Hsla,
    hover_pill: Hsla,
    pill_radius: Pixels,
    show_settled_pill: bool,
}

/// Renders an uppercase section divider label shared by `ExpandedSidebar` and `FloatingGlassRail`.
pub(crate) fn render_caps_section(label: &SharedString, muted: Hsla, first: bool) -> AnyElement {
    div()
        .flex_shrink_0()
        .pt(px(if first { 2.0 } else { 10.0 }))
        .pb(px(4.0))
        .px(px(10.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(muted)
        .child(label.to_uppercase())
        .into_any_element()
}

pub(crate) fn build_expanded_stack(
    ctx: NavStackCtx<'_>,
    items: Vec<NorelNavItem>,
    cx: &App,
) -> AnyElement {
    let style = &ctx.preset.style;
    let colors = &style.colors;
    let scope = ctx.raw_scope.unwrap_or_default();
    let accent = rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary));
    let hover_tint = if ctx.preset.feedback.use_state_layer_tint {
        scope.accent_override.unwrap_or(colors.primary)
    } else {
        colors.on_surface
    };
    let palette = SidebarRowPalette {
        accent,
        active_bg: rgba_to_hsla(active_surface_bg(SurfaceLevel::High, cx)),
        hover_bg: color_with_alpha(hover_tint, ctx.preset.feedback.hover_opacity),
        fg: rgba_to_hsla(colors.on_surface),
        muted: rgba_to_hsla(colors.on_surface_muted),
        row_radius: px(scope.radius_override.unwrap_or(style.radius.md)),
        row_height: px(ctx.row_height),
        bar_height: px(ctx.bar_height),
        body_px: px(style.typography.body_px),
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
            rows.push(render_caps_section(sec, palette.muted, ix == 0));
            last_section = Some(sec.clone());
        }
        let selected = item.id == *ctx.active_id;
        let meta = ctx.item_meta(ix, total, selected, handle);
        rows.push(
            render_sidebar_item(ctx.rail_id, item, meta, palette, &ctx.book, ctx.on_select)
                .into_any_element(),
        );
    }

    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(SIDEBAR_ROW_GAP))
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
                    .bg(accent)
                    .child(request_glide_frame()),
            )
        })
        .into_any_element()
}

pub(crate) fn build_tonal_stack(ctx: NavStackCtx<'_>, items: Vec<NorelNavItem>) -> AnyElement {
    let style = &ctx.preset.style;
    let colors = &style.colors;
    let scope = ctx.raw_scope.unwrap_or_default();
    let pill_bg = scope
        .accent_override
        .map(|c| color_with_alpha(c, 0.22))
        .unwrap_or_else(|| rgba_to_hsla(colors.secondary_container));
    let palette = TonalItemPalette {
        active_pill_bg: pill_bg,
        active_fg: rgba_to_hsla(colors.on_secondary_container),
        muted: rgba_to_hsla(colors.on_surface_muted),
        hover_pill: color_with_alpha(colors.on_surface, ctx.preset.feedback.hover_opacity),
        pill_radius: px(style.radius.pill),
        show_settled_pill: ctx.gliding.is_none(),
    };

    div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(TONAL_ITEM_GAP))
        .child(stack_bounds_observer(Rc::clone(&ctx.book)))
        .when_some(ctx.gliding, |this, slot| {
            this.child(
                div()
                    .absolute()
                    .left(px(slot.x))
                    .top(px(slot.y))
                    .w(px(slot.width))
                    .h(px(slot.height))
                    .rounded(palette.pill_radius)
                    .bg(pill_bg)
                    .child(request_glide_frame()),
            )
        })
        .children({
            let total = items.len();
            items
                .into_iter()
                .zip(ctx.focus_handles)
                .enumerate()
                .map(move |(ix, (item, handle))| {
                    let selected = item.id == *ctx.active_id;
                    let meta = ctx.item_meta(ix, total, selected, handle);
                    render_tonal_item(ctx.rail_id, item, meta, palette, &ctx.book, ctx.on_select)
                })
        })
        .into_any_element()
}

fn render_sidebar_item(
    rail_id: &ElementId,
    item: NorelNavItem,
    meta: NavItemMeta<'_>,
    p: SidebarRowPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> impl IntoElement + use<> {
    let (item_id, obs_id, label) = (item.id.clone(), item.id.clone(), item.label.clone());
    let selected = meta.selected;
    let row = div()
        .id((rail_id.clone(), item.id))
        .relative()
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(p.compact, |this| this.justify_center())
        .gap(px(8.0))
        .min_h(p.row_height)
        .py(px(3.0))
        .px(if p.compact { px(0.0) } else { px(10.0) })
        .rounded(p.row_radius)
        .cursor_pointer()
        .text_size(p.body_px)
        .text_color(if selected { p.fg } else { p.muted })
        .when(selected, |this| {
            this.bg(p.active_bg).font_weight(FontWeight::MEDIUM)
        })
        .when(!selected, |this| {
            this.hover(move |s| s.bg(p.hover_bg).text_color(p.fg))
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
                            .h(p.bar_height)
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
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(item.label),
            )
        });
    wire_nav_item(row, item_id, label, meta, Vec::new(), on_select)
}

fn render_tonal_item(
    rail_id: &ElementId,
    item: NorelNavItem,
    meta: NavItemMeta<'_>,
    p: TonalItemPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> impl IntoElement + use<> {
    let (item_id, obs_id, label) = (item.id.clone(), item.id.clone(), item.label.clone());
    let selected = meta.selected;
    let row = div()
        .id((rail_id.clone(), item.id))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_start()
        .py(px(4.0))
        .gap(px(2.0))
        .rounded(px(8.0))
        .cursor_pointer()
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(px(TONAL_PILL_WIDTH))
                .h(px(TONAL_PILL_HEIGHT))
                .rounded(p.pill_radius)
                .when(selected && p.show_settled_pill, |this| {
                    this.bg(p.active_pill_bg)
                })
                .when(!selected, |this| this.hover(move |s| s.bg(p.hover_pill)))
                .child(slot_bounds_observer(Rc::clone(book), obs_id))
                .child(Icon::new(item.icon).size(px(17.0)).text_color(if selected {
                    p.active_fg
                } else {
                    p.muted
                })),
        )
        .child(
            div()
                .w_full()
                .text_center()
                .text_size(px(11.0))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { p.active_fg } else { p.muted })
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(item.label),
        );
    wire_nav_item(row, item_id, label, meta, Vec::new(), on_select)
}
