//! Foundations / Motion & Feedback interactive lab: 6-Signature Interaction Lab,
//! 6-Style Switch Lab, interruptible `NorelExpand`, analytic springs, and live tokens.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    App, Div, FontWeight, ParentElement as _, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{DesignPreset, InteractionSignature, SurfaceLevel};
use norel_ui::{NorelFeedbackLayer, NorelSurface, hard_offset_box_shadow};

use super::motion_expand::{
    render_asymmetric_ripple_tile, render_expand_accordion_card, render_retarget_and_motion_strip,
};
use super::motion_specs::{render_motion_spec_cards, render_spring_tracks_card};
use super::motion_switch_lab::render_switch_lab_card;
use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_page_header, render_section_label, rgba_hsla};

/// Renders the `Foundations / Motion & Feedback` interactive 6-Signature & 6-Switch Lab.
pub fn render_motion_and_feedback(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    window: &mut Window,
    cx: &mut App,
    on_action: DemoActionHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    let reduced = cx.reduce_motion();

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.lg))
        .child(render_page_header(
            "Motion & Feedback Lab",
            "6-Signature interaction physics, 6-Style spring switches, interruptible expanders, and live motion tokens.",
            preset,
        ))
        .child(render_interaction_lab_card(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_switch_lab_card(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(12.0))
                .w_full()
                .min_w(px(0.0))
                .child(render_expand_accordion_card(
                    preset,
                    state,
                    mono_font,
                    on_action.clone(),
                ))
                .child(render_spring_tracks_card(
                    preset,
                    state,
                    mono_font,
                    window,
                    cx,
                    on_action.clone(),
                )),
        )
        .child(render_retarget_and_motion_strip(
            preset,
            state,
            mono_font,
            reduced,
            on_action,
        ))
        .child(render_motion_spec_cards(preset, mono_font, reduced))
}

const fn signature_meta(sig: InteractionSignature) -> (&'static str, &'static str, f32) {
    match sig {
        InteractionSignature::MechanicalCrisp => (
            "Precision",
            "Hover/click: instant 1px crisp accent outline, zero ripple or glow.",
            4.0,
        ),
        InteractionSignature::ElasticRipple => (
            "Tonal",
            "Click anywhere: origin ink ripple + underdamped press spring.",
            16.0,
        ),
        InteractionSignature::InkCrossFade => (
            "Paper",
            "Hover/press: calm 2px centered warm ink underline + quiet wash.",
            2.0,
        ),
        InteractionSignature::SpecularSpotlight => (
            "Atmosphere",
            "Move cursor: real-time radial reveal glow + near-edge specular rim.",
            12.0,
        ),
        InteractionSignature::PhysicalDetent => (
            "Tactile",
            "Press down: physical detent depression + hardware lock border, 0% idle CPU.",
            6.0,
        ),
        InteractionSignature::HardOffsetPress => (
            "Swiss",
            "Hover/press: bold 2px ink outline + hard offset press shift, 0% idle CPU.",
            0.0,
        ),
    }
}

fn render_interaction_lab_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let f = &preset.feedback;
    let colors = &preset.style.colors;

    let mut sig_grid = div()
        .flex()
        .flex_wrap()
        .gap(px(10.0))
        .w_full()
        .min_w(px(0.0));
    for (idx, sig) in InteractionSignature::ALL.into_iter().enumerate() {
        sig_grid = sig_grid.child(render_signature_pad(
            idx,
            sig,
            state.signature_clicks(sig),
            preset,
            mono_font,
            on_action.clone(),
        ));
    }

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .w_full()
        .min_w(px(0.0))
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(10.0))
                .min_w(px(0.0))
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(render_section_label("6-Signature Interaction Lab", preset))
                        .child(
                            div()
                                .flex_shrink_0()
                                .whitespace_nowrap()
                                .text_size(px(preset.style.typography.caption_px))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child(format!(
                                    "{} · {}ms · α={:.2}",
                                    f.signature.label(),
                                    f.ripple_duration_ms,
                                    f.ripple_alpha
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(10.0))
                        .w_full()
                        .min_w(px(0.0))
                        .child(render_active_preset_pad(
                            state.ripple_preset_clicks,
                            preset,
                            mono_font,
                            on_action.clone(),
                        ))
                        .child(render_asymmetric_ripple_tile(
                            state.ripple_asymmetric_clicks,
                            preset,
                            mono_font,
                            on_action,
                        )),
                )
                .child(sig_grid),
        )
}

