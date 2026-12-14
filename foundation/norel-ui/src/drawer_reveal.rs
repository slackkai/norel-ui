//! Horizontal critically-damped spring reveal/collapse drawer container ([`NorelDrawerReveal`]).
//!
//! Mirrors [`crate::expand::NorelExpand`] horizontally with animated leading/trailing seam gaps
//! and lazy child construction. Outer clip shell is plain non-rounded (zero `FastRoundedClip`);
//! inner wrapper locks to `.w(target_width).flex_shrink_0()` so content never squishes mid-slide.

use std::time::Instant;

use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Refineable as _, RenderOnce, SpringState, StyleRefinement, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::SpringSpec;

use crate::a11y_focus::use_keyed_focus_handle;
use crate::expand::{DEFAULT_EXPAND_EPSILON_PX, step_expand_spring};
use crate::theme_bridge::with_active_design_state;

type LazyChildBuilder = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

#[derive(Clone, Copy, Debug)]
struct DrawerRevealState {
    spring: SpringState,
    target_open: bool,
    updated_at: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct DrawerMetrics {
    width_px: f32,
    leading_gap_px: f32,
    trailing_gap_px: f32,
    opacity: f32,
    settled_closed: bool,
}

fn compute_drawer_metrics(
    width_px: f32,
    target_w: f32,
    gaps: (f32, f32),
    fade: bool,
    open: bool,
    settled: bool,
) -> DrawerMetrics {
    let clamped_w = width_px.max(0.0);
    let frac = if target_w > 0.5 {
        (clamped_w / target_w).clamp(0.0, 1.0)
    } else {
        f32::from(u8::from(open))
    };
    let settled_closed = !open && clamped_w <= DEFAULT_EXPAND_EPSILON_PX && settled;
    DrawerMetrics {
        width_px: if settled_closed { 0.0 } else { clamped_w },
        leading_gap_px: (gaps.0.max(0.0) * frac).max(0.0),
        trailing_gap_px: (gaps.1.max(0.0) * frac).max(0.0),
        opacity: if !fade || (open && settled) {
            1.0
        } else {
            frac
        },
        settled_closed,
    }
}

fn step_drawer_state(
    st: &mut DrawerRevealState,
    open: bool,
    target_w: f32,
    spec: SpringSpec,
    instant: bool,
    now: Instant,
) -> (f32, bool) {
    let dst = if open { target_w.max(0.0) } else { 0.0 };
    let at_rest = st.target_open == open
        && (st.spring.position - dst).abs() <= DEFAULT_EXPAND_EPSILON_PX
        && st.spring.velocity.abs() <= DEFAULT_EXPAND_EPSILON_PX * 8.0;
    if instant || at_rest {
        st.spring = SpringState {
            position: dst,
            velocity: 0.0,
        };
        st.target_open = open;
        st.updated_at = now;
        return (dst, true);
    }
    let dt = if st.target_open != open && st.spring.velocity == 0.0 {
        0.0
    } else {
        now.saturating_duration_since(st.updated_at).as_secs_f32()
    };
    let (next, settled) = step_expand_spring(spec, st.spring, dst, dt, DEFAULT_EXPAND_EPSILON_PX);
    st.spring = next;
    st.target_open = open;
    st.updated_at = now;
    (next.position, settled)
}

/// Horizontal critically-damped spring reveal/collapse drawer container.
#[derive(IntoElement)]
pub struct NorelDrawerReveal {
    id: ElementId,
    open: bool,
    target_width: Pixels,
    leading_gap: Pixels,
    trailing_gap: Pixels,
    fade: bool,
    restore_focus: Option<FocusHandle>,
    child: Option<LazyChildBuilder>,
    style: StyleRefinement,
}

impl NorelDrawerReveal {
    /// Creates a horizontal spring drawer keyed by `id` targeting `open` at `target_width`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, open: bool, target_width: Pixels) -> Self {
        Self {
            id: id.into(),
            open,
            target_width,
            leading_gap: px(0.0),
            trailing_gap: px(0.0),
            fade: true,
            restore_focus: None,
            child: None,
            style: StyleRefinement::default(),
        }
    }

    /// Animates a leading left margin (`gap * open_frac`) so closed drawers leave `0px` dead gap.
    #[must_use]
    pub fn leading_gap(mut self, gap: Pixels) -> Self {
        self.leading_gap = gap;
        self
    }

    /// Animates a trailing right margin (`gap * open_frac`) so closed drawers leave `0px` dead gap.
    #[must_use]
    pub fn trailing_gap(mut self, gap: Pixels) -> Self {
        self.trailing_gap = gap;
        self
    }

    /// Enables or disables subtle opacity fading during slide transitions (default `true`).
    #[must_use]
    pub fn fade(mut self, enabled: bool) -> Self {
        self.fade = enabled;
        self
    }

    /// Restores keyboard focus to `handle` when collapsing a drawer that held focus, preventing
    /// focus from dropping to nowhere when drawer children unmount.
    #[must_use]
    pub fn restore_focus(mut self, handle: FocusHandle) -> Self {
        self.restore_focus = Some(handle);
        self
    }

