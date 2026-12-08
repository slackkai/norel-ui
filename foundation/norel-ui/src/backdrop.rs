//! Safe, zero-`unsafe` host backdrop capability probing and dual-backend
//! [`WindowBackgroundAppearance`] adaptation delegated via [`crate::backend`].
//!
//! Guarantees:
//! - Never sets a translucent [`WindowBackgroundAppearance`] on unsupported OS builds,
//!   active High Contrast accessibility mode, disabled OS transparency effects,
//!   `GPUI_DISABLE_DIRECT_COMPOSITION=1|true`, `ThemeMode::Oled`, or OS Light/Dark
//!   polarity conflicts;
//! - Delegates engine-specific DWM/WCA transition hygiene to
//!   [`crate::backend::prepare_backdrop_transition`] and always calls `window.refresh()`.

use gpui_kit::{App, Window, WindowAppearance, WindowBackgroundAppearance};
use norel_design::pal::{
    BackdropCapability, BackdropFallbackReason, PlatformCapabilities, PlatformKind,
};
use norel_design::preset::DesignPreset;

#[cfg(target_os = "windows")]
const HIGH_CONTRAST_KEY: &str = r"Control Panel\Accessibility\HighContrast";
#[cfg(target_os = "windows")]
const PERSONALIZE_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize";
#[cfg(target_os = "windows")]
const DISABLE_DCOMP_ENV: &str = "GPUI_DISABLE_DIRECT_COMPOSITION";
#[cfg(any(target_os = "windows", test))]
const HCF_HIGHCONTRASTON_BIT: u32 = 0x1;

/// Safe, zero-`unsafe` host capability probe (callable before `gpui_kit::application().run`).
///
/// - **Windows**: reads `windows_version::OsVersion::current().build`,
///   `HKCU\Control Panel\Accessibility\HighContrast\Flags` (bit `0x1`),
///   `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency`,
///   and env `GPUI_DISABLE_DIRECT_COMPOSITION` (forces `transparency_enabled = false` to
///   prevent black frames when DirectComposition is disabled).
/// - **macOS**: returns `PlatformCapabilities::for_platform(PlatformKind::MacOs)` (`Vibrancy`).
/// - **Linux / other**: conservative `Opaque` baseline.
#[must_use]
pub fn detect_host_capabilities() -> PlatformCapabilities {
    #[cfg(target_os = "windows")]
    {
        let build = windows_version::OsVersion::current().build;
        let high_contrast = probe_windows_high_contrast();
        let transparency_enabled =
            !is_direct_composition_disabled() && probe_windows_transparency_enabled();
        PlatformCapabilities::windows_runtime(build, high_contrast, transparency_enabled)
    }

    #[cfg(target_os = "macos")]
    {
        PlatformCapabilities::for_platform(PlatformKind::MacOs)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        PlatformCapabilities::detect_baseline()
    }
}

/// Refines [`detect_host_capabilities`] with live GPUI `cx.reduce_motion()`.
#[must_use]
pub fn detect_runtime_capabilities(cx: &App) -> PlatformCapabilities {
    let mut caps = detect_host_capabilities();
    caps.system_reduce_motion = cx.reduce_motion();
    caps
}

/// Maps a safe resolved [`BackdropCapability`] + [`PlatformKind`] to GPUI
/// [`WindowBackgroundAppearance`].
///
/// - Windows: `Mica -> MicaBackdrop`, `MicaAlt -> MicaAltBackdrop`, `Acrylic -> Blurred`,
///   others -> `Opaque`.
/// - macOS: `Vibrancy -> Blurred`, all others -> `Opaque` (never passes `MicaBackdrop` on macOS).
/// - Linux / Android: always `Opaque`.
#[must_use]
pub const fn map_window_background(
    capability: BackdropCapability,
    platform: PlatformKind,
) -> WindowBackgroundAppearance {
    match platform {
        PlatformKind::Windows => match capability {
            BackdropCapability::Mica => WindowBackgroundAppearance::MicaBackdrop,
            BackdropCapability::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
            BackdropCapability::Acrylic => WindowBackgroundAppearance::Blurred,
            BackdropCapability::Opaque | BackdropCapability::Vibrancy => {
                WindowBackgroundAppearance::Opaque
            }
        },
        PlatformKind::MacOs => match capability {
            BackdropCapability::Vibrancy => WindowBackgroundAppearance::Blurred,
            BackdropCapability::Opaque
            | BackdropCapability::Mica
            | BackdropCapability::MicaAlt
            | BackdropCapability::Acrylic => WindowBackgroundAppearance::Opaque,
        },
        PlatformKind::Linux | PlatformKind::Android => WindowBackgroundAppearance::Opaque,
    }
}

