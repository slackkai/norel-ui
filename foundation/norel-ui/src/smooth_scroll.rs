//! Zero-idle-CPU smooth mouse-wheel vertical scroll container ([`NorelSmoothScroll`]).
//!
//! `ScrollDelta::Lines` glides via a critically-damped spring (`ζ = 1.0`, `epsilon = 0.5px`) and
//! stops propagation only when movable; `ScrollDelta::Pixels` and external offset mutations
//! (scrollbar drag, `set_offset`, `scroll_to_bottom`) cancel/sync immediately.
//!
//! Scrollbars are slim overlays ([`norel_slim_scrollbar`]): transparent `8px` track,
//! `3.5px` resting thumb widening to `5.5px` on hover/drag, revealed only while scrolling
//! by default ([`ScrollbarVisibility::Auto`]) so they never sit as a static grey column.

use std::mem::take;
use std::time::Instant;

use gpui_kit::component::scroll::{Scrollbar, ScrollbarHandle, ScrollbarMode};
use gpui_kit::component::v_flex;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, Modifiers,
    ParentElement, Refineable as _, RenderOnce, ScrollDelta, ScrollEvent, ScrollHandle,
    SpringState, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div,
    point, prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::spec::{BorderStyle, SpringSpec, StyleSpec};

use crate::expand::step_expand_spring;
use crate::theme_bridge::active_design_preset;

/// Vertical settling threshold in logical pixels.
pub const SMOOTH_SCROLL_EPSILON_PX: f32 = 0.5;
const EPS: f32 = SMOOTH_SCROLL_EPSILON_PX;

const fn ss(position: f32, velocity: f32) -> SpringState {
    SpringState { position, velocity }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SmoothScrollState {
    depth: SpringState,
    target_depth: f32,
    last_written_y: f32,
    active: bool,
    updated_at: Instant,
}

impl SmoothScrollState {
    pub(crate) fn at(actual_y: f32, now: Instant) -> Self {
        let d = (-actual_y).max(0.0);
        Self {
            depth: ss(d, 0.0),
            target_depth: d,
            last_written_y: actual_y,
            active: false,
            updated_at: now,
        }
    }

    pub(crate) fn target_y(&self) -> Option<f32> {
        self.active.then_some(-self.target_depth)
    }

    /// Editors follow a wheel reversal immediately, even in the middle of a long glide.
    /// A pending glide at its destination still owns subsequent ticks in that direction.
    pub(crate) fn editor_wheel(&mut self, y: f32, max: f32, dy: f32, now: Instant) -> bool {
        if self.active && (self.target_depth + y) * dy > 0. {
            *self = Self::at(y, now);
        }
        self.accumulate_wheel(y, max, dy, now) || self.active
    }

    fn accumulate_wheel(&mut self, actual_y: f32, max_y: f32, delta_y: f32, now: Instant) -> bool {
        if !self.active || (actual_y - self.last_written_y).abs() > EPS {
            *self = Self::at(actual_y, now);
        }
        let max_s = max_y.max(0.0);
        let base = self.target_depth.clamp(0.0, max_s);
        let next = (base - delta_y).clamp(0.0, max_s);
        if max_s <= EPS || !delta_y.is_finite() || (next - base).abs() <= 0.1 {
            return false;
        }
        if !self.active {
            (self.depth, self.last_written_y, self.updated_at) =
                (ss((-actual_y).clamp(0.0, max_s), 0.0), actual_y, now);
        }
        (self.target_depth, self.active) = (next, true);
        true
    }

    pub(crate) fn step(
        &mut self,
        actual_y: f32,
        max_y: f32,
        ms: u32,
        allow: bool,
        now: Instant,
    ) -> Option<(f32, bool)> {
        if !self.active || (actual_y - self.last_written_y).abs() > EPS {
            *self = Self::at(actual_y, now);
            return None;
        }
        let max_s = max_y.max(0.0);
        let target = self.target_depth.clamp(0.0, max_s);
        self.target_depth = target;
        if !allow {
            *self = Self::at(-target, now);
            return Some((-target, false));
        }
        let dt = now.saturating_duration_since(self.updated_at).as_secs_f32();
        self.updated_at = now;
        let spec = SpringSpec::new(ms.max(40), 1.0, EPS);
        let (next, done) = step_expand_spring(spec, self.depth, target, dt, EPS);
        let d = next.position.clamp(0.0, max_s);
        (self.depth, self.last_written_y, self.active) =
            (ss(d, if done { 0.0 } else { next.velocity }), -d, !done);
        Some((-d, !done))
    }
}

/// Overlay scrollbar reveal policy for [`NorelSmoothScroll`] and [`norel_slim_scrollbar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollbarVisibility {
    /// Slim overlay that gently reveals while scrolling, then fades away (recommended).
    #[default]
    Auto,
    /// Reveal only while scrolling.
    Scrolling,
    /// Reveal while the pointer hovers the scroll area.
    Hover,
    /// Always painted (still slim).
    Always,
    /// Never painted; wheel / trackpad scrolling keeps working (narrow icon rails).
    Hidden,
}

