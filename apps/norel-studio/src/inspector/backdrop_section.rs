//! Backdrop capability switcher and live host fallback diagnostics inside the Inspector.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{
    BackdropCapability, BackdropFallbackReason, DesignPreset, PlatformCapabilities, PlatformKind,
};

use super::controls::{inspector_inset_box, render_segmented_row, section_title};
use super::{InspectorAction, InspectorHandler, InspectorState};
use crate::theme_ext::rgba_hsla;

/// Renders the Inspector Backdrop mode selector and live host/fallback diagnostics card.
pub(super) fn render_backdrop_section(
    state: &InspectorState,
    preset: &DesignPreset,
    effective_backdrop: BackdropCapability,
    fallback_reason: BackdropFallbackReason,
    mono_font: &SharedString,
    serif_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let requested = state.config.requested_backdrop;
    let translucent = effective_backdrop.is_translucent();
    let selector = render_backdrop_selector(state.capabilities.platform, requested, on_action);
    let diagnostics = render_backdrop_diagnostics(
        state.capabilities,
        effective_backdrop,
        fallback_reason,
        preset,
        mono_font,
    );

    let effective_color = if translucent {
        rgba_hsla(colors.primary)
    } else {
        rgba_hsla(colors.on_surface_muted)
    };

    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(section_title("Backdrop", preset, serif_font).flex_shrink_0())
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(effective_color)
                        .whitespace_nowrap()
                        .child(effective_backdrop.label()),
                ),
        )
        .child(selector)
        .child(diagnostics)
}

fn render_backdrop_selector(
    platform: PlatformKind,
    requested: BackdropCapability,
    on_action: InspectorHandler,
) -> Div {
    if matches!(platform, PlatformKind::MacOs) {
        let items = [
            (
                BackdropCapability::Opaque.label(),
                requested == BackdropCapability::Opaque,
                InspectorAction::SetBackdrop(BackdropCapability::Opaque),
            ),
            (
                BackdropCapability::Vibrancy.label(),
                requested == BackdropCapability::Vibrancy,
                InspectorAction::SetBackdrop(BackdropCapability::Vibrancy),
            ),
        ];
        return div().w_full().min_w(px(0.0)).child(render_segmented_row(
            "inspector-backdrop-mac",
            &items,
            on_action,
        ));
    }

    let row0 = [
        (
            BackdropCapability::Opaque.label(),
            requested == BackdropCapability::Opaque,
            InspectorAction::SetBackdrop(BackdropCapability::Opaque),
        ),
        (
            BackdropCapability::Mica.label(),
            requested == BackdropCapability::Mica,
            InspectorAction::SetBackdrop(BackdropCapability::Mica),
        ),
    ];
    let row1 = [
        (
            BackdropCapability::MicaAlt.label(),
            requested == BackdropCapability::MicaAlt,
            InspectorAction::SetBackdrop(BackdropCapability::MicaAlt),
        ),
        (
            BackdropCapability::Acrylic.label(),
            requested == BackdropCapability::Acrylic,
            InspectorAction::SetBackdrop(BackdropCapability::Acrylic),
        ),
    ];

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(4.0))
        .child(render_segmented_row(
            "inspector-backdrop-r0",
            &row0,
            on_action.clone(),
        ))
        .child(render_segmented_row(
            "inspector-backdrop-r1",
            &row1,
            on_action,
        ))
}

fn render_backdrop_diagnostics(
    caps: PlatformCapabilities,
    effective: BackdropCapability,
    reason: BackdropFallbackReason,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let caption = px(preset.style.typography.caption_px);
    let translucent = effective.is_translucent();
    let effective_fg = if translucent {
        rgba_hsla(colors.primary)
    } else {
        rgba_hsla(colors.on_surface)
    };

    inspector_inset_box(preset, translucent)
        .p(px(8.0))
        .gap(px(4.0))
        .child(diag_row(
            "Host",
            format_host_os_summary(caps),
            preset,
            mono_font,
            rgba_hsla(colors.on_surface),
        ))
        .child(diag_row(
            "OS Flags",
            format_os_flags_summary(caps),
            preset,
            mono_font,
            rgba_hsla(colors.on_surface_muted),
        ))
        .child(diag_row(
            "Effective",
            effective.label(),
            preset,
            mono_font,
            effective_fg,
        ))
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .pt(px(2.0))
                .text_size(caption)
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(reason.description()),
        )
}

fn diag_row(
    label: &'static str,
    value: impl Into<SharedString>,
    preset: &DesignPreset,
    mono_font: &SharedString,
    value_color: gpui_kit::Hsla,
) -> Div {
    let colors = &preset.style.colors;
    let caption = px(preset.style.typography.caption_px);
    h_flex()
        .w_full()
        .min_w(px(0.0))
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .flex_shrink_0()
                .text_size(caption)
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(label),
        )
        .child(
            div().min_w(px(0.0)).overflow_hidden().child(
                div()
                    .text_size(caption)
                    .font_family(mono_font.clone())
                    .text_color(value_color)
                    .truncate()
                    .child(value.into()),
            ),
        )
}

/// Formats a compact host OS + optional Windows build readout for Inspector diagnostics.
#[must_use]
pub(super) fn format_host_os_summary(caps: PlatformCapabilities) -> String {
    match caps.os_build_number {
        Some(build) => format!("{} · Build {build}", caps.platform.display_name()),
        None => caps.platform.display_name().to_string(),
    }
}

/// Formats OS transparency and high-contrast accessibility flags for Inspector diagnostics.
#[must_use]
pub(super) fn format_os_flags_summary(caps: PlatformCapabilities) -> String {
    let transparency = if caps.transparency_enabled {
        "On"
    } else {
        "Off"
    };
    let high_contrast = if caps.high_contrast { "On" } else { "Off" };
    format!("Trans {transparency} · HC {high_contrast}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_and_flag_formatters_surface_build_transparency_and_high_contrast() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        assert_eq!(format_host_os_summary(win11), "Windows · Build 26100");
        assert_eq!(format_os_flags_summary(win11), "Trans On · HC Off");

        let win_hc = PlatformCapabilities::windows_runtime(22_621, true, false);
        assert_eq!(format_host_os_summary(win_hc), "Windows · Build 22621");
        assert_eq!(format_os_flags_summary(win_hc), "Trans Off · HC On");

        let mac = PlatformCapabilities::for_platform(PlatformKind::MacOs);
        assert_eq!(format_host_os_summary(mac), "macOS");
        assert_eq!(format_os_flags_summary(mac), "Trans On · HC Off");
    }
}
