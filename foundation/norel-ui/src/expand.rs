//! Interruptible velocity-preserving spring height and opacity expand/collapse container.
//!
//! Strict `gpui-fast` invariant: the outer clipping shell is ALWAYS a plain non-rounded
//! `div().h(px(h)).overflow_hidden()` (zero `FastRoundedClip` `rounded_clip_scene::compile` overhead).
//! Any rounded card styling belongs on inner child elements (e.g. `NorelSurface`).

use std::time::Instant;

use gpui_kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Refineable as _, RenderOnce,
    SpringConfig, SpringState, StyleRefinement, Styled, Window, canvas, div, px,
};
use norel_design::spec::{NorelScope, SpringSpec};

use crate::switch::spring_config_from_spec;
use crate::theme_bridge::with_active_design_state;

/// Default height settling threshold in logical pixels (prevents sub-pixel tail frames).
pub const DEFAULT_EXPAND_EPSILON_PX: f32 = 0.5;

#[derive(Clone, Copy, Debug)]
struct ExpandState {
    measured_height: f32,
    spring: SpringState,
    target_open: bool,
    initialized: bool,
    updated_at: Instant,
}

/// Critically-damped (`damping >= 1.0`) spring step for height animations with zero overshoot.
#[must_use]
pub fn step_expand_spring(
    spec: SpringSpec,
    state: SpringState,
    target_px: f32,
    dt_secs: f32,
    epsilon_px: f32,
) -> (SpringState, bool) {
    let clamped_spec = SpringSpec::new(
        spec.response_ms.max(40),
        spec.damping_ratio.max(1.0),
        epsilon_px.max(0.1),
    );
    let config: SpringConfig = spring_config_from_spec(clamped_spec);
    let dt = dt_secs.clamp(0.0, 0.05);
    let next = config.step(state, target_px.max(0.0), dt);
    if !next.position.is_finite() || !next.velocity.is_finite() {
        return (
            SpringState {
                position: target_px.max(0.0),
                velocity: 0.0,
            },
            true,
        );
    }

    let eps = epsilon_px.max(0.1);
    let vel_eps = eps * 8.0;
    let settled = (next.position - target_px).abs() <= eps && next.velocity.abs() <= vel_eps;
    if settled {
        (
            SpringState {
                position: target_px.max(0.0),
                velocity: 0.0,
            },
            true,
        )
    } else {
        (
            SpringState {
                position: next.position.max(0.0),
                velocity: next.velocity,
            },
            false,
        )
    }
}

type LazyExpandChild = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

/// Interruptible spring height + opacity expand/collapse container.
#[derive(IntoElement)]
pub struct NorelExpand {
    id: ElementId,
    open: bool,
    scope: Option<NorelScope>,
    epsilon_px: f32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    lazy_child: Option<LazyExpandChild>,
}

impl NorelExpand {
    /// Creates an expand/collapse container keyed by `id` targeting `open`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            scope: None,
            epsilon_px: DEFAULT_EXPAND_EPSILON_PX,
            style: StyleRefinement::default(),
            children: Vec::new(),
            lazy_child: None,
        }
    }

    /// Lazily builds the expanded body only when visible or animating (skipped completely while
    /// settled closed).
    #[must_use]
    pub fn child_with<E: IntoElement + 'static>(
        mut self,
        build: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.lazy_child = Some(Box::new(move |w, cx| build(w, cx).into_any_element()));
        self
    }

    /// Optional local scope override (reserved for consistent Norel container composition).
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Sets the height convergence threshold in logical pixels (default `0.5`).
    #[must_use]
    pub fn epsilon(mut self, epsilon_px: f32) -> Self {
        self.epsilon_px = epsilon_px.max(0.1);
        self
    }
}

impl ParentElement for NorelExpand {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelExpand {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelExpand {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let _ = self.scope;
        let spring_spec = with_active_design_state(cx, |p, _| p.motion.spring_control);
        let now = cx.background_executor().now();
        let entity =
            window.use_keyed_state((self.id.clone(), "expand-state"), cx, |_, _| ExpandState {
                measured_height: 0.0,
                spring: SpringState {
                    position: 0.0,
                    velocity: 0.0,
                },
                target_open: self.open,
                initialized: !self.open,
                updated_at: now,
            });

        let snap = *entity.read(cx);
        let instant = cx.reduce_motion() || !window.is_window_active();

        if instant {
            return render_instant_expand(
                self.open,
                self.children,
                self.lazy_child,
                self.style,
                &entity,
                now,
                window,
                cx,
            )
            .into_any_element();
        }

        let target_h = if self.open { snap.measured_height } else { 0.0 };
        let already_closed = !self.open
            && snap.spring.position <= self.epsilon_px
            && snap.spring.velocity.abs() <= self.epsilon_px * 8.0;

        if already_closed {
            if snap.spring.position != 0.0 || snap.spring.velocity != 0.0 || snap.target_open {
                entity.update(cx, |s, _| {
                    s.spring = SpringState {
                        position: 0.0,
                        velocity: 0.0,
                    };
                    s.target_open = false;
                    s.updated_at = now;
                });
            }
            return div().w_full().h(px(0.0)).into_any_element();
        }

        let (current_h, settled) = advance_expand_spring(
            &entity,
            snap,
            self.open,
            target_h,
            spring_spec,
            self.epsilon_px,
            now,
            window,
            cx,
        );

        let opacity = if snap.measured_height > 1.0 {
            (current_h / snap.measured_height).clamp(0.0, 1.0)
        } else if self.open && settled {
            1.0
        } else {
            0.0
        };

