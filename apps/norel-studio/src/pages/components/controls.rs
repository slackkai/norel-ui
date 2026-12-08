//! Components / Controls & Inputs page.

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Disableable as _, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{App, Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelButton, NorelButtonVariant, NorelSurface};

use super::controls_desktop::render_controls_desktop_section;
use super::controls_forms::{render_form_controls_kit_card, render_inputs_card};
use super::controls_primitives::{render_button_styles_strip, render_norel_primitives_card};
use crate::pages::{
    ControlsEntities, DateTimeColorEntities, DemoAction, DemoActionHandler, StudioDemoState,
};
use crate::theme_ext::{
    color_with_alpha, control_size, render_page_header, render_section_label, rgba_hsla,
};

const BUTTON_VARIANTS: [(&str, &str, NorelButtonVariant, bool, bool); 9] = [
    (
        "btn-primary",
        "Primary",
        NorelButtonVariant::Primary,
        false,
        false,
    ),
    (
        "btn-secondary",
        "Secondary",
        NorelButtonVariant::Secondary,
        false,
        false,
    ),
    (
        "btn-outline",
        "Outline",
        NorelButtonVariant::Outline,
        false,
        false,
    ),
    (
        "btn-ghost",
        "Ghost",
        NorelButtonVariant::Ghost,
        false,
        false,
    ),
    (
        "btn-selected",
        "Selected",
        NorelButtonVariant::Secondary,
        false,
        true,
    ),
    (
        "btn-success",
        "Success",
        NorelButtonVariant::Success,
        false,
        false,
    ),
    (
        "btn-warning",
        "Warning",
        NorelButtonVariant::Warning,
        false,
        false,
    ),
    (
        "btn-danger",
        "Danger",
        NorelButtonVariant::Danger,
        false,
        false,
    ),
    (
        "btn-disabled",
        "Disabled",
        NorelButtonVariant::Primary,
        true,
        false,
    ),
];

/// Renders the `Components / Controls & Inputs` page.
pub fn render_controls_and_inputs(
    preset: &DesignPreset,
    state: &StudioDemoState,
    entities: &ControlsEntities,
    desktop: &DateTimeColorEntities,
    mono_font: &SharedString,
    cx: &App,
    on_action: DemoActionHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Controls & Inputs",
            "Adaptive 8-language NorelButton, NorelSwitch, NorelFeedbackLayer, Date/Time/Color pickers, NorelRating, Form Controls, NorelInputFrame, and NorelTextareaFrame.",
            preset,
        ))
        .child(render_buttons_card(preset, state, mono_font, on_action.clone()))
        .child(render_norel_primitives_card(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_controls_desktop_section(
            preset,
            state,
            desktop,
            mono_font,
            on_action.clone(),
        ))
        .child(render_form_controls_kit_card(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_selection_and_slider_row(
            preset, state, entities, mono_font, cx, on_action,
        ))
        .child(render_inputs_card(preset, entities, mono_font, cx))
}

fn render_buttons_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let row = render_buttons_variant_row(preset, on_action.clone());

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
                .child(render_section_label("NorelButton Variants", preset))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!(
                            "{} · {}",
                            preset.style.button_style.label(),
                            preset.feedback.signature.label()
                        )),
                ),
        )
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .gap(px(12.0))
                        .min_w(px(0.0))
                        .child(row)
                        .child(
                            div()
                                .h(px(1.0))
                                .w_full()
                                .bg(color_with_alpha(colors.outline_variant, 0.45)),
                        )
                        .child(render_button_styles_strip(preset, mono_font, on_action))
                        .child(
                            div()
                                .w_full()
                                .h(px(18.0))
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .truncate()
                                .child(state.last_control_event.clone()),
                        ),
                ),
        )
}

