//! Foundations / Motion & Feedback interactive lab powered by real Phase 2 primitives:
//! `NorelFeedbackLayer`, `NorelSwitch`, `NorelExpand`, `gpui_base::spring`, and `TabBar`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    App, Corners, Div, FontWeight, ParentElement as _, SharedString, Styled as _, Window, div, px,
};
use norel_design::{DesignPreset, NorelScope, SurfaceLevel};
use norel_ui::{NorelFeedbackLayer, NorelSurface, NorelSwitch};

use super::motion_expand::{render_expand_accordion_card, render_retarget_and_motion_strip};
use super::motion_specs::{render_motion_spec_cards, render_spring_tracks_card};
use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_page_header, render_section_label, rgba_hsla};

/// Renders the `Foundations / Motion & Feedback` interactive Motion & Feedback Lab.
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
            "Click-origin ripples, elastic switches, interruptible spring expanders, and live Theme::motion tokens.",
            preset,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(12.0))
                .w_full()
                .min_w(px(0.0))
                .child(render_ripple_pad_card(
                    preset,
                    state,
                    mono_font,
                    on_action.clone(),
                ))
                .child(render_elastic_switch_card(
                    preset,
                    state,
                    mono_font,
                    on_action.clone(),
                )),
        )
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

fn render_ripple_pad_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let f = &preset.feedback;
    let colors = &preset.style.colors;
    let preset_handler = on_action.clone();
    let override_handler = on_action.clone();
    let asym_handler = on_action;
    let override_enabled = !f.ripple_enabled;

    let preset_pad = render_ripple_tile(
        "motion-ripple-preset",
        "Preset Default",
        if f.ripple_enabled {
            "Click-origin Ink Ripple"
        } else {
            "Quiet state layer"
        },
        state.ripple_preset_clicks,
        None,
        preset,
        mono_font,
        move |window, cx| preset_handler(DemoAction::RipplePresetClicked, window, cx),
    );
    let override_pad = render_ripple_tile(
        "motion-ripple-override",
        "NorelScope Override",
        if override_enabled {
            "with_ripple(true)"
        } else {
            "with_ripple(false)"
        },
        state.ripple_override_clicks,
        Some(NorelScope::new().with_ripple(override_enabled)),
        preset,
        mono_font,
        move |window, cx| override_handler(DemoAction::RippleOverrideClicked, window, cx),
    );
    let asym_pad = render_asymmetric_ripple_tile(
        state.ripple_asymmetric_clicks,
        preset,
        mono_font,
        move |window, cx| asym_handler(DemoAction::RippleAsymmetricClicked, window, cx),
    );

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(300.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(10.0))
                .min_w(px(0.0))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(render_section_label("Click-Origin Ripple Pad", preset))
                        .child(
                            div()
                                .flex_shrink_0()
                                .whitespace_nowrap()
                                .text_size(px(preset.style.typography.caption_px))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child(format!(
                                    "{} · {}ms · α={:.2}",
                                    if f.ripple_enabled { "on" } else { "off" },
                                    f.ripple_duration_ms,
                                    f.ripple_alpha
                                )),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .gap(px(10.0))
                        .child(preset_pad)
                        .child(override_pad),
                )
                .child(asym_pad),
        )
}

#[allow(clippy::too_many_arguments)]
fn render_ripple_tile(
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    clicks: usize,
    scope: Option<NorelScope>,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> NorelFeedbackLayer {
    let colors = &preset.style.colors;
    let radius = px(preset.style.radius.md);
    let mut layer = NorelFeedbackLayer::new(id)
        .flex_1()
        .min_w(px(0.0))
        .corner_radius(radius)
        .on_click(move |_, window, cx| on_click(window, cx));
    if let Some(scope) = scope {
        layer = layer.scope(scope);
    }

    layer.child(
        NorelSurface::new(SurfaceLevel::Low)
            .w_full()
            .p(px(12.0))
            .rounded(radius)
            .border_1()
            .border_color(color_with_alpha(colors.outline_variant, 0.7))
            .child(
                v_flex()
                    .gap(px(4.0))
                    .min_w(px(0.0))
                    .child(
                        div()
                            .text_size(px(preset.style.typography.body_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_hsla(colors.on_surface))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(preset.style.typography.caption_px))
                            .text_color(rgba_hsla(colors.on_surface_muted))
                            .child(subtitle),
                    )
                    .child(
                        div()
                            .w_full()
                            .pt(px(4.0))
                            .whitespace_nowrap()
                            .text_size(px(preset.style.typography.mono_px - 1.0))
                            .font_family(mono_font.clone())
                            .text_color(rgba_hsla(colors.primary))
                            .child(format!("Clicks: {clicks}")),
                    ),
            ),
    )
}

fn render_asymmetric_ripple_tile(
    clicks: usize,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> NorelFeedbackLayer {
    let colors = &preset.style.colors;
    let corners = Corners {
        top_left: px(16.0),
        top_right: px(16.0),
        bottom_left: px(2.0),
        bottom_right: px(2.0),
    };

    NorelFeedbackLayer::new("motion-ripple-asymmetric")
        .w_full()
        .min_w(px(0.0))
        .corner_radii(corners)
        .scope(NorelScope::new().with_ripple(true))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(
            NorelSurface::new(SurfaceLevel::Low)
                .w_full()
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
                        .gap(px(2.0))
                        .child(
                            h_flex()
                                .w_full()
                                .min_w(px(0.0))
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.body_px))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba_hsla(colors.on_surface))
                                        .child("Asymmetric Corners"),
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
                        )
                        .child(
                            div()
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child("corner_radii([16, 16, 2, 2]) · click any corner"),
                        ),
                ),
        )
}

fn render_elastic_switch_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let elastic = preset.feedback.elastic_switch_thumb;
    let default_handler = on_action.clone();
    let override_handler = on_action;

    let default_label = if elastic {
        "Preset: Tonal elastic (52×30px)"
    } else {
        "Preset: Precision crisp (36×20px)"
    };
    let override_label = if elastic {
        "Scope: Precision crisp (36×20px)"
    } else {
        "Scope: Tonal elastic (52×30px)"
    };

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(280.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(10.0))
                .min_w(px(0.0))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(render_section_label("Elastic Switch Showcase", preset))
                        .child(
                            div()
                                .text_size(px(preset.style.typography.caption_px))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child("gpui_base::Switch"),
                        ),
                )
                .child(
                    NorelSwitch::new("motion-norel-switch-default")
                        .checked(state.norel_switch_default)
                        .label(default_label)
                        .on_change(move |checked, _, window, cx| {
                            default_handler(DemoAction::SetNorelSwitchDefault(checked), window, cx)
                        }),
                )
                .child(
                    NorelSwitch::new("motion-norel-switch-override")
                        .checked(state.norel_switch_override)
                        .scope(NorelScope::new().with_elastic_switch(!elastic))
                        .label(override_label)
                        .on_change(move |checked, _, window, cx| {
                            override_handler(
                                DemoAction::SetNorelSwitchOverride(checked),
                                window,
                                cx,
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child("Tab/Space accessible · rapid clicks preserve spring velocity."),
                ),
        )
}
