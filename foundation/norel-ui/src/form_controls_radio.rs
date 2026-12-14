//! Six-language adaptive single-selection radio group ([`NorelRadioGroup`]),
//! [`NorelRadioOption`], and [`RadioLayout`], re-exported by [`crate::form_controls`].

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::{
    App, BoxShadow, ElementId, Hsla, InteractiveElement as _, IntoElement, Orientation,
    ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Toggled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SpringSpec};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, RovingAxis, RovingItem, RovingSelectHandler, RovingSelection,
    ScopedItemKeys, ScopedKeyNamespace, SuppressMouseFocusExt as _, attach_roving_key_handler,
    focus_ring_box_shadows, is_keyboard_focused, roving_tab_stop_index, use_keyed_focus_handle,
};
use crate::form_controls_style::{
    RadioVisual, render_option_copy, render_radio_indicator, resolve_radio_visual,
};
use crate::scope::{ScopedDesign, with_scoped_preset};
use crate::switch::sample_unit_spring;
use crate::theme_bridge::rgba_to_hsla;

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
    /// Machine value emitted to [`NorelRadioGroup::on_change`]. Use unique values;
    /// when repeated, only the first occurrence can display the selected state.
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
    on_change: Option<RovingSelectHandler>,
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

struct RadioResolved {
    visuals: (RadioVisual, RadioVisual),
    spring_control: SpringSpec,
    focus_ring: Vec<BoxShadow>,
    body_px: f32,
    caption_px: f32,
    on_surface: Hsla,
    on_surface_muted: Hsla,
}

fn resolve_radio_tokens(
    scope_opt: Option<&NorelScope>,
    kb_focused: bool,
    resolved: &ScopedDesign<'_>,
) -> RadioResolved {
    let preset = resolved.preset();
    let style = &preset.style;
    let scope = scope_opt.copied().unwrap_or_default();
    let backdrop = resolved.backdrop();
    let visuals = (
        resolve_radio_visual(style, false, scope, backdrop),
        resolve_radio_visual(style, true, scope, backdrop),
    );
    let focus_ring = if kb_focused {
        focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Outset)
    } else {
        Vec::new()
    };
    RadioResolved {
        visuals,
        spring_control: preset.motion.spring_control,
        focus_ring,
        body_px: style.typography.body_px,
        caption_px: style.typography.caption_px,
        on_surface: rgba_to_hsla(style.colors.on_surface),
        on_surface_muted: rgba_to_hsla(style.colors.on_surface_muted),
    }
}

fn radio_key_generators(
    parent_id: &ElementId,
    item_count: usize,
) -> (ScopedItemKeys, ScopedKeyNamespace) {
    (
        ScopedItemKeys::new(parent_id, "radio-opt", "radio-focus", item_count),
        ScopedKeyNamespace::new(parent_id, "radio-spring"),
    )
}

fn radio_hover_group(
    parent_id: &ElementId,
    value: &SharedString,
    occurrence: usize,
) -> SharedString {
    SharedString::from(format!(
        "norel-radio-{parent_id:?}-{}:{value}-{occurrence}",
        value.len()
    ))
}

