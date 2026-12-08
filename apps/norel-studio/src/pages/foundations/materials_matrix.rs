//! Live host capability telemetry and multi-platform backdrop fallback matrix
//! for `Foundations / Styles & Materials`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{
    BackdropCapability, BackdropFallbackReason, DesignPreset, PlatformCapabilities, PlatformKind,
    SurfaceLevel, ThemeMode, WINDOWS_MICA_MIN_BUILD,
};
use norel_ui::NorelSurface;

use crate::theme_ext::{color_with_alpha, render_kv_row, render_section_label, rgba_hsla};

/// One evaluated row in the cross-platform backdrop degradation matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FallbackMatrixRow {
    pub environment: &'static str,
    pub requested: BackdropCapability,
    pub mode: ThemeMode,
    pub resolved: BackdropCapability,
    pub reason: BackdropFallbackReason,
}

/// Evaluates canonical cross-platform environments against `PlatformCapabilities::explain_backdrop`.
#[must_use]
pub(super) fn build_platform_fallback_matrix() -> Vec<FallbackMatrixRow> {
    let win11_ready = PlatformCapabilities::windows_runtime(26_100, false, true);
    let win11_hc = PlatformCapabilities::windows_runtime(26_100, true, true);
    let win11_no_trans = PlatformCapabilities::windows_runtime(26_100, false, false);
    let win10 = PlatformCapabilities::windows_runtime(19_045, false, true);
    let macos = PlatformCapabilities::for_platform(PlatformKind::MacOs);
    let linux = PlatformCapabilities::for_platform(PlatformKind::Linux);
    let android = PlatformCapabilities::for_platform(PlatformKind::Android);

    let cases = [
        (
            "Win 11 22H2+ (26100)",
            win11_ready,
            BackdropCapability::Mica,
            ThemeMode::Dark,
        ),
        (
            "Win 11 22H2+ (OLED)",
            win11_ready,
            BackdropCapability::Mica,
            ThemeMode::Oled,
        ),
        (
            "Win 11 High Contrast",
            win11_hc,
            BackdropCapability::Mica,
            ThemeMode::Dark,
        ),
        (
            "Win 11 Transparency Off",
            win11_no_trans,
            BackdropCapability::Acrylic,
            ThemeMode::Dark,
        ),
        (
            "Win 10 Legacy (19045)",
            win10,
            BackdropCapability::Mica,
            ThemeMode::Dark,
        ),
        (
            "macOS Desktop",
            macos,
            BackdropCapability::Vibrancy,
            ThemeMode::Dark,
        ),
        (
            "Linux (Wayland / X11)",
            linux,
            BackdropCapability::Acrylic,
            ThemeMode::Dark,
        ),
        (
            "Android Touch Baseline",
            android,
            BackdropCapability::Mica,
            ThemeMode::Dark,
        ),
    ];

    cases
        .into_iter()
        .map(|(environment, caps, requested, mode)| {
            let (resolved, reason) = caps.explain_backdrop(requested, mode);
            FallbackMatrixRow {
                environment,
                requested,
                mode,
                resolved,
                reason,
            }
        })
        .collect()
}

/// Formats a concise active-language telemetry readout across all 8 presets
/// (including `Terminal` Mono UI and `Ceramic` `Soft Sculpted` elevation).
#[must_use]
pub(super) fn preset_language_profile_summary(preset: &DesignPreset) -> String {
    let style = &preset.style;
    let typo = if style.use_mono_ui {
        "Mono UI"
    } else if style.use_serif_headings {
        "Serif Headings"
    } else {
        "Sans UI"
    };
    format!(
        "{} · {} · {} · {typo}",
        preset.display_name(),
        style.shell_layout.label(),
        style.card_shadow.label()
    )
}

/// Renders the live host capability readout alongside the cross-platform fallback matrix.
pub(super) fn render_host_and_fallback_matrix(
    preset: &DesignPreset,
    caps: PlatformCapabilities,
    effective_backdrop: BackdropCapability,
    fallback_reason: BackdropFallbackReason,
    mono_font: &SharedString,
) -> Div {
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(12.0))
        .child(render_live_host_card(
            preset,
            caps,
            effective_backdrop,
            fallback_reason,
            mono_font,
        ))
        .child(render_fallback_matrix_card(preset, mono_font))
}

fn live_host_telemetry_rows(
    preset: &DesignPreset,
    caps: PlatformCapabilities,
    effective_backdrop: BackdropCapability,
) -> [(&'static str, String); 5] {
    let host_summary = match caps.os_build_number {
        Some(build) => format!(
            "{} · Build {build} (Mica >= {WINDOWS_MICA_MIN_BUILD})",
            caps.platform.display_name()
        ),
        None => format!(
            "{} · Baseline capability profile",
            caps.platform.display_name()
        ),
    };
    let on_off = |enabled: bool| if enabled { "ON" } else { "OFF" };

    [
        ("Host OS & Build", host_summary),
        (
            "Active Language Profile",
            preset_language_profile_summary(preset),
        ),
        (
            "Requested -> Effective",
            format!(
                "{} -> {}",
                preset.config.requested_backdrop.label(),
                effective_backdrop.label()
            ),
        ),
        (
            "OS Transparency / High Contrast",
            format!(
                "Transparency: {} · High Contrast: {}",
                on_off(caps.transparency_enabled),
                on_off(caps.high_contrast)
            ),
        ),
        (
            "Supported Materials",
            format!(
                "Mica={} · MicaAlt={} · Acrylic={} · Vibrancy={}",
                caps.supports_mica,
                caps.supports_mica_alt,
                caps.supports_acrylic,
                caps.supports_vibrancy
            ),
        ),
    ]
}

fn render_live_host_card(
    preset: &DesignPreset,
    caps: PlatformCapabilities,
    effective_backdrop: BackdropCapability,
    fallback_reason: BackdropFallbackReason,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let status_color = match fallback_reason {
        BackdropFallbackReason::None => colors.success,
        BackdropFallbackReason::ExplicitOpaque => colors.on_surface_muted,
        _ => colors.warning,
    };

    let mut rows = v_flex().w_full().min_w(px(0.0)).gap(px(4.0));
    for (label, value) in live_host_telemetry_rows(preset, caps, effective_backdrop) {
        rows = rows.child(render_kv_row(label, value, preset, true, mono_font));
    }

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_section_label("Live Host Backdrop Telemetry", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    rows.child(
                        div()
                            .pt(px(6.0))
                            .text_size(px(preset.style.typography.caption_px))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba_hsla(status_color))
                            .child(fallback_reason.description()),
                    ),
                ),
        )
}

