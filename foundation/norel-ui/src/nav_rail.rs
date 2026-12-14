//! Morphing navigation container switching seamlessly across all six [`NavStyle`] worlds:
//! - [`NavStyle::ExpandedSidebar`] (`Precision`: `196/52px` docked sidebar, `2px` sharp bar)
//! - [`NavStyle::TonalNavRail`] (`Tonal`: `80px` borderless rail, `999px` spring capsule)
//! - [`NavStyle::EditorialNav`] (`Paper`: `212/52px` borderless serif TOC, zero filled box,
//!   `2px` warm bookmark tick + ink underline)
//! - [`NavStyle::FloatingGlassRail`] (`Atmosphere`: `204/56px` Mica-breathing `8px`-inset rail,
//!   frosted specular capsule + `SpecularSpotlight` hover)
//! - [`NavStyle::HardwareRail`] (`Tactile`: `208/54px` anodized panel, recessed active well + `6px` LED)
//! - [`NavStyle::GridIndex`] (`Swiss`: `216/56px` `2px` ink edge, monospace `01/02` index + inverted block)

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::component::{IconName, v_flex};
use gpui_kit::{
    AnyElement, App, BoxShadow, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, Role, SharedString, SpringState, Stateful,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NavStyle, NorelScope, SpringSpec, StyleSpec, SurfaceLevel};

use crate::a11y_focus::{
    A11yProps, FocusRingExt as _, FocusRingPlacement, RovingAxis, focus_ring_box_shadows,
    roving_move_for_key, roving_step_index, roving_tab_stop_index, use_keyed_focus_handle,
};

use crate::expand::{DEFAULT_EXPAND_EPSILON_PX, NorelExpand, step_expand_spring};
use crate::nav_rail_hardware_swiss::{build_grid_index_stack, build_hardware_stack};
use crate::nav_rail_items::{
    NavSelectHandler, NavStackCtx, RailChrome, RailPadding, build_expanded_stack,
    build_tonal_stack, rail_padding, resolve_rail_chrome,
};
use crate::nav_rail_motion::{NavBoundsBook, NavRailMotion, RelativeSlot, precision_bar_height};
use crate::nav_rail_styles::{build_editorial_stack, build_glass_stack, editorial_bookmark_height};
use crate::scope::{control_scope, resolve_scoped_preset, scoped_surface_bg};
use crate::smooth_scroll::{NorelSmoothScroll, ScrollbarVisibility};
use crate::theme_bridge::rgba_to_hsla;

/// Navigation item rendered by [`NorelNavRail`].
#[derive(Clone)]
pub struct NorelNavItem {
    /// Stable identifier passed back to `on_select`.
    pub id: SharedString,
    /// Display label rendered next to or beneath the icon.
    pub label: SharedString,
    /// Icon from `gpui-component`'s bundled icon set.
    pub icon: IconName,
    /// Optional section heading displayed above the first item of a group in expanded sidebars.
    pub section: Option<SharedString>,
}

impl NorelNavItem {
    /// Creates a new navigation item with `id`, `label`, and `icon`.
    #[must_use]
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        let (id, label) = (id.into(), label.into());
        Self {
            id,
            label,
            icon,
            section: None,
        }
    }

    /// Assigns a section group title (shown in expanded sidebar / TOC / glass rail modes).
    #[must_use]
    pub fn section(mut self, section: impl Into<SharedString>) -> Self {
        self.section = Some(section.into());
        self
    }
}

/// Morphing navigation sidebar / tonal rail / editorial TOC / floating glass rail synchronized
/// with the active [`norel_design::preset::DesignPreset`].
#[derive(IntoElement)]
pub struct NorelNavRail {
    id: ElementId,
    items: Vec<NorelNavItem>,
    active_id: SharedString,
    collapsed: bool,
    nav_style_override: Option<NavStyle>,
    scope: Option<NorelScope>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_select: Option<NavSelectHandler>,
    style: StyleRefinement,
}

macro_rules! rail_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
}

