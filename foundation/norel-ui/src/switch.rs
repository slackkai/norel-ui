//! Dual-preset interactive switch built directly on headless `gpui_base::{Switch, SwitchTrack,
//! SwitchThumb}` with an analytic interruptible spring (`SpringConfig::step`).
//!
//! - **`Tonal` (`elastic = true`)**: `52×30px` pill track, thumb morphing `16px -> 23px`,
//!   velocity-coupled mid-flight horizontal stretch (max `+6px`, strictly clamped within track
//!   insets), and crisp `IconName::Check` inside the checked thumb.
//! - **`Precision` (`elastic = false`)**: crisp `36×20px` desktop track + `14px` circular thumb,
//!   critically damped (`150ms, ζ=1.0`) with zero overshoot or stretch.

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base::{LayoutDirection, Switch as BaseSwitch, SwitchThumb, SwitchTrack};
use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, ParentElement as _, Refineable as _, RenderOnce,
    SharedString, SpringState, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::spec::{NorelScope, SpringSpec};

use crate::switch_physics::{
    PRECISION_BORDER, PRECISION_TRACK_H, PRECISION_TRACK_W, SWITCH_POS_EPSILON, TONAL_BORDER,
    TONAL_TRACK_H, TONAL_TRACK_W,
};
use crate::theme_bridge::{active_design_preset, color_with_alpha, rgba_to_hsla};

pub use crate::switch_physics::{
    SwitchThumbMetrics, compute_thumb_metrics, resolve_elastic_switch, spring_config_from_spec,
    step_switch_spring,
};

type SwitchChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy, Debug)]
struct SwitchSpringState {
    spring: SpringState,
    target: f32,
    updated_at: Instant,
}

/// Dual-preset switch built directly on headless `gpui_base::{Switch, SwitchTrack, SwitchThumb}`.
#[derive(IntoElement)]
pub struct NorelSwitch {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    disabled: bool,
    elastic_override: Option<bool>,
    scope: Option<NorelScope>,
    on_change: Option<SwitchChangeHandler>,
    style: StyleRefinement,
}

impl NorelSwitch {
    /// Creates a new switch keyed by `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            label: None,
            disabled: false,
            elastic_override: None,
            scope: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the controlled checked state.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the visible and accessible label rendered beside the switch track.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Disables pointer and keyboard activation.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Instance-level override for M3 elastic thumb morphing and velocity stretch
    /// (`instance -> NorelScope -> Preset.feedback.elastic_switch_thumb`).
    #[must_use]
    pub fn elastic(mut self, elastic: bool) -> Self {
        self.elastic_override = Some(elastic);
        self
    }

    /// Applies an optional local [`NorelScope`] override (`elastic_switch_thumb`, `accent_override`).
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Registers a change callback receiving the requested next checked state.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelSwitch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let scope = self.scope;

        let elastic =
            resolve_elastic_switch(self.elastic_override, scope.as_ref(), &preset.feedback);
        let spring_spec = if elastic {
            preset.motion.spring_move
        } else {
            SpringSpec::new(150, 1.0, SWITCH_POS_EPSILON)
        };
        let target = if self.checked { 1.0 } else { 0.0 };
        let spring_state = sample_switch_spring(&self.id, target, spring_spec, window, cx);
        let metrics = compute_thumb_metrics(spring_state, elastic);

        let focus_handle = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let is_focused = focus_handle.is_focused(window);
        let track = build_switch_track(
            &self.id,
            self.checked,
            self.disabled,
            elastic,
            is_focused,
            metrics,
            scope,
            cx,
        );

        let colors = &preset.style.colors;
        let label_fg = if self.disabled {
            rgba_to_hsla(colors.on_surface_muted)
        } else {
            rgba_to_hsla(colors.on_surface)
        };

        let a11y_label = self.label.clone();
        let mut base = BaseSwitch::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .tab_stop(!self.disabled)
            .track_focus(&focus_handle)
            .when_some(a11y_label, |this, text| this.accessibility_label(text))
            .when_some(self.on_change, |this, handler| {
                this.on_change(move |next, event, window, cx| handler(next, event, window, cx))
            })
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(!self.disabled, |this| this.cursor_pointer())
            .when(self.disabled, |this| this.cursor_not_allowed())
            .child(track)
            .when_some(self.label, |this, text| {
                this.child(
                    div()
                        .text_size(px(preset.style.typography.body_px))
                        .text_color(label_fg)
                        .whitespace_nowrap()
                        .child(text),
                )
            });

        base.style().refine(&self.style);
        base
    }
}

