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
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Refineable as _, RenderOnce, SharedString, SpringState, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NavStyle, NorelScope, SpringSpec, StyleSpec, SurfaceLevel};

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
        Self {
            id: id.into(),
            label: label.into(),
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

    /// Forces collapsed icon-only mode for collapsible [`NavStyle`] variants.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Overrides the preset's [`NavStyle`] (useful for side-by-side comparison views).
    #[must_use]
    pub fn nav_style(mut self, nav_style: NavStyle) -> Self {
        self.nav_style_override = Some(nav_style);
        self
    }

    /// Applies an optional local [`NorelScope`] override (e.g. `accent_override` or `show_border`).
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Optional header element pinned at the top of the rail/sidebar.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Optional footer element pinned at the bottom of the rail/sidebar.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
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

/// Resolves exact navigation rail width from `style.spacing` (zero hardcoded collapse constants).
#[must_use]
pub(crate) const fn resolve_rail_width(nav: NavStyle, compact: bool, style: &StyleSpec) -> f32 {
    if matches!(nav, NavStyle::TonalNavRail) || compact {
        style.spacing.nav_rail_width
    } else {
        style.spacing.sidebar_width
    }
}

fn build_nav_body(
    nav_style: NavStyle,
    ctx: NavStackCtx<'_>,
    items: Vec<NorelNavItem>,
    cx: &App,
) -> AnyElement {
    match nav_style {
        NavStyle::ExpandedSidebar => build_expanded_stack(ctx, items, cx),
        NavStyle::TonalNavRail => build_tonal_stack(ctx, items),
        NavStyle::EditorialNav => build_editorial_stack(ctx, items, cx),
        NavStyle::FloatingGlassRail => build_glass_stack(ctx, items, cx),
        NavStyle::HardwareRail => build_hardware_stack(ctx, items, cx),
        NavStyle::GridIndex => build_grid_index_stack(ctx, items, cx),
    }
}

impl RenderOnce for NorelNavRail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let style = &preset.style;
        let nav_style = self
            .nav_style_override
            .unwrap_or(preset.interaction.nav_style);
        let scope = control_scope(self.scope).unwrap_or_default();
        let compact = nav_style.supports_collapse()
            && (self.collapsed
                || window.viewport_size().width < px(style.spacing.sidebar_collapse_breakpoint));
        let target_width = resolve_rail_width(nav_style, compact, style);
        let (width, animating_w) = sample_rail_width(
            &self.id,
            nav_style,
            target_width,
            preset.motion.spring_move,
            window,
            cx,
        );

        let row_height = match nav_style {
            NavStyle::ExpandedSidebar => style.spacing.list_row_height.max(28.0),
            NavStyle::EditorialNav | NavStyle::FloatingGlassRail => {
                style.spacing.list_row_height.max(30.0)
            }
            NavStyle::HardwareRail => style.spacing.list_row_height.max(32.0),
            NavStyle::GridIndex => style.spacing.list_row_height.max(34.0),
            NavStyle::TonalNavRail => 32.0,
        };
        let bar_h = match nav_style {
            NavStyle::ExpandedSidebar => Some(precision_bar_height(row_height)),
            NavStyle::EditorialNav => Some(editorial_bookmark_height(row_height)),
            _ => None,
        };

        let (book, gliding) = sample_nav_motion(
            (&self.id, &self.active_id),
            (nav_style, compact, bar_h),
            preset.motion.spring_move,
            window,
            cx,
        );
        let body = build_nav_body(
            nav_style,
            NavStackCtx {
                rail_id: &self.id,
                active_id: &self.active_id,
                preset: &preset,
                raw_scope: self.scope,
                row_height,
                bar_height: bar_h.unwrap_or(16.0),
                compact,
                book,
                gliding,
                on_select: &self.on_select,
            },
            self.items,
            cx,
        );

        let mut chrome = resolve_rail_chrome(nav_style, style, scope, cx);
        let bg_lvl = if matches!(nav_style, NavStyle::EditorialNav | NavStyle::GridIndex) {
            SurfaceLevel::Canvas
        } else {
            SurfaceLevel::Low
        };
        chrome.bg = rgba_to_hsla(scoped_surface_bg(&preset, self.scope.as_ref(), bg_lvl, cx));
        let pad = rail_padding(nav_style, compact, style);
        wrap_rail_shell(
            self.id,
            (self.header, self.footer),
            self.style,
            (width, animating_w, target_width),
            chrome,
            pad,
            body,
        )
    }
}

