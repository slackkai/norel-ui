//! Input and slider bindings shared by host and sample preferences.
use super::*;
pub(super) fn build_slider(
    id: SettingId,
    model: &SettingsModel,
    cx: &mut Context<SettingsPattern>,
) -> Entity<SliderState> {
    let (min, max, step) = match setting_descriptor(id).kind {
        SettingKind::Slider { min, max, step, .. } => (min, max, step),
        _ => (0.0, 100.0, 1.0),
    };
    let initial = model.number_value(id);
    cx.new(|_| {
        SliderState::new()
            .min(min)
            .max(max)
            .step(step)
            .default_value(initial)
    })
}

pub(super) fn build_text_input(
    id: SettingId,
    model: &SettingsModel,
    window: &mut Window,
    cx: &mut Context<SettingsPattern>,
) -> Entity<InputState> {
    let placeholder = match setting_descriptor(id).kind {
        SettingKind::Text { placeholder } => placeholder,
        _ => "",
    };
    let initial = model.text_value(id).to_string();
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(placeholder)
            .default_value(initial)
    })
}

pub(super) fn subscribe_slider(
    id: SettingId,
    slider: &Entity<SliderState>,
    window: &mut Window,
    cx: &mut Context<SettingsPattern>,
) -> Subscription {
    cx.subscribe_in(
        slider,
        window,
        move |this, _, event: &SliderEvent, window, cx| match event {
            SliderEvent::Change(val) | SliderEvent::Release(val) => {
                let prev = this.model.value(id).clone();
                this.model.set_number(id, val.end());
                this.finish_draft_edit(id, &prev, window, cx);
            }
        },
    )
}

pub(super) fn subscribe_text(
    id: SettingId,
    input: &Entity<InputState>,
    window: &mut Window,
    cx: &mut Context<SettingsPattern>,
) -> Subscription {
    cx.subscribe_in(
        input,
        window,
        move |this, state, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::Change) {
                let prev = this.model.value(id).clone();
                this.model.set_text(id, state.read(cx).value().to_string());
                this.finish_draft_edit(id, &prev, window, cx);
            }
        },
    )
}

pub(super) fn sync_controls(
    pattern: &mut SettingsPattern,
    window: &mut Window,
    cx: &mut Context<SettingsPattern>,
) {
    let ui_scale = pattern.model.number_value(SettingId::UiScale);
    let autosave = pattern.model.number_value(SettingId::AutosaveDelayMs);
    let timeout = pattern.model.number_value(SettingId::TimeoutSecs);
    let chord = pattern.model.text_value(SettingId::ChordPrefix).to_string();
    let proxy = pattern
        .model
        .text_value(SettingId::ProxyEndpoint)
        .to_string();

    if (pattern.ui_scale_slider.read(cx).value().end() - ui_scale).abs() > f32::EPSILON {
        pattern
            .ui_scale_slider
            .update(cx, |s, cx| s.set_value(ui_scale, window, cx));
    }
    if (pattern.autosave_slider.read(cx).value().end() - autosave).abs() > f32::EPSILON {
        pattern
            .autosave_slider
            .update(cx, |s, cx| s.set_value(autosave, window, cx));
    }
    if (pattern.timeout_slider.read(cx).value().end() - timeout).abs() > f32::EPSILON {
        pattern
            .timeout_slider
            .update(cx, |s, cx| s.set_value(timeout, window, cx));
    }
    if pattern.chord_input.read(cx).value().as_str() != chord {
        pattern
            .chord_input
            .update(cx, |i, cx| i.set_value(chord, window, cx));
    }
    if pattern.proxy_input.read(cx).value().as_str() != proxy {
        pattern
            .proxy_input
            .update(cx, |i, cx| i.set_value(proxy, window, cx));
    }
    cx.notify();
}
