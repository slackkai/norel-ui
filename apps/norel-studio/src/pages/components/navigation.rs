//! Components / Navigation & Tabs page.

use gpui_kit::component::button::Button;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, NorelScope, SurfaceLevel, SurfacePolicy};
use norel_ui::NorelSurface;

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{
    button_radius, control_size, render_kv_row, render_page_header, render_section_label, rgba_hsla,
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
            "Spring-animated TabBar variants, adaptive NorelNavRail policy, and local NorelScope.",
            preset,
        ))
        .child(render_tabbar_card(preset, state, on_action.clone()))
        .child(render_scope_surfaces(preset, local_scope, on_action))
        .child(render_nav_policy_card(preset, mono_font))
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

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "TabBar Variants (Shared Spring Indicator)",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .gap(px(14.0))
                        .min_w(px(0.0))
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(render_section_label("Segmented", preset))
                                .child(
                                    TabBar::new("nav-demo-segmented")
                                        .segmented()
                                        .with_size(size)
                                        .selected_index(state.tab_segmented)
                                        .child(Tab::new().label("Overview"))
                                        .child(Tab::new().label("Tokens"))
                                        .child(Tab::new().label("Metrics"))
                                        .on_click(move |idx, window, cx| {
                                            h_seg(DemoAction::SetTabSegmented(*idx), window, cx)
                                        }),
                                ),
                        )
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(render_section_label("Pill", preset))
                                .child(
                                    TabBar::new("nav-demo-pill")
                                        .pill()
                                        .with_size(size)
                                        .selected_index(state.tab_pill)
                                        .child(Tab::new().label("All"))
                                        .child(Tab::new().label("Active"))
                                        .child(Tab::new().label("Archived"))
                                        .on_click(move |idx, window, cx| {
                                            h_pill(DemoAction::SetTabPill(*idx), window, cx)
                                        }),
                                ),
                        )
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(render_section_label("Underline", preset))
                                .child(
                                    TabBar::new("nav-demo-underline")
                                        .underline()
                                        .with_size(size)
                                        .selected_index(state.tab_underline)
                                        .child(Tab::new().label("Design"))
                                        .child(Tab::new().label("Motion"))
                                        .child(Tab::new().label("Export"))
                                        .on_click(move |idx, window, cx| {
                                            h_under(DemoAction::SetTabUnderline(*idx), window, cx)
                                        }),
                                ),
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
        .with_surface_policy(SurfacePolicy::Hairline)
        .with_radius(4.0)
        .with_border(true);
    let tonal_scope = NorelScope::new()
        .with_surface_policy(SurfacePolicy::TonalElevation)
        .with_radius(20.0)
        .with_border(false);

    let live_scope_label = match local_scope.surface_policy {
        None => "Scope: Inherited",
        Some(SurfacePolicy::Hairline) => "Scope: Hairline",
        Some(SurfacePolicy::TonalElevation) => "Scope: Tonal",
        Some(SurfacePolicy::TranslucentBackdrop) => "Scope: Backdrop",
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
                    live_scope_label,
                    "Bound to InspectorState::local_scope_preview for live scope override testing.",
                    preset,
                    colors.on_surface,
                ))
                .child(
                    h_flex().child(
                        Button::new("nav-cycle-scope-btn")
                            .outline()
                            .xsmall()
                            .rounded(button_radius(preset))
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
            "Scoped Hairline",
            "Local NorelScope forces 1px hairline + 4px radius even in Tonal.",
            preset,
            colors.on_surface,
        ));

    let tonal_card = NorelSurface::new(SurfaceLevel::High)
        .card()
        .scope(tonal_scope)
        .min_w(px(210.0))
        .flex_1()
        .p(px(14.0))
        .child(scope_card_body(
            "Scoped Tonal",
            "Local NorelScope forces borderless 20px tonal elevation even in Precision.",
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
                .child(tonal_card),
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

fn render_nav_policy_card(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let sp = &preset.style.spacing;
    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Adaptive Shell Policy", preset))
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
                            preset.interaction.nav_style.label(),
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
                        )),
                ),
        )
}
