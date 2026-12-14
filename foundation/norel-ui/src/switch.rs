//! Six-paradigm interactive toggle switch built directly on headless
//! `gpui_base::{Switch, SwitchTrack, SwitchThumb}` with analytic interruptible springs
//! (`MechanicalCompact`, `MaterialElastic`, `EditorialInk`, `FrostedGlass`, `HardwareRocker`,
//! and `BrutalistToggle`).

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base::{LayoutDirection, Switch as BaseSwitch};
use gpui_kit::{
    App, BoxShadow, ClickEvent, ElementId, Hsla, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, SpringState, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::color::RgbaColor;
use norel_design::spec::{NorelScope, SpringSpec, SwitchStyle};

use crate::a11y_focus::{
    FocusRingPlacement, SuppressMouseFocusExt as _, element_id_fallback_label,
    focus_ring_box_shadows, is_keyboard_focused, use_keyed_focus_handle,
};
use crate::scope::{ScopedDesign, with_scoped_preset};
use crate::switch_physics::switch_spring_spec;
use crate::switch_visuals::{SwitchVisuals, build_switch_track, resolve_switch_visuals};
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

pub use crate::switch_physics::{
    SwitchGeometry, SwitchThumbMetrics, compute_thumb_metrics, compute_thumb_metrics_for_style,
    resolve_elastic_switch, resolve_switch_style, spring_config_from_spec, step_switch_spring,
    switch_geometry,
};

type SwitchChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy, Debug)]
struct SwitchSpringState {
    spring: SpringState,
    target: f32,
    updated_at: Instant,
}

/// Six-style interactive switch built directly on headless `gpui_base::{Switch, SwitchTrack, SwitchThumb}`.
#[derive(IntoElement)]
pub struct NorelSwitch {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    disabled: bool,
    style_override: Option<SwitchStyle>,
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
            aria_label: None,
            disabled: false,
            style_override: None,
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

    /// Sets an explicit accessible name (`aria-label`), overriding the visible label fallback.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Disables pointer and keyboard activation.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Instance-level override for [`SwitchStyle`]
    /// (`instance.switch_style -> instance.elastic -> NorelScope -> Preset.style.switch_style`).
    #[must_use]
    pub fn switch_style(mut self, style: SwitchStyle) -> Self {
        self.style_override = Some(style);
        self
    }

    /// Instance-level override for M3 elastic thumb morphing and velocity stretch.
    #[must_use]
    pub fn elastic(mut self, elastic: bool) -> Self {
        self.elastic_override = Some(elastic);
        self
    }

    /// Applies an optional local [`NorelScope`] override (`switch_style`, `elastic_switch_thumb`, `accent_override`).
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

struct SwitchResolved {
    resolved_style: SwitchStyle,
    spring_spec: SpringSpec,
    accent: RgbaColor,
    visuals: SwitchVisuals,
    show_focus_ring: bool,
    focus_ring_color: Hsla,
    focus_ring_shadows: Vec<BoxShadow>,
    body_px: f32,
    label_fg: Hsla,
}

fn resolve_switch_tokens(
    checked: bool,
    disabled: bool,
    kb_focused: bool,
    style_override: Option<SwitchStyle>,
    elastic_override: Option<bool>,
    scope: Option<&NorelScope>,
    resolved: &ScopedDesign<'_>,
) -> SwitchResolved {
    let preset = resolved.preset();
    let resolved_style = resolve_switch_style(style_override, elastic_override, scope, preset);
    let spring_spec = switch_spring_spec(resolved_style);
    let accent = scope
        .and_then(|s| s.accent_override)
        .unwrap_or(preset.style.colors.primary);
    let visuals = resolve_switch_visuals(resolved_style, checked, accent, resolved);
    let focus_ring_shadows = if kb_focused && !disabled {
        focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Outset)
    } else {
        Vec::new()
    };
    let colors = &preset.style.colors;
    let label_fg = if disabled {
        rgba_to_hsla(colors.on_surface_muted)
    } else {
        rgba_to_hsla(colors.on_surface)
    };
    SwitchResolved {
        resolved_style,
        spring_spec,
        accent,
        visuals,
        show_focus_ring: preset.style.show_focus_ring,
        focus_ring_color: color_with_alpha(accent, 0.55),
        focus_ring_shadows,
        body_px: preset.style.typography.body_px,
        label_fg,
    }
}

