//! Analytic spring tracks and `MotionSpec` / `FeedbackSpec` token cards for the Motion Lab.

use gpui_kit::base::spring;
use gpui_kit::component::{ActiveTheme as _, IconName, h_flex, v_flex};
use gpui_kit::{App, Div, ParentElement as _, SharedString, Styled as _, Window, div, px};
use norel_design::{DesignPreset, RgbaColor, SurfaceLevel};
use norel_ui::{NorelButton, NorelStableSlot, NorelSurface, switch_geometry};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_kv_row, render_section_label, rgba_hsla};

/// Renders the live `gpui_base::spring` impulse tracks (`spring_control` and `spring_move`).
pub(super) fn render_spring_tracks_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    window: &mut Window,
    cx: &mut App,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let motion_tokens = cx.theme().motion_tokens().clone();
    let reduced = cx.reduce_motion();

    let ctrl_target: f32 = if state.spring_impulse { 1.0 } else { 0.0 };
    let move_target_px: f32 = if state.spring_impulse { 148.0 } else { 0.0 };

    let ctrl_val = spring(
        "studio-motion-lab-control",
        ctrl_target,
        motion_tokens.spring_control,
        window,
        cx,
    );
    let move_px = spring(
        "studio-motion-lab-move",
        move_target_px,
        motion_tokens.spring_move,
        window,
        cx,
    );

    let ctrl_offset = (ctrl_val * 148.0).clamp(0.0, 156.0);
    let move_offset = move_px.clamp(0.0, 156.0);
    let ctrl_desc = format!(
        "{}ms · ζ={:.2}",
        preset.motion.spring_control.response_ms, preset.motion.spring_control.damping_ratio
    );
    let move_desc = format!(
        "{}ms · ζ={:.2}",
        preset.motion.spring_move.response_ms, preset.motion.spring_move.damping_ratio
    );

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(280.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(12.0))
                .min_w(px(0.0))
                .child(render_spring_lab_header(
                    preset,
                    state.spring_impulse,
                    reduced,
                    mono_font,
                    on_action,
                ))
                .child(render_spring_track(
                    "spring_control",
                    &ctrl_desc,
                    ctrl_offset,
                    colors.primary,
                    preset,
                    mono_font,
                ))
                .child(render_spring_track(
                    "spring_move",
                    &move_desc,
                    move_offset,
                    colors.secondary_container,
                    preset,
                    mono_font,
                )),
        )
}

fn render_spring_lab_header(
    preset: &DesignPreset,
    spring_impulse: bool,
    reduced: bool,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let toggle_btn = NorelButton::new("motion-lab-impulse-btn")
        .primary()
        .icon(IconName::Play)
        .stable_label(
            if spring_impulse {
                "Return Impulse"
            } else {
                "Fire Impulse"
            },
            ["Fire Impulse", "Return Impulse"],
        )
        .on_click(move |_, window, cx| on_action(DemoAction::ToggleSpringImpulse, window, cx));

    h_flex()
        .w_full()
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .child(toggle_btn)
        .child(
            NorelStableSlot::label(
                if reduced {
                    "instant snap"
                } else {
                    "analytic spring"
                },
                ["instant snap", "analytic spring"],
            )
            .end()
            .text_size(px(preset.style.typography.caption_px))
            .font_family(mono_font.clone())
            .text_color(rgba_hsla(preset.style.colors.on_surface_muted)),
        )
}

fn render_spring_track(
    name: &str,
    params: &str,
    offset_px: f32,
    puck_color: RgbaColor,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    h_flex()
        .w_full()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .child(
            v_flex()
                .flex_shrink_0()
                .gap(px(2.0))
                .child(
                    NorelStableSlot::label(name.to_string(), ["spring_control", "spring_move"])
                        .start()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface)),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(params.to_string()),
                ),
        )
        .child(
            div()
                .w(px(196.0))
                .h(px(26.0))
                .p(px(4.0))
                .rounded(px(preset.style.radius.pill))
                .bg(rgba_hsla(colors.surfaces.surface_container_high))
                .border_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.5))
                .child(
                    div()
                        .ml(px(offset_px))
                        .w(px(30.0))
                        .h(px(16.0))
                        .rounded(px(preset.style.radius.pill))
                        .bg(rgba_hsla(puck_color)),
                ),
        )
}

/// Renders the `MotionSpec` and `FeedbackSpec` token readouts.
pub(super) fn render_motion_spec_cards(
    preset: &DesignPreset,
    mono_font: &SharedString,
    effective_reduced: bool,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(render_motion_tokens_card(
            preset,
            mono_font,
            effective_reduced,
        ))
        .child(render_feedback_tokens_card(preset, mono_font))
}

fn render_motion_tokens_card(
    preset: &DesignPreset,
    mono_font: &SharedString,
    effective_reduced: bool,
) -> NorelSurface {
    let m = &preset.motion;
    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(230.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(4.0))
                .min_w(px(0.0))
                .child(render_section_label("MotionSpec Tokens", preset))
                .child(render_kv_row(
                    "Fast / Normal / Slow",
                    format!(
                        "{}ms / {}ms / {}ms",
                        m.duration_fast_ms, m.duration_normal_ms, m.duration_slow_ms
                    ),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Enter Bezier",
                    format!(
                        "({:.2}, {:.2}, {:.2}, {:.2})",
                        m.easing_enter.x1, m.easing_enter.y1, m.easing_enter.x2, m.easing_enter.y2
                    ),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Short / Medium Travel",
                    format!(
                        "{:.0}px / {:.0}px",
                        m.distance_short_px, m.distance_medium_px
                    ),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Effective Reduced",
                    if effective_reduced { "true" } else { "false" },
                    preset,
                    true,
                    mono_font,
                )),
        )
}

fn render_feedback_tokens_card(preset: &DesignPreset, mono_font: &SharedString) -> NorelSurface {
    let f = &preset.feedback;
    let sw = preset.style.switch_style;
    let geom = switch_geometry(sw);

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(230.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(4.0))
                .min_w(px(0.0))
                .child(render_section_label("FeedbackSpec Tokens", preset))
                .child(render_kv_row(
                    "Interaction Signature",
                    f.signature.label(),
                    preset,
                    false,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Ink Ripple / Timing",
                    format!(
                        "{} · {}ms · α={:.2}",
                        if f.ripple_enabled { "on" } else { "off" },
                        f.ripple_duration_ms,
                        f.ripple_alpha
                    ),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Spotlight Radius / Alpha",
                    format!(
                        "{:.0}px · α={:.2}",
                        f.spotlight_radius_px, f.spotlight_alpha
                    ),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Switch Style / Geom",
                    format!("{} ({:.0}×{:.0}px)", sw.label(), geom.track_w, geom.track_h),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Hover / Pressed Alpha",
                    format!("{:.2} / {:.2}", f.hover_opacity, f.pressed_opacity),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Focus Ring / Tint",
                    format!(
                        "{:.1}px · {}",
                        f.focus_ring_width_px,
                        if f.use_state_layer_tint {
                            "Primary"
                        } else {
                            "Neutral"
                        }
                    ),
                    preset,
                    true,
                    mono_font,
                )),
        )
}
