//! Live OS system appearance following and Windows Mica/High-Contrast/Reduce-Motion
//! reconciliation.

use gpui_kit::{App, Subscription, Window, WindowAppearance};
use norel_design::pal::PlatformCapabilities;
use norel_design::preset::DesignPreset;
use norel_design::spec::ThemeMode;
use serde::{Deserialize, Serialize};

use crate::backdrop::detect_runtime_capabilities;
use crate::theme_bridge::{active_design_preset, apply_design_preset};

/// Policy controlling how a desktop window responds when the OS appearance changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SystemThemePolicy {
    /// Keep the application's configured [`ThemeMode`], while still reconciling live host
    /// capabilities and Windows DWM backdrop polarity on OS theme flips.
    #[default]
    Manual,
    /// Follow OS appearance (`Light` / `VibrantLight` -> `ThemeMode::Light`,
    /// `Dark` / `VibrantDark` -> `ThemeMode::Dark`).
    FollowSystem,
    /// Follow OS appearance, mapping OS dark appearance to [`ThemeMode::Oled`].
    FollowSystemPreferOled,
}

impl SystemThemePolicy {
    /// Returns `true` when this policy switches [`ThemeMode`] automatically with the OS.
    #[must_use]
    pub const fn follows_system(self) -> bool {
        !matches!(self, Self::Manual)
    }
}

/// Computes the effective [`ThemeMode`] for an OS [`WindowAppearance`] under `policy`.
#[must_use]
pub const fn resolve_mode_for_appearance(
    appearance: WindowAppearance,
    policy: SystemThemePolicy,
    current: ThemeMode,
) -> ThemeMode {
    let os_is_dark = matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    );
    match policy {
        SystemThemePolicy::Manual => current,
        SystemThemePolicy::FollowSystem => {
            if os_is_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            }
        }
        SystemThemePolicy::FollowSystemPreferOled => {
            if os_is_dark {
                ThemeMode::Oled
            } else {
                ThemeMode::Light
            }
        }
    }
}

fn has_custom_overrides(preset: &DesignPreset) -> bool {
    preset.is_custom()
        || DesignPreset::resolve(preset.config.clone(), preset.capabilities) != *preset
}

/// Rebuilds or reconciles `current` against live `appearance`, `policy`, and `live_caps`.
///
/// Custom presets keep their custom name, slug, structural styles, typography switches, motion,
/// and feedback overrides while adopting WCAG-resolved colors for the target [`ThemeMode`].
#[must_use]
pub fn resolve_preset_for_appearance(
    current: &DesignPreset,
    appearance: WindowAppearance,
    policy: SystemThemePolicy,
    live_caps: PlatformCapabilities,
) -> DesignPreset {
    let target_mode = resolve_mode_for_appearance(appearance, policy, current.style.mode);
    let customized = has_custom_overrides(current);

    if target_mode == current.style.mode {
        if customized {
            let mut next = current.clone();
            next.capabilities = live_caps;
            next.style.resolved_backdrop = live_caps
                .explain_backdrop(next.config.requested_backdrop, next.style.mode)
                .0;
            return next;
        }
        return DesignPreset::resolve(current.config.clone(), live_caps);
    }

    let mut cfg = current.config.clone();
    cfg.mode = target_mode;
    let mut next = DesignPreset::resolve(cfg, live_caps);

    if customized {
        next.custom_name = current.custom_name.clone();
        next.custom_slug = current.custom_slug.clone();
        next.style.shell_layout = current.style.shell_layout;
        next.interaction.nav_style = current.interaction.nav_style;
        next.style.card_style = current.style.card_style;
        next.style.button_style = current.style.button_style;
        next.style.input_style = current.style.input_style;
        next.style.switch_style = current.style.switch_style;
        next.style.border_style = current.style.border_style;
        next.style.card_shadow = current.style.card_shadow;
        next.style.overlay_shadow = current.style.overlay_shadow;
        next.style.radius = current.style.radius;
        next.style.use_serif_headings = current.style.use_serif_headings;
        next.style.use_mono_ui = current.style.use_mono_ui;
        next.motion = current.motion;
        next.feedback = current.feedback;
    }

    next
}