impl ScrollbarVisibility {
    /// Upstream [`ScrollbarMode`] for this policy (`None` = do not mount a scrollbar).
    #[must_use]
    pub const fn mode(self) -> Option<ScrollbarMode> {
        match self {
            Self::Auto | Self::Scrolling => Some(ScrollbarMode::Scrolling),
            Self::Hover => Some(ScrollbarMode::Hover),
            Self::Always => Some(ScrollbarMode::Always),
            Self::Hidden => None,
        }
    }

    /// Rail / sidebar policy: narrow icon rails (`<= 110px`: 80px Tonal, 52–56px collapsed)
    /// never paint a scrollbar over their pills; wider rails use slim scroll-only reveal.
    #[must_use]
    pub fn for_rail_width(target_width_px: f32) -> Self {
        if target_width_px <= 110.0 {
            Self::Hidden
        } else {
            Self::Scrolling
        }
    }
}

/// Slim overlay scrollbar geometry in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlimScrollbarMetrics {
    /// Transparent hit-track width.
    pub track_width: f32,
    /// Resting thumb width.
    pub thumb_width: f32,
    /// Hovered / dragged thumb width.
    pub thumb_hover_width: f32,
    /// Thumb inset from the track's outer edge.
    pub inset: f32,
    /// Thumb corner radius (`999` capsule, `0` for Swiss `BoldInk` coherence).
    pub radius: f32,
}

/// Resolves slim scrollbar geometry for the active preset.
#[must_use]
pub fn slim_scrollbar_metrics(style: &StyleSpec) -> SlimScrollbarMetrics {
    SlimScrollbarMetrics {
        track_width: 8.0,
        thumb_width: 3.5,
        thumb_hover_width: 5.5,
        inset: 2.0,
        radius: if style.border_style == BorderStyle::BoldInk {
            0.0
        } else {
            999.0
        },
    }
}

/// Builds a slim, quiet overlay vertical [`Scrollbar`] for any scroll handle (plain
/// [`ScrollHandle`], `UniformListScrollHandle`, virtual lists). Returns `None` for
/// [`ScrollbarVisibility::Hidden`]. Thumb colors follow the theme's `scrollbar_thumb` tokens.
///
/// `#[track_caller]`: the default scrollbar id is the caller's location (chain `.id(..)` for
/// loop-rendered lists).
#[must_use]
#[track_caller]
pub fn norel_slim_scrollbar<H: ScrollbarHandle + Clone>(
    handle: &H,
    visibility: ScrollbarVisibility,
    style: &StyleSpec,
) -> Option<Scrollbar> {
    let mode = visibility.mode()?;
    let m = slim_scrollbar_metrics(style);
    let clear = transparent_black();
    let sb = Scrollbar::vertical(handle).mode(mode).styles(|s| {
        s.track(|t| t.width(px(m.track_width)).bg(clear).border_color(clear))
            .track_hover(|t| t.bg(clear).border_color(clear))
            .track_active(|t| t.bg(clear).border_color(clear))
            .thumb(|t| {
                t.width(px(m.thumb_width))
                    .inset(px(m.inset))
                    .radius(px(m.radius))
                    .min_length(px(32.0))
            })
            .thumb_hover(|t| {
                t.width(px(m.thumb_hover_width))
                    .inset(px(m.inset))
                    .radius(px(m.radius))
            })
            .thumb_active(|t| {
                t.width(px(m.thumb_hover_width))
                    .inset(px(m.inset))
                    .radius(px(m.radius))
            })
    });
    Some(sb)
}

fn resolve_response_ms(override_ms: Option<f32>, preset_ms: u32) -> u32 {
    let base = (preset_ms as f32).clamp(140.0, 220.0);
    override_ms
        .filter(|v| v.is_finite())
        .map_or(base, |v| v.clamp(40.0, 600.0))
        .round() as u32
}

/// Zero-idle-CPU smooth mouse-wheel vertical scroll container with optional overlay scrollbar.
#[derive(IntoElement)]
pub struct NorelSmoothScroll {
    id: ElementId,
    external_handle: Option<ScrollHandle>,
    visibility: ScrollbarVisibility,
    response_ms_override: Option<f32>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NorelSmoothScroll {
    /// Creates a smooth vertical scroll container keyed by `id` (slim auto-revealing overlay
    /// scrollbar by default).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            external_handle: None,
            visibility: ScrollbarVisibility::Auto,
            response_ms_override: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Binds an external [`ScrollHandle`] instead of allocating an internal keyed handle.
    #[must_use]
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.external_handle = Some(handle.clone());
        self
    }

    /// Enables ([`ScrollbarVisibility::Auto`]) or hides the overlay vertical [`Scrollbar`]
    /// (default `true`).
    #[must_use]
    pub fn scrollbar(mut self, show: bool) -> Self {
        self.visibility = if show {
            ScrollbarVisibility::Auto
        } else {
            ScrollbarVisibility::Hidden
        };
        self
    }