        let mut children = self.children;
        if let Some(build) = self.lazy_child {
            children.push(build(window, cx));
        }
        let measure_overlay = build_height_measurer(entity.clone(), self.open);
        let inner = div()
            .relative()
            .w_full()
            .min_w(px(0.0))
            .flex_shrink_0()
            .children(children)
            .child(measure_overlay);

        // Plain non-rounded clip container: ZERO `FastRoundedClip` compilation overhead.
        let mut shell = div().w_full().min_w(px(0.0)).opacity(opacity);
        if !(self.open && settled) {
            shell = shell.h(px(current_h)).overflow_hidden();
        }
        shell.style().refine(&self.style);
        shell.child(inner).into_any_element()
    }
}

#[allow(clippy::too_many_arguments)]
fn advance_expand_spring(
    entity: &gpui_kit::Entity<ExpandState>,
    snap: ExpandState,
    open: bool,
    target_h: f32,
    spring_spec: SpringSpec,
    epsilon_px: f32,
    now: Instant,
    window: &mut Window,
    cx: &mut App,
) -> (f32, bool) {
    let awaiting_measure = open && snap.measured_height <= 0.5;
    let already_open_settled = open
        && snap.initialized
        && snap.target_open
        && (snap.spring.position - target_h).abs() <= epsilon_px
        && snap.spring.velocity.abs() <= epsilon_px * 8.0;

    if awaiting_measure {
        (0.0, false)
    } else if already_open_settled {
        (target_h, true)
    } else if open && !snap.initialized {
        entity.update(cx, |s, _| {
            s.spring = SpringState {
                position: snap.measured_height,
                velocity: 0.0,
            };
            s.target_open = true;
            s.initialized = true;
            s.updated_at = now;
        });
        (snap.measured_height, true)
    } else {
        let dt = if snap.target_open != open && snap.spring.velocity == 0.0 {
            0.0
        } else {
            now.saturating_duration_since(snap.updated_at).as_secs_f32()
        };
        let (next, is_settled) =
            step_expand_spring(spring_spec, snap.spring, target_h, dt, epsilon_px);
        entity.update(cx, |s, _| {
            s.spring = next;
            s.target_open = open;
            s.initialized = true;
            s.updated_at = now;
        });
        if !is_settled {
            window.request_animation_frame();
        }
        (next.position, is_settled)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_instant_expand(
    open: bool,
    mut children: Vec<AnyElement>,
    lazy_child: Option<LazyExpandChild>,
    style: StyleRefinement,
    entity: &gpui_kit::Entity<ExpandState>,
    now: Instant,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let snap = *entity.read(cx);
    if !open {
        if snap.spring.position != 0.0
            || snap.spring.velocity != 0.0
            || snap.target_open
            || !snap.initialized
        {
            entity.update(cx, |s, _| {
                s.spring = SpringState {
                    position: 0.0,
                    velocity: 0.0,
                };
                s.target_open = false;
                s.initialized = true;
                s.updated_at = now;
            });
        }
        return div().w_full().h(px(0.0)).into_any_element();
    }

    let measured = snap.measured_height;
    if (snap.spring.position - measured).abs() > 0.5
        || snap.spring.velocity != 0.0
        || !snap.target_open
        || !snap.initialized
    {
        entity.update(cx, |s, _| {
            s.spring = SpringState {
                position: measured,
                velocity: 0.0,
            };
            s.target_open = true;
            s.initialized = true;
            s.updated_at = now;
        });
    }

    if let Some(build) = lazy_child {
        children.push(build(window, cx));
    }
    let measurer = build_height_measurer(entity.clone(), true);
    let inner = div()
        .relative()
        .w_full()
        .min_w(px(0.0))
        .flex_shrink_0()
        .children(children)
        .child(measurer);
    let mut shell = div().w_full().min_w(px(0.0));
    shell.style().refine(&style);
    shell.child(inner).into_any_element()
}

fn build_height_measurer(entity: gpui_kit::Entity<ExpandState>, open: bool) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let h = f32::from(bounds.size.height).max(0.0);
            if h <= 0.0 || (entity.read(cx).measured_height - h).abs() <= 0.5 {
                return;
            }
            entity.update(cx, |s, _| s.measured_height = h);
            if open && window.is_window_active() {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    #[test]
    fn expand_spring_has_zero_overshoot_and_preserves_midflight_velocity() {
        // Even if given an underdamped spec (damping < 1.0), NorelExpand enforces damping >= 1.0.
        let underdamped = SpringSpec::new(240, 0.72, 0.5);
        let mut state = SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        let target = 200.0;
        let mut max_seen = 0.0_f32;
        let mut settled = false;

        for _ in 0..160 {
            let (next, done) = step_expand_spring(underdamped, state, target, 0.016, 0.5);
            max_seen = max_seen.max(next.position);
            state = next;
            if done {
                settled = true;
                break;
            }
        }
        assert!(settled);
        assert!(max_seen <= target + 0.5, "height must not overshoot target");
        assert_eq!(state.position, target);

        // Mid-flight interruption check: open -> interrupt halfway -> collapse smoothly.
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let mut mid = SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        for _ in 0..4 {
            let (next, _) =
                step_expand_spring(tonal.motion.spring_control, mid, target, 0.016, 0.5);
            mid = next;
        }
        assert!(mid.position > 20.0 && mid.position < target);
        assert!(mid.velocity > 50.0);

        let (reversed, _) = step_expand_spring(tonal.motion.spring_control, mid, 0.0, 0.008, 0.5);
        assert!(reversed.position >= 0.0);
        assert!(reversed.velocity.is_finite());
    }
}
