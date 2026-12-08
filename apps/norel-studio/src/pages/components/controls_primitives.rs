//! Norel 6-language primitive showcases (`ButtonStyle` comparison strip, 6-style `NorelSwitch`,
//! and 6-signature `NorelFeedbackLayer`) for `Controls & Inputs`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{ButtonStyle, DesignPreset, InteractionSignature, SurfaceLevel, SwitchStyle};
use norel_ui::{NorelButton, NorelFeedbackLayer, NorelSurface, NorelSwitch, switch_geometry};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_section_label, rgba_hsla};

const fn button_style_summary(style: ButtonStyle) -> &'static str {
    match style {
        ButtonStyle::SharpOutlined => "Precision · 4px · 1px hairline · Mechanical Crisp",
        ButtonStyle::TonalPill => "Tonal · 999px pill · Borderless fill · Elastic Ripple",
        ButtonStyle::InkStamp => "Paper · 4px ink stamp · Underline ghost · Cross-Fade",
        ButtonStyle::FrostedGlass => "Atmosphere · 10px frosted · 1px top rim · Spotlight",
        ButtonStyle::RaisedKeycap => "Tactile · 6px keycap · 1px rim + 2px lip · Detent",
        ButtonStyle::HardOffsetBlock => "Swiss · 0px 2px ink · 3px hard shadow · Offset Press",
    }
}

const fn switch_style_summary(style: SwitchStyle) -> &'static str {
    match style {
        SwitchStyle::MechanicalCompact => "4px mechanical track · chamfered thumb · 130ms",
        SwitchStyle::MaterialElastic => "M3 pill · elastic velocity stretch + check · 280ms",
        SwitchStyle::EditorialInk => "Hollow 1.5px warm ink outline · circular dot · 210ms",
        SwitchStyle::FrostedGlass => "Frosted glass track · 1px top rim · pearl glow · 200ms",
        SwitchStyle::HardwareRocker => "44×22px anodized rocker · beveled cap + LED · 110ms",
        SwitchStyle::BrutalistToggle => "42×22px 0px 2px ink frame · block + shadow · 90ms",
    }
}

const fn feedback_signature_summary(sig: InteractionSignature) -> &'static str {
    match sig {
        InteractionSignature::MechanicalCrisp => "Instant 1px crisp accent outline; zero ripple",
        InteractionSignature::ElasticRipple => "Click-origin ink ripple + spring press rebound",
        InteractionSignature::InkCrossFade => "Calm 2px bottom ink underline reveal + soft wash",
        InteractionSignature::SpecularSpotlight => "Cursor-tracking reveal glow + near-edge rim",
        InteractionSignature::PhysicalDetent => "Event-driven downward detent + hardware lock rim",
        InteractionSignature::HardOffsetPress => "Event-driven 2px ink hover + hard press shift",
    }
}

/// Renders all six [`ButtonStyle`] paradigms live side-by-side inside the Buttons card.
pub(super) fn render_button_styles_strip(
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let mut grid = div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .w_full()
        .min_w(px(0.0));

    for (idx, style) in ButtonStyle::ALL.into_iter().enumerate() {
        grid = grid.child(render_button_style_tile(
            idx,
            style,
            preset,
            mono_font,
            on_action.clone(),
        ));
    }

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child("6-ButtonStyle Side-by-Side Comparison"),
        )
        .child(grid)
}

fn render_button_style_tile(
    idx: usize,
    style: ButtonStyle,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let is_active = preset.style.button_style == style;
    let border = if is_active {
        color_with_alpha(colors.primary, 0.7)
    } else {
        color_with_alpha(colors.outline_variant, 0.55)
    };

    NorelSurface::new(SurfaceLevel::Low)
        .min_w(px(164.0))
        .flex_1()
        .p(px(10.0))
        .rounded(px(preset.style.radius.md))
        .border_1()
        .border_color(border)
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(6.0))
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
                        .text_size(px(11.0))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(button_style_summary(style)),
                )
                .child(render_button_style_actions(idx, style, on_action)),
        )
}

fn render_button_style_actions(
    idx: usize,
    style: ButtonStyle,
    on_action: DemoActionHandler,
) -> Div {
    let pri_handler = on_action.clone();
    let pri_msg: SharedString = format!("ButtonStyle ({}) Primary clicked", style.label()).into();
    let sec_msg: SharedString = format!("ButtonStyle ({}) Secondary clicked", style.label()).into();

    h_flex()
        .w_full()
        .flex_wrap()
        .gap(px(6.0))
        .pt(px(2.0))
        .child(
            NorelButton::new(("ctrl-bs-pri", idx))
                .primary()
                .small()
                .button_style(style)
                .label("Apply")
                .on_click(move |_, window, cx| {
                    pri_handler(DemoAction::ControlTriggered(pri_msg.clone()), window, cx)
                }),
        )
        .child(
            NorelButton::new(("ctrl-bs-sec", idx))
                .secondary()
                .small()
                .button_style(style)
                .label("Action")
                .on_click(move |_, window, cx| {
                    on_action(DemoAction::ControlTriggered(sec_msg.clone()), window, cx)
                }),
        )
}

/// Renders side-by-side active 6-style `NorelSwitch` and 6-signature `NorelFeedbackLayer` examples.
pub(super) fn render_norel_primitives_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let sw_handler = on_action.clone();
    let sw_style = preset.style.switch_style;
    let geom = switch_geometry(sw_style);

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
                                .min_w(px(230.0))
                                .flex_1()
                                .child(
                                    NorelSwitch::new("ctrl-norel-switch")
                                        .checked(state.controls_norel_switch)
                                        .label(format!("NorelSwitch ({})", sw_style.label()))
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
                                        .text_color(rgba_hsla(colors.primary))
                                        .child(format!(
                                            "{} · {:.0}×{:.0}px",
                                            sw_style.label(),
                                            geom.track_w,
                                            geom.track_h
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.caption_px))
                                        .text_color(rgba_hsla(colors.on_surface_muted))
                                        .child(switch_style_summary(sw_style)),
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
    let sig = preset.feedback.signature;

    NorelFeedbackLayer::new("ctrl-feedback-pad")
        .min_w(px(240.0))
        .flex_1()
        .corner_radius(radius)
        .on_click(move |_, window, cx| on_action(DemoAction::ControlsFeedbackClicked, window, cx))
        .child(
            NorelSurface::new(SurfaceLevel::Low)
                .w_full()
                .h_full()
                .flex_1()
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
                                        .child(format!("NorelFeedbackLayer · {}", sig.label())),
                                )
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.caption_px))
                                        .text_color(rgba_hsla(colors.on_surface_muted))
                                        .child(feedback_signature_summary(sig)),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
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
