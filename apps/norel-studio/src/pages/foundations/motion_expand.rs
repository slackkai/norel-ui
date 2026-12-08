//! Interruptible `NorelExpand` accordion and rapid-retarget `TabBar` / Reduced Motion strip
//! for the `Foundations / Motion & Feedback` lab.

use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Corners, Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{CardStyle, DesignPreset, ReduceMotionMode, SurfaceLevel};
use norel_ui::{NorelButton, NorelExpand, NorelFeedbackLayer, NorelStableSlot, NorelSurface};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, control_size, render_section_label, rgba_hsla};

/// Renders the interruptible `NorelExpand` spring accordion card.
pub(super) fn render_expand_accordion_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let open = state.expand_lab_open;
    let radius = px(preset.style.radius.md);

    let body_radius = if preset.style.card_style == CardStyle::HardOffsetCard {
        px(0.0)
    } else {
        radius
    };

    let expanded_body = NorelSurface::new(SurfaceLevel::Low)
        .w_full()
        .mt(px(8.0))
        .p(px(12.0))
        .rounded(body_radius)
        .when(preset.style.card_style == CardStyle::HardOffsetCard, |s| {
            s.border_2().border_color(rgba_hsla(colors.outline))
        })
        .when(preset.style.card_style == CardStyle::BeveledChassis, |s| {
            s.border_1().border_color(rgba_hsla(colors.outline))
        })
        .when(
            matches!(
                preset.style.card_style,
                CardStyle::HairlineBox | CardStyle::EditorialRule | CardStyle::SpecularGlass
            ),
            |s| {
                s.border_1()
                    .border_color(color_with_alpha(colors.outline_variant, 0.5))
            },
        )
        .child(
            v_flex()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.primary))
                        .child(format!(
                            "NorelExpand · {}ms · ζ >= 1.0 · ε = 0.5px",
                            preset.motion.spring_control.response_ms
                        )),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(
                            "Click rapidly mid-flight to reverse height & opacity with zero overshoot.",
                        ),
                ),
        );

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(300.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(render_section_label("NorelExpand Container", preset))
                .child(render_expand_header(preset, open, mono_font, on_action))
                .child(
                    NorelExpand::new("motion-lab-expand", open)
                        .w_full()
                        .min_w(px(0.0))
                        .child(expanded_body),
                ),
        )
}

fn render_expand_header(
    preset: &DesignPreset,
    open: bool,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelFeedbackLayer {
    let style = &preset.style;
    let colors = &style.colors;
    let header_radius = match style.card_style {
        CardStyle::HardOffsetCard => px(0.0),
        CardStyle::EditorialRule => px(2.0),
        CardStyle::HairlineBox
        | CardStyle::BorderlessTonal
        | CardStyle::SpecularGlass
        | CardStyle::BeveledChassis => px(style.radius.md),
    };
    let chevron = if open {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };

    let row = match style.card_style {
        CardStyle::HairlineBox => h_flex()
            .bg(rgba_hsla(colors.surfaces.surface_container_low))
            .border_1()
            .border_color(rgba_hsla(colors.outline_variant)),
        CardStyle::BorderlessTonal => {
            h_flex().bg(rgba_hsla(colors.surfaces.surface_container_high))
        }
        CardStyle::EditorialRule => h_flex()
            .border_b_1()
            .border_color(color_with_alpha(colors.outline_variant, 0.72)),
        CardStyle::SpecularGlass => h_flex()
            .bg(color_with_alpha(
                colors.surfaces.surface_container_low,
                0.55,
            ))
            .border_1()
            .border_color(color_with_alpha(
                colors.outline_variant,
                style.backdrop_alpha.border_alpha,
            )),
        CardStyle::BeveledChassis => h_flex()
            .bg(rgba_hsla(colors.surfaces.surface_container_low))
            .border_1()
            .border_color(rgba_hsla(colors.outline)),
        CardStyle::HardOffsetCard => h_flex()
            .bg(rgba_hsla(colors.surfaces.surface_container_low))
            .border_2()
            .border_color(rgba_hsla(colors.outline)),
    };

    NorelFeedbackLayer::new("motion-expand-toggle")
        .w_full()
        .rounded(header_radius)
        .corner_radius(header_radius)
        .on_click(move |_, window, cx| on_action(DemoAction::ToggleExpandLab, window, cx))
        .child(
            row.w_full()
                .rounded(header_radius)
                .px(px(10.0))
                .py(px(8.0))
                .justify_between()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(style.typography.body_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_hsla(colors.on_surface))
                        .truncate()
                        .child("Interruptible Spring Accordion"),
                )
                .child(
                    h_flex()
                        .gap(px(6.0))
                        .items_center()
                        .child(
                            NorelStableSlot::label(
                                if open { "Expanded" } else { "Collapsed" },
                                ["Expanded", "Collapsed"],
                            )
                            .end()
                            .text_size(px(style.typography.caption_px))
                            .font_family(mono_font.clone())
                            .text_color(rgba_hsla(colors.on_surface_muted)),
                        )
                        .child(
                            Icon::new(chevron)
                                .small()
                                .text_color(rgba_hsla(colors.on_surface_muted)),
                        ),
                ),
        )
}