impl NorelNavRail {
    /// Creates a new navigation rail keyed by `id` with `items` and the currently `active_id`.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<NorelNavItem>,
        active_id: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            active_id: active_id.into(),
            collapsed: false,
            nav_style_override: None,
            scope: None,
            header: None,
            footer: None,
            on_select: None,
            style: StyleRefinement::default(),
        }
    }

    rail_setters! {
        /// Forces collapsed icon-only mode for collapsible [`NavStyle`] variants.
        collapsed(v: bool) => collapsed = v;
        /// Overrides the preset's [`NavStyle`] (useful for side-by-side comparison views).
        nav_style(v: NavStyle) => nav_style_override = Some(v);
        /// Applies an optional local [`NorelScope`] override (e.g. `accent_override` or `show_border`).
        scope(v: NorelScope) => scope = Some(v);
        /// Optional header element pinned at the top of the rail/sidebar.
        header(v: impl IntoElement) => header = Some(v.into_any_element());
        /// Optional footer element pinned at the bottom of the rail/sidebar.
        footer(v: impl IntoElement) => footer = Some(v.into_any_element());
    }

    /// Registers a click callback invoked with the selected item's [`NorelNavItem::id`].
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelNavRail {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Per-item roving focus, ring, and AccessKit metadata shared across all six [`NavStyle`] renderers.
#[derive(Clone, Copy)]
pub(crate) struct NavItemMeta<'a> {
    pub ix: usize,
    pub total: usize,
    pub selected: bool,
    pub is_stop: bool,
    pub handle: &'a FocusHandle,
    pub ring: &'a [BoxShadow],
}

/// Builds AccessKit `Tab` metadata with an always-present accessible label (even when collapsed).
pub(crate) fn nav_item_a11y(
    label: SharedString,
    selected: bool,
    ix: usize,
    total: usize,
) -> A11yProps {
    A11yProps {
        role: Some(Role::Tab),
        label: Some(label),
        selected: Some(selected),
        position: Some((ix + 1, total)),
        ..Default::default()
    }
}

/// Wires roving focus tracking, keyboard-only `Inset` focus ring, `.on_click` activation,
/// and `Role::Tab` AccessKit properties onto a nav item container.
pub(crate) fn wire_nav_item(
    el: Stateful<Div>,
    item_id: SharedString,
    label: SharedString,
    meta: NavItemMeta<'_>,
    base_shadows: Vec<BoxShadow>,
    on_select: &Option<NavSelectHandler>,
) -> Stateful<Div> {
    let handler = on_select.clone();
    let el = el
        .track_focus(meta.handle)
        .norel_focus_ring(base_shadows, meta.ring.to_vec());
    nav_item_a11y(label, meta.selected, meta.ix, meta.total).apply(el.on_click(
        move |_, window, cx| {
            cx.stop_propagation();
            if let Some(cb) = &handler {
                cb(&item_id, window, cx);
            }
        },
    ))
}

/// Resolves exact navigation rail width from `style.spacing` (zero hardcoded collapse constants).
#[must_use]
pub(crate) const fn resolve_rail_width(nav: NavStyle, compact: bool, style: &StyleSpec) -> f32 {
    if matches!(nav, NavStyle::TonalNavRail) || compact {
        style.spacing.nav_rail_width
    } else {
        style.spacing.sidebar_width
    }
}