fn render_fallback_matrix_card(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let colors = &preset.style.colors;
    let rows = build_platform_fallback_matrix();
    let total = rows.len();

    let mut list = v_flex().w_full().min_w(px(0.0));
    for (idx, row) in rows.into_iter().enumerate() {
        list = list.child(render_matrix_row(row, idx + 1 < total, preset, mono_font));
    }

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_section_label(
            "Multi-Platform Safe Degradation Matrix",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .px(px(14.0))
                .py(px(8.0))
                .child(
                    v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .pb(px(6.0))
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child(
                                    "Every unsupported OS version, accessibility mode, OLED mode, or foreign material resolves deterministically to Opaque.",
                                ),
                        )
                        .child(list),
                ),
        )
}

fn render_matrix_row(
    row: FallbackMatrixRow,
    show_divider: bool,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let (badge_bg, badge_fg) = if row.resolved.is_translucent() {
        (colors.success_container, colors.on_success_container)
    } else {
        (
            colors.surfaces.surface_container_high,
            colors.on_surface_muted,
        )
    };

    let mut container = h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .py(px(7.0))
        .child(
            v_flex()
                .flex_1()
                .min_w(px(170.0))
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.body_px))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba_hsla(colors.on_surface))
                        .child(row.environment),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(row.reason.description()),
                ),
        )
        .child(
            h_flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!("{} · {}", row.requested.label(), row.mode.label())),
                )
                .child(
                    div()
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(px(preset.style.radius.sm))
                        .bg(rgba_hsla(badge_bg))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_family(mono_font.clone())
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgba_hsla(badge_fg))
                                .child(row.resolved.label()),
                        ),
                ),
        );

    if show_divider {
        container = container
            .border_b_1()
            .border_color(color_with_alpha(colors.outline_variant, 0.45));
    }
    container
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_matrix_matches_platform_capability_rules() {
        let rows = build_platform_fallback_matrix();
        assert_eq!(rows.len(), 8);

        assert_eq!(rows[0].resolved, BackdropCapability::Mica);
        assert_eq!(rows[0].reason, BackdropFallbackReason::None);

        assert_eq!(rows[1].resolved, BackdropCapability::Opaque);
        assert_eq!(rows[1].reason, BackdropFallbackReason::OledRequiresOpaque);

        assert_eq!(rows[2].resolved, BackdropCapability::Opaque);
        assert_eq!(rows[2].reason, BackdropFallbackReason::HighContrastActive);

        assert_eq!(rows[3].resolved, BackdropCapability::Opaque);
        assert_eq!(
            rows[3].reason,
            BackdropFallbackReason::TransparencyDisabledByOs
        );

        assert_eq!(rows[4].resolved, BackdropCapability::Opaque);
        assert_eq!(rows[4].reason, BackdropFallbackReason::UnsupportedOsVersion);

        assert_eq!(rows[5].resolved, BackdropCapability::Vibrancy);
        assert_eq!(rows[5].reason, BackdropFallbackReason::None);

        assert_eq!(rows[6].resolved, BackdropCapability::Opaque);
        assert_eq!(
            rows[6].reason,
            BackdropFallbackReason::UnsupportedPlatformMaterial
        );

        assert_eq!(rows[7].resolved, BackdropCapability::Opaque);
        assert_eq!(
            rows[7].reason,
            BackdropFallbackReason::UnsupportedPlatformMaterial
        );
    }

    #[test]
    fn language_profile_summary_covers_all_eight_presets_including_terminal_and_ceramic() {
        use norel_design::{DesignConfig, PresetId, ShadowElevation, ShellLayoutKind};

        let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
        assert_eq!(PresetId::ALL.len(), 8);
        for id in PresetId::ALL {
            let preset = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
            let summary = preset_language_profile_summary(&preset);
            assert!(summary.contains(id.label()));
            if id == PresetId::Terminal {
                assert!(summary.contains("Mono UI"));
                assert_eq!(preset.style.card_shadow, ShadowElevation::None);
            }
            if id == PresetId::Ceramic {
                assert!(summary.contains("Soft Sculpted"));
                assert!(summary.contains("Floating Island"));
                assert_eq!(preset.style.shell_layout, ShellLayoutKind::FloatingIsland);
                assert_eq!(preset.style.resolved_backdrop, BackdropCapability::Opaque);
            }
        }
    }
}
