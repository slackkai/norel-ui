//! Six-language adaptive horizontal bars: [`NorelToolbar`] and [`NorelStatusBar`],
//! both implementing `Default`, `ParentElement`, and `Styled`, with `.flex_wrap()` narrow-window safety.

use gpui_kit::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Refineable as _, RenderOnce,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::pal::BackdropCapability;
use norel_design::preset::DesignPreset;
use norel_design::spec::{Density, NorelScope, StyleSpec};

use crate::bars_style::{
    StatusBarVisual, ToolbarBorder, ToolbarVisual, resolve_status_bar_visual,
    resolve_toolbar_visual,
};
use crate::scope::resolve_scoped_design;
use crate::theme_bridge::{rgba_to_hsla, with_active_design_state};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarJustify {
    Start,
    Center,
    End,
    Between,
}

const fn resolve_bar_justify(
    has_leading: bool,
    has_center: bool,
    has_trailing: bool,
) -> BarJustify {
    match (has_leading, has_center, has_trailing) {
        (false, true, false) => BarJustify::Center,
        (false, false, true) => BarJustify::End,
        (true, false, false) | (false, false, false) => BarJustify::Start,
        _ => BarJustify::Between,
    }
}

fn toolbar_inner_radius(radius_px: f32, border: ToolbarBorder) -> f32 {
    match border {
        ToolbarBorder::All1 => (radius_px - 1.0).max(0.0),
        ToolbarBorder::All2 => (radius_px - 2.0).max(0.0),
        ToolbarBorder::None | ToolbarBorder::Bottom1 => radius_px.max(0.0),
    }
}

fn toolbar_min_height(style: &StyleSpec, scope: NorelScope) -> f32 {
    match scope.density {
        Some(density) if density != style.density => match density {
            Density::Compact => 38.0,
            Density::Standard => 44.0,
            Density::Comfortable => 48.0,
        },
        _ => style.spacing.control_height + 10.0,
    }
}

struct ToolbarRenderTokens {
    visual: ToolbarVisual,
    min_h_px: f32,
    fg: Hsla,
}

fn resolve_toolbar_tokens(
    base: &DesignPreset,
    bordered: bool,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> ToolbarRenderTokens {
    let resolved = resolve_scoped_design(base, backdrop, Some(&scope));
    let style = &resolved.preset().style;
    ToolbarRenderTokens {
        visual: resolve_toolbar_visual(style, bordered, scope, resolved.backdrop()),
        // A local density override changes the density token but not the base spacing scale.
        min_h_px: toolbar_min_height(&base.style, scope),
        fg: rgba_to_hsla(style.colors.on_surface),
    }
}

#[derive(Clone, Copy, Debug)]
struct StatusBarRenderTokens {
    visual: StatusBarVisual,
    caption_px: f32,
    fg: Hsla,
}

fn resolve_status_bar_tokens(
    base: &DesignPreset,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> StatusBarRenderTokens {
    let resolved = resolve_scoped_design(base, backdrop, Some(&scope));
    let style = &resolved.preset().style;
    StatusBarRenderTokens {
        visual: resolve_status_bar_visual(style, scope, resolved.backdrop()),
        caption_px: style.typography.caption_px,
        fg: rgba_to_hsla(style.colors.on_surface_muted),
    }
}

fn apply_bar_justify(bar: gpui_kit::Div, justify: BarJustify) -> gpui_kit::Div {
    match justify {
        BarJustify::Start => bar.justify_start(),
        BarJustify::Center => bar.justify_center(),
        BarJustify::End => bar.justify_end(),
        BarJustify::Between => bar.justify_between(),
    }
}

impl RenderOnce for NorelToolbar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope.unwrap_or_default();
        let tokens = with_active_design_state(cx, |preset, backdrop| {
            resolve_toolbar_tokens(preset, self.bordered, scope, backdrop)
        });
        let visual = tokens.visual;
        let has_overlay = visual.top_overlay.is_some() || visual.bottom_lip.is_some();
        let inner_r = toolbar_inner_radius(visual.radius_px, visual.border);

        let mut leading = self.leading;
        leading.extend(self.children);
        let justify = resolve_bar_justify(
            !leading.is_empty(),
            !self.center.is_empty(),
            !self.trailing.is_empty(),
        );

        let mut bar = apply_bar_justify(
            div()
                .when(has_overlay, |this| this.relative())
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center(),
            justify,
        )
        .w_full()
        .min_w(px(0.0))
        .min_h(px(tokens.min_h_px))
        .px(px(10.0))
        .py(px(6.0))
        .gap(px(8.0))
        .rounded(px(visual.radius_px))
        .bg(visual.bg)
        .text_color(tokens.fg)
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
        .max_w_full()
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
        let scope = self.scope.unwrap_or_default();
        let tokens = with_active_design_state(cx, |preset, backdrop| {
            resolve_status_bar_tokens(preset, scope, backdrop)
        });
        let visual = tokens.visual;

        let mut leading = self.leading;
        leading.extend(self.children);
        let justify = resolve_bar_justify(!leading.is_empty(), false, !self.trailing.is_empty());

        let mut bar = apply_bar_justify(
            div()
                .when(visual.top_sheen.is_some(), |this| this.relative())
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center(),
            justify,
        )
        .w_full()
        .min_w(px(0.0))
        .min_h(px(visual.min_h_px))
        .px(px(10.0))
        .py(px(3.0))
        .gap(px(8.0))
        .bg(visual.bg)
        .text_size(px(tokens.caption_px))
        .text_color(tokens.fg)
        .when(visual.top_border_px > 1.5, |this| {
            this.border_t_2().border_color(visual.border_color)
        })
        .when(
            visual.top_border_px > 0.0 && visual.top_border_px <= 1.5,
            |this| this.border_t_1().border_color(visual.border_color),
        );
        bar.style().refine(&self.style);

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
#[path = "bars_tests.rs"]
mod tests;