impl RenderOnce for NorelNavRail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sc_ref = self.scope.as_ref();
        let preset = resolve_scoped_preset(sc_ref, cx);
        let style = &preset.style;
        let nav = self
            .nav_style_override
            .unwrap_or(preset.interaction.nav_style);
        let scope = control_scope(self.scope).unwrap_or_default();
        let bp = px(style.spacing.sidebar_collapse_breakpoint);
        let compact =
            nav.supports_collapse() && (self.collapsed || window.viewport_size().width < bp);
        let target_w = resolve_rail_width(nav, compact, style);
        let sp = preset.motion.spring_move;
        let (width, animating_w) = sample_rail_width(&self.id, nav, target_w, sp, window, cx);
        let lrh = style.spacing.list_row_height;
        let (ed, ex) = (lrh.max(30.0), lrh.max(28.0));
        let (row_h, bar_h) = match nav {
            NavStyle::ExpandedSidebar => (ex, Some(precision_bar_height(ex))),
            NavStyle::EditorialNav => (ed, Some(editorial_bookmark_height(ed))),
            NavStyle::FloatingGlassRail => (ed, None),
            NavStyle::HardwareRail => (lrh.max(32.0), None),
            NavStyle::GridIndex => (lrh.max(34.0), None),
            NavStyle::TonalNavRail => (32.0, None),
        };
        let (ids, nk) = ((&self.id, &self.active_id), (nav, compact, bar_h));
        let (book, gliding) = sample_nav_motion(ids, nk, sp, window, cx);
        let active_idx = self.items.iter().position(|it| it.id == self.active_id);
        let tab_stop = roving_tab_stop_index(active_idx, self.items.len(), |_| false);
        let mut handles = Vec::with_capacity(self.items.len());
        for (ix, it) in self.items.iter().enumerate() {
            let k = (self.id.clone(), it.id.clone());
            handles.push(use_keyed_focus_handle(k, tab_stop == Some(ix), window, cx));
        }
        let ring = focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Inset);
        let ctx = NavStackCtx {
            rail_id: &self.id,
            active_id: &self.active_id,
            preset: &preset,
            raw_scope: self.scope,
            row_height: row_h,
            bar_height: bar_h.unwrap_or(16.0),
            compact,
            book,
            gliding,
            focus_handles: &handles,
            focus_ring: &ring,
            tab_stop,
            on_select: &self.on_select,
        };
        let body = match nav {
            NavStyle::ExpandedSidebar => build_expanded_stack(ctx, self.items, cx),
            NavStyle::TonalNavRail => build_tonal_stack(ctx, self.items),
            NavStyle::EditorialNav => build_editorial_stack(ctx, self.items, cx),
            NavStyle::FloatingGlassRail => build_glass_stack(ctx, self.items, cx),
            NavStyle::HardwareRail => build_hardware_stack(ctx, self.items, cx),
            NavStyle::GridIndex => build_grid_index_stack(ctx, self.items, cx),
        };
        let mut chrome = resolve_rail_chrome(nav, style, scope, cx);
        let canvas = matches!(nav, NavStyle::EditorialNav | NavStyle::GridIndex);
        let lvl = [SurfaceLevel::Low, SurfaceLevel::Canvas][usize::from(canvas)];
        chrome.bg = rgba_to_hsla(scoped_surface_bg(&preset, sc_ref, lvl, cx));
        let pad = rail_padding(nav, compact, style);
        let (slots, sw) = ((self.header, self.footer), (width, animating_w, target_w));
        wrap_rail_shell(self.id, slots, self.style, sw, (chrome, pad), body, handles)
    }
}

fn wrap_rail_shell(
    id: ElementId,
    (header, footer): (Option<AnyElement>, Option<AnyElement>),
    style_ref: StyleRefinement,
    (width, animating_w, target_w): (f32, bool, f32),
    (chrome, pad): (RailChrome, RailPadding),
    body: AnyElement,
    handles: Vec<FocusHandle>,
) -> impl IntoElement + use<> {
    let slot = |el: AnyElement, top: f32, bot: f32| {
        let d = div().when(pad.center_slots, |d| d.flex().justify_center());
        d.pl(px(pad.left))
            .pr(px(pad.right))
            .pt(px(top))
            .pb(px(bot))
            .child(el)
    };
    let scroll = NorelSmoothScroll::new((id.clone(), "scroll"))
        .scrollbar_visibility(ScrollbarVisibility::for_rail_width(target_w))
        .flex_1()
        .min_h_0()
        .pl(px(pad.left))
        .pr(px(pad.right))
        .pt(px(pad.top))
        .pb(px(pad.bottom.max(10.0) + 6.0))
        .child(body);
    let hdr = NorelExpand::new((id.clone(), "header-expand"), header.is_some())
        .when_some(header, |e, h| e.child(slot(h, pad.top, 4.0)));
    let r = v_flex()
        .id(id)
        .flex_shrink_0()
        .w(px(width))
        .h_full()
        .bg(chrome.bg);
    let r = r
        .when(animating_w, Styled::overflow_hidden)
        .when(chrome.border_w > 0.0, |d| {
            d.border_r(px(chrome.border_w)).border_color(chrome.border)
        })
        .child(hdr)
        .child(scroll)
        .when_some(footer, |d, f| d.child(slot(f, 4.0, pad.bottom)));
    let lbl = Some(SharedString::from("Primary navigation"));
    let a11y = A11yProps {
        role: Some(Role::Navigation),
        label: lbl,
        ..Default::default()
    };
    let mut rail = a11y.apply(r);
    if !handles.is_empty() {
        rail = rail.on_key_down(move |ev, win, cx| {
            let Some(mv) = roving_move_for_key(&ev.keystroke, RovingAxis::Vertical) else {
                return;
            };
            let Some(cur) = handles.iter().position(|h| h.is_focused(win)) else {
                return;
            };
            if let Some(next) = roving_step_index(cur, handles.len(), |_| false, mv, true) {
                handles[next].focus(win, cx);
                cx.stop_propagation();
            }
        });
    }
    rail.style().refine(&style_ref);
    rail
}

