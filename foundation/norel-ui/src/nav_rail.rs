//! Morphing navigation container switching seamlessly between `Precision`
//! [`NavStyle::ExpandedSidebar`] (collapsible sidebar with `2.5px` accent bar) and `Tonal`
//! [`NavStyle::TonalNavRail`] (`80px` vertical rail with pill capsule indicator).
//!
//! Uses a layout-driven hybrid indicator: settled states (including Frame 0) render natively
//! inside the active row/pill with zero Frame-0 animation frames, while active transitions glide
//! smoothly between passively recorded prior-frame bounds via an interruptible spring.

use std::rc::Rc;

use gpui_kit::component::IconName;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Refineable as _, RenderOnce, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NavStyle, NorelScope};

use crate::nav_rail_items::{
    NavSelectHandler, SIDEBAR_ROW_GAP, SidebarRowPalette, TONAL_ITEM_GAP, TonalItemPalette,
    build_sidebar_rows, render_tonal_item,
};
use crate::nav_rail_motion::{
    NavRailMotion, precision_bar_height, request_glide_frame, stack_bounds_observer,
};
use crate::theme_bridge::{active_design_preset, color_with_alpha, rgba_to_hsla};

const COLLAPSED_SIDEBAR_WIDTH: f32 = 56.0;

/// Navigation item rendered by [`NorelNavRail`].
#[derive(Clone)]
pub struct NorelNavItem {
    /// Stable identifier passed back to `on_select`.
    pub id: SharedString,
    /// Display label rendered next to or beneath the icon.
    pub label: SharedString,
    /// Icon from `gpui-component`'s bundled icon set.
    pub icon: IconName,
    /// Optional section heading displayed above the first item of a group in expanded sidebars.
    pub section: Option<SharedString>,
}

impl NorelNavItem {
    /// Creates a new navigation item with `id`, `label`, and `icon`.
    #[must_use]
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            section: None,
        }
    }

    /// Assigns a section group title (shown in expanded sidebar mode).
    #[must_use]
    pub fn section(mut self, section: impl Into<SharedString>) -> Self {
        self.section = Some(section.into());
        self
    }
}

/// Morphing navigation sidebar / tonal rail synchronized with the active
/// [`norel_design::preset::DesignPreset`].
#[derive(IntoElement)]
pub struct NorelNavRail {
    id: ElementId,
    items: Vec<NorelNavItem>,
    active_id: SharedString,
    collapsed: bool,
    nav_style_override: Option<NavStyle>,
    scope: Option<NorelScope>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_select: Option<NavSelectHandler>,
    style: StyleRefinement,
}

impl NorelNavRail {
    /// Creates a new navigation rail keyed by `id` with `items` and the currently `active_id`.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<NorelNavItem>,
        active_id: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            active_id: active_id.into(),
            collapsed: false,
            nav_style_override: None,
            scope: None,
            header: None,
            footer: None,
            on_select: None,
            style: StyleRefinement::default(),
        }
    }

    /// Forces collapsed icon-only mode when rendering [`NavStyle::ExpandedSidebar`].
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Overrides the preset's [`NavStyle`] (useful for side-by-side comparison views).
    #[must_use]
    pub fn nav_style(mut self, nav_style: NavStyle) -> Self {
        self.nav_style_override = Some(nav_style);
        self
    }

    /// Applies an optional local [`NorelScope`] override (e.g. `accent_override` or `show_border`).
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Optional header element pinned at the top of the rail/sidebar.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Optional footer element pinned at the bottom of the rail/sidebar.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Registers a click callback invoked with the selected item's [`NorelNavItem::id`].
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelNavRail {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelNavRail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let nav_style = self
            .nav_style_override
            .unwrap_or(preset.interaction.nav_style);

        match nav_style {
            NavStyle::ExpandedSidebar => {
                self.render_expanded_sidebar(window, cx).into_any_element()
            }
            NavStyle::TonalNavRail => self.render_tonal_rail(window, cx).into_any_element(),
        }
    }
}

