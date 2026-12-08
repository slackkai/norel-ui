//! Six-language status badges ([`NorelBadge`]) and interactive selectable/removable chips
//! ([`NorelChip`]) powered by [`NorelFeedbackLayer`] with `cx.stop_propagation()` isolation.

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AccessibleAction, App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Toggled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::NorelScope;

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, focus_ring_box_shadows, use_keyed_focus_handle,
};
use crate::badge_style::{badge_rim_overlay, render_chip_remove_button, resolve_badge_paint};
use crate::feedback::NorelFeedbackLayer;
use crate::scope::{control_scope, resolve_scoped_preset};

pub(crate) type ChipClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Semantic color and contrast variant for [`NorelBadge`] and [`NorelChip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelBadgeVariant {
    /// Quiet neutral surface pill/tag.
    #[default]
    Neutral,
    /// Accent primary container emphasis.
    Primary,
    /// Positive / healthy status.
    Success,
    /// Cautionary status.
    Warning,
    /// Error / destructive status.
    Danger,
    /// Transparent fill with crisp `outline` border.
    Outline,
}

impl NorelBadgeVariant {
    /// All six badge variants in canonical order.
    pub const ALL: [Self; 6] = [
        Self::Neutral,
        Self::Primary,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Outline,
    ];

    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::Primary => "Primary",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Danger => "Danger",
            Self::Outline => "Outline",
        }
    }
}

/// Compactness scale for [`NorelBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelBadgeSize {
    /// Compact metadata badge (`18px` height).
    Small,
    /// Standard badge (`22px` height).
    #[default]
    Medium,
}

/// Non-interactive status pill/tag morphing across all six `CardStyle` paradigms.
#[derive(IntoElement)]
pub struct NorelBadge {
    label: SharedString,
    variant: NorelBadgeVariant,
    size: NorelBadgeSize,
    dot: bool,
    icon: Option<IconName>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

macro_rules! badge_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
}

macro_rules! badge_variants {
    ($($(#[$m:meta])* $f:ident => $v:ident;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(self) -> Self { self.variant(NorelBadgeVariant::$v) })*
    };
}

impl NorelBadge {
    /// Creates a new neutral medium badge with `label`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: NorelBadgeVariant::default(),
            size: NorelBadgeSize::default(),
            dot: false,
            icon: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    badge_setters! {
        /// Sets the semantic [`NorelBadgeVariant`].
        variant(v: NorelBadgeVariant) => variant = v;
        /// Sets the [`NorelBadgeSize`].
        size(v: NorelBadgeSize) => size = v;
        /// Enables or hides a leading semantic status dot / LED indicator.
        dot(v: bool) => dot = v;
        /// Sets an optional leading icon.
        icon(v: IconName) => icon = Some(v);
        /// Applies an explicit local [`NorelScope`] override.
        scope(v: NorelScope) => scope = Some(v);
    }

    badge_variants! {
        /// Shorthand for `.variant(NorelBadgeVariant::Neutral)`.
        neutral => Neutral;
        /// Shorthand for `.variant(NorelBadgeVariant::Primary)`.
        primary => Primary;
        /// Shorthand for `.variant(NorelBadgeVariant::Success)`.
        success => Success;
        /// Shorthand for `.variant(NorelBadgeVariant::Warning)`.
        warning => Warning;
        /// Shorthand for `.variant(NorelBadgeVariant::Danger)`.
        danger => Danger;
        /// Shorthand for `.variant(NorelBadgeVariant::Outline)`.
        outline => Outline;
    }

    /// Shorthand for `.size(NorelBadgeSize::Small)`.
    #[must_use]
    pub fn small(self) -> Self {
        self.size(NorelBadgeSize::Small)
    }
}

impl Styled for NorelBadge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Interactive selectable/filterable and/or removable chip built over [`NorelFeedbackLayer`].
#[derive(IntoElement)]
pub struct NorelChip {
    id: ElementId,
    label: SharedString,
    aria_label: Option<SharedString>,
    icon: Option<IconName>,
    selected: bool,
    disabled: bool,
    variant: NorelBadgeVariant,
    scope: Option<NorelScope>,
    on_click: Option<ChipClickHandler>,
    on_remove: Option<ChipClickHandler>,
    style: StyleRefinement,
}

impl NorelChip {
    /// Creates a new chip keyed by `id` displaying `label`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            aria_label: None,
            icon: None,
            selected: false,
            disabled: false,
            variant: NorelBadgeVariant::Neutral,
            scope: None,
            on_click: None,
            on_remove: None,
            style: StyleRefinement::default(),
        }
    }

    badge_setters! {
        /// Sets an optional leading icon.
        icon(v: IconName) => icon = Some(v);
        /// Marks this chip as toggled/selected.
        selected(v: bool) => selected = v;
        /// Disables chip click and removal interactions.
        disabled(v: bool) => disabled = v;
        /// Sets the semantic [`NorelBadgeVariant`].
        variant(v: NorelBadgeVariant) => variant = v;
        /// Sets an explicit accessible name (`aria-label`), overriding the label fallback.
        aria_label(v: impl Into<SharedString>) => aria_label = Some(v.into());
        /// Applies an explicit local [`NorelScope`] override.
        scope(v: NorelScope) => scope = Some(v);
    }

    /// Registers an activation callback for selecting or toggling this chip.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// Registers a trailing remove (`×`) button callback isolated via `cx.stop_propagation()`.
    #[must_use]
    pub fn on_remove(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(f));
        self
    }
}

