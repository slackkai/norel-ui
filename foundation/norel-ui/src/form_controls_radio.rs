//! Six-language adaptive single-selection radio group ([`NorelRadioGroup`]),
//! [`NorelRadioOption`], and [`RadioLayout`], re-exported by [`crate::form_controls`].

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::{
    App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    Refineable as _, RenderOnce, Rgba, SharedString, SpringState, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SpringSpec};

use crate::form_controls_style::{RadioVisual, render_option_copy, resolve_radio_visual};
use crate::switch_physics::{spring_config_from_spec, step_switch_spring};
use crate::theme_bridge::{active_backdrop_status, active_design_preset, rgba_to_hsla};

type RadioChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// Arrangement direction for [`NorelRadioGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RadioLayout {
    /// Stacked vertical list of radio options (default).
    #[default]
    Vertical,
    /// Wrapping horizontal row of radio options.
    Horizontal,
}

/// Single selectable option inside a [`NorelRadioGroup`].
#[derive(Clone, Debug)]
pub struct NorelRadioOption {
    /// Machine value emitted to [`NorelRadioGroup::on_change`].
    pub value: SharedString,
    /// Primary display label.
    pub label: SharedString,
    /// Optional muted secondary description.
    pub description: Option<SharedString>,
    /// Disables selection for this option individually.
    pub disabled: bool,
}

impl NorelRadioOption {
    /// Creates a new enabled radio option with `value` and `label`.
    #[must_use]
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// Attaches muted explanatory copy beneath the option label.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks this individual option disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Six-language adaptive single-selection radio group supporting vertical and wrapping horizontal layouts.
#[derive(IntoElement)]
pub struct NorelRadioGroup {
    id: ElementId,
    options: Vec<NorelRadioOption>,
    selected: SharedString,
    layout: RadioLayout,
    disabled: bool,
    scope: Option<NorelScope>,
    on_change: Option<RadioChangeHandler>,
    style: StyleRefinement,
}

impl NorelRadioGroup {
    /// Creates a new radio group keyed by `id` with `options` and active `selected` value.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        options: Vec<NorelRadioOption>,
        selected: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            options,
            selected: selected.into(),
            layout: RadioLayout::default(),
            disabled: false,
            scope: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets [`RadioLayout::Vertical`] or [`RadioLayout::Horizontal`].
    #[must_use]
    pub fn layout(mut self, layout: RadioLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Shorthand for `.layout(RadioLayout::Horizontal)`.
    #[must_use]
    pub fn horizontal(self) -> Self {
        self.layout(RadioLayout::Horizontal)
    }

    /// Shorthand for `.layout(RadioLayout::Vertical)`.
    #[must_use]
    pub fn vertical(self) -> Self {
        self.layout(RadioLayout::Vertical)
    }

    /// Disables all options in the group.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Registers a selection callback receiving `(&selected_value, window, cx)`.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelRadioGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelRadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();
        let label_fg = rgba_to_hsla(style.colors.on_surface);
        let desc_fg = rgba_to_hsla(style.colors.on_surface_muted);
        let off_visual = resolve_radio_visual(style, false, scope, backdrop);
        let on_visual = resolve_radio_visual(style, true, scope, backdrop);
        let spring_spec = preset.motion.spring_control;

        let mut root = div().flex().w_full().min_w(px(0.0));
        root = match self.layout {
            RadioLayout::Vertical => root.flex_col().gap(px(8.0)),
            RadioLayout::Horizontal => root.flex_row().flex_wrap().gap(px(14.0)),
        };
        root.style().refine(&self.style);

        for (idx, option) in self.options.into_iter().enumerate() {
            let is_selected = option.value == self.selected;
            let is_disabled = self.disabled || option.disabled;
            let target = if is_selected { 1.0 } else { 0.0 };
            let progress = sample_control_spring(
                ElementId::from((self.id.clone(), format!("radio-spring-{idx}"))),
                target,
                spring_spec,
                window,
                cx,
            );
            let group_name = SharedString::from(format!("norel-radio-{:?}-{idx}", self.id));
            let cb = (!is_disabled && !is_selected)
                .then(|| self.on_change.clone())
                .flatten();
            let value = option.value;

            let mut item = div()
                .id((self.id.clone(), format!("opt-{idx}")))
                .flex()
                .flex_row()
                .items_start()
                .gap(px(9.0))
                .min_w(px(0.0))
                .when(!is_disabled, |this| {
                    this.group(group_name.clone()).cursor_pointer()
                })
                .when(is_disabled, |this| this.cursor_not_allowed().opacity(0.48))
                .when_some(cb, move |this, handler| {
                    this.on_click(move |_, win, cx| handler(&value, win, cx))
                })
                .child(render_radio_indicator(
                    &off_visual,
                    &on_visual,
                    progress,
                    !is_disabled,
                    group_name,
                ));

            if let Some(copy) = render_option_copy(
                Some(option.label),
                option.description,
                style.typography.body_px,
                style.typography.caption_px,
                label_fg,
                desc_fg,
            ) {
                item = item.child(copy);
            }
            root = root.child(item);
        }

        root
    }
}

fn render_radio_indicator(
    off: &RadioVisual,
    on: &RadioVisual,
    progress: f32,
    interactive: bool,
    group_name: SharedString,
) -> impl IntoElement {
    let t = progress.clamp(0.0, 1.0);
    let bg = lerp_hsla(off.bg, on.bg, t);
    let border_color = lerp_hsla(off.border_color, on.border_color, t);
    let border_px = off.border_px + (on.border_px - off.border_px) * t;
    let hover_bg = lerp_hsla(off.hover_bg, on.hover_bg, t);
    let hover_border = lerp_hsla(off.hover_border_color, on.hover_border_color, t);
    let inner_r = (on.radius_px - border_px).max(0.0);
    let max_dot = (on.outer_px - border_px * 2.0 - 2.0).max(2.0);
    let dot_size = (on.dot_px * progress.clamp(0.0, 1.15))
        .min(max_dot)
        .max(1.0);
    let top_overlay = lerp_opt_hsla(off.top_overlay, on.top_overlay, t);

    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .mt(px(1.0))
        .w(px(on.outer_px))
        .h(px(on.outer_px))
        .rounded(px(on.radius_px))
        .bg(bg)
        .border(px(border_px))
        .border_color(border_color)
        .when(!on.shadows.is_empty(), |this| {
            this.shadow(on.shadows.clone())
        })
        .when(interactive, move |this| {
            this.group_hover(group_name, move |s| {
                s.bg(hover_bg).border_color(hover_border)
            })
        })
        .when(progress > 0.02, |this| {
            this.child(
                div()
                    .w(px(dot_size))
                    .h(px(dot_size))
                    .rounded(px(on.dot_radius_px))
                    .bg(on.dot_color.opacity(t)),
            )
        })
        .when_some(top_overlay, |this, color| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(inner_r))
                    .border_t_1()
                    .border_color(color),
            )
        })
}