    /// Lazily builds the drawer child, skipping invocation completely while settled closed.
    #[must_use]
    pub fn child_with<E: IntoElement>(mut self, f: impl FnOnce() -> E + 'static) -> Self {
        self.child = Some(Box::new(move |_, _| f().into_any_element()));
        self
    }

    /// Lazily builds the drawer child with access to `(&mut Window, &mut App)` only when open
    /// or animating (skipping all state/preset clones while settled closed).
    #[must_use]
    pub fn child_with_cx<E: IntoElement>(
        mut self,
        f: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.child = Some(Box::new(move |w, cx| f(w, cx).into_any_element()));
        self
    }

    /// Sets an eagerly constructed child element (dropped without mounting when settled closed).
    #[must_use]
    pub fn child(mut self, el: impl IntoElement) -> Self {
        let any = el.into_any_element();
        self.child = Some(Box::new(move |_, _| any));
        self
    }
}

impl Styled for NorelDrawerReveal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelDrawerReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let spec = with_active_design_state(cx, |preset, _| preset.motion.spring_move);
        let now = cx.background_executor().now();
        let target_w = f32::from(self.target_width).max(0.0);
        let init_w = if self.open { target_w } else { 0.0 };
        let key = (self.id.clone(), "drawer-reveal-state");
        let entity = window.use_keyed_state(key, cx, |_, _| DrawerRevealState {
            spring: SpringState {
                position: init_w,
                velocity: 0.0,
            },
            target_open: self.open,
            updated_at: now,
        });
        let container_focus =
            use_keyed_focus_handle((self.id.clone(), "drawer-focus"), false, window, cx);
        if !self.open
            && let Some(restore) = self.restore_focus
            && container_focus.contains_focused(window, cx)
        {
            window.defer(cx, move |w, cx| restore.focus(w, cx));
        }

        let dst = if self.open { target_w } else { 0.0 };
        let cur = *entity.read(cx);
        let already_settled = cur.target_open == self.open
            && (cur.spring.position - dst).abs() <= DEFAULT_EXPAND_EPSILON_PX
            && cur.spring.velocity.abs() <= DEFAULT_EXPAND_EPSILON_PX * 8.0;
        let instant = cx.reduce_motion() || !window.is_window_active();
        let (w, settled) = if already_settled {
            (dst, true)
        } else {
            entity.update(cx, |s, _| {
                step_drawer_state(s, self.open, target_w, spec, instant, now)
            })
        };
        if !settled && !instant {
            window.request_animation_frame();
        }

        let gaps = (f32::from(self.leading_gap), f32::from(self.trailing_gap));
        let m = compute_drawer_metrics(w, target_w, gaps, self.fade, self.open, settled);
        if m.settled_closed {
            return div().h_full().w(px(0.0)).flex_shrink_0().into_any_element();
        }

        let inner = div()
            .w(px(target_w))
            .h_full()
            .min_h(px(0.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .when_some(self.child.map(|f| f(window, cx)), |d, el| d.child(el));

        // Plain non-rounded clip shell while sliding: ZERO `FastRoundedClip` overhead.
        let mut shell = div()
            .track_focus(&container_focus)
            .h_full()
            .min_h(px(0.0))
            .w(px(m.width_px))
            .flex_shrink_0()
            .when(m.leading_gap_px > 0.0, |d| d.ml(px(m.leading_gap_px)))
            .when(m.trailing_gap_px > 0.0, |d| d.mr(px(m.trailing_gap_px)))
            .when(!(self.open && settled), |d| d.overflow_hidden())
            .when(m.opacity < 0.999, |d| d.opacity(m.opacity));
        shell.style().refine(&self.style);
        shell.child(inner).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn drawer_spring_opens_closes_without_overshoot_and_interpolates_gaps() {
        let spec = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo)
            .motion
            .spring_move;
        let mut t = Instant::now();
        let mut st = DrawerRevealState {
            spring: SpringState {
                position: 0.0,
                velocity: 0.0,
            },
            target_open: false,
            updated_at: t,
        };
        assert_eq!(
            step_drawer_state(&mut st, true, 288.0, spec, false, t),
            (0.0, false)
        );

        let (mut max_w, mut opened) = (0.0_f32, false);
        for _ in 1..=140 {
            t += Duration::from_millis(16);
            let (w, done) = step_drawer_state(&mut st, true, 288.0, spec, false, t);
            max_w = max_w.max(w);
            let m = compute_drawer_metrics(w, 288.0, (12.0, 6.0), true, true, done);
            assert!(m.leading_gap_px <= 12.0 + 1e-4 && m.trailing_gap_px <= 6.0 + 1e-4);
            if done {
                assert!((m.leading_gap_px - 12.0).abs() < 1e-4 && m.opacity == 1.0);
                opened = true;
                break;
            }
        }
        assert!(opened && max_w <= 288.0 + 0.5);

        let closed = (1..=140).any(|_| {
            t += Duration::from_millis(16);
            let (w, done) = step_drawer_state(&mut st, false, 288.0, spec, false, t);
            let m = compute_drawer_metrics(w, 288.0, (12.0, 6.0), true, false, done);
            done && m.settled_closed && m.width_px == 0.0 && m.leading_gap_px == 0.0
        });
        assert!(closed);
    }
}
