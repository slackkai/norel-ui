//! Norel Phase 2 interactive primitive showcase (`NorelSwitch`, `NorelFeedbackLayer`)
//! embedded inside `Components / Controls & Inputs`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelFeedbackLayer, NorelSurface, NorelSwitch};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_section_label, rgba_hsla};

/// Renders side-by-side `NorelSwitch` and `NorelFeedbackLayer` live examples.
pub(super) fn render_norel_primitives_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let sw_handler = on_action.clone();
    let sw_desc = if preset.feedback.elastic_switch_thumb {
        "Tonal 52×30px elastic thumb + check"
    } else {
        "Precision 36×20px critically-damped"
    };

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Norel Adaptive Primitives", preset))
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
                        .items_center()
                        .justify_between()
                        .w_full()
                        .min_w(px(0.0))
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .min_w(px(220.0))
                                .child(
                                    NorelSwitch::new("ctrl-norel-switch")
                                        .checked(state.controls_norel_switch)
                                        .label("NorelSwitch (adaptive spring)")
                                        .on_change(move |v, _, window, cx| {
                                            sw_handler(
                                                DemoAction::SetControlsNorelSwitch(v),
                                                window,
                                                cx,
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.caption_px))
                                        .font_family(mono_font.clone())
                                        .text_color(rgba_hsla(colors.on_surface_muted))
                                        .child(sw_desc),
                                ),
                        )
                        .child(render_feedback_sample_tile(
                            preset,
                            state.controls_feedback_clicks,
                            mono_font,
                            on_action,
                        )),
                ),
        )
}

fn render_feedback_sample_tile(
    preset: &DesignPreset,
    clicks: usize,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelFeedbackLayer {
    let colors = &preset.style.colors;
    let radius = px(preset.style.radius.md);
    let fb_desc = if preset.feedback.ripple_enabled {
        "Click-origin Ink Ripple enabled"
    } else {
        "Quiet state layer (Precision)"
    };

    NorelFeedbackLayer::new("ctrl-feedback-pad")
        .min_w(px(240.0))
        .flex_1()
        .corner_radius(radius)
        .on_click(move |_, window, cx| on_action(DemoAction::ControlsFeedbackClicked, window, cx))
        .child(
            NorelSurface::new(SurfaceLevel::Low)
                .w_full()
                .px(px(12.0))
                .py(px(10.0))
                .rounded(radius)
                .border_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.7))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            v_flex()
                                .gap(px(2.0))
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.body_px))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba_hsla(colors.on_surface))
                                        .child("NorelFeedbackLayer"),
                                )
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.caption_px))
                                        .text_color(rgba_hsla(colors.on_surface_muted))
                                        .child(fb_desc),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_right()
                                .whitespace_nowrap()
                                .text_size(px(preset.style.typography.mono_px - 1.0))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(colors.primary))
                                .child(format!("Clicks: {clicks}")),
                        ),
                ),
        )
}