fn rail_slot(el: AnyElement, pad: RailPadding, top: f32, bottom: f32) -> gpui_kit::Div {
    div()
        .when(pad.center_slots, |d| d.flex().justify_center())
        .pl(px(pad.left))
        .pr(px(pad.right))
        .pt(px(top))
        .pb(px(bottom))
        .child(el)
}

fn wrap_rail_shell(
    id: ElementId,
    (header, footer): (Option<AnyElement>, Option<AnyElement>),
    style_ref: StyleRefinement,
    (width, animating_w, target_w): (f32, bool, f32),
    chrome: RailChrome,
    pad: RailPadding,
    body: AnyElement,
) -> impl IntoElement + use<> {
    let scroll_id = (id.clone(), "scroll");
    let hdr_expand = NorelExpand::new((id.clone(), "header-expand"), header.is_some())
        .when_some(header, |e, hdr| e.child(rail_slot(hdr, pad, pad.top, 4.0)));
    let mut rail = v_flex()
        .id(id)
        .flex_shrink_0()
        .w(px(width))
        .h_full()
        .when(animating_w, |d| d.overflow_hidden())
        .bg(chrome.bg)
        .when(chrome.border_w > 0.0, |d| {
            d.border_r(px(chrome.border_w)).border_color(chrome.border)
        })
        .child(hdr_expand)
        .child(
            NorelSmoothScroll::new(scroll_id)
                .scrollbar_visibility(ScrollbarVisibility::for_rail_width(target_w))
                .flex_1()
                .min_h_0()
                .pl(px(pad.left))
                .pr(px(pad.right))
                .pt(px(pad.top))
                .pb(px(pad.bottom.max(10.0) + 6.0))
                .child(body),
        )
        .when_some(footer, |d, ftr| {
            d.child(rail_slot(ftr, pad, 4.0, pad.bottom))
        });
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
        Self {
            spring: SpringState {
                position: w,
                velocity: 0.0,
            },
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
        let dt = if (self.target_w - dst).abs() > eps && self.spring.velocity == 0.0 {
            0.0
        } else {
            now.saturating_duration_since(self.updated_at).as_secs_f32()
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
    let now = cx.background_executor().now();
    let ent = window.use_keyed_state((id.clone(), "nav-width-spring"), cx, |_, _| {
        RailWidthState::at(nav, dst, now)
    });
    let instant = cx.reduce_motion() || !window.is_window_active();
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
    let now = cx.background_executor().now();
    let allow = !cx.reduce_motion() && window.is_window_active();
    motion.update(cx, |m, _| {
        let slot = m.sync_and_sample(active_id, nav, compact, bar_h, allow, spring, now);
        (Rc::clone(&m.book), slot)
    })
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn rail_widths_and_paddings_follow_preset_spacing_without_hardcoding() {
        use NavStyle as N;
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let prec = DesignPreset::precision(ThemeMode::Dark);
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let paper = DesignPreset::paper(ThemeMode::Light);
        let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        let tactile = DesignPreset::tactile(ThemeMode::Light);
        let swiss = DesignPreset::swiss(ThemeMode::Light);

        for (nav, st, exp, col) in [
            (N::ExpandedSidebar, &prec.style, 196.0_f32, 52.0_f32),
            (N::TonalNavRail, &tonal.style, 80.0, 80.0),
            (N::EditorialNav, &paper.style, 212.0, 52.0),
            (N::FloatingGlassRail, &atmo.style, 204.0, 56.0),
            (N::HardwareRail, &tactile.style, 208.0, 54.0),
            (N::GridIndex, &swiss.style, 216.0, 56.0),
        ] {
            assert!((resolve_rail_width(nav, false, st) - exp).abs() < 1e-4);
            assert!((resolve_rail_width(nav, true, st) - col).abs() < 1e-4);
        }
        let gpad = rail_padding(N::FloatingGlassRail, false, &atmo.style);
        assert!((gpad.left - 8.0).abs() < 1e-4 && (gpad.top - 8.0).abs() < 1e-4);
        let spad = rail_padding(N::GridIndex, false, &swiss.style);
        assert!(spad.left.abs() < 1e-4 && spad.right.abs() < 1e-4);

        let (t0, sp) = (Instant::now(), prec.motion.spring_move);
        let mut ws = RailWidthState::at(N::ExpandedSidebar, 196.0, t0);
        let eq = ws.step(N::ExpandedSidebar, 196.0, sp, false, t0);
        assert_eq!(eq, (196.0, false));
        assert!(ws.step(N::ExpandedSidebar, 52.0, sp, false, t0).1);
        let sw = ws.step(N::EditorialNav, 212.0, sp, false, t0);
        assert_eq!(sw, (212.0, false));
    }
}