/// Reconciles `preset` against live `window_appearance` (OS Light/Dark polarity).
///
/// On Windows, DWM's `DWMWA_USE_IMMERSIVE_DARK_MODE` follows OS appearance rather than app
/// theme override; if `preset.style.mode.is_dark() != os_is_dark`, degrades cleanly to
/// `(BackdropCapability::Opaque, BackdropFallbackReason::AppearancePolarityMismatch)`.
#[must_use]
pub fn resolve_window_backdrop(
    preset: &DesignPreset,
    window_appearance: WindowAppearance,
) -> (BackdropCapability, BackdropFallbackReason) {
    let (resolved, reason) = preset
        .capabilities
        .explain_backdrop(preset.config.requested_backdrop, preset.style.mode);

    if !resolved.is_translucent() {
        return (BackdropCapability::Opaque, reason);
    }

    if !preset.style.resolved_backdrop.is_translucent() {
        return (
            BackdropCapability::Opaque,
            BackdropFallbackReason::ExplicitOpaque,
        );
    }

    let os_is_dark = window_appearance_is_dark(window_appearance);
    if preset.style.mode.is_dark() != os_is_dark {
        return (
            BackdropCapability::Opaque,
            BackdropFallbackReason::AppearancePolarityMismatch,
        );
    }

    (resolved, BackdropFallbackReason::None)
}

/// Applies the safe resolved [`WindowBackgroundAppearance`] to `window`, delegating engine-specific
/// transition hygiene to [`crate::backend::prepare_backdrop_transition`] and calling `window.refresh()`.
pub fn apply_window_backdrop(
    preset: &DesignPreset,
    window: &mut Window,
) -> (BackdropCapability, BackdropFallbackReason) {
    let (effective, reason) = resolve_window_backdrop(preset, window.appearance());
    let target = map_window_background(effective, preset.capabilities.platform);

    crate::backend::prepare_backdrop_transition(window, target);
    window.set_background_appearance(target);
    window.refresh();

    (effective, reason)
}

const fn window_appearance_is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

#[cfg(any(target_os = "windows", test))]
fn parse_high_contrast_flags(raw: &str) -> Option<bool> {
    let trimmed = raw.trim();
    let bits = if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        trimmed.parse::<u32>().ok()?
    };
    Some((bits & HCF_HIGHCONTRASTON_BIT) != 0)
}

#[cfg(any(target_os = "windows", test))]
fn parse_dcomp_disabled(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed == "1" || trimmed.eq_ignore_ascii_case("true")
}

#[cfg(target_os = "windows")]
fn probe_windows_high_contrast() -> bool {
    let Ok(key) = windows_registry::CURRENT_USER.open(HIGH_CONTRAST_KEY) else {
        return false;
    };
    if let Ok(raw) = key.get_string("Flags")
        && let Some(active) = parse_high_contrast_flags(&raw)
    {
        return active;
    }
    key.get_u32("Flags")
        .map(|bits| (bits & HCF_HIGHCONTRASTON_BIT) != 0)
        .unwrap_or(false)
}

#[cfg(target_os = "windows")]
fn probe_windows_transparency_enabled() -> bool {
    let Ok(key) = windows_registry::CURRENT_USER.open(PERSONALIZE_KEY) else {
        return true;
    };
    key.get_u32("EnableTransparency")
        .map(|value| value != 0)
        .unwrap_or(true)
}

