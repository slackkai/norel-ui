//! Six-paradigm adaptive action button ([`NorelButton`]) driven by [`ButtonStyle`] and backed
//! by [`NorelFeedbackLayer`] for signature-matched tactile feedback and keyboard accessibility.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Hsla, IntoElement, ParentElement, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::spec::{ButtonStyle, NorelScope, SurfaceLevel};

use crate::button_style::{
    ButtonPaintTokens, resolve_button_paint, resolve_button_radius, resolve_button_signature,
    resolve_button_size,
};
use crate::feedback::NorelFeedbackLayer;
use crate::scope::{control_scope, resolve_scoped_preset, scoped_surface_bg};
use crate::stable_slot::NorelStableSlot;
use crate::theme_bridge::color_with_alpha;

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
        let radius = resolve_button_radius(resolved_style, scope.as_ref());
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

        let focus_handle = window
            .use_keyed_state((self.id.clone(), "btn-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let is_focused = focus_handle.is_focused(window);
        let show_focus = is_focused && !self.disabled && preset.style.show_focus_ring;
        let focus_ring = resolve_focus_ring(show_focus, scope, &preset);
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
            .when_some(active_press, |this, active| this.active_style(active))
            .when_some(scope, |this, sc| this.scope(sc))
            .when(!self.disabled || is_focused, |this| {
                this.track_focus_handle(focus_handle, !self.disabled)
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

        layer.style().refine(&self.style);

        let layer = layer
            .when_some(self.icon, |this, ic| {
                this.child(Icon::new(ic).size(px(metrics.icon_px)).text_color(paint.fg))
            })
            .when_some(self.label, |this, text| {
                this.child(render_button_label(text, self.stable_candidates))
            })
            .children(self.children)
            .when_some(self.trailing_icon, |this, ic| {
                this.child(Icon::new(ic).size(px(metrics.icon_px)).text_color(paint.fg))
            });
        attach_button_overlays(
            layer,
            radius,
            paint.specular_rim,
            paint.bottom_rule,
            focus_ring,
        )
    }
}

fn attach_button_overlays(
    layer: NorelFeedbackLayer,
    radius: f32,
    specular_rim: Option<Hsla>,
    bottom_rule: Option<Hsla>,
    focus_ring: Option<(f32, Hsla)>,
) -> NorelFeedbackLayer {
    layer
        .when_some(specular_rim, |this, rim| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius))
                    .border_t_1()
                    .border_color(rim),
            )
        })
        .when_some(bottom_rule, |this, rule| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(2.0))
                    .bg(rule),
            )
        })
        .when_some(focus_ring, |this, (width, color)| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius))
                    .border(px(width))
                    .border_color(color),
            )
        })
}

fn resolve_focus_ring(
    show_focus: bool,
    scope: Option<NorelScope>,
    preset: &norel_design::preset::DesignPreset,
) -> Option<(f32, Hsla)> {
    show_focus.then(|| {
        let accent = scope
            .and_then(|s| s.accent_override)
            .unwrap_or(preset.style.colors.primary);
        (
            preset.feedback.focus_ring_width_px.max(1.5),
            color_with_alpha(accent, 0.65),
        )
    })
}

fn build_active_press_style(paint: &ButtonPaintTokens) -> Option<StyleRefinement> {
    let (dx, dy) = paint.active_press_offset?;
    let mut s = StyleRefinement::default();
    if dx.abs() > 0.01 {
        s = s.left(px(dx));
    }
    if dy.abs() > 0.01 {
        s = s.top(px(dy));
    }
    if let Some(sh) = &paint.active_shadows {
        s = s.shadow(sh.clone());
    }
    Some(s)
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