/// Immediately probes live host capabilities, reconciles the active [`DesignPreset`] against
/// `window.appearance()` under `policy`, applies all 6 theme/backdrop channels, and returns the
/// effective [`ThemeMode`].
pub fn apply_system_appearance(
    policy: SystemThemePolicy,
    window: &mut Window,
    cx: &mut App,
) -> ThemeMode {
    let live_caps = detect_runtime_capabilities(cx);
    let current = active_design_preset(cx);
    let next = resolve_preset_for_appearance(&current, window.appearance(), policy, live_caps);
    let effective_mode = next.style.mode;
    apply_design_preset(next, Some(window), cx);
    effective_mode
}

/// Subscribes to live OS appearance changes (`WM_SETTINGCHANGE` / `"ImmersiveColorSet"` on
/// Windows) and reconciles the active preset and backdrop polarity automatically.
pub fn watch_system_theme(window: &Window, policy: SystemThemePolicy) -> Subscription {
    window.observe_window_appearance(move |window, cx| {
        apply_system_appearance(policy, window, cx);
    })
}

/// Like [`watch_system_theme`], additionally invoking `on_change` with the effective
/// [`ThemeMode`] so host views can keep their own state/contracts synchronized.
pub fn watch_system_theme_with(
    window: &Window,
    policy: SystemThemePolicy,
    mut on_change: impl FnMut(ThemeMode, &mut Window, &mut App) + 'static,
) -> Subscription {
    window.observe_window_appearance(move |window, cx| {
        let mode = apply_system_appearance(policy, window, cx);
        on_change(mode, window, cx);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::pal::BackdropCapability;
    use norel_design::preset::{DesignConfig, PresetId};
    use norel_design::spec::CardStyle;

    #[test]
    fn resolve_mode_for_appearance_covers_all_policies() {
        assert_eq!(
            resolve_mode_for_appearance(
                WindowAppearance::Light,
                SystemThemePolicy::Manual,
                ThemeMode::Oled,
            ),
            ThemeMode::Oled
        );
        assert_eq!(
            resolve_mode_for_appearance(
                WindowAppearance::Light,
                SystemThemePolicy::FollowSystem,
                ThemeMode::Dark,
            ),
            ThemeMode::Light
        );
        assert_eq!(
            resolve_mode_for_appearance(
                WindowAppearance::Dark,
                SystemThemePolicy::FollowSystem,
                ThemeMode::Light,
            ),
            ThemeMode::Dark
        );
        assert_eq!(
            resolve_mode_for_appearance(
                WindowAppearance::VibrantDark,
                SystemThemePolicy::FollowSystemPreferOled,
                ThemeMode::Light,
            ),
            ThemeMode::Oled
        );
        assert_eq!(
            resolve_mode_for_appearance(
                WindowAppearance::VibrantLight,
                SystemThemePolicy::FollowSystemPreferOled,
                ThemeMode::Oled,
            ),
            ThemeMode::Light
        );
    }

    #[test]
    fn resolve_preset_preserves_custom_brand_structure_and_updates_capabilities() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let custom = DesignPreset::custom("Norel Brand")
            .card_style(CardStyle::BeveledChassis)
            .mode(ThemeMode::Dark)
            .build();

        let switched = resolve_preset_for_appearance(
            &custom,
            WindowAppearance::Light,
            SystemThemePolicy::FollowSystem,
            win11,
        );
        assert_eq!(switched.display_name(), "Norel Brand");
        assert_eq!(switched.style.mode, ThemeMode::Light);
        assert_eq!(switched.style.card_style, CardStyle::BeveledChassis);
        assert!(switched.validate_contrast().is_all_pass());

        let mut atmo = DesignConfig::for_preset(PresetId::Atmosphere);
        atmo.mode = ThemeMode::Dark;
        atmo.requested_backdrop = BackdropCapability::Mica;
        let base = DesignPreset::resolve(atmo, win11);
        let high_contrast = PlatformCapabilities::windows_runtime(26_100, true, true);
        let reconciled = resolve_preset_for_appearance(
            &base,
            WindowAppearance::Dark,
            SystemThemePolicy::Manual,
            high_contrast,
        );
        assert_eq!(reconciled.style.mode, ThemeMode::Dark);
        assert_eq!(
            reconciled.style.resolved_backdrop,
            BackdropCapability::Opaque
        );
    }
}
