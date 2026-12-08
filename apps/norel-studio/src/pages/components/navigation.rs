//! Components / Navigation & Tabs page.

use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{CardStyle, DesignPreset, NavStyle, NorelScope, SurfaceLevel, SurfacePolicy};
use norel_ui::{NorelButton, NorelSurface};

use super::navigation_kit::{render_breadcrumb_and_bars_card, render_norel_tabs_card};
use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{
    color_with_alpha, control_size, render_kv_row, render_page_header, render_section_label,
    rgba_hsla,
};

/// Renders the `Components / Navigation & Tabs` page.
pub fn render_navigation_and_tabs(
    preset: &DesignPreset,
    state: &StudioDemoState,
    local_scope: &NorelScope,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Navigation & Tabs",
            "Adaptive 5-style NorelTabs, interactive NorelBreadcrumb, NorelToolbar, NorelStatusBar, six NavStyle architectures, and local NorelScope priority.",
            preset,
        ))
        .child(render_norel_tabs_card(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_breadcrumb_and_bars_card(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_tabbar_card(preset, state, on_action.clone()))
        .child(render_scope_surfaces(preset, local_scope, on_action))
        .child(render_nav_policy_card(preset, mono_font))
}

fn add_tabs(mut bar: TabBar, labels: [&'static str; 3]) -> TabBar {
    for label in labels {
        bar = bar.child(Tab::new().label(label));
    }
    bar
}

fn render_tabbar_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let size = control_size(preset.style.density);
    let h_seg = on_action.clone();
    let h_pill = on_action.clone();
    let h_under = on_action;

    let seg = add_tabs(
        TabBar::new("nav-demo-segmented")
            .segmented()
            .with_size(size)
            .selected_index(state.tab_segmented),
        ["Overview", "Tokens", "Metrics"],
    )
    .on_click(move |idx, window, cx| h_seg(DemoAction::SetTabSegmented(*idx), window, cx));
    let pill = add_tabs(
        TabBar::new("nav-demo-pill")
            .pill()
            .with_size(size)
            .selected_index(state.tab_pill),
        ["All", "Active", "Archived"],
    )
    .on_click(move |idx, window, cx| h_pill(DemoAction::SetTabPill(*idx), window, cx));
    let under = add_tabs(
        TabBar::new("nav-demo-underline")
            .underline()
            .with_size(size)
            .selected_index(state.tab_underline),
        ["Design", "Motion", "Export"],
    )
    .on_click(move |idx, window, cx| h_under(DemoAction::SetTabUnderline(*idx), window, cx));

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "Spring TabBar Comparison (Segmented / Pill / Underline)",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(14.0))
                        .min_w(px(0.0))
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(render_section_label("Segmented", preset))
                                .child(seg),
                        )
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(render_section_label("Pill", preset))
                                .child(pill),
                        )
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(render_section_label("Underline", preset))
                                .child(under),
                        ),
                ),
        )
}

fn render_scope_surfaces(
    preset: &DesignPreset,
    local_scope: &NorelScope,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let hairline_scope = NorelScope::new()
        .with_card_style(CardStyle::HairlineBox)
        .with_radius(6.0)
        .with_border(true);
    let editorial_scope = NorelScope::new().with_card_style(CardStyle::EditorialRule);

    let live_scope_label = match (local_scope.card_style, local_scope.surface_policy) {
        (Some(card), _) => format!("Scope: {}", card.label()),
        (None, Some(SurfacePolicy::Hairline)) => "Scope: Hairline".to_string(),
        (None, Some(SurfacePolicy::TonalElevation)) => "Scope: Tonal".to_string(),
        (None, Some(SurfacePolicy::TranslucentBackdrop)) => "Scope: Backdrop".to_string(),
        (None, None) => "Scope: Inherited".to_string(),
    };

    let live_card = NorelSurface::new(SurfaceLevel::Default)
        .card()
        .scope(*local_scope)
        .min_w(px(210.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(8.0))
                .child(scope_card_body(
                    &live_scope_label,
                    "Bound to InspectorState local scope preview for live override testing.",
                    preset,
                    colors.on_surface,
                ))
                .child(
                    h_flex().child(
                        NorelButton::new("nav-cycle-scope-btn")
                            .outline()
                            .xsmall()
                            .label("Cycle Scope")
                            .on_click(move |_, window, cx| {
                                on_action(DemoAction::CycleLocalScopePreview, window, cx)
                            }),
                    ),
                ),
        );

    let hairline_card = NorelSurface::new(SurfaceLevel::High)
        .card()
        .scope(hairline_scope)
        .min_w(px(210.0))
        .flex_1()
        .p(px(14.0))
        .child(scope_card_body(
            "Scoped HairlineBox",
            "Local NorelScope forces 1px hairline + 6px radius even in Tonal or Atmosphere.",
            preset,
            colors.on_surface,
        ));

    let editorial_card = NorelSurface::new(SurfaceLevel::High)
        .card()
        .scope(editorial_scope)
        .min_w(px(210.0))
        .flex_1()
        .p(px(14.0))
        .child(scope_card_body(
            "Scoped EditorialRule",
            "Local NorelScope forces unboxed top & bottom ink rules with zero side walls.",
            preset,
            colors.on_surface,
        ));

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "NorelSurface & Local NorelScope Priority",
            preset,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(12.0))
                .w_full()
                .min_w(px(0.0))
                .child(live_card)
                .child(hairline_card)
                .child(editorial_card),
        )
}