impl RenderOnce for NorelSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle =
            use_keyed_focus_handle((self.id.clone(), "focus"), !self.disabled, window, cx);
        let kb_focused = !self.disabled && is_keyboard_focused(&focus_handle, window);
        let is_rtl = LayoutDirection::global(cx).is_rtl();
        let resolved = with_scoped_preset(self.scope.as_ref(), cx, |scoped| {
            resolve_switch_tokens(
                self.checked,
                self.disabled,
                kb_focused,
                self.style_override,
                self.elastic_override,
                self.scope.as_ref(),
                &scoped,
            )
        });

        let target = if self.checked { 1.0 } else { 0.0 };
        let spring_state = sample_unit_spring(
            ElementId::from((self.id.clone(), "switch-spring")),
            target,
            resolved.spring_spec,
            window,
            cx,
        );
        let metrics = compute_thumb_metrics_for_style(spring_state, resolved.resolved_style);

        let track = build_switch_track(
            &self.id,
            self.checked,
            self.disabled,
            kb_focused,
            is_rtl,
            metrics,
            resolved.resolved_style,
            resolved.accent,
            resolved.show_focus_ring,
            resolved.focus_ring_color,
            resolved.focus_ring_shadows,
            resolved.visuals,
        );

        let a11y_label = self
            .aria_label
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| element_id_fallback_label(&self.id));
        let mut base = BaseSwitch::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .tab_stop(!self.disabled)
            .track_focus(&focus_handle)
            .suppress_mouse_focus()
            .accessibility_label(a11y_label)
            .when_some(self.on_change, |this, handler| {
                this.on_change(move |next, event, window, cx| handler(next, event, window, cx))
            })
            .flex()
            .items_center()
            .min_w(px(0.0))
            .gap(px(8.0))
            .when(!self.disabled, |this| this.cursor_pointer())
            .when(self.disabled, |this| this.cursor_not_allowed())
            .child(track)
            .when_some(self.label, |this, text| {
                this.child(
                    div()
                        .min_w(px(0.0))
                        .flex_1()
                        .text_size(px(resolved.body_px))
                        .text_color(resolved.label_fg)
                        .child(text),
                )
            });

        base.style().refine(&self.style);
        base
    }
}

pub(crate) fn sample_unit_spring(
    id: ElementId,
    target: f32,
    spec: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> SpringState {
    let now = cx.background_executor().now();
    let rest = SpringState {
        position: target,
        velocity: 0.0,
    };
    let entity = window.use_keyed_state(id, cx, |_, _| SwitchSpringState {
        spring: rest,
        target,
        updated_at: now,
    });
    let snap = *entity.read(cx);
    let write = |s: &mut SwitchSpringState, spring| {
        s.spring = spring;
        s.target = target;
        s.updated_at = now;
    };
    if cx.reduce_motion() || !window.is_window_active() {
        if snap.spring.position != target || snap.spring.velocity != 0.0 {
            entity.update(cx, |s, _| write(s, rest));
        }
        return rest;
    }
    if snap.spring.position == target && snap.spring.velocity == 0.0 {
        return snap.spring;
    }
    let dt = if (snap.target - target).abs() > f32::EPSILON && snap.spring.velocity == 0.0 {
        0.0
    } else {
        now.saturating_duration_since(snap.updated_at).as_secs_f32()
    };
    let (next, settled) =
        step_switch_spring(spring_config_from_spec(spec), snap.spring, target, dt);
    entity.update(cx, |s, _| write(s, next));
    if !settled {
        window.request_animation_frame();
    }
    next
}

#[cfg(test)]
#[path = "switch_tests.rs"]
mod tests;
