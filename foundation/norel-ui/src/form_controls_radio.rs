//! Six-language adaptive single-selection radio group ([`NorelRadioGroup`]),
//! [`NorelRadioOption`], and [`RadioLayout`], re-exported by [`crate::form_controls`].

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::{
    App, BoxShadow, ElementId, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    Orientation, ParentElement as _, Refineable as _, RenderOnce, Rgba, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Toggled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SpringSpec};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, RovingAxis, focus_ring_box_shadows, is_keyboard_focused,
    roving_move_for_key, roving_step_index, roving_tab_stop_index, use_keyed_focus_handle,
};
use crate::form_controls_style::{RadioVisual, render_option_copy, resolve_radio_visual};
use crate::scope::resolve_scoped_preset;
use crate::switch::sample_unit_spring;
use crate::theme_bridge::{active_backdrop_status, rgba_to_hsla};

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

macro_rules! rg_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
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

    rg_setters! {
        /// Attaches muted explanatory copy beneath the option label.
        description(v: impl Into<SharedString>) => description = Some(v.into());
        /// Marks this individual option disabled.
        disabled(v: bool) => disabled = v;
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
    aria_label: Option<SharedString>,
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
            aria_label: None,
            scope: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    rg_setters! {
        /// Sets [`RadioLayout::Vertical`] or [`RadioLayout::Horizontal`].
        layout(v: RadioLayout) => layout = v;
        /// Disables all options in the group.
        disabled(v: bool) => disabled = v;
        /// Sets an accessible name (`aria-label`) on the radio group container.
        aria_label(v: impl Into<SharedString>) => aria_label = Some(v.into());
        /// Applies an optional local [`NorelScope`] override.
        scope(v: NorelScope) => scope = Some(v);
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

    /// Registers a selection callback receiving `(&selected_value, window, cx)`.
    #[must_use]
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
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
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let (style, scope) = (&preset.style, self.scope.unwrap_or_default());
        let visuals = (
            resolve_radio_visual(style, false, scope, backdrop),
            resolve_radio_visual(style, true, scope, backdrop),
        );
        let len = self.options.len();
        let selected_idx = self.options.iter().position(|o| o.value == self.selected);
        let disabled: Vec<bool> = self
            .options
            .iter()
            .map(|o| self.disabled || o.disabled)
            .collect();
        let stop_idx = roving_tab_stop_index(selected_idx, len, |i| disabled[i]);
        let handles: Vec<FocusHandle> = (0..len)
            .map(|ix| {
                let id = (self.id.clone(), format!("radio-focus-{ix}"));
                use_keyed_focus_handle(id, stop_idx == Some(ix), window, cx)
            })
            .collect();
        let values: Vec<SharedString> = self.options.iter().map(|o| o.value.clone()).collect();
        let is_horiz = self.layout == RadioLayout::Horizontal;
        let orient = if is_horiz {
            Orientation::Horizontal
        } else {
            Orientation::Vertical
        };
        let mut root = A11yProps {
            role: Some(Role::RadioGroup),
            label: self.aria_label,
            orientation: Some(orient),
            ..A11yProps::default()
        }
        .apply(
            div()
                .id(self.id.clone())
                .flex()
                .w_full()
                .min_w(px(0.0))
                .when(!is_horiz, |d| d.flex_col().gap(px(8.0)))
                .when(is_horiz, |d| d.flex_row().flex_wrap().gap(px(14.0))),
        );
        if !self.disabled && len > 0 {
            let keys = (handles.clone(), values, disabled.clone());
            let sel = (selected_idx, self.selected.clone());
            root = attach_radio_roving_keys(root, keys, sel, self.on_change.clone());
        }
        root.style().refine(&self.style);

        let ctx = RadioRenderCtx {
            id: &self.id,
            preset: &preset,
            visuals: &visuals,
            selected: &self.selected,
            on_change: self.on_change.as_ref(),
            len,
        };
        for (idx, (option, handle)) in self.options.into_iter().zip(handles).enumerate() {
            root = root.child(render_radio_item(
                &ctx,
                idx,
                option,
                handle,
                disabled[idx],
                window,
                cx,
            ));
        }
        root.a11y_disabled(self.disabled)
    }
}

struct RadioRenderCtx<'a> {
    id: &'a ElementId,
    preset: &'a norel_design::preset::DesignPreset,
    visuals: &'a (RadioVisual, RadioVisual),
    selected: &'a SharedString,
    on_change: Option<&'a RadioChangeHandler>,
    len: usize,
}

type RovingKeyData = (Vec<FocusHandle>, Vec<SharedString>, Vec<bool>);

fn attach_radio_roving_keys(
    root: gpui_kit::Stateful<gpui_kit::Div>,
    (handles, values, disabled): RovingKeyData,
    (selected_idx, current_selected): (Option<usize>, SharedString),
    on_change: Option<RadioChangeHandler>,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    root.on_key_down(move |ev, win, cx| {
        let Some(mv) = roving_move_for_key(&ev.keystroke, RovingAxis::Both) else {
            return;
        };
        let cur = handles
            .iter()
            .position(|h| h.is_focused(win))
            .or(selected_idx)
            .unwrap_or(0);
        let Some(next) = roving_step_index(cur, values.len(), |i| disabled[i], mv, true) else {
            return;
        };
        handles[next].focus(win, cx);
        if let Some(cb) = &on_change
            && values[next] != current_selected
        {
            cb(&values[next], win, cx);
        }
        cx.stop_propagation();
    })
}

