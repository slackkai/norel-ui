//! Concentric pattern chrome: hosts inset patterns by [`PatternChromeMetrics::stage_inset`] and
//! patterns round outer-corner panels by [`PatternChromeMetrics::corner_radius`]
//! (`R_inner = R_outer - shell_border - inset`) in every [`ShellLayoutKind`]; rounded nodes
//! NEVER chain `.overflow_hidden()` (zero `FastRoundedClip`).

use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, Hsla, IntoElement, SharedString,
    Styled, prelude::FluentBuilder, px, transparent_black,
};
use norel_design::spec::{CardStyle, ShellLayoutKind, StyleSpec, SurfaceLevel};

use crate::theme_bridge::{active_surface_bg, color_with_alpha, rgba_to_hsla};

/// Content-switch fade duration (thread / document / file / category changes).
pub const CONTENT_FADE_MS: u64 = 130;
/// Subtle downward settle distance of the content-switch transition.
pub const CONTENT_SETTLE_PX: f32 = 5.0;

/// Per-edge stage inset (`top`, `right`, `bottom`, `left`) in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PatternInset {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl PatternInset {
    /// Uniform inset on all four edges.
    #[must_use]
    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }
}

/// Resolved pattern chrome geometry for the active shell topology.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatternChromeMetrics {
    /// Corner radius of the host shell surface the stage sits in (`0` = square shell).
    pub shell_radius: f32,
    /// Host shell border width (glass rim / chassis bevel) inside `shell_radius`.
    pub shell_border: f32,
    /// Padding the host applies around a pattern stage.
    pub stage_inset: PatternInset,
    /// Concentric radius for pattern panels touching an outer stage corner.
    pub corner_radius: f32,
    /// Gap between sibling chrome panels (`> 0` = floating tonal blocks, `0` = docked).
    pub panel_gap: f32,
    /// Whether sidebars / toolbars draw structural divider lines.
    pub show_chrome_dividers: bool,
    /// Divider stroke width (`1` hairline / editorial / bevel, `2` Swiss ink, `0` none).
    pub divider_width: f32,
    /// Whether the pattern root stays transparent, inheriting the host shell surface.
    pub transparent_root: bool,
}

impl PatternChromeMetrics {
    /// `R_inner = max(R_outer - border - inset, 0)`: optically concentric inner curvature.
    #[must_use]
    pub fn concentric_radius(shell_radius: f32, shell_border: f32, inset: f32) -> f32 {
        (shell_radius - shell_border - inset).max(0.0)
    }
}

/// Resolves concentric pattern chrome for `style.shell_layout` / `style.card_style`.
#[must_use]
pub fn resolve_pattern_chrome(style: &StyleSpec) -> PatternChromeMetrics {
    // (shell radius, shell border, stage inset, panel gap, divider width, transparent root)
    let (shell_radius, shell_border, inset, panel_gap, divider_width, transparent_root) =
        match style.shell_layout {
            ShellLayoutKind::DockedGrid => (0.0, 0.0, 0.0, 0.0, 1.0, false),
            // 20px top-rounded tonal canvas, 8px breathing inset -> 12px floating tonal blocks.
            ShellLayoutKind::TonalBlocks => (20.0, 0.0, 8.0, 8.0, 0.0, true),
            ShellLayoutKind::EditorialCanvas => (0.0, 0.0, 0.0, 0.0, 1.0, false),
            // 14px glass island with 1px rim, 5px inset -> 8px concentric corners.
            ShellLayoutKind::FloatingIsland => (14.0, 1.0, 5.0, 0.0, 1.0, true),
            // 8px beveled chassis with 1px frame, 3px inset -> 4px concentric corners.
            ShellLayoutKind::HardwareChassis => (8.0, 1.0, 3.0, 0.0, 1.0, true),
            ShellLayoutKind::SwissGrid => (0.0, 0.0, 0.0, 0.0, 2.0, false),
        };
    let show_chrome_dividers =
        style.card_style != CardStyle::BorderlessTonal && divider_width > 0.0;
    PatternChromeMetrics {
        shell_radius,
        shell_border,
        stage_inset: PatternInset::all(inset),
        corner_radius: PatternChromeMetrics::concentric_radius(shell_radius, shell_border, inset),
        panel_gap,
        show_chrome_dividers,
        divider_width: divider_width * f32::from(u8::from(show_chrome_dividers)),
        transparent_root,
    }
}

/// Which corners of a pattern panel touch an outer stage corner (compose with
/// [`PatternCorners::union`] / [`PatternCorners::when`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PatternCorners {
    pub top_left: bool,
    pub top_right: bool,
    pub bottom_right: bool,
    pub bottom_left: bool,
}

impl PatternCorners {
    const fn of(top_left: bool, top_right: bool, bottom_right: bool, bottom_left: bool) -> Self {
        Self {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }

    /// No rounded corners (named sets below: single corners, edge pairs, all four).
    pub const NONE: Self = Self::of(false, false, false, false);
    pub const TOP_LEFT: Self = Self::of(true, false, false, false);
    pub const TOP_RIGHT: Self = Self::of(false, true, false, false);
    pub const BOTTOM_RIGHT: Self = Self::of(false, false, true, false);
    pub const BOTTOM_LEFT: Self = Self::of(false, false, false, true);
    pub const TOP: Self = Self::of(true, true, false, false);
    pub const BOTTOM: Self = Self::of(false, false, true, true);
    pub const LEFT: Self = Self::of(true, false, false, true);
    pub const RIGHT: Self = Self::of(false, true, true, false);
    /// All four corners (floating tonal block).
    pub const ALL: Self = Self::of(true, true, true, true);

    /// Union of two corner sets.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self::of(
            self.top_left || other.top_left,
            self.top_right || other.top_right,
            self.bottom_right || other.bottom_right,
            self.bottom_left || other.bottom_left,
        )
    }

    /// `self` when `cond`, otherwise [`Self::NONE`].
    #[must_use]
    pub const fn when(self, cond: bool) -> Self {
        if cond { self } else { Self::NONE }
    }
}