impl RenderOnce for NorelRadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let len = self.options.len();
        let selected_idx = self.options.iter().position(|o| o.value == self.selected);
        let stop_idx = roving_tab_stop_index(selected_idx, len, |i| {
            self.disabled || self.options[i].disabled
        });
        let resolved = with_scoped_preset(self.scope.as_ref(), cx, |scoped| {
            resolve_radio_tokens(self.scope.as_ref(), !self.disabled && len > 0, &scoped)
        });
        let mut focus_ring = (!resolved.focus_ring.is_empty()).then_some(resolved.focus_ring);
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
        root.style().refine(&self.style);

        let (mut item_keys, spring_ns) = radio_key_generators(&self.id, len);
        let mut roving = Vec::with_capacity(len);
        let ctx = RadioRenderCtx {
            id: &self.id,
            visuals: &resolved.visuals,
            spring_control: resolved.spring_control,
            body_px: resolved.body_px,
            caption_px: resolved.caption_px,
            on_surface: resolved.on_surface,
            on_surface_muted: resolved.on_surface_muted,
            selected: &self.selected,
            on_change: self.on_change.as_ref(),
            len,
        };
        for (idx, option) in self.options.into_iter().enumerate() {
            let (option_id, focus_id, occurrence) =
                item_keys.next_keys(&option.value, &roving, |e: &RovingItem| &e.id);
            let spring_id = spring_ns.key(&option.value, occurrence);
            let is_disabled = self.disabled || option.disabled;
            let handle = use_keyed_focus_handle(focus_id, stop_idx == Some(idx), window, cx);
            let ring = if !is_disabled && is_keyboard_focused(&handle, window) {
                focus_ring.take().unwrap_or_default()
            } else {
                Vec::new()
            };
            let entry_value = option.value.clone();
            root = root.child(render_radio_item(
                &ctx,
                idx,
                option,
                (option_id, spring_id, occurrence),
                (&handle, is_disabled),
                ring,
                window,
                cx,
            ));
            roving.push(RovingItem {
                handle,
                id: entry_value,
                disabled: is_disabled,
            });
        }
        if !self.disabled && len > 0 {
            root = attach_roving_key_handler(
                root,
                roving,
                selected_idx,
                self.selected,
                RovingAxis::Both,
                self.on_change,
            );
        }
        root.a11y_disabled(self.disabled)
    }
}

struct RadioRenderCtx<'a> {
    id: &'a ElementId,
    visuals: &'a (RadioVisual, RadioVisual),
    spring_control: SpringSpec,
    body_px: f32,
    caption_px: f32,
    on_surface: Hsla,
    on_surface_muted: Hsla,
    selected: &'a SharedString,
    on_change: Option<&'a RovingSelectHandler>,
    len: usize,
}

#[allow(clippy::too_many_arguments)]
fn render_radio_item(
    ctx: &RadioRenderCtx<'_>,
    idx: usize,
    option: NorelRadioOption,
    (option_id, spring_id, occurrence): (ElementId, ElementId, usize),
    (handle, is_disabled): (&gpui_kit::FocusHandle, bool),
    ring: Vec<BoxShadow>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let selection = RovingSelection::for_item(&option.value, ctx.selected, occurrence);
    let is_selected = selection == RovingSelection::Active;
    let progress = sample_control_spring(
        spring_id,
        if is_selected { 1.0 } else { 0.0 },
        ctx.spring_control,
        window,
        cx,
    );
    let grp = (!is_disabled).then(|| radio_hover_group(ctx.id, &option.value, occurrence));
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
        ctx.body_px,
        ctx.caption_px,
        ctx.on_surface,
        ctx.on_surface_muted,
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
            .id(option_id)
            .flex()
            .flex_row()
            .items_start()
            .gap(px(9.0))
            .min_w(px(0.0))
            .suppress_mouse_focus()
            .when(!is_disabled || handle.is_focused(window), |t| {
                t.track_focus(handle)
            })
            .when(!is_disabled, |t| t.cursor_pointer())
            .when_some(grp.clone(), |t, g| t.group(g))
            .when(is_disabled, |t| t.cursor_not_allowed().opacity(0.48))
            .when_some(cb, move |t, h| {
                t.on_click(move |_, w, cx| {
                    if selection == RovingSelection::Other {
                        h(&value, w, cx)
                    }
                })
            })
            .child(render_radio_indicator(ctx.visuals, progress, grp, ring))
            .when_some(copy, |t, c| t.child(c)),
    )
    .a11y_disabled(is_disabled)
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

#[cfg(test)]
#[path = "form_controls_radio_tests.rs"]
mod tests;