impl Styled for NorelChip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let paint = resolve_badge_paint(
            self.variant,
            false,
            false,
            &preset.style,
            control_scope(self.scope).as_ref(),
        );
        let (h, px_pad, font_px, icon_px, dot_px) = match self.size {
            NorelBadgeSize::Small => (18.0, 6.0, 10.5, 11.0, 5.0),
            NorelBadgeSize::Medium => (22.0, 8.0, 11.5, 12.0, 6.0),
        };

        let mut badge = div()
            .when(paint.top_rim.is_some(), |d| d.relative())
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .gap(px(5.0))
            .h(px(h))
            .px(px(px_pad))
            .rounded(px(paint.radius))
            .bg(paint.bg)
            .text_color(paint.fg)
            .text_size(px(font_px))
            .font_weight(paint.weight)
            .when_some(paint.border, |d, (w, c)| d.border(px(w)).border_color(c))
            .when(self.dot, |d| {
                d.child(
                    div()
                        .flex_shrink_0()
                        .w(px(dot_px))
                        .h(px(dot_px))
                        .rounded_full()
                        .bg(paint.dot),
                )
            })
            .when_some(self.icon, |d, ic| {
                d.child(Icon::new(ic).size(px(icon_px)).text_color(paint.fg))
            })
            .child(div().whitespace_nowrap().child(self.label))
            .when_some(paint.top_rim, |d, rim| {
                d.child(badge_rim_overlay(paint.radius, rim))
            });

        badge.style().refine(&self.style);
        badge
    }
}