impl NorelNavRail {
    fn render_expanded_sidebar(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let scope = self.scope.unwrap_or_default();

        let compact = self.collapsed
            || window.viewport_size().width < px(style.spacing.sidebar_collapse_breakpoint);
        let width = if compact {
            COLLAPSED_SIDEBAR_WIDTH
        } else {
            style.spacing.sidebar_width
        };

        let row_height_f32 = style.spacing.control_height.max(28.0);
        let bar_height = precision_bar_height(row_height_f32);
        let accent = rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary));

        let (book, gliding) = sample_nav_motion(
            &self.id,
            &self.active_id,
            NavStyle::ExpandedSidebar,
            compact,
            Some(bar_height),
            preset.motion.spring_move,
            window,
            cx,
        );

        let palette = SidebarRowPalette {
            accent,
            active_bg: rgba_to_hsla(colors.surfaces.surface_container_high),
            hover_bg: color_with_alpha(colors.on_surface, preset.feedback.hover_opacity),
            fg: rgba_to_hsla(colors.on_surface),
            muted: rgba_to_hsla(colors.on_surface_muted),
            row_radius: px(scope.radius_override.unwrap_or(style.radius.md)),
            row_height: px(row_height_f32),
            bar_height: px(bar_height),
            body_px: px(style.typography.body_px),
            compact,
            show_settled_bar: gliding.is_none(),
        };

        let rows = build_sidebar_rows(
            &self.id,
            self.items,
            &self.active_id,
            palette,
            &book,
            &self.on_select,
        );

        let show_border = scope.show_border.unwrap_or(true);
        let border = rgba_to_hsla(colors.outline_variant);
        let bg = rgba_to_hsla(colors.surfaces.surface_container_low);

        let rows_stack = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(SIDEBAR_ROW_GAP))
            .child(stack_bounds_observer(book))
            .children(rows)
            .when_some(gliding, |this, slot| {
                this.child(
                    div()
                        .absolute()
                        .left(px(slot.x))
                        .top(px(slot.y))
                        .w(px(slot.width))
                        .h(px(slot.height))
                        .rounded(px(2.0))
                        .bg(accent)
                        .child(request_glide_frame()),
                )
            });

        let scroll_id = (self.id.clone(), "scroll");
        let mut rail = div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(width))
            .h_full()
            .bg(bg)
            .when(show_border, |this| this.border_r_1().border_color(border))
            .when_some(self.header, |this, hdr| {
                this.child(div().px(px(8.0)).pt(px(8.0)).pb(px(4.0)).child(hdr))
            })
            .child(
                div()
                    .id(scroll_id)
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .p(px(8.0))
                    .child(rows_stack),
            )
            .when_some(self.footer, |this, ftr| {
                this.child(div().p(px(8.0)).child(ftr))
            });

        rail.style().refine(&self.style);
        rail
    }

    fn render_tonal_rail(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let scope = self.scope.unwrap_or_default();

        let width = style.spacing.nav_rail_width;
        let pill_bg = scope
            .accent_override
            .map(|c| color_with_alpha(c, 0.22))
            .unwrap_or_else(|| rgba_to_hsla(colors.secondary_container));

        let (book, gliding) = sample_nav_motion(
            &self.id,
            &self.active_id,
            NavStyle::TonalNavRail,
            false,
            None,
            preset.motion.spring_move,
            window,
            cx,
        );

        let palette = TonalItemPalette {
            active_pill_bg: pill_bg,
            active_fg: rgba_to_hsla(colors.on_secondary_container),
            muted: rgba_to_hsla(colors.on_surface_muted),
            hover_pill: color_with_alpha(colors.on_surface, preset.feedback.hover_opacity),
            pill_radius: px(style.radius.pill),
            show_settled_pill: gliding.is_none(),
        };

        let items_stack = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(TONAL_ITEM_GAP))
            .child(stack_bounds_observer(Rc::clone(&book)))
            .when_some(gliding, |this, slot| {
                this.child(
                    div()
                        .absolute()
                        .left(px(slot.x))
                        .top(px(slot.y))
                        .w(px(slot.width))
                        .h(px(slot.height))
                        .rounded(palette.pill_radius)
                        .bg(pill_bg)
                        .child(request_glide_frame()),
                )
            })
            .children(self.items.into_iter().map(|item| {
                let selected = item.id == self.active_id;
                render_tonal_item(&self.id, item, selected, palette, &book, &self.on_select)
            }));

        let show_border = scope.show_border.unwrap_or(false);
        let border = rgba_to_hsla(colors.outline_variant);
        let bg = rgba_to_hsla(colors.surfaces.surface_container_low);

        let scroll_id = (self.id.clone(), "scroll");
        let mut rail = div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(width))
            .h_full()
            .bg(bg)
            .when(show_border, |this| this.border_r_1().border_color(border))
            .when_some(self.header, |this, hdr| {
                this.child(
                    div()
                        .flex()
                        .justify_center()
                        .pt(px(10.0))
                        .pb(px(4.0))
                        .child(hdr),
                )
            })
            .child(
                div()
                    .id(scroll_id)
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .px(px(8.0))
                    .py(px(8.0))
                    .child(items_stack),
            )
            .when_some(self.footer, |this, ftr| {
                this.child(
                    div()
                        .flex()
                        .justify_center()
                        .px(px(6.0))
                        .pb(px(10.0))
                        .child(ftr),
                )
            });

        rail.style().refine(&self.style);
        rail
    }
}

#[allow(clippy::too_many_arguments)]
fn sample_nav_motion(
    id: &ElementId,
    active_id: &SharedString,
    nav_style: NavStyle,
    compact: bool,
    bar_height: Option<f32>,
    spring: norel_design::spec::SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> (
    Rc<std::cell::RefCell<crate::nav_rail_motion::NavBoundsBook>>,
    Option<crate::nav_rail_motion::RelativeSlot>,
) {
    let motion =
        window.use_keyed_state((id.clone(), "nav-motion"), cx, |_, _| NavRailMotion::new());
    let now = cx.background_executor().now();
    let allow_motion = !cx.reduce_motion() && window.is_window_active();
    motion.update(cx, |m, _| {
        let slot = m.sync_and_sample(
            active_id,
            nav_style,
            compact,
            bar_height,
            allow_motion,
            spring,
            now,
        );
        (Rc::clone(&m.book), slot)
    })
}
