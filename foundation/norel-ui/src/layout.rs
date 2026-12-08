//! Structural layout primitives: [`NorelInsetFrame`] (translucent-safe rounded scroll framing
//! with zero `FastRoundedClip`) and [`NorelSplitLayout`] (responsive 2-pane resizable split
//! with automatic narrow-viewport collapse for `720x520` zero-clipping safety).

use gpui_kit::component::{h_resizable, resizable_panel, v_resizable};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, Entity, IntoElement, ParentElement, Pixels, Refineable as _,
    RenderOnce, StyleRefinement, Styled, Window, canvas, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

use crate::patterns::NARROW_PATTERN_BREAKPOINT_PX;
use crate::surface::NorelSurface;
use crate::theme_bridge::{active_backdrop_status, active_design_preset, color_with_alpha};

const MIN_STRUCTURAL_INSET_PX: f32 = 6.0;
const CARD_RADIUS_INSET_RATIO: f32 = 0.45;
const DEFAULT_PRIMARY_MIN_PX: f32 = 160.0;
const DEFAULT_SECONDARY_MIN_PX: f32 = 180.0;

/// Structural Inset Framing container over [`NorelSurface`] for rounded scrollable lists and tables.
///
/// Uses vertical structural padding instead of combining `.rounded(...)` with `.overflow_hidden()`
/// or opaque corner overlays, achieving zero `FastRoundedClip` overhead and 100% compatibility
/// with translucent Mica/Acrylic/Vibrancy backdrops.
#[derive(IntoElement)]
pub struct NorelInsetFrame {
    level: SurfaceLevel,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    inset_y: Option<f32>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NorelInsetFrame {
    /// Creates a rounded structural inset container at `level` on the 5-level surface ladder.
    #[must_use]
    pub fn new(level: SurfaceLevel) -> Self {
        Self {
            level,
            header: None,
            footer: None,
            inset_y: None,
            scope: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Attaches a fixed non-scrolling header separated from the body by a solid hairline rule.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Attaches a fixed non-scrolling footer separated from the body by a solid hairline rule.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Overrides the vertical structural inset protecting rounded corners
    /// (defaults to `max(6.0, radius.card * 0.45)`).
    #[must_use]
    pub fn inset_y(mut self, inset_px: f32) -> Self {
        self.inset_y = Some(inset_px.max(0.0));
        self
    }

    /// Applies an optional local [`NorelScope`] override to the underlying [`NorelSurface`].
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl ParentElement for NorelInsetFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelInsetFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Computes the vertical structural inset protecting rounded corners on [`NorelInsetFrame`].
#[must_use]
pub(crate) fn compute_inset_y(card_radius: f32, explicit_inset: Option<f32>) -> f32 {
    match explicit_inset {
        Some(custom) if custom.is_finite() => custom.max(0.0),
        _ => (card_radius.max(0.0) * CARD_RADIUS_INSET_RATIO).max(MIN_STRUCTURAL_INSET_PX),
    }
}

impl RenderOnce for NorelInsetFrame {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let card_radius = self
            .scope
            .and_then(|s| s.radius_override)
            .unwrap_or(style.radius.card);
        let inset = compute_inset_y(card_radius, self.inset_y);
        let border_alpha = if active_backdrop_status(cx).0.is_translucent() {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        let divider_color = color_with_alpha(style.colors.outline_variant, border_alpha);

        let has_header = self.header.is_some();
        let has_footer = self.footer.is_some();
        let body_pt = if self.inset_y.is_some() || !has_header {
            inset
        } else {
            4.0
        };
        let body_pb = if self.inset_y.is_some() || !has_footer {
            inset
        } else {
            4.0
        };

        let mut surface = NorelSurface::new(self.level)
            .card()
            .flex()
            .flex_col()
            .w_full()
            .min_w(px(0.0))
            .min_h(px(0.0));
        if let Some(scope) = self.scope {
            surface = surface.scope(scope);
        }
        surface.style().refine(&self.style);

        surface
            .when_some(self.header, |this, header| {
                this.child(div().flex_shrink_0().w_full().min_w(px(0.0)).child(header))
                    .child(div().flex_shrink_0().w_full().h(px(1.0)).bg(divider_color))
            })
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .w_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .pt(px(body_pt))
                    .pb(px(body_pb))
                    .children(self.children),
            )
            .when_some(self.footer, |this, footer| {
                this.child(div().flex_shrink_0().w_full().h(px(1.0)).bg(divider_color))
                    .child(div().flex_shrink_0().w_full().min_w(px(0.0)).child(footer))
            })
    }
}

/// Responsive 2-pane split layout wrapping upstream `h_resizable` / `v_resizable` with automatic
/// narrow-viewport collapse (`720x520` zero-clipping guarantee).
#[derive(IntoElement)]
pub struct NorelSplitLayout {
    id: ElementId,
    axis: Axis,
    primary: AnyElement,
    secondary: AnyElement,
    primary_size: Option<Pixels>,
    primary_min: Pixels,
    secondary_min: Pixels,
    collapse_below: f32,
    stack_when_narrow: bool,
    style: StyleRefinement,
}

impl NorelSplitLayout {
    /// Creates a horizontal (left / right) resizable 2-pane split keyed by `id`.
    #[must_use]
    pub fn horizontal(
        id: impl Into<ElementId>,
        primary: impl IntoElement,
        secondary: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Horizontal,
            primary: primary.into_any_element(),
            secondary: secondary.into_any_element(),
            primary_size: None,
            primary_min: px(DEFAULT_PRIMARY_MIN_PX),
            secondary_min: px(DEFAULT_SECONDARY_MIN_PX),
            collapse_below: NARROW_PATTERN_BREAKPOINT_PX,
            stack_when_narrow: true,
            style: StyleRefinement::default(),
        }
    }

    /// Creates a vertical (top / bottom) resizable 2-pane split keyed by `id`.
    #[must_use]
    pub fn vertical(
        id: impl Into<ElementId>,
        primary: impl IntoElement,
        secondary: impl IntoElement,
    ) -> Self {
        Self {
            axis: Axis::Vertical,
            primary_min: px(100.0),
            secondary_min: px(100.0),
            ..Self::horizontal(id, primary, secondary)
        }
    }

    /// Sets the initial size of the primary pane along the split axis.
    #[must_use]
    pub fn primary_size(mut self, size: Pixels) -> Self {
        self.primary_size = Some(size);
        self
    }

    /// Sets the minimum size of the primary pane along the split axis.
    #[must_use]
    pub fn primary_min(mut self, min: Pixels) -> Self {
        self.primary_min = min.max(px(0.0));
        self
    }

    /// Sets the minimum size of the secondary pane along the split axis.
    #[must_use]
    pub fn secondary_min(mut self, min: Pixels) -> Self {
        self.secondary_min = min.max(px(0.0));
        self
    }

    /// Sets the width below which a horizontal split collapses or stacks
    /// (default [`NARROW_PATTERN_BREAKPOINT_PX`]).
    #[must_use]
    pub fn collapse_below(mut self, width_px: f32) -> Self {
        self.collapse_below = width_px.max(0.0);
        self
    }

    /// Controls narrow behavior: `true` stacks `primary` above `secondary`;
    /// `false` hides `secondary` (default `true`).
    #[must_use]
    pub fn stack_when_narrow(mut self, stack: bool) -> Self {
        self.stack_when_narrow = stack;
        self
    }
}

impl Styled for NorelSplitLayout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Pure collapse classifier: only horizontal splits collapse when available width drops
/// strictly below `collapse_below_px`.
#[must_use]
pub(crate) fn should_collapse_split(
    axis: Axis,
    available_width_px: f32,
    collapse_below_px: f32,
) -> bool {
    axis == Axis::Horizontal && available_width_px < collapse_below_px
}

impl RenderOnce for NorelSplitLayout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let spacing_sm = preset.style.spacing.sm;
        let width_state =
            window.use_keyed_state((self.id.clone(), "split-width"), cx, |_, _| None::<f32>);
        let measured = *width_state.read(cx);
        let viewport_w = f32::from(window.viewport_size().width);
        let effective_w = measured.unwrap_or(viewport_w);
        let collapsed = should_collapse_split(self.axis, effective_w, self.collapse_below);

        let probe = (self.axis == Axis::Horizontal)
            .then(|| build_split_width_probe(width_state.clone(), collapsed, self.collapse_below));

        if collapsed {
            let mut container = div()
                .relative()
                .w_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .flex()
                .flex_col()
                .when(self.stack_when_narrow, |this| this.gap(px(spacing_sm)));
            container.style().refine(&self.style);

            return container
                .child(
                    div()
                        .w_full()
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(0.0))
                        .child(self.primary),
                )
                .when(self.stack_when_narrow, |this| {
                    this.child(
                        div()
                            .w_full()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .child(self.secondary),
                    )
                })
                .when_some(probe, |this, el| this.child(el));
        }

