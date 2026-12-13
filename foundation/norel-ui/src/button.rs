//! Six-paradigm adaptive action button ([`NorelButton`]) driven by [`ButtonStyle`] and backed
//! by [`NorelFeedbackLayer`] for signature-matched tactile feedback and keyboard accessibility.

use std::rc::Rc;

use gpui_kit::component::{Disableable, Icon, IconName, Selectable};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, Refineable as _,
    RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{ButtonStyle, NorelScope, SurfaceLevel};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, element_id_fallback_label, focus_ring_box_shadows,
    use_keyed_focus_handle,
};
use crate::button_style::{
    attach_button_overlays, build_active_press_style, resolve_button_paint, resolve_button_radius,
    resolve_button_signature, resolve_button_size,
};
use crate::feedback::NorelFeedbackLayer;
use crate::scope::{control_scope, resolve_scoped_preset, scoped_surface_bg};
use crate::stable_slot::NorelStableSlot;

type ButtonClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Semantic emphasis and status variant for [`NorelButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelButtonVariant {
    /// High-emphasis primary action.
    Primary,
    /// Standard surface or tonal secondary action.
    #[default]
    Secondary,
    /// Hairline/frosted outlined action.
    Outline,
    /// Minimal chrome-free action (underline-reveal in `Paper`, spotlight in `Atmosphere`).
    Ghost,
    /// Destructive action.
    Danger,
    /// Positive confirmation action.
    Success,
    /// Cautionary action.
    Warning,
}

/// Control height & padding preset for [`NorelButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelButtonSize {
    /// Compact badge/toolbar size (`22px`).
    XSmall,
    /// Small desktop control (`26px`).
    Small,
    /// Follows `preset.style.spacing.control_height` and local `NorelScope::density`.
    #[default]
    Auto,
    /// Standard medium button (`32px`).
    Medium,
    /// Spacious call-to-action button (`38px`).
    Large,
}

/// Adaptive 6-language button supporting `SharpOutlined`, `TonalPill`, `InkStamp`,
/// `FrostedGlass`, `RaisedKeycap`, and `HardOffsetBlock`, with width-stabilizing
/// [`Self::stable_label`], keyboard `FocusHandle` (`Enter`/`Space`), and automatic
/// [`NorelFeedbackLayer`] integration.
#[derive(IntoElement)]
pub struct NorelButton {
    id: ElementId,
    label: Option<SharedString>,
    stable_candidates: Option<Vec<SharedString>>,
    icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    variant: NorelButtonVariant,
    size: NorelButtonSize,
    button_style: Option<ButtonStyle>,
    disabled: bool,
    selected: bool,
    tab_stop: Option<bool>,
    aria_label: Option<SharedString>,
    scope: Option<NorelScope>,
    on_click: Option<ButtonClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NorelButton {
    /// Creates a new button keyed by `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            stable_candidates: None,
            icon: None,
            trailing_icon: None,
            variant: NorelButtonVariant::default(),
            size: NorelButtonSize::default(),
            button_style: None,
            disabled: false,
            selected: false,
            tab_stop: None,
            aria_label: None,
            scope: None,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets the visible text label.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self.stable_candidates = None;
        self
    }

    /// Sets a dynamic text label wrapped in [`NorelStableSlot`] so width never jitters across states.
    #[must_use]
    pub fn stable_label(
        mut self,
        label: impl Into<SharedString>,
        candidates: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.label = Some(label.into());
        self.stable_candidates = Some(candidates.into_iter().map(Into::into).collect());
        self
    }

    /// Sets an optional leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets an optional trailing icon.
    #[must_use]
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Sets the semantic [`NorelButtonVariant`].
    #[must_use]
    pub fn variant(mut self, variant: NorelButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Shorthand for `.variant(NorelButtonVariant::Primary)`.
    #[must_use]
    pub fn primary(self) -> Self {
        self.variant(NorelButtonVariant::Primary)
    }

    /// Shorthand for `.variant(NorelButtonVariant::Secondary)`.
    #[must_use]
    pub fn secondary(self) -> Self {
        self.variant(NorelButtonVariant::Secondary)
    }

    /// Shorthand for `.variant(NorelButtonVariant::Outline)`.
    #[must_use]
    pub fn outline(self) -> Self {
        self.variant(NorelButtonVariant::Outline)
    }

    /// Shorthand for `.variant(NorelButtonVariant::Ghost)`.
    #[must_use]
    pub fn ghost(self) -> Self {
        self.variant(NorelButtonVariant::Ghost)
    }

    /// Shorthand for `.variant(NorelButtonVariant::Danger)`.
    #[must_use]
    pub fn danger(self) -> Self {
        self.variant(NorelButtonVariant::Danger)
    }

    /// Shorthand for `.variant(NorelButtonVariant::Success)`.
    #[must_use]
    pub fn success(self) -> Self {
        self.variant(NorelButtonVariant::Success)
    }

    /// Shorthand for `.variant(NorelButtonVariant::Warning)`.
    #[must_use]
    pub fn warning(self) -> Self {
        self.variant(NorelButtonVariant::Warning)
    }

    /// Sets the [`NorelButtonSize`].
    #[must_use]
    pub fn size(mut self, size: NorelButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Shorthand for `.size(NorelButtonSize::XSmall)`.
    #[must_use]
    pub fn xsmall(self) -> Self {
        self.size(NorelButtonSize::XSmall)
    }

    /// Shorthand for `.size(NorelButtonSize::Small)`.
    #[must_use]
    pub fn small(self) -> Self {
        self.size(NorelButtonSize::Small)
    }

    /// Shorthand for `.size(NorelButtonSize::Medium)`.
    #[must_use]
    pub fn medium(self) -> Self {
        self.size(NorelButtonSize::Medium)
    }

    /// Shorthand for `.size(NorelButtonSize::Large)`.
    #[must_use]
    pub fn large(self) -> Self {
        self.size(NorelButtonSize::Large)
    }

    /// Instance-level override for [`ButtonStyle`] (defaults to `preset.style.button_style`).
    #[must_use]
    pub fn button_style(mut self, style: ButtonStyle) -> Self {
        self.button_style = Some(style);
        self
    }

    /// Disables pointer and keyboard activation.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks this button as selected/toggled-on (e.g., segmented controls or active view toggles).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Overrides whether this button participates in `Tab` focus order (defaults to `!disabled`).
    #[must_use]
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = Some(tab_stop);
        self
    }

    /// Sets an explicit accessible name (`aria-label`), overriding the label / id fallback.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Applies an explicit local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Registers an activation callback (fired by mouse click or focused `Enter`/`Space`).
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for NorelButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Selectable for NorelButton {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Disableable for NorelButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for NorelButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let glass_bg = scoped_surface_bg(&preset, self.scope.as_ref(), SurfaceLevel::High, cx);
        let translucent = glass_bg.a < 255;
        let scope = self.scope;

        let resolved_style = self.button_style.unwrap_or(preset.style.button_style);
        let signature = resolve_button_signature(resolved_style, scope.as_ref());
        let radius = resolve_button_radius(resolved_style, &preset.style, scope.as_ref());
        let metrics = resolve_button_size(self.size, resolved_style, &preset, scope.as_ref());
        let paint = resolve_button_paint(
            resolved_style,
            self.variant,
            self.selected,
            &preset,
            control_scope(scope).as_ref(),
            glass_bg,
            translucent,
        );

        let tab_stop = !self.disabled && self.tab_stop.unwrap_or(true);
        let focus_handle =
            use_keyed_focus_handle((self.id.clone(), "btn-focus"), tab_stop, window, cx);
        let is_focused = focus_handle.is_focused(window);
        let focus_ring = if !self.disabled {
            focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Outset)
        } else {
            Vec::new()
        };
        let a11y = A11yProps {
            role: Some(Role::Button),
            label: Some(
                self.aria_label
                    .or_else(|| self.label.clone())
                    .unwrap_or_else(|| element_id_fallback_label(&self.id)),
            ),
            selected: self.selected.then_some(true),
            ..A11yProps::default()
        };
        let icon_only = self.label.is_none()
            && self.children.is_empty()
            && (self.icon.is_some() || self.trailing_icon.is_some());
        let active_press = (!self.disabled)
            .then(|| build_active_press_style(&paint))
            .flatten();

        let mut layer = NorelFeedbackLayer::new(self.id)
            .signature(signature)
            .ripple_color(paint.feedback_tint)
            .spotlight_color(paint.spotlight_tint)
            .press_feedback(!self.disabled)
            .corner_radius(px(radius))
            .suppress_mouse_focus(true)
            .focus_ring(focus_ring)
            .a11y(a11y)
            .a11y_disabled(self.disabled)
            .when_some(active_press, |this, active| this.active_style(active))
            .when_some(scope, |this, sc| this.scope(sc))
            .when(!self.disabled || is_focused, |this| {
                this.track_focus_handle(focus_handle, tab_stop)
            })
            .when_some(
                (!self.disabled).then_some(self.on_click).flatten(),
                |this, cb| this.on_click(move |ev, win, cx| cb(ev, win, cx)),
            )
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .gap(px(metrics.gap))
            .h(px(metrics.height))
            .when(icon_only, |this| this.min_w(px(metrics.height)).px(px(0.0)))
            .when(!icon_only, |this| this.px(px(metrics.pad_x)))
            .bg(paint.bg)
            .text_color(paint.fg)
            .text_size(px(metrics.font_px))
            .font_weight(paint.font_weight)
            .when_some(paint.border, |this, b| {
                this.border(px(paint.border_width_px)).border_color(b)
            })
            .when(!paint.shadows.is_empty(), |this| this.shadow(paint.shadows))
            .when(self.disabled, |this| {
                this.cursor_not_allowed().opacity(0.48)
            });

        let icon_fg = self.style.text.color.unwrap_or(paint.fg);
        layer.style().refine(&self.style);
        let layer = attach_button_contents(
            layer,
            self.icon,
            self.label,
            self.stable_candidates,
            self.children,
            self.trailing_icon,
            metrics.icon_px,
            icon_fg,
        );
        attach_button_overlays(layer, radius, paint.specular_rim, paint.bottom_rule)
    }
}

#[allow(clippy::too_many_arguments)]
fn attach_button_contents(
    layer: NorelFeedbackLayer,
    icon: Option<IconName>,
    label: Option<SharedString>,
    candidates: Option<Vec<SharedString>>,
    children: Vec<AnyElement>,
    trailing_icon: Option<IconName>,
    icon_px: f32,
    fg: gpui_kit::Hsla,
) -> NorelFeedbackLayer {
    layer
        .when_some(icon, |this, ic| {
            this.child(Icon::new(ic).size(px(icon_px)).text_color(fg))
        })
        .when_some(label, |this, text| {
            this.child(render_button_label(text, candidates))
        })
        .children(children)
        .when_some(trailing_icon, |this, ic| {
            this.child(Icon::new(ic).size(px(icon_px)).text_color(fg))
        })
}

fn render_button_label(text: SharedString, candidates: Option<Vec<SharedString>>) -> AnyElement {
    if let Some(cands) = candidates
        && !cands.is_empty()
    {
        NorelStableSlot::label(text, cands).into_any_element()
    } else {
        div().whitespace_nowrap().child(text).into_any_element()
    }
}
