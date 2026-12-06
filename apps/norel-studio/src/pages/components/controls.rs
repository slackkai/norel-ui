//! Components / Controls & Inputs page.

use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::slider::Slider;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Disableable as _, Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{App, Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::NorelSurface;

use super::controls_primitives::render_norel_primitives_card;
use crate::pages::{ControlsEntities, DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{
    button_radius, color_with_alpha, control_size, render_page_header, render_section_label,
    rgba_hsla,
};

/// Renders the `Components / Controls & Inputs` page.
pub fn render_controls_and_inputs(
    preset: &DesignPreset,
    state: &StudioDemoState,
    entities: &ControlsEntities,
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
            "Upstream gpui-component controls synchronized to the active DesignPreset.",
            preset,
        ))
        .child(render_buttons_card(preset, state, on_action.clone()))
        .child(render_norel_primitives_card(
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
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let radius = button_radius(preset);

    let variants: [(&str, &str, ButtonVariant, bool); 8] = [
        ("btn-primary", "Primary", ButtonVariant::Primary, false),
        ("btn-default", "Default", ButtonVariant::Default, false),
        (
            "btn-secondary",
            "Secondary",
            ButtonVariant::Secondary,
            false,
        ),
        ("btn-ghost", "Ghost", ButtonVariant::Ghost, false),
        ("btn-success", "Success", ButtonVariant::Success, false),
        ("btn-warning", "Warning", ButtonVariant::Warning, false),
        ("btn-danger", "Danger", ButtonVariant::Danger, false),
        ("btn-disabled", "Disabled", ButtonVariant::Primary, true),
    ];

    let mut row = h_flex().w_full().flex_wrap().gap(px(8.0)).items_center();
    for (id, label, variant, disabled) in variants {
        let handler = on_action.clone();
        let event_msg: SharedString = format!("Button clicked: {label}").into();
        row = row.child(
            Button::new(id)
                .with_variant(variant)
                .with_size(size)
                .rounded(radius)
                .disabled(disabled)
                .label(label)
                .on_click(move |_, window, cx| {
                    handler(DemoAction::ControlTriggered(event_msg.clone()), window, cx)
                }),
        );
    }

    let icon_handler = on_action;
    row = row.child(
        Button::new("btn-icon-action")
            .outline()
            .with_size(size)
            .rounded(radius)
            .icon(IconName::Plus)
            .label("New Action")
            .on_click(move |_, window, cx| {
                icon_handler(
                    DemoAction::ControlTriggered("Button clicked: New Action".into()),
                    window,
                    cx,
                )
            }),
    );

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Buttons", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex().gap(px(12.0)).min_w(px(0.0)).child(row).child(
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
    let cb1 = on_action.clone();
    let cb2 = on_action.clone();
    let cb3 = on_action;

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
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .child(
                            Checkbox::new("ctrl-cb-strict")
                                .with_size(size)
                                .checked(state.checkbox_strict)
                                .label("Enforce WCAG contrast gate")
                                .on_change(move |v, window, cx| {
                                    cb1(DemoAction::SetCheckboxStrict(*v), window, cx)
                                }),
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
                                    cb3(DemoAction::CycleCheckboxMixed, window, cx)
                                }),
                        ),
                ),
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

fn render_inputs_card(
    preset: &DesignPreset,
    entities: &ControlsEntities,
    mono_font: &SharedString,
    cx: &App,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let current_text = entities.text_input.read(cx).value();
    let char_count = current_text.chars().count();

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Text Inputs & CJK IME", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .gap(px(12.0))
                        .min_w(px(0.0))
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .min_w(px(0.0))
                                .child(
                                    h_flex()
                                        .w_full()
                                        .gap(px(8.0))
                                        .items_center()
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_size(px(preset.style.typography.caption_px))
                                                .text_color(rgba_hsla(colors.on_surface_muted))
                                                .child("Single-line Input (prefix icon + clear)"),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .text_right()
                                                .whitespace_nowrap()
                                                .text_size(px(preset.style.typography.caption_px))
                                                .font_family(mono_font.clone())
                                                .text_color(rgba_hsla(colors.on_surface_muted))
                                                .child(format!("{char_count} chars")),
                                        ),
                                )
                                .child(
                                    Input::new(&entities.text_input)
                                        .with_size(size)
                                        .prefix(
                                            Icon::new(IconName::Search)
                                                .small()
                                                .text_color(rgba_hsla(colors.on_surface_muted)),
                                        )
                                        .cleanable(true),
                                ),
                        )
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.caption_px))
                                        .text_color(rgba_hsla(colors.on_surface_muted))
                                        .child("Multi-line Textarea"),
                                )
                                .child(
                                    Textarea::new(&entities.notes_textarea)
                                        .with_size(size)
                                        .h(px(84.0)),
                                ),
                        ),
                ),
        )
}
