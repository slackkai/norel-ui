//! Six-language adaptive horizontal bars: [`NorelToolbar`] and [`NorelStatusBar`],
//! both implementing `Default`, `ParentElement`, and `Styled`, with `.flex_wrap()` narrow-window safety.

use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Refineable as _, RenderOnce, StyleRefinement,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::NorelScope;

use crate::bars_style::{ToolbarBorder, resolve_status_bar_visual, resolve_toolbar_visual};
use crate::theme_bridge::{active_backdrop_status, active_design_preset, rgba_to_hsla};

/// Wrapping horizontal action toolbar with leading, center, trailing, and child slots.
#[derive(IntoElement)]
pub struct NorelToolbar {
    leading: Vec<AnyElement>,
    center: Vec<AnyElement>,
    trailing: Vec<AnyElement>,
    children: Vec<AnyElement>,
    bordered: bool,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl Default for NorelToolbar {
    fn default() -> Self {
        Self::new()
    }
}

impl NorelToolbar {
    /// Creates an empty bordered toolbar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            leading: Vec::new(),
            center: Vec::new(),
            trailing: Vec::new(),
            children: Vec::new(),
            bordered: true,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Appends an element to the leading (left) slot.
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading.push(element.into_any_element());
        self
    }

    /// Appends an element to the center slot.
    #[must_use]
    pub fn center(mut self, element: impl IntoElement) -> Self {
        self.center.push(element.into_any_element());
        self
    }

    /// Appends an element to the trailing (right) slot.
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }

    /// Toggles the toolbar border/rule chrome (default `true`).
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl ParentElement for NorelToolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelToolbar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelToolbar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();
        let visual = resolve_toolbar_visual(style, self.bordered, scope, backdrop);
        let has_overlay = visual.top_overlay.is_some() || visual.bottom_lip.is_some();
        let inner_r = (visual.radius_px - 1.0).max(0.0);

        let mut bar = div()
            .when(has_overlay, |this| this.relative())
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .w_full()
            .min_w(px(0.0))
            .min_h(px(style.spacing.control_height + 10.0))
            .px(px(10.0))
            .py(px(6.0))
            .gap(px(8.0))
            .rounded(px(visual.radius_px))
            .bg(visual.bg)
            .text_color(rgba_to_hsla(style.colors.on_surface))
            .when(!visual.shadows.is_empty(), |this| {
                this.shadow(visual.shadows)
            });

        bar = match visual.border {
            ToolbarBorder::None => bar,
            ToolbarBorder::All1 => bar.border_1().border_color(visual.border_color),
            ToolbarBorder::All2 => bar.border_2().border_color(visual.border_color),
            ToolbarBorder::Bottom1 => bar.border_b_1().border_color(visual.border_color),
        };
        bar.style().refine(&self.style);

        let mut leading = self.leading;
        leading.extend(self.children);
        bar.when(!leading.is_empty(), |this| {
            this.child(render_bar_cluster(leading, 6.0, false, false))
        })
        .when(!self.center.is_empty(), |this| {
            this.child(render_bar_cluster(self.center, 6.0, true, false))
        })
        .when(!self.trailing.is_empty(), |this| {
            this.child(render_bar_cluster(self.trailing, 6.0, false, true))
        })
        .when_some(visual.top_overlay, |this, color| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(inner_r))
                    .border_t_1()
                    .border_color(color),
            )
        })
        .when_some(visual.bottom_lip, |this, color| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(inner_r))
                    .border_b_2()
                    .border_color(color),
            )
        })
    }
}

fn render_bar_cluster(
    items: Vec<AnyElement>,
    gap_px: f32,
    center: bool,
    end: bool,
) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .when(center, |this| this.justify_center())
        .when(end, |this| this.justify_end())
        .gap(px(gap_px))
        .min_w(px(0.0))
        .children(items)
}

/// Compact bottom status strip (`26–30px` tall) adapting top rule and surface tier across all 6 styles.
#[derive(IntoElement)]
pub struct NorelStatusBar {
    leading: Vec<AnyElement>,
    trailing: Vec<AnyElement>,
    children: Vec<AnyElement>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl Default for NorelStatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl NorelStatusBar {
    /// Creates an empty compact status bar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            leading: Vec::new(),
            trailing: Vec::new(),
            children: Vec::new(),
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Appends a status item to the leading (left) cluster.
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading.push(element.into_any_element());
        self
    }

    /// Appends a status item to the trailing (right) cluster.
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl ParentElement for NorelStatusBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelStatusBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelStatusBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();
        let visual = resolve_status_bar_visual(style, scope, backdrop);

        let mut bar = div()
            .when(visual.top_sheen.is_some(), |this| this.relative())
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .w_full()
            .min_w(px(0.0))
            .min_h(px(visual.min_h_px))
            .px(px(10.0))
            .py(px(3.0))
            .gap(px(8.0))
            .bg(visual.bg)
            .text_size(px(style.typography.caption_px))
            .text_color(rgba_to_hsla(style.colors.on_surface_muted))
            .when(visual.top_border_px > 1.5, |this| {
                this.border_t_2().border_color(visual.border_color)
            })
            .when(
                visual.top_border_px > 0.0 && visual.top_border_px <= 1.5,
                |this| this.border_t_1().border_color(visual.border_color),
            );
        bar.style().refine(&self.style);

        let mut leading = self.leading;
        leading.extend(self.children);
        bar.when(!leading.is_empty(), |this| {
            this.child(render_bar_cluster(leading, 8.0, false, false))
        })
        .when(!self.trailing.is_empty(), |this| {
            this.child(render_bar_cluster(self.trailing, 8.0, false, true))
        })
        .when_some(visual.top_sheen, |this, color| {
            this.child(div().absolute().inset_0().border_t_1().border_color(color))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_defaults_and_builders_preserve_slots() {
        let tb = NorelToolbar::default()
            .leading(div())
            .center(div())
            .trailing(div())
            .bordered(false);
        assert!(!tb.bordered);
        assert_eq!(tb.leading.len(), 1);
        assert_eq!(tb.center.len(), 1);
        assert_eq!(tb.trailing.len(), 1);

        let sb = NorelStatusBar::default().leading(div()).trailing(div());
        assert_eq!(sb.leading.len(), 1);
        assert_eq!(sb.trailing.len(), 1);
    }
}