        let mut primary_panel = resizable_panel()
            .size_range(self.primary_min..Pixels::MAX)
            .child(
                div()
                    .size_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .child(self.primary),
            );
        if let Some(size) = self.primary_size {
            primary_panel = primary_panel.size(size.max(self.primary_min));
        }
        let secondary_panel = resizable_panel()
            .size_range(self.secondary_min..Pixels::MAX)
            .child(
                div()
                    .size_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .child(self.secondary),
            );

        let group = match self.axis {
            Axis::Horizontal => h_resizable(self.id),
            Axis::Vertical => v_resizable(self.id),
        }
        .child(primary_panel)
        .child(secondary_panel);

        let mut container = div().relative().size_full().min_w(px(0.0)).min_h(px(0.0));
        container.style().refine(&self.style);
        container
            .child(group)
            .when_some(probe, |this, el| this.child(el))
    }
}

/// Passive zero-height width observer that triggers at most one deferred refresh when
/// the split container crosses `collapse_below_px`.
fn build_split_width_probe(
    width_state: Entity<Option<f32>>,
    was_collapsed: bool,
    collapse_below_px: f32,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let width = f32::from(bounds.size.width).max(0.0);
            if width <= 1.0 {
                return;
            }
            let now_collapsed = should_collapse_split(Axis::Horizontal, width, collapse_below_px);
            if now_collapsed != was_collapsed {
                let state = width_state.clone();
                window.defer(cx, move |window, cx| {
                    state.update(cx, |slot, _| *slot = Some(width));
                    window.refresh();
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .right_0()
    .h(px(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inset_y_scales_with_card_radius_and_honors_explicit_override() {
        assert!((compute_inset_y(8.0, None) - 6.0).abs() < 1e-4);
        assert!((compute_inset_y(14.0, None) - 6.3).abs() < 1e-4);
        assert!((compute_inset_y(20.0, None) - 9.0).abs() < 1e-4);
        assert!((compute_inset_y(20.0, Some(12.0)) - 12.0).abs() < 1e-4);
        assert!((compute_inset_y(20.0, Some(-4.0)) - 0.0).abs() < 1e-4);
        assert!((compute_inset_y(20.0, Some(f32::NAN)) - 9.0).abs() < 1e-4);
    }

    #[test]
    fn split_collapse_rule_applies_only_to_narrow_horizontal_layouts() {
        assert!(should_collapse_split(
            Axis::Horizontal,
            640.0,
            NARROW_PATTERN_BREAKPOINT_PX
        ));
        assert!(!should_collapse_split(
            Axis::Horizontal,
            680.0,
            NARROW_PATTERN_BREAKPOINT_PX
        ));
        assert!(!should_collapse_split(
            Axis::Vertical,
            400.0,
            NARROW_PATTERN_BREAKPOINT_PX
        ));
    }

    #[test]
    fn split_layout_builders_preserve_configuration() {
        let split = NorelSplitLayout::horizontal("demo-split", div(), div())
            .primary_size(px(260.0))
            .primary_min(px(140.0))
            .secondary_min(px(200.0))
            .collapse_below(740.0)
            .stack_when_narrow(false);
        assert_eq!(split.axis, Axis::Horizontal);
        assert_eq!(split.primary_size, Some(px(260.0)));
        assert_eq!(split.primary_min, px(140.0));
        assert_eq!(split.secondary_min, px(200.0));
        assert!((split.collapse_below - 740.0).abs() < 1e-4);
        assert!(!split.stack_when_narrow);

        let vert = NorelSplitLayout::vertical("demo-vert", div(), div());
        assert_eq!(vert.axis, Axis::Vertical);
        assert!(vert.stack_when_narrow);
    }
}