#[allow(clippy::too_many_arguments)]
fn build_switch_track(
    id: &ElementId,
    checked: bool,
    disabled: bool,
    elastic: bool,
    is_focused: bool,
    metrics: SwitchThumbMetrics,
    scope: Option<NorelScope>,
    cx: &App,
) -> impl IntoElement + use<> {
    let preset = active_design_preset(cx);
    let colors = &preset.style.colors;
    let accent = scope
        .and_then(|s| s.accent_override)
        .unwrap_or(colors.primary);

    let track_checked_bg = rgba_to_hsla(accent);
    let track_unchecked_bg = rgba_to_hsla(colors.surfaces.surface_container_highest);
    let border_unchecked = rgba_to_hsla(colors.outline);
    let thumb_bg = if checked {
        rgba_to_hsla(colors.on_primary)
    } else if elastic {
        rgba_to_hsla(colors.outline)
    } else {
        rgba_to_hsla(colors.on_surface_muted)
    };
    let check_fg = rgba_to_hsla(accent);
    let focus_ring_color = color_with_alpha(accent, 0.45);

    let (track_w, track_h, border_w) = if elastic {
        (TONAL_TRACK_W, TONAL_TRACK_H, TONAL_BORDER)
    } else {
        (PRECISION_TRACK_W, PRECISION_TRACK_H, PRECISION_BORDER)
    };
    let inner_w = track_w - border_w * 2.0;
    let inner_h = track_h - border_w * 2.0;
    let rtl = LayoutDirection::global(cx).is_rtl();
    let thumb_x = if rtl {
        (inner_w - metrics.left_px - metrics.width_px).max(0.0)
    } else {
        metrics.left_px
    };
    let thumb_y = ((inner_h - metrics.height_px) * 0.5).max(0.0);

    let thumb = SwitchThumb::new(checked)
        .disabled(disabled)
        .absolute()
        .left(px(thumb_x))
        .top(px(thumb_y))
        .w(px(metrics.width_px))
        .h(px(metrics.height_px))
        .rounded(px(999.0))
        .bg(thumb_bg)
        .flex()
        .items_center()
        .justify_center()
        .when(elastic && metrics.check_opacity > 0.05, |this| {
            this.child(
                Icon::new(IconName::Check)
                    .size(px(13.0))
                    .text_color(check_fg.alpha(metrics.check_opacity)),
            )
        });

    SwitchTrack::new((id.clone(), "track"))
        .checked(checked)
        .disabled(disabled)
        .relative()
        .flex_shrink_0()
        .w(px(track_w))
        .h(px(track_h))
        .rounded(px(999.0))
        .when(elastic, |this| this.border_2())
        .when(!elastic, |this| this.border_1())
        .border_color(if checked {
            track_checked_bg
        } else {
            border_unchecked
        })
        .bg(if checked {
            track_checked_bg
        } else {
            track_unchecked_bg
        })
        .when(disabled, |this| this.opacity(0.5))
        .when(is_focused && preset.style.show_focus_ring, |this| {
            this.border_color(focus_ring_color)
        })
        .child(thumb)
}

fn sample_switch_spring(
    id: &ElementId,
    target: f32,
    spec: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> SpringState {
    let now = cx.background_executor().now();
    let entity = window.use_keyed_state((id.clone(), "switch-spring"), cx, |_, _| {
        SwitchSpringState {
            spring: SpringState {
                position: target,
                velocity: 0.0,
            },
            target,
            updated_at: now,
        }
    });

    let snap = *entity.read(cx);
    let instant = cx.reduce_motion() || !window.is_window_active();
    if instant {
        if snap.spring.position != target || snap.spring.velocity != 0.0 {
            entity.update(cx, |s, _| {
                s.spring = SpringState {
                    position: target,
                    velocity: 0.0,
                };
                s.target = target;
                s.updated_at = now;
            });
        }
        return SpringState {
            position: target,
            velocity: 0.0,
        };
    }

    let at_rest = snap.spring.position == target && snap.spring.velocity == 0.0;
    if at_rest {
        return snap.spring;
    }

    let dt = if (snap.target - target).abs() > f32::EPSILON && snap.spring.velocity == 0.0 {
        0.0
    } else {
        now.saturating_duration_since(snap.updated_at).as_secs_f32()
    };
    let config = spring_config_from_spec(spec);
    let (next, settled) = step_switch_spring(config, snap.spring, target, dt);

    entity.update(cx, |s, _| {
        s.spring = next;
        s.target = target;
        s.updated_at = now;
    });

    if !settled {
        window.request_animation_frame();
    }
    next
}