    /// Sets the overlay scrollbar reveal policy (default [`ScrollbarVisibility::Auto`]).
    #[must_use]
    pub fn scrollbar_visibility(mut self, visibility: ScrollbarVisibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// Overrides the critically-damped wheel spring response time in milliseconds.
    #[must_use]
    pub fn response_ms(mut self, ms: f32) -> Self {
        self.response_ms_override = Some(ms);
        self
    }
}

impl ParentElement for NorelSmoothScroll {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelSmoothScroll {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn split_scroll_styles(mut inner: StyleRefinement) -> (StyleRefinement, StyleRefinement) {
    let outer = StyleRefinement {
        size: take(&mut inner.size),
        min_size: take(&mut inner.min_size),
        max_size: take(&mut inner.max_size),
        flex_grow: inner.flex_grow.take(),
        flex_shrink: inner.flex_shrink.take(),
        flex_basis: inner.flex_basis.take(),
        align_self: inner.align_self.take(),
        margin: take(&mut inner.margin),
        position: inner.position.take(),
        inset: take(&mut inner.inset),
        ..Default::default()
    };
    (inner.overflow, inner.corner_radii) = (Default::default(), Default::default());
    (outer, inner)
}

fn should_smooth_wheel(
    dx: f32,
    dy: f32,
    modifiers: Modifiers,
    reduce_motion: bool,
    window_active: bool,
) -> bool {
    !reduce_motion
        && window_active
        && !modifiers.shift
        && !modifiers.control
        && !modifiers.platform
        && !modifiers.alt
        && dy.abs() >= dx.abs()
        && dy != 0.0
}

fn tick_canvas(h: ScrollHandle, st: Entity<SmoothScrollState>, ms: Option<u32>) -> AnyElement {
    canvas(
        move |_, win, cx| {
            let (off, now) = (h.offset(), cx.background_executor().now());
            let y = f32::from(off.y);
            let Some(ms) = ms else {
                st.update(cx, |s, _| {
                    if s.active && (y - s.last_written_y).abs() > EPS {
                        *s = SmoothScrollState::at(y, now);
                    }
                });
                return;
            };
            let max_y = f32::from(h.max_offset().y).max(0.0);
            let allow = !cx.reduce_motion() && win.is_window_active();
            if let Some((ny, anim)) = st.update(cx, |s, _| s.step(y, max_y, ms, allow, now)) {
                h.set_offset(point(off.x, px(ny)));
                if anim && allow {
                    win.request_animation_frame();
                }
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
    .into_any_element()
}

impl RenderOnce for NorelSmoothScroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let p_ms = preset.motion.spring_control.response_ms;
        let ms = resolve_response_ms(self.response_ms_override, p_ms);
        let h = self.external_handle.unwrap_or_else(|| {
            let k = (self.id.clone(), "smooth-scroll-handle");
            window
                .use_keyed_state(k, cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let now = cx.background_executor().now();
        let y0 = f32::from(h.offset().y);
        let st = window.use_keyed_state((self.id.clone(), "smooth-scroll-state"), cx, |_, _| {
            SmoothScrollState::at(y0, now)
        });
        let (outer_style, content_style) = split_scroll_styles(self.style);
        let (wh, ws) = (h.clone(), st.clone());

        let mut content = div().w_full().min_w_0().flex_none().h_auto().min_h_full();
        content.style().refine(&content_style);
        let content = content
            .on_scroll(move |ev: &ScrollEvent, win, cx| {
                let (y, t) = (f32::from(wh.offset().y), cx.background_executor().now());
                match ev.delta {
                    ScrollDelta::Lines(l)
                        if should_smooth_wheel(
                            l.x,
                            l.y,
                            ev.modifiers,
                            cx.reduce_motion(),
                            win.is_window_active(),
                        ) =>
                    {
                        let dy = f32::from(win.line_height() * l.y);
                        let max_y = f32::from(wh.max_offset().y).max(0.0);
                        if ws.update(cx, |s, _| s.accumulate_wheel(y, max_y, dy, t)) {
                            cx.stop_propagation();
                            win.refresh();
                        }
                    }
                    ScrollDelta::Lines(_) | ScrollDelta::Pixels(_) => {
                        ws.update(cx, |s, _| *s = SmoothScrollState::at(y, t));
                    }
                }
            })
            .children(self.children);

        let vp = v_flex()
            .id((self.id.clone(), "viewport"))
            .flex_1()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&h)
            .child(content);

        // Plain non-rounded clip container: ZERO `FastRoundedClip` overhead.
        let mut outer = v_flex().relative().min_w_0().min_h_0().overflow_hidden();
        outer.style().refine(&outer_style);
        let scrollbar = norel_slim_scrollbar(&h, self.visibility, &preset.style);
        outer
            .child(tick_canvas(h.clone(), st.clone(), Some(ms)))
            .child(vp)
            .child(tick_canvas(h.clone(), st, None))
            .when_some(scrollbar, |d, sb| {
                let sb = sb.id((self.id.clone(), "scrollbar")).viewport_from_layout();
                d.child(div().absolute().inset_0().child(sb))
            })
    }
}

#[cfg(test)]
#[path = "smooth_scroll_tests.rs"]
mod tests;