/// Renders the rapid-retarget `TabBar` and live `ReduceMotionMode` control strip.
pub(super) fn render_retarget_and_motion_strip(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    effective_reduced: bool,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let tab_handler = on_action.clone();

    v_flex()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "Rapid-Retarget Tabs & Reduced Motion Strip",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            TabBar::new("motion-lab-tabs")
                                .segmented()
                                .with_size(size)
                                .selected_index(state.motion_tab)
                                .child(Tab::new().label("Fast"))
                                .child(Tab::new().label("Normal"))
                                .child(Tab::new().label("Slow"))
                                .on_click(move |idx, window, cx| {
                                    tab_handler(DemoAction::SetMotionTab(*idx), window, cx)
                                }),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(10.0))
                                .child(render_reduce_mode_selector(preset, on_action))
                                .child(
                                    NorelStableSlot::label(
                                        if effective_reduced {
                                            "effective: instant snap"
                                        } else {
                                            "effective: springs live"
                                        },
                                        ["effective: instant snap", "effective: springs live"],
                                    )
                                    .end()
                                    .text_size(px(preset.style.typography.caption_px))
                                    .font_family(mono_font.clone())
                                    .text_color(rgba_hsla(colors.on_surface_muted)),
                                ),
                        ),
                ),
        )
}

fn render_reduce_mode_selector(preset: &DesignPreset, on_action: DemoActionHandler) -> Div {
    let active_mode = preset.interaction.reduce_motion;
    let mut mode_row = h_flex().gap(px(4.0)).items_center();

    for (idx, mode) in [
        ReduceMotionMode::System,
        ReduceMotionMode::Reduce,
        ReduceMotionMode::Allow,
    ]
    .into_iter()
    .enumerate()
    {
        let selected = active_mode == mode;
        let handler = on_action.clone();
        mode_row = mode_row.child(
            NorelButton::new(("motion-reduce-mode", idx))
                .ghost()
                .xsmall()
                .selected(selected)
                .label(mode.label())
                .on_click(move |_, window, cx| {
                    handler(DemoAction::SetReduceMotionMode(mode), window, cx)
                }),
        );
    }

    mode_row
}

/// Renders the asymmetric corner ripple test pad inside the 6-Signature Interaction Lab.
pub(super) fn render_asymmetric_ripple_tile(
    clicks: usize,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelFeedbackLayer {
    let colors = &preset.style.colors;
    let corners = Corners {
        top_left: px(16.0),
        top_right: px(16.0),
        bottom_left: px(2.0),
        bottom_right: px(2.0),
    };

    NorelFeedbackLayer::new("motion-ripple-asymmetric")
        .min_w(px(230.0))
        .flex_1()
        .corner_radii(corners)
        .signature(norel_design::InteractionSignature::ElasticRipple)
        .on_click(move |_, window, cx| on_action(DemoAction::RippleAsymmetricClicked, window, cx))
        .child(
            NorelSurface::new(SurfaceLevel::Low)
                .w_full()
                .h_full()
                .flex_1()
                .px(px(12.0))
                .py(px(10.0))
                .rounded_tl(corners.top_left)
                .rounded_tr(corners.top_right)
                .rounded_bl(corners.bottom_left)
                .rounded_br(corners.bottom_right)
                .border_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.7))
                .child(
                    v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .gap(px(3.0))
                        .child(
                            h_flex()
                                .w_full()
                                .min_w(px(0.0))
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .min_w(px(0.0))
                                        .text_size(px(preset.style.typography.body_px))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba_hsla(colors.on_surface))
                                        .truncate()
                                        .child("Asymmetric Corner Ripple"),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .whitespace_nowrap()
                                        .text_size(px(preset.style.typography.mono_px - 1.0))
                                        .font_family(mono_font.clone())
                                        .text_color(rgba_hsla(colors.primary))
                                        .child(format!("Clicks: {clicks}")),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child("Radii [16, 16, 2, 2] · click any corner to inspect asymmetric ripple clipping"),
                        ),
                ),
        )
}