fn render_buttons_variant_row(preset: &DesignPreset, on_action: DemoActionHandler) -> Div {
    let style_label = preset.style.button_style.label();
    let mut row = h_flex().w_full().flex_wrap().gap(px(8.0)).items_center();

    for (id, label, variant, disabled, selected) in BUTTON_VARIANTS {
        let handler = on_action.clone();
        let event_msg: SharedString =
            format!("NorelButton ({style_label}) clicked: {label}").into();
        row = row.child(
            NorelButton::new(id)
                .variant(variant)
                .disabled(disabled)
                .selected(selected)
                .label(label)
                .on_click(move |_, window, cx| {
                    handler(DemoAction::ControlTriggered(event_msg.clone()), window, cx)
                }),
        );
    }

    row.child(
        NorelButton::new("btn-icon-action")
            .outline()
            .icon(IconName::Plus)
            .label("New Action")
            .on_click(move |_, window, cx| {
                on_action(
                    DemoAction::ControlTriggered("NorelButton clicked: New Action".into()),
                    window,
                    cx,
                )
            }),
    )
}

fn render_selection_and_slider_row(
    preset: &DesignPreset,
    state: &StudioDemoState,
    entities: &ControlsEntities,
    mono_font: &SharedString,
    cx: &App,
    on_action: DemoActionHandler,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(render_toggles_card(preset, state, on_action))
        .child(render_slider_card(preset, entities, mono_font, cx))
}

fn render_toggles_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let sw1 = on_action.clone();
    let sw2 = on_action.clone();

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(230.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(12.0))
                .min_w(px(0.0))
                .child(render_section_label("Switches & Checkboxes", preset))
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .child(
                            Switch::new("ctrl-sw-primary")
                                .with_size(size)
                                .checked(state.switch_primary)
                                .label("Live theme synchronization")
                                .on_change(move |v, window, cx| {
                                    sw1(DemoAction::SetSwitchPrimary(*v), window, cx)
                                }),
                        )
                        .child(
                            Switch::new("ctrl-sw-notif")
                                .with_size(size)
                                .checked(state.switch_notifications)
                                .label("Desktop notifications")
                                .on_change(move |v, window, cx| {
                                    sw2(DemoAction::SetSwitchNotifications(*v), window, cx)
                                }),
                        )
                        .child(
                            Switch::new("ctrl-sw-disabled")
                                .with_size(size)
                                .checked(true)
                                .disabled(true)
                                .label("Locked policy (disabled)"),
                        ),
                )
                .child(
                    div()
                        .h(px(1.0))
                        .w_full()
                        .bg(color_with_alpha(colors.outline_variant, 0.5)),
                )
                .child(render_checkbox_group(size, state, on_action)),
        )
}

fn render_checkbox_group(
    size: gpui_kit::component::Size,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let cb1 = on_action.clone();
    let cb2 = on_action.clone();

    v_flex()
        .gap(px(8.0))
        .child(
            Checkbox::new("ctrl-cb-strict")
                .with_size(size)
                .checked(state.checkbox_strict)
                .label("Enforce WCAG contrast gate")
                .on_change(move |v, window, cx| cb1(DemoAction::SetCheckboxStrict(*v), window, cx)),
        )
        .child(
            Checkbox::new("ctrl-cb-telemetry")
                .with_size(size)
                .checked(state.checkbox_telemetry)
                .label("Include layout timing metrics")
                .on_change(move |v, window, cx| {
                    cb2(DemoAction::SetCheckboxTelemetry(*v), window, cx)
                }),
        )
        .child(
            Checkbox::new("ctrl-cb-mixed")
                .with_size(size)
                .checked(state.checkbox_mixed)
                .indeterminate(!state.checkbox_mixed)
                .label("Mixed selection state")
                .on_change(move |_, window, cx| {
                    on_action(DemoAction::CycleCheckboxMixed, window, cx)
                }),
        )
}

fn render_slider_card(
    preset: &DesignPreset,
    entities: &ControlsEntities,
    mono_font: &SharedString,
    cx: &App,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let slider_val = entities.slider_state.read(cx).value().end();

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(230.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(14.0))
                .min_w(px(0.0))
                .child(
                    h_flex()
                        .w_full()
                        .gap(px(8.0))
                        .items_center()
                        .child(render_section_label("Range Slider", preset).flex_shrink_0())
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_right()
                                .whitespace_nowrap()
                                .text_size(px(preset.style.typography.mono_px))
                                .font_family(mono_font.clone())
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_hsla(colors.primary))
                                .child(format!("{slider_val:.0}%")),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .py(px(6.0))
                        .child(Slider::new(&entities.slider_state)),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(
                            "Drag thumb or use arrow keys; hover ring animates via spring_control.",
                        ),
                ),
        )
}
