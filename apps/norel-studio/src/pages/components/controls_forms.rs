//! Interactive Form Controls & Selection Kit (`NorelSegmentedControl`, `NorelField`,
//! `NorelCheckbox`, `NorelRadioGroup`, `NorelStepper`) and 6-style `NorelInputFrame` /
//! `NorelTextareaFrame` cards for `Components / Controls & Inputs`.

use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{App, Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, InputStyle, SurfaceLevel};
use norel_ui::{
    NorelCheckbox, NorelDivider, NorelField, NorelInputFrame, NorelRadioGroup, NorelRadioOption,
    NorelSegmentItem, NorelSegmentedControl, NorelStepper, NorelSurface, NorelSwitch,
    NorelTextareaFrame,
};

use crate::pages::{ControlsEntities, DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{control_size, render_section_label, rgba_hsla};

/// Renders the Form Controls & Selection Kit showcase card.
pub(super) fn render_form_controls_kit_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;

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
                .child(render_section_label(
                    "Form Controls & Selection Kit",
                    preset,
                ))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!(
                            "{} · {}",
                            preset.style.card_style.label(),
                            preset.style.input_style.label()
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
                        .w_full()
                        .min_w(px(0.0))
                        .gap(px(14.0))
                        .child(render_segmented_and_stepper_row(
                            preset,
                            state,
                            on_action.clone(),
                        ))
                        .child(NorelDivider::horizontal())
                        .child(render_checkbox_and_radio_row(preset, state, on_action)),
                ),
        )
}

fn render_segmented_and_stepper_row(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let seg_handler = on_action.clone();
    let err_handler = on_action.clone();
    let step_handler = on_action;

    let seg_items = vec![
        NorelSegmentItem::new("compact", "Compact").icon(IconName::Menu),
        NorelSegmentItem::new("balanced", "Balanced").icon(IconName::Settings2),
        NorelSegmentItem::new("spacious", "Spacious").icon(IconName::Frame),
    ];

    let segment_control = NorelSegmentedControl::new(
        "controls-kit-segment",
        seg_items,
        state.controls_segment.clone(),
    )
    .on_change(move |value, window, cx| {
        seg_handler(DemoAction::SetControlsSegment(value.clone()), window, cx)
    });

    let field_error = state.controls_field_show_error.then(|| {
        SharedString::from(
            "Validation error: profile preset conflicts with locked workspace policy.",
        )
    });

    let segmented_field = NorelField::new("Workspace Layout Profile", segment_control)
        .required(true)
        .helper("Morphs across Hairline, Tonal, Paper, Glass, Beveled Chassis, and Swiss Grid.")
        .optional_error(field_error);

    let stepper_control = NorelStepper::new("controls-kit-stepper", state.controls_stepper_value)
        .min(4.0)
        .max(48.0)
        .step(2.0)
        .precision(0)
        .suffix(" px")
        .aria_label("Workspace step count")
        .on_change(move |next, window, cx| {
            step_handler(DemoAction::SetControlsStepper(next), window, cx)
        });

    let stepper_field = NorelField::new("Grid Gutter Spacing", stepper_control)
        .helper("Width-stabilized readout prevents sibling layout jitter across digits.");

    div()
        .flex()
        .flex_wrap()
        .gap(px(16.0))
        .w_full()
        .min_w(px(0.0))
        .child(
            v_flex()
                .flex_1()
                .min_w(px(240.0))
                .gap(px(10.0))
                .child(segmented_field)
                .child(
                    NorelSwitch::new("controls-field-error-toggle")
                        .checked(state.controls_field_show_error)
                        .label("Simulate field validation error")
                        .on_change(move |next, _, window, cx| {
                            err_handler(DemoAction::ToggleControlsFieldError(next), window, cx)
                        }),
                ),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w(px(220.0))
                .gap(px(8.0))
                .child(stepper_field)
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(preset.style.colors.on_surface_muted))
                        .child(format!(
                            "Active profile: {} · Gutter: {:.0} px",
                            state.controls_segment, state.controls_stepper_value
                        )),
                ),
        )
}

fn render_checkbox_and_radio_row(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(16.0))
        .w_full()
        .min_w(px(0.0))
        .child(render_norel_checkbox_column(
            preset,
            state,
            on_action.clone(),
        ))
        .child(render_norel_radio_column(preset, state, on_action))
}