#[derive(Clone, Copy)]
struct RailWidthState {
    spring: SpringState,
    nav_style: NavStyle,
    target_w: f32,
    updated_at: Instant,
}

impl RailWidthState {
    fn at(nav_style: NavStyle, w: f32, now: Instant) -> Self {
        let spring = SpringState {
            position: w,
            velocity: 0.0,
        };
        Self {
            spring,
            nav_style,
            target_w: w,
            updated_at: now,
        }
    }

    fn step(
        &mut self,
        nav: NavStyle,
        dst: f32,
        spec: SpringSpec,
        instant: bool,
        now: Instant,
    ) -> (f32, bool) {
        let eps = DEFAULT_EXPAND_EPSILON_PX;
        let rest = (self.spring.position - dst).abs() <= eps
            && self.spring.velocity.abs() <= eps * 8.0
            && (self.target_w - dst).abs() <= eps;
        if instant || self.nav_style != nav || rest {
            *self = Self::at(nav, dst, now);
            return (dst, false);
        }
        let dt = if (self.target_w - dst).abs() <= eps || self.spring.velocity != 0.0 {
            now.saturating_duration_since(self.updated_at).as_secs_f32()
        } else {
            0.0
        };
        let (next, settled) = step_expand_spring(spec, self.spring, dst, dt, eps);
        (self.spring, self.target_w, self.updated_at) = (next, dst, now);
        (next.position, !settled)
    }
}

fn sample_rail_width(
    id: &ElementId,
    nav: NavStyle,
    dst: f32,
    spec: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> (f32, bool) {
    let (now, instant) = (
        cx.background_executor().now(),
        cx.reduce_motion() || !window.is_window_active(),
    );
    let ent = window.use_keyed_state((id.clone(), "nav-width-spring"), cx, |_, _| {
        RailWidthState::at(nav, dst, now)
    });
    let eps = DEFAULT_EXPAND_EPSILON_PX;
    let cur = *ent.read(cx);
    if cur.nav_style == nav
        && (cur.spring.position - dst).abs() <= eps
        && cur.spring.velocity.abs() <= eps * 8.0
        && (cur.target_w - dst).abs() <= eps
    {
        return (dst, false);
    }
    let (w, anim) = ent.update(cx, |s, _| s.step(nav, dst, spec, instant, now));
    if anim && !instant {
        window.request_animation_frame();
    }
    (w, anim)
}

fn sample_nav_motion(
    (id, active_id): (&ElementId, &SharedString),
    (nav, compact, bar_h): (NavStyle, bool, Option<f32>),
    spring: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> (Rc<RefCell<NavBoundsBook>>, Option<RelativeSlot>) {
    let motion =
        window.use_keyed_state((id.clone(), "nav-motion"), cx, |_, _| NavRailMotion::new());
    let (now, allow) = (
        cx.background_executor().now(),
        !cx.reduce_motion() && window.is_window_active(),
    );
    motion.update(cx, |m, _| {
        let slot = m.sync_and_sample(active_id, nav, compact, bar_h, allow, spring, now);
        (Rc::clone(&m.book), slot)
    })
}

#[cfg(test)]
#[path = "nav_rail_tests.rs"]
mod tests;