#[cfg(target_os = "windows")]
fn is_direct_composition_disabled() -> bool {
    std::env::var(DISABLE_DCOMP_ENV).is_ok_and(|value| parse_dcomp_disabled(&value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::preset::{DesignConfig, PresetId};
    use norel_design::spec::ThemeMode;

    fn atmosphere_preset(
        mode: ThemeMode,
        requested_backdrop: BackdropCapability,
        caps: PlatformCapabilities,
    ) -> DesignPreset {
        let mut config = DesignConfig::for_preset(PresetId::Atmosphere);
        config.mode = mode;
        config.requested_backdrop = requested_backdrop;
        DesignPreset::resolve(config, caps)
    }

    #[test]
    fn map_window_background_respects_platform_contracts() {
        assert_eq!(
            map_window_background(BackdropCapability::Opaque, PlatformKind::Windows),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            map_window_background(BackdropCapability::Mica, PlatformKind::Windows),
            WindowBackgroundAppearance::MicaBackdrop
        );
        assert_eq!(
            map_window_background(BackdropCapability::MicaAlt, PlatformKind::Windows),
            WindowBackgroundAppearance::MicaAltBackdrop
        );
        assert_eq!(
            map_window_background(BackdropCapability::Acrylic, PlatformKind::Windows),
            WindowBackgroundAppearance::Blurred
        );
        assert_eq!(
            map_window_background(BackdropCapability::Vibrancy, PlatformKind::Windows),
            WindowBackgroundAppearance::Opaque
        );

        assert_eq!(
            map_window_background(BackdropCapability::Vibrancy, PlatformKind::MacOs),
            WindowBackgroundAppearance::Blurred
        );
        assert_eq!(
            map_window_background(BackdropCapability::Mica, PlatformKind::MacOs),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            map_window_background(BackdropCapability::MicaAlt, PlatformKind::MacOs),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            map_window_background(BackdropCapability::Acrylic, PlatformKind::MacOs),
            WindowBackgroundAppearance::Opaque
        );

        for cap in BackdropCapability::ALL {
            assert_eq!(
                map_window_background(cap, PlatformKind::Linux),
                WindowBackgroundAppearance::Opaque
            );
            assert_eq!(
                map_window_background(cap, PlatformKind::Android),
                WindowBackgroundAppearance::Opaque
            );
        }
    }

    #[test]
    fn resolve_window_backdrop_enforces_polarity_and_capability_fallbacks() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);

        let dark_mica = atmosphere_preset(ThemeMode::Dark, BackdropCapability::Mica, win11);
        assert_eq!(
            resolve_window_backdrop(&dark_mica, WindowAppearance::Dark),
            (BackdropCapability::Mica, BackdropFallbackReason::None)
        );
        assert_eq!(
            resolve_window_backdrop(&dark_mica, WindowAppearance::Light),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::AppearancePolarityMismatch
            )
        );

        let light_acrylic = atmosphere_preset(ThemeMode::Light, BackdropCapability::Acrylic, win11);
        assert_eq!(
            resolve_window_backdrop(&light_acrylic, WindowAppearance::Light),
            (BackdropCapability::Acrylic, BackdropFallbackReason::None)
        );
        assert_eq!(
            resolve_window_backdrop(&light_acrylic, WindowAppearance::Dark),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::AppearancePolarityMismatch
            )
        );

        let oled_mica = atmosphere_preset(ThemeMode::Oled, BackdropCapability::Mica, win11);
        assert_eq!(
            resolve_window_backdrop(&oled_mica, WindowAppearance::Dark),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::OledRequiresOpaque
            )
        );

        let win10 = PlatformCapabilities::windows_runtime(19_045, false, true);
        let win10_mica = atmosphere_preset(ThemeMode::Dark, BackdropCapability::Mica, win10);
        assert_eq!(
            resolve_window_backdrop(&win10_mica, WindowAppearance::Dark),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::UnsupportedOsVersion
            )
        );

        let high_contrast = PlatformCapabilities::windows_runtime(26_100, true, true);
        let hc_mica = atmosphere_preset(ThemeMode::Dark, BackdropCapability::Mica, high_contrast);
        assert_eq!(
            resolve_window_backdrop(&hc_mica, WindowAppearance::Dark),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::HighContrastActive
            )
        );

        let no_trans = PlatformCapabilities::windows_runtime(26_100, false, false);
        let nt_mica = atmosphere_preset(ThemeMode::Dark, BackdropCapability::Mica, no_trans);
        assert_eq!(
            resolve_window_backdrop(&nt_mica, WindowAppearance::Dark),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::TransparencyDisabledByOs
            )
        );
    }

    #[test]
    fn resolve_window_backdrop_handles_macos_vibrancy_and_explicit_opaque() {
        let mac = PlatformCapabilities::for_platform(PlatformKind::MacOs);
        let dark_vib = atmosphere_preset(ThemeMode::Dark, BackdropCapability::Vibrancy, mac);
        assert_eq!(
            resolve_window_backdrop(&dark_vib, WindowAppearance::VibrantDark),
            (BackdropCapability::Vibrancy, BackdropFallbackReason::None)
        );
        assert_eq!(
            resolve_window_backdrop(&dark_vib, WindowAppearance::VibrantLight),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::AppearancePolarityMismatch
            )
        );

        let explicit_opaque = atmosphere_preset(ThemeMode::Dark, BackdropCapability::Opaque, mac);
        assert_eq!(
            resolve_window_backdrop(&explicit_opaque, WindowAppearance::Dark),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::ExplicitOpaque
            )
        );
    }

    #[test]
    fn windows_probe_parsers_decode_registry_and_env_values() {
        assert_eq!(parse_high_contrast_flags("56"), Some(false));
        assert_eq!(parse_high_contrast_flags("126"), Some(false));
        assert_eq!(parse_high_contrast_flags("127"), Some(true));
        assert_eq!(parse_high_contrast_flags(" 0x7F "), Some(true));
        assert_eq!(parse_high_contrast_flags("0x7E"), Some(false));
        assert_eq!(parse_high_contrast_flags("invalid"), None);

        assert!(parse_dcomp_disabled("1"));
        assert!(parse_dcomp_disabled("true"));
        assert!(parse_dcomp_disabled(" TRUE "));
        assert!(!parse_dcomp_disabled("0"));
        assert!(!parse_dcomp_disabled("false"));
        assert!(!parse_dcomp_disabled(""));
    }

    #[test]
    fn detect_host_capabilities_matches_compile_time_platform() {
        let caps = detect_host_capabilities();
        assert_eq!(caps.platform, PlatformKind::current());
        #[cfg(target_os = "windows")]
        {
            assert!(caps.os_build_number.is_some_and(|build| build > 0));
        }
    }
}