/// Rounds the selected corners by `radius` WITHOUT ever adding `.overflow_hidden()`.
#[must_use]
pub fn apply_corner_radii<E: Styled + FluentBuilder>(
    el: E,
    corners: PatternCorners,
    radius: f32,
) -> E {
    if radius <= 0.0 || !radius.is_finite() {
        return el;
    }
    let r = px(radius);
    el.when(corners.top_left, |e| e.rounded_tl(r))
        .when(corners.top_right, |e| e.rounded_tr(r))
        .when(corners.bottom_right, |e| e.rounded_br(r))
        .when(corners.bottom_left, |e| e.rounded_bl(r))
}

/// Panel edge carrying a structural divider (`Bottom` for headers, `Right` for leading
/// sidebars, `Left` for trailing TOC / inspector, `Top` for composers / dirty bars).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternEdge {
    Top,
    Right,
    Bottom,
    Left,
}

/// Draws a structural divider on `edge` only when the preset wants dividers (never inside
/// borderless tonal blocks). Swiss / chassis use full-strength `outline` ink.
#[must_use]
pub fn apply_chrome_divider<E: Styled>(
    el: E,
    edge: PatternEdge,
    metrics: &PatternChromeMetrics,
    style: &StyleSpec,
) -> E {
    if metrics.divider_width <= 0.0 {
        return el;
    }
    let ink = match style.shell_layout {
        ShellLayoutKind::SwissGrid | ShellLayoutKind::HardwareChassis => style.colors.outline,
        _ => style.colors.outline_variant,
    };
    let w = px(metrics.divider_width);
    let el = match edge {
        PatternEdge::Top => el.border_t(w),
        PatternEdge::Right => el.border_r(w),
        PatternEdge::Bottom => el.border_b(w),
        PatternEdge::Left => el.border_l(w),
    };
    el.border_color(rgba_to_hsla(ink))
}

/// Semantic role of a pattern surface: `Root` container, `Chrome` (sidebars, headers,
/// toolbars, composers), main `Content`, or `Raised` accents (dirty bars, selected cards).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternSurface {
    Root,
    Chrome,
    Content,
    Raised,
}

/// Background for a pattern surface. Glass islands get faint ink tints instead of stacked
/// opaque rungs so Mica translucency keeps breathing through.
#[must_use]
pub fn pattern_chrome_bg(
    surface: PatternSurface,
    metrics: &PatternChromeMetrics,
    style: &StyleSpec,
    cx: &App,
) -> Hsla {
    let glass = style.shell_layout == ShellLayoutKind::FloatingIsland;
    let level = match surface {
        PatternSurface::Root | PatternSurface::Content if metrics.transparent_root => {
            return transparent_black();
        }
        PatternSurface::Root | PatternSurface::Content => SurfaceLevel::Canvas,
        PatternSurface::Chrome if glass => return color_with_alpha(style.colors.on_surface, 0.035),
        PatternSurface::Raised if glass => return color_with_alpha(style.colors.on_surface, 0.07),
        PatternSurface::Chrome => SurfaceLevel::Low,
        PatternSurface::Raised => SurfaceLevel::High,
    };
    rgba_to_hsla(active_surface_bg(level, cx))
}

/// Pattern root: fills the stage, never forces min-content overflow, and paints a background
/// only when the host shell does not already provide one.
#[must_use]
pub fn pattern_root_style<E: Styled>(
    el: E,
    metrics: &PatternChromeMetrics,
    style: &StyleSpec,
    cx: &App,
) -> E {
    let bg = pattern_chrome_bg(PatternSurface::Root, metrics, style, cx);
    el.size_full().min_w(px(0.0)).min_h(px(0.0)).bg(bg)
}

/// Shared content-switch transition: `130ms` ease-out-cubic fade + `5px` settle keyed by
/// `generation`; bypassed when `generation == 0` or `reduce_motion`. Requests no frames once
/// complete (`0.00%` idle CPU).
pub fn wrap_content_fade<E: Styled + IntoElement + 'static>(
    id_prefix: impl Into<SharedString>,
    generation: u64,
    reduce_motion: bool,
    content: E,
) -> AnyElement {
    if generation == 0 || reduce_motion {
        return content.into_any_element();
    }
    let id = ElementId::NamedInteger(id_prefix.into(), generation);
    let anim = Animation::new(Duration::from_millis(CONTENT_FADE_MS)).with_easing(ease_out_cubic);
    content
        .with_animation(id, anim, |el, delta| {
            let d = delta.clamp(0.0, 1.0);
            el.opacity(d).mt(px((1.0 - d) * CONTENT_SETTLE_PX))
        })
        .into_any_element()
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

#[cfg(test)]
#[path = "pattern_chrome_tests.rs"]
mod tests;
