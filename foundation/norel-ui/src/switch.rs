//! Six-paradigm interactive toggle switch built directly on headless
//! `gpui_base::{Switch, SwitchTrack, SwitchThumb}` with analytic interruptible springs
//! (`MechanicalCompact`, `MaterialElastic`, `EditorialInk`, `FrostedGlass`, `HardwareRocker`,
//! and `BrutalistToggle`).

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base::{LayoutDirection, Switch as BaseSwitch, SwitchThumb, SwitchTrack};
use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, ParentElement as _, Refineable as _, RenderOnce,
    SharedString, SpringState, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::{NorelScope, SpringSpec, SwitchStyle};

use crate::a11y_focus::{
    FocusRingPlacement, SuppressMouseFocusExt as _, element_id_fallback_label,
    focus_ring_box_shadows, is_keyboard_focused, use_keyed_focus_handle,
};
use crate::scope::resolve_scoped_preset;
use crate::switch_physics::switch_spring_spec;
use crate::switch_visuals::resolve_switch_visuals;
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

impl RenderOnce for NorelSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let scope = self.scope;

        let resolved_style = resolve_switch_style(
            self.style_override,
            self.elastic_override,
            scope.as_ref(),
            &preset,
        );
        let spring_spec = switch_spring_spec(resolved_style);
        let target = if self.checked { 1.0 } else { 0.0 };
        let spring_state = sample_unit_spring(
            ElementId::from((self.id.clone(), "switch-spring")),
            target,
            spring_spec,
            window,
            cx,
        );
        let metrics = compute_thumb_metrics_for_style(spring_state, resolved_style);

        let focus_handle =
            use_keyed_focus_handle((self.id.clone(), "focus"), !self.disabled, window, cx);
        let kb_focused = !self.disabled && is_keyboard_focused(&focus_handle, window);
        let track = build_switch_track(
            &self.id,
            self.checked,
            self.disabled,
            resolved_style,
            kb_focused,
            metrics,
            scope,
            &preset,
            cx,
        );

        let colors = &preset.style.colors;
        let label_fg = if self.disabled {
            rgba_to_hsla(colors.on_surface_muted)
        } else {
            rgba_to_hsla(colors.on_surface)
        };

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
                        .text_size(px(preset.style.typography.body_px))
                        .text_color(label_fg)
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
    style: SwitchStyle,
    is_focused: bool,
    metrics: SwitchThumbMetrics,
    scope: Option<NorelScope>,
    preset: &DesignPreset,
    cx: &App,
) -> impl IntoElement + use<> {
    let accent = scope
        .and_then(|s| s.accent_override)
        .unwrap_or(preset.style.colors.primary);
    let visuals = resolve_switch_visuals(style, checked, accent, preset, cx);
    let geom = switch_geometry(style);
    let focus_ring_color = color_with_alpha(accent, 0.55);

    let (inner_w, inner_h) = (
        geom.track_w - geom.border_w * 2.0,
        geom.track_h - geom.border_w * 2.0,
    );
    let thumb_x = if LayoutDirection::global(cx).is_rtl() {
        (inner_w - metrics.left_px - metrics.width_px).max(0.0)
    } else {
        metrics.left_px
    };
    let thumb_y = ((inner_h - metrics.height_px) * 0.5).max(0.0);

    let thumb = build_switch_thumb(
        checked, disabled, style, metrics, geom, &visuals, accent, thumb_x, thumb_y,
    );
    let mut track_shadows = visuals.track_shadows;
    if is_focused && !disabled {
        track_shadows.extend(focus_ring_box_shadows(
            &preset.style,
            &preset.feedback,
            FocusRingPlacement::Outset,
        ));
    }

    SwitchTrack::new((id.clone(), "track"))
        .checked(checked)
        .disabled(disabled)
        .relative()
        .flex_shrink_0()
        .w(px(geom.track_w))
        .h(px(geom.track_h))
        .rounded(px(geom.track_radius))
        .border(px(geom.border_w))
        .border_color(if is_focused && preset.style.show_focus_ring {
            focus_ring_color
        } else {
            visuals.track_border
        })
        .bg(visuals.track_bg)
        .when(!track_shadows.is_empty(), |this| this.shadow(track_shadows))
        .when(disabled, |this| this.opacity(0.5))
        .when_some(visuals.specular_rim, |this, rim| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(geom.track_radius))
                    .border_t_1()
                    .border_color(rim),
            )
        })
        .child(thumb)
}

#[allow(clippy::too_many_arguments)]
fn build_switch_thumb(
    checked: bool,
    disabled: bool,
    style: SwitchStyle,
    metrics: SwitchThumbMetrics,
    geom: SwitchGeometry,
    visuals: &crate::switch_visuals::SwitchVisuals,
    accent: norel_design::color::RgbaColor,
    thumb_x: f32,
    thumb_y: f32,
) -> impl IntoElement + use<> {
    SwitchThumb::new(checked)
        .disabled(disabled)
        .absolute()
        .left(px(thumb_x))
        .top(px(thumb_y))
        .w(px(metrics.width_px))
        .h(px(metrics.height_px))
        .rounded(px(geom.thumb_radius))
        .bg(visuals.thumb_bg)
        .when_some(visuals.thumb_border, |this, border| {
            this.border_1().border_color(border)
        })
        .when(!visuals.thumb_shadows.is_empty(), |this| {
            this.shadow(visuals.thumb_shadows.clone())
        })
        .flex()
        .items_center()
        .justify_center()
        .when_some(visuals.thumb_rim, |this, rim| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px((geom.thumb_radius - 1.0).max(0.0)))
                    .border_t_1()
                    .border_color(rim),
            )
        })
        .when_some(visuals.led_dot.clone(), |this, (led_color, led_glow)| {
            this.child(
                div()
                    .w(px(5.0))
                    .h(px(5.0))
                    .rounded(px(999.0))
                    .bg(led_color)
                    .when_some(led_glow, |d, glow| d.shadow(vec![glow])),
            )
        })
        .when(
            style == SwitchStyle::MaterialElastic && metrics.check_opacity > 0.05,
            |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(13.0))
                        .text_color(rgba_to_hsla(accent).alpha(metrics.check_opacity)),
                )
            },
        )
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