fn render_radio_item(
    ctx: &RadioRenderCtx<'_>,
    idx: usize,
    option: NorelRadioOption,
    handle: FocusHandle,
    is_disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let style = &ctx.preset.style;
    let is_selected = option.value == *ctx.selected;
    let progress = sample_control_spring(
        ElementId::from((ctx.id.clone(), format!("radio-spring-{idx}"))),
        if is_selected { 1.0 } else { 0.0 },
        ctx.preset.motion.spring_control,
        window,
        cx,
    );
    let ring = if !is_disabled && is_keyboard_focused(&handle, window) {
        focus_ring_box_shadows(style, &ctx.preset.feedback, FocusRingPlacement::Outset)
    } else {
        Vec::new()
    };
    let grp = SharedString::from(format!("norel-radio-{:?}-{idx}", ctx.id));
    let cb = (!is_disabled).then(|| ctx.on_change.cloned()).flatten();
    let (value, a11y_label) = (option.value, option.label.clone());
    let toggled = if is_selected {
        Toggled::True
    } else {
        Toggled::False
    };
    let copy = render_option_copy(
        Some(option.label),
        option.description,
        style.typography.body_px,
        style.typography.caption_px,
        rgba_to_hsla(style.colors.on_surface),
        rgba_to_hsla(style.colors.on_surface_muted),
    );
    A11yProps {
        role: Some(Role::RadioButton),
        label: Some(a11y_label),
        toggled: Some(toggled),
        position: Some((idx + 1, ctx.len)),
        ..A11yProps::default()
    }
    .apply(
        div()
            .id((ctx.id.clone(), format!("opt-{idx}")))
            .flex()
            .flex_row()
            .items_start()
            .gap(px(9.0))
            .min_w(px(0.0))
            .when(!is_disabled || handle.is_focused(window), |t| {
                t.track_focus(&handle)
            })
            .when(!is_disabled, |t| t.group(grp.clone()).cursor_pointer())
            .when(is_disabled, |t| t.cursor_not_allowed().opacity(0.48))
            .when_some(cb, move |t, h| {
                t.on_click(move |_, w, cx| {
                    if !is_selected {
                        h(&value, w, cx)
                    }
                })
            })
            .child(render_radio_indicator(
                ctx.visuals,
                progress,
                !is_disabled,
                grp,
                ring,
            ))
            .when_some(copy, |t, c| t.child(c)),
    )
    .a11y_disabled(is_disabled)
}

fn render_radio_indicator(
    (off, on): &(RadioVisual, RadioVisual),
    progress: f32,
    interactive: bool,
    group_name: SharedString,
    focus_ring: Vec<BoxShadow>,
) -> impl IntoElement {
    let t = progress.clamp(0.0, 1.0);
    let (bg, border_color) = (
        lerp_hsla(off.bg, on.bg, t),
        lerp_hsla(off.border_color, on.border_color, t),
    );
    let (hover_bg, hover_border) = (
        lerp_hsla(off.hover_bg, on.hover_bg, t),
        lerp_hsla(off.hover_border_color, on.hover_border_color, t),
    );
    let border_px = off.border_px + (on.border_px - off.border_px) * t;
    let inner_r = (on.radius_px - border_px).max(0.0);
    let max_dot = (on.outer_px - border_px * 2.0 - 2.0).max(2.0);
    let dot_size = (on.dot_px * progress.clamp(0.0, 1.15))
        .min(max_dot)
        .max(1.0);
    let top_overlay = lerp_opt_hsla(off.top_overlay, on.top_overlay, t);
    let mut shadows = on.shadows.clone();
    shadows.extend(focus_ring);

    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .mt(px(1.0))
        .size(px(on.outer_px))
        .rounded(px(on.radius_px))
        .bg(bg)
        .border(px(border_px))
        .border_color(border_color)
        .when(!shadows.is_empty(), |d| d.shadow(shadows))
        .when(interactive, move |d| {
            d.group_hover(group_name, move |s| {
                s.bg(hover_bg).border_color(hover_border)
            })
        })
        .when(progress > 0.02, |d| {
            d.child(
                div()
                    .size(px(dot_size))
                    .rounded(px(on.dot_radius_px))
                    .bg(on.dot_color.opacity(t)),
            )
        })
        .when_some(top_overlay, |d, c| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(inner_r))
                    .border_t_1()
                    .border_color(c),
            )
        })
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
    sample_unit_spring(id, target, spec, window, cx).position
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
    let m = |x: f32, y: f32| x + (y - x) * t;
    Hsla::from(Rgba {
        r: m(ca.r, cb.r),
        g: m(ca.g, cb.g),
        b: m(ca.b, cb.b),
        a: m(ca.a, cb.a),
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
