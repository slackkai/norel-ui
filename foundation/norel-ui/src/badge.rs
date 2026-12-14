//! Six-language status badges ([`NorelBadge`]) and interactive selectable/removable chips
//! ([`NorelChip`]) powered by [`crate::feedback::NorelFeedbackLayer`] with `cx.stop_propagation()` isolation.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    App, ClickEvent, Div, ElementId, IntoElement, ParentElement as _, Refineable as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::NorelScope;

use crate::badge_style::{BadgePaint, badge_rim_overlay, resolve_badge_paint};
#[cfg(test)]
use crate::feedback::NorelFeedbackLayer;
use crate::scope::{control_scope, with_scoped_preset};

#[path = "badge_chip.rs"]
mod chip;

#[cfg(test)]
use chip::{
    chip_a11y_label, chip_remove_a11y_label, has_explicit_corner_radii, is_chip_remove_key,
    resolve_chip_interaction,
};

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

/// Interactive selectable/filterable and/or removable chip built over
/// [`crate::feedback::NorelFeedbackLayer`].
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

pub(crate) fn render_truncating_label(label: SharedString) -> Div {
    div().min_w(px(0.0)).max_w_full().truncate().child(label)
}

impl NorelBadge {
    fn resolve_paint(&self, cx: &App) -> BadgePaint {
        let scope = self.scope;
        with_scoped_preset(scope.as_ref(), cx, |resolved| {
            resolve_badge_paint(
                self.variant,
                false,
                false,
                &resolved.preset().style,
                control_scope(scope).as_ref(),
            )
        })
    }

    pub(crate) fn build_element(self, paint: BadgePaint) -> Div {
        let (h, px_pad, font_px, icon_px, dot_px) = match self.size {
            NorelBadgeSize::Small => (18.0, 6.0, 10.5, 11.0, 5.0),
            NorelBadgeSize::Medium => (22.0, 8.0, 11.5, 12.0, 6.0),
        };
        let content_fg = self.style.text.color.unwrap_or(paint.fg);

        let mut badge = div()
            .when(paint.top_rim.is_some(), |d| d.relative())
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .min_w(px(0.0))
            .max_w_full()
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
                        .bg(paint.dot_color()),
                )
            })
            .when_some(self.icon, |d, ic| {
                d.child(
                    Icon::new(ic)
                        .flex_shrink_0()
                        .size(px(icon_px))
                        .text_color(content_fg),
                )
            })
            .child(render_truncating_label(self.label))
            .when_some(paint.top_rim, |d, rim| {
                d.child(badge_rim_overlay(paint.radius, rim))
            });

        badge.style().refine(&self.style);
        badge
    }
}

impl RenderOnce for NorelBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let paint = self.resolve_paint(cx);
        self.build_element(paint)
    }
}

#[cfg(test)]
#[path = "badge_tests.rs"]
mod tests;