impl RenderOnce for NorelChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let scope = self.scope;
        let paint = resolve_badge_paint(
            self.variant,
            self.selected,
            true,
            &preset.style,
            control_scope(scope).as_ref(),
        );
        let clickable = !self.disabled && self.on_click.is_some();
        let focusable = !self.disabled && (self.on_click.is_some() || self.on_remove.is_some());
        let focus_handle = use_keyed_focus_handle((self.id.clone(), "chip"), focusable, window, cx);
        let is_focused = focus_handle.is_focused(window);
        let focus_ring = if focusable {
            focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Outset)
        } else {
            Vec::new()
        };
        let toggled = (self.on_click.is_some() || self.selected).then_some(if self.selected {
            Toggled::True
        } else {
            Toggled::False
        });
        let a11y = A11yProps {
            role: Some(Role::Button),
            label: Some(self.aria_label.unwrap_or_else(|| self.label.clone())),
            toggled,
            ..A11yProps::default()
        };
        let remove_id = ElementId::from((self.id.clone(), "chip-remove"));
        let key_remove = (!self.disabled).then(|| self.on_remove.clone()).flatten();

        let mut layer = NorelFeedbackLayer::new(self.id)
            .corner_radius(px(paint.radius))
            .ripple_color(paint.fg)
            .press_feedback(clickable)
            .suppress_mouse_focus(true)
            .focus_ring(focus_ring)
            .a11y(a11y)
            .a11y_disabled(self.disabled)
            .when(focusable || is_focused, |t| {
                t.track_focus_handle(focus_handle, focusable)
            })
            .when_some(scope, |this, sc| this.scope(sc))
            .when_some(key_remove, |this, cb| {
                this.on_key_down(move |ev, win, cx| {
                    if !ev.keystroke.modifiers.modified()
                        && matches!(ev.keystroke.key.as_str(), "backspace" | "delete")
                    {
                        cb(&ClickEvent::default(), win, cx);
                        cx.stop_propagation();
                    }
                })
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
            .gap(px(5.0))
            .h(px(26.0))
            .pl(px(10.0))
            .pr(px(if self.on_remove.is_some() { 5.0 } else { 10.0 }))
            .rounded(px(paint.radius))
            .bg(paint.bg)
            .text_color(paint.fg)
            .text_size(px(12.0))
            .font_weight(paint.weight)
            .when_some(paint.border, |d, (w, c)| d.border(px(w)).border_color(c))
            .when(!paint.shadows.is_empty(), |d| d.shadow(paint.shadows))
            .when(self.disabled, |d| d.cursor_not_allowed().opacity(0.48));

        layer.style().refine(&self.style);
        let remove_label = self.label.clone();
        layer
            .when_some(self.icon, |d, ic| {
                d.child(Icon::new(ic).size(px(13.0)).text_color(paint.fg))
            })
            .child(div().whitespace_nowrap().child(self.label))
            .when_some(self.on_remove, |d, cb| {
                d.child(render_accessible_chip_remove(
                    remove_id,
                    &remove_label,
                    paint.fg,
                    paint.radius,
                    self.disabled,
                    cb,
                ))
            })
            .when_some(paint.top_rim, |d, rim| {
                d.child(badge_rim_overlay(paint.radius, rim))
            })
    }
}

fn render_accessible_chip_remove(
    id: ElementId,
    label: &SharedString,
    fg: Hsla,
    radius: f32,
    disabled: bool,
    cb: ChipClickHandler,
) -> impl IntoElement {
    let inner = render_chip_remove_button(
        ElementId::from((id.clone(), "btn")),
        fg,
        radius,
        disabled,
        cb.clone(),
    );
    A11yProps {
        role: Some(Role::Button),
        label: Some(SharedString::from(format!("Remove {label}"))),
        ..A11yProps::default()
    }
    .apply(
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .tab_stop(false)
            .when(!disabled, move |d| {
                d.on_a11y_action(AccessibleAction::Click, move |_, win, cx| {
                    cb(&ClickEvent::default(), win, cx);
                })
            })
            .child(inner),
    )
    .a11y_disabled(disabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_variants_and_builders_preserve_contract() {
        assert_eq!(NorelBadgeVariant::ALL.len(), 6);
        for v in NorelBadgeVariant::ALL {
            assert!(!v.label().is_empty());
        }
        let b = NorelBadge::new("Healthy")
            .success()
            .small()
            .dot(true)
            .icon(IconName::CircleCheck);
        assert_eq!(b.variant, NorelBadgeVariant::Success);
        assert_eq!(b.size, NorelBadgeSize::Small);
        assert!(b.dot && b.icon.is_some());

        let chip = NorelChip::new("chip-rust", "Rust")
            .icon(IconName::Check)
            .selected(true)
            .variant(NorelBadgeVariant::Primary)
            .disabled(false);
        assert!(chip.selected && !chip.disabled && chip.icon.is_some());
        assert_eq!(chip.variant, NorelBadgeVariant::Primary);
    }
}