fn scope_card_body(
    title: &str,
    desc: &str,
    preset: &DesignPreset,
    title_color: norel_design::RgbaColor,
) -> Div {
    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .text_size(px(preset.style.typography.body_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(title_color))
                .truncate()
                .child(title.to_string()),
        )
        .child(
            div()
                .min_h(px(36.0))
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(preset.style.colors.on_surface_muted))
                .child(desc.to_string()),
        )
}

const fn nav_style_details(style: NavStyle) -> (&'static str, &'static str) {
    match style {
        NavStyle::ExpandedSidebar => (
            "196px / 52px · Collapsible",
            "Precision docked sidebar with 1px divider and 2px sharp accent indicator.",
        ),
        NavStyle::TonalNavRail => (
            "80px Fixed · Always Rail",
            "Tonal borderless vertical rail with centered icons and 999px spring pill.",
        ),
        NavStyle::EditorialNav => (
            "212px / 52px · Collapsible",
            "Paper unboxed serif TOC with zero selection box, 2px bookmark tick, and ink rule.",
        ),
        NavStyle::FloatingGlassRail => (
            "204px / 56px · Collapsible",
            "Atmosphere 8px-inset Mica rail with frosted specular pill and spotlight hover.",
        ),
        NavStyle::HardwareRail => (
            "208px / 54px · Collapsible",
            "Tactile anodized instrument rail with recessed active well and 6px signal LED.",
        ),
        NavStyle::GridIndex => (
            "216px / 56px · Collapsible",
            "Swiss 2px ink rail with monospace 01/02 index numbers and inverted active block.",
        ),
    }
}

fn render_nav_policy_card(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let sp = &preset.style.spacing;
    let active_nav = preset.interaction.nav_style;

    let mut styles_grid = div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .w_full()
        .min_w(px(0.0))
        .pt(px(8.0));
    for style in NavStyle::ALL {
        styles_grid = styles_grid.child(render_nav_style_tile(
            style,
            active_nav == style,
            preset,
            mono_font,
        ));
    }

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "Adaptive Shell & 6-NavStyle Architecture",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .child(render_kv_row(
                            "Active NavStyle",
                            active_nav.label(),
                            preset,
                            false,
                            mono_font,
                        ))
                        .child(render_kv_row(
                            "Shell Layout",
                            preset.style.shell_layout.label(),
                            preset,
                            false,
                            mono_font,
                        ))
                        .child(render_kv_row(
                            "Supports Collapse",
                            if active_nav.supports_collapse() {
                                "Yes (collapses to icon rail)"
                            } else {
                                "No (fixed vertical rail)"
                            },
                            preset,
                            false,
                            mono_font,
                        ))
                        .child(render_kv_row(
                            "Sidebar / Rail Width",
                            format!("{:.0}px / {:.0}px", sp.sidebar_width, sp.nav_rail_width),
                            preset,
                            true,
                            mono_font,
                        ))
                        .child(render_kv_row(
                            "Auto-Collapse Breakpoint",
                            format!("{:.0}px", sp.sidebar_collapse_breakpoint),
                            preset,
                            true,
                            mono_font,
                        ))
                        .child(styles_grid),
                ),
        )
}

fn render_nav_style_tile(
    style: NavStyle,
    is_active: bool,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let (geom, desc) = nav_style_details(style);

    NorelSurface::new(SurfaceLevel::Low)
        .min_w(px(165.0))
        .flex_1()
        .p(px(10.0))
        .rounded(px(preset.style.radius.md))
        .border_1()
        .border_color(if is_active {
            color_with_alpha(colors.primary, 0.7)
        } else {
            color_with_alpha(colors.outline_variant, 0.5)
        })
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(3.0))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .justify_between()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .min_w(px(0.0))
                                .text_size(px(preset.style.typography.caption_px))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_hsla(colors.on_surface))
                                .truncate()
                                .child(style.label()),
                        )
                        .when(is_active, |this| {
                            this.child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(10.5))
                                    .font_family(mono_font.clone())
                                    .text_color(rgba_hsla(colors.primary))
                                    .child("ACTIVE"),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.primary))
                        .child(geom),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(desc),
                ),
        )
}