#[derive(Clone, Copy, Debug)]
struct ControlSpringState {
    spring: SpringState,
    target: f32,
    updated_at: Instant,
}

/// Samples a keyed 1D analytic control spring (`0.0 <-> 1.0`), snapping immediately on Frame 0,
/// `cx.reduce_motion()`, or inactive windows so idle CPU stays strictly `0.00%`.
pub(crate) fn sample_control_spring(
    id: ElementId,
    target: f32,
    spec: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let now = cx.background_executor().now();
    let rest = SpringState {
        position: target,
        velocity: 0.0,
    };
    let entity = window.use_keyed_state(id, cx, |_, _| ControlSpringState {
        spring: rest,
        target,
        updated_at: now,
    });
    let snap = *entity.read(cx);
    let write = |s: &mut ControlSpringState, spring| {
        s.spring = spring;
        s.target = target;
        s.updated_at = now;
    };
    if cx.reduce_motion() || !window.is_window_active() {
        if snap.spring.position != target || snap.spring.velocity != 0.0 {
            entity.update(cx, |s, _| write(s, rest));
        }
        return target;
    }
    if snap.spring.position == target && snap.spring.velocity == 0.0 {
        return snap.spring.position;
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
    next.position
}

/// Smooth sRGB linear interpolation between two [`Hsla`] colors with clean transparent endpoints.
pub(crate) fn lerp_hsla(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    if a.a <= 1e-4 {
        return b.alpha(b.a * t);
    }
    if b.a <= 1e-4 {
        return a.alpha(a.a * (1.0 - t));
    }
    let (ca, cb) = (Rgba::from(a), Rgba::from(b));
    let mix = |x: f32, y: f32| x + (y - x) * t;
    Hsla::from(Rgba {
        r: mix(ca.r, cb.r),
        g: mix(ca.g, cb.g),
        b: mix(ca.b, cb.b),
        a: mix(ca.a, cb.a),
    })
}

pub(crate) fn lerp_opt_hsla(a: Option<Hsla>, b: Option<Hsla>, t: f32) -> Option<Hsla> {
    match (a, b) {
        (Some(ca), Some(cb)) => Some(lerp_hsla(ca, cb, t)),
        (None, Some(cb)) => (t > 0.01).then(|| cb.opacity(t)),
        (Some(ca), None) => (t < 0.99).then(|| ca.opacity(1.0 - t)),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_group_builders_preserve_layout_and_option_state() {
        let group = NorelRadioGroup::new(
            "rg-test",
            vec![
                NorelRadioOption::new("system", "System").description("Follows OS setting"),
                NorelRadioOption::new("manual", "Manual").disabled(true),
            ],
            "system",
        )
        .horizontal();
        assert_eq!(group.layout, RadioLayout::Horizontal);
        assert_eq!(group.options.len(), 2);
        assert!(group.options[1].disabled);
        assert_eq!(group.selected.as_ref(), "system");

        let red = gpui_kit::red();
        let blue = gpui_kit::blue();
        assert_eq!(lerp_hsla(red, blue, 0.0), red);
        assert_eq!(lerp_hsla(red, blue, 1.0), blue);
        let fade_in = lerp_hsla(Hsla::transparent_black(), blue.alpha(0.8), 0.5);
        assert!((fade_in.a - 0.4).abs() < 1e-4 && (fade_in.h - blue.h).abs() < 1e-4);
        assert!(lerp_opt_hsla(None, Some(blue), 0.0).is_none());
        assert!((lerp_opt_hsla(None, Some(blue), 0.5).map_or(0.0, |c| c.a) - 0.5).abs() < 1e-4);
    }
}