fn render_norel_checkbox_column(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let cb_strict = on_action.clone();
    let cb_telemetry = on_action.clone();
    let cb_mixed = on_action;

    v_flex()
        .flex_1()
        .min_w(px(230.0))
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(preset.style.colors.on_surface))
                .child("NorelCheckbox (Checked / Unchecked / Indeterminate)"),
        )
        .child(
            NorelCheckbox::new("controls-kit-cb-strict")
                .checked(state.checkbox_strict)
                .label("Enforce WCAG contrast gate")
                .description("Checks foreground and surface tokens across all six presets.")
                .on_change(move |next, _, window, cx| {
                    cb_strict(DemoAction::SetCheckboxStrict(next), window, cx)
                }),
        )
        .child(
            NorelCheckbox::new("controls-kit-cb-telemetry")
                .checked(state.checkbox_telemetry)
                .label("Overlay responsive spacing metrics")
                .description("Displays adaptive breakpoint and padding dimensions.")
                .on_change(move |next, _, window, cx| {
                    cb_telemetry(DemoAction::SetCheckboxTelemetry(next), window, cx)
                }),
        )
        .child(
            NorelCheckbox::new("controls-kit-cb-mixed")
                .checked(state.checkbox_mixed)
                .indeterminate(!state.checkbox_mixed)
                .label("Partial design-token sync")
                .description("Indeterminate minus state toggles cleanly to checked.")
                .on_change(move |_, _, window, cx| {
                    cb_mixed(DemoAction::CycleCheckboxMixed, window, cx)
                }),
        )
        .child(
            NorelCheckbox::new("controls-kit-cb-disabled")
                .checked(true)
                .disabled(true)
                .label("Locked enterprise policy (disabled)"),
        )
}

fn render_norel_radio_column(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let vertical_handler = on_action.clone();
    let horizontal_handler = on_action;

    let vertical_options = vec![
        NorelRadioOption::new("system", "Follow System Appearance")
            .description("Synchronizes automatically with host light or dark mode."),
        NorelRadioOption::new("light", "Daylight Anodized / Paper")
            .description("High-luminance matte surfaces with crisp ink contrast."),
        NorelRadioOption::new("dark", "Low-Glare Studio Dark")
            .description("Calibrated charcoal and OLED surfaces for extended focus."),
    ];

    let horizontal_options = vec![
        NorelRadioOption::new("system", "System"),
        NorelRadioOption::new("light", "Light"),
        NorelRadioOption::new("dark", "Dark"),
    ];

    v_flex()
        .flex_1()
        .min_w(px(230.0))
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(preset.style.colors.on_surface))
                .child("NorelRadioGroup (Vertical with Descriptions)"),
        )
        .child(
            NorelRadioGroup::new(
                "controls-kit-radio-vertical",
                vertical_options,
                state.controls_radio.clone(),
            )
            .vertical()
            .on_change(move |value, window, cx| {
                vertical_handler(DemoAction::SetControlsRadio(value.clone()), window, cx)
            }),
        )
        .child(
            div()
                .pt(px(2.0))
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(preset.style.colors.on_surface))
                .child("NorelRadioGroup (Horizontal Compact)"),
        )
        .child(
            NorelRadioGroup::new(
                "controls-kit-radio-horizontal",
                horizontal_options,
                state.controls_radio.clone(),
            )
            .horizontal()
            .on_change(move |value, window, cx| {
                horizontal_handler(DemoAction::SetControlsRadio(value.clone()), window, cx)
            }),
        )
}

const fn input_style_description(style: InputStyle) -> &'static str {
    match style {
        InputStyle::CrispBox => "4px recessed box with crisp 1px hairline border",
        InputStyle::FilledPill => {
            "999px borderless tonal pill (12px cap on multiline) with focus ring"
        }
        InputStyle::UnderlineRule => "Zero-box transparent field with bottom-only warm ink rule",
        InputStyle::GlassField => "10px translucent frosted glass well with 1px curved top sheen",
        InputStyle::RecessedWell => {
            "6px machined recessed well with top inner shadow and bottom sheen"
        }
        InputStyle::BoldGridBox => {
            "0px 2px solid ink grid box with 2px accent hard offset on focus"
        }
    }
}

/// Renders the `NorelInputFrame` and `NorelTextareaFrame` card across all six `InputStyle`s.
pub(super) fn render_inputs_card(
    preset: &DesignPreset,
    entities: &ControlsEntities,
    mono_font: &SharedString,
    cx: &App,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let input_style = preset.style.input_style;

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
                        .child(render_single_line_input_section(
                            preset, entities, size, mono_font, cx,
                        ))
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.caption_px))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgba_hsla(colors.on_surface))
                                        .child(format!(
                                            "NorelTextareaFrame · {}",
                                            input_style.label()
                                        )),
                                )
                                .child(
                                    NorelTextareaFrame::new(&entities.notes_textarea)
                                        .with_size(size)
                                        .height(px(84.0)),
                                ),
                        ),
                ),
        )
}

fn render_single_line_input_section(
    preset: &DesignPreset,
    entities: &ControlsEntities,
    size: gpui_kit::component::Size,
    mono_font: &SharedString,
    cx: &App,
) -> Div {
    let colors = &preset.style.colors;
    let input_style = preset.style.input_style;
    let char_count = entities.text_input.read(cx).value().chars().count();

    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap(px(8.0))
                .items_center()
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba_hsla(colors.on_surface))
                        .child(format!("NorelInputFrame · {}", input_style.label())),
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
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(input_style_description(input_style)),
        )
        .child(
            NorelInputFrame::new(&entities.text_input)
                .with_size(size)
                .prefix(
                    Icon::new(IconName::Search)
                        .small()
                        .text_color(rgba_hsla(colors.on_surface_muted)),
                )
                .cleanable(true),
        )
}