fn render_active_preset_pad(
    clicks: usize,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelFeedbackLayer {
    let colors = &preset.style.colors;
    let sig = preset.feedback.signature;
    let (_, hint, _) = signature_meta(sig);
    let radius = px(preset.style.radius.md);

    NorelFeedbackLayer::new("motion-ripple-preset")
        .min_w(px(230.0))
        .flex_1()
        .corner_radius(radius)
        .on_click(move |_, window, cx| on_action(DemoAction::RipplePresetClicked, window, cx))
        .child(
            NorelSurface::new(SurfaceLevel::Low)
                .w_full()
                .h_full()
                .flex_1()
                .px(px(12.0))
                .py(px(10.0))
                .rounded(radius)
                .border_1()
                .border_color(color_with_alpha(colors.primary, 0.55))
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
                                        .child(format!("Active Preset: {}", sig.label())),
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
                                .child(hint),
                        ),
                ),
        )
}

fn build_signature_surface(
    sig: InteractionSignature,
    is_active: bool,
    preset: &DesignPreset,
    pad_radius: f32,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let border_col = if is_active {
        color_with_alpha(colors.primary, 0.72)
    } else if matches!(
        sig,
        InteractionSignature::PhysicalDetent | InteractionSignature::HardOffsetPress
    ) {
        rgba_hsla(colors.outline)
    } else {
        color_with_alpha(colors.outline_variant, 0.7)
    };
    let hard_shadow_col = rgba_hsla(colors.outline);

    NorelSurface::new(SurfaceLevel::Low)
        .w_full()
        .h_full()
        .flex_1()
        .min_h(px(94.0))
        .p(px(12.0))
        .rounded(px(pad_radius))
        .when(sig == InteractionSignature::InkCrossFade, |this| {
            this.border_t_1().border_b_1().border_color(border_col)
        })
        .when(
            matches!(
                sig,
                InteractionSignature::MechanicalCrisp
                    | InteractionSignature::SpecularSpotlight
                    | InteractionSignature::PhysicalDetent
            ),
            |this| this.border_1().border_color(border_col),
        )
        .when(sig == InteractionSignature::HardOffsetPress, |this| {
            this.bg(rgba_hsla(
                colors.surfaces.surface_container_low.with_alpha(255),
            ))
            .border_2()
            .border_color(border_col)
            .shadow(vec![hard_offset_box_shadow(2.0, hard_shadow_col)])
        })
        .when(
            sig == InteractionSignature::ElasticRipple && is_active,
            |this| this.border_1().border_color(border_col),
        )
}

fn render_signature_pad(
    idx: usize,
    sig: InteractionSignature,
    clicks: usize,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelFeedbackLayer {
    let colors = &preset.style.colors;
    let is_active = preset.feedback.signature == sig;
    let (origin, hint, pad_radius) = signature_meta(sig);
    let surface = build_signature_surface(sig, is_active, preset, pad_radius);

    NorelFeedbackLayer::new(("motion-sig-pad", idx))
        .min_w(px(172.0))
        .flex_1()
        .signature(sig)
        .corner_radius(px(pad_radius))
        .on_click(move |_, window, cx| on_action(DemoAction::SignaturePadClicked(sig), window, cx))
        .child(
            surface.child(
                v_flex()
                    .w_full()
                    .min_w(px(0.0))
                    .gap(px(4.0))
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
                                    .text_size(px(preset.style.typography.body_px))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba_hsla(colors.on_surface))
                                    .truncate()
                                    .child(sig.label()),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(10.5))
                                    .font_family(mono_font.clone())
                                    .text_color(rgba_hsla(if is_active {
                                        colors.primary
                                    } else {
                                        colors.on_surface_muted
                                    }))
                                    .child(if is_active { "ACTIVE" } else { origin }),
                            ),
                    )
                    .child(
                        div()
                            .min_h(px(32.0))
                            .text_size(px(11.0))
                            .text_color(rgba_hsla(colors.on_surface_muted))
                            .child(hint),
                    )
                    .child(
                        div()
                            .w_full()
                            .pt(px(2.0))
                            .whitespace_nowrap()
                            .text_size(px(preset.style.typography.mono_px - 1.0))
                            .font_family(mono_font.clone())
                            .text_color(rgba_hsla(colors.primary))
                            .child(format!("Clicks: {clicks}")),
                    ),
            ),
        )
}
