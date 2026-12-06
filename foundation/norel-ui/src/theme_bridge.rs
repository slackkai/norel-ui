//! Single-source-of-truth projection from `norel-design` [`DesignPreset`] into
//! `gpui-component::Theme`, `Theme::motion`, `gpui-base` reduced motion, and [`NorelDesignState`].

use std::time::Duration;

use gpui_kit::base::{Easing, ReduceMotionPreference, Spring, set_reduce_motion_preference};
use gpui_kit::component::{MotionTokens, Size, Theme, ThemeMode as ComponentThemeMode};
use gpui_kit::{App, BoxShadow, Global, Hsla, SharedString, Window, point, px, rems, rgba};
use norel_design::color::RgbaColor;
use norel_design::pal::{FontStack, PlatformCapabilities};
use norel_design::preset::{DesignConfig, DesignPreset};
use norel_design::spec::{
    CubicBezier, Density, MotionSpec, ReduceMotionMode, ShadowElevation, SpringSpec, ThemeMode,
};

use crate::theme_colors::project_theme_colors;

/// Global design-system state synchronized alongside `gpui_component::Theme`.
#[derive(Clone, Debug)]
pub struct NorelDesignState {
    /// Currently active 8-dimension resolved preset.
    pub preset: DesignPreset,
    /// Detected installed CJK + Latin primary UI font family.
    pub ui_font: SharedString,
    /// Detected installed monospace font family.
    pub mono_font: SharedString,
}

impl Global for NorelDesignState {}

/// Converts a pure-Rust [`RgbaColor`] to GPUI [`Hsla`].
#[must_use]
pub fn rgba_to_hsla(color: RgbaColor) -> Hsla {
    rgba(color.to_u32_rgba()).into()
}

/// Returns a GPUI [`Hsla`] from `color` with an explicit normalized alpha override (`0.0..=1.0`).
#[must_use]
pub fn color_with_alpha(color: RgbaColor, alpha: f32) -> Hsla {
    rgba_to_hsla(color).alpha(alpha.clamp(0.0, 1.0))
}

/// Maps a Norel [`Density`] to the matching upstream `gpui-component` [`Size`].
#[must_use]
pub const fn density_control_size(density: Density) -> Size {
    match density {
        Density::Compact => Size::Small,
        Density::Standard => Size::Medium,
        Density::Comfortable => Size::Large,
    }
}

/// Maps [`ReduceMotionMode`] 1:1 to `gpui_base::ReduceMotionPreference`.
#[must_use]
pub const fn map_reduce_motion(mode: ReduceMotionMode) -> ReduceMotionPreference {
    match mode {
        ReduceMotionMode::System => ReduceMotionPreference::System,
        ReduceMotionMode::Reduce => ReduceMotionPreference::Reduce,
        ReduceMotionMode::Allow => ReduceMotionPreference::Allow,
    }
}

/// Maps a [`ShadowElevation`] rung into GPUI [`BoxShadow`] layers.
#[must_use]
pub fn shadow_box_shadows(elevation: ShadowElevation, is_dark: bool) -> Vec<BoxShadow> {
    let base = RgbaColor::from_hex(0x00_00_00);
    let dark_scale = if is_dark { 1.45 } else { 1.0 };
    match elevation {
        ShadowElevation::None => Vec::new(),
        ShadowElevation::Subtle => vec![BoxShadow {
            color: color_with_alpha(base, 0.08 * dark_scale),
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(8.0),
            spread_radius: px(0.0),
            inset: false,
        }],
        ShadowElevation::Medium => vec![
            BoxShadow {
                color: color_with_alpha(base, 0.14 * dark_scale),
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(14.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: color_with_alpha(base, 0.06 * dark_scale),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(3.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ],
        ShadowElevation::Floating => vec![
            BoxShadow {
                color: color_with_alpha(base, 0.22 * dark_scale),
                offset: point(px(0.0), px(12.0)),
                blur_radius: px(30.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: color_with_alpha(base, 0.10 * dark_scale),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(6.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ],
    }
}

/// Converts a pure-Rust [`MotionSpec`] into upstream `gpui-component` [`MotionTokens`].
#[must_use]
pub fn build_motion_tokens(spec: &MotionSpec) -> MotionTokens {
    let mut motion = MotionTokens::default();
    motion.duration_instant = Duration::from_millis(u64::from(spec.duration_instant_ms));
    motion.duration_fast = Duration::from_millis(u64::from(spec.duration_fast_ms));
    motion.duration_normal = Duration::from_millis(u64::from(spec.duration_normal_ms));
    motion.duration_slow = Duration::from_millis(u64::from(spec.duration_slow_ms));
    motion.easing_enter = build_cubic_bezier(spec.easing_enter);
    motion.easing_exit = build_cubic_bezier(spec.easing_exit);
    motion.easing_move = build_cubic_bezier(spec.easing_move);
    motion.spring_control = build_spring(spec.spring_control);
    motion.spring_move = build_spring(spec.spring_move);
    motion.distance_short = rems(spec.distance_short_rems());
    motion.distance_medium = rems(spec.distance_medium_rems());
    motion
}

fn build_cubic_bezier(curve: CubicBezier) -> Easing {
    Easing::cubic_bezier(curve.x1, curve.y1, curve.x2, curve.y2).unwrap_or(Easing::Linear)
}

fn build_spring(spec: SpringSpec) -> Spring {
    Spring::new(Duration::from_millis(u64::from(spec.response_ms)))
        .with_damping(spec.damping_ratio)
        .with_epsilon(spec.epsilon)
}

/// Initializes `norel-ui` and upstream `gpui-component`, registering overlay scroll-bleed guards
/// and applying the initial [`DesignPreset`] across all 6 theme/motion channels.
///
/// Must be called once during application startup before creating windows.
pub fn init_norel_ui(cx: &mut App, config: DesignConfig, caps: PlatformCapabilities) {
    // Register the scroll/click shield plugin BEFORE `gpui_component::init` so it sits
    // strictly above the application view and strictly below `WindowState` (Sheet/Dialog/Toast).
    crate::root::register_overlay_guard_plugin(cx);
    gpui_kit::component::init(cx);
    let preset = DesignPreset::resolve(config, caps);
    apply_design_preset(preset, None, cx);
}

/// Synchronizes a resolved [`DesignPreset`] across all 6 channels in one call:
/// 1. Global [`NorelDesignState`]
/// 2. `gpui_base` reduced-motion preference
/// 3. Upstream `ThemeMode` + full `ColorRoles` -> `ThemeColor` projection
/// 4. Geometry & chrome (`radius`, `radius_lg`, `shadow`, `focus_ring`, `sheet.margin_top`)
/// 5. Installed CJK+Latin UI & monospace typography tokens
/// 6. Upstream `Theme::motion` (`MotionTokens`)
pub fn apply_design_preset(preset: DesignPreset, window: Option<&mut Window>, cx: &mut App) {
    let (ui_font, mono_font) = resolve_fonts(&preset.style.fonts, cx);

    cx.set_global(NorelDesignState {
        preset: preset.clone(),
        ui_font: ui_font.clone(),
        mono_font: mono_font.clone(),
    });

    set_reduce_motion_preference(map_reduce_motion(preset.interaction.reduce_motion), cx);

    let target_mode = match preset.style.mode {
        ThemeMode::Light => ComponentThemeMode::Light,
        ThemeMode::Dark | ThemeMode::Oled => ComponentThemeMode::Dark,
    };

    // Switch mode in its own update first: `Theme::edit` reloads the default mode theme
    // whenever `mode` changes, which would otherwise overwrite our custom `ThemeColor` edits.
    if Theme::global(cx).mode != target_mode {
        Theme::change(target_mode, None, cx);
    }

    let motion_tokens = build_motion_tokens(&preset.motion);
    let style = preset.style;

    Theme::update(cx, |theme| {
        project_theme_colors(&mut theme.colors, &style.colors, style.mode.is_dark());

        theme.radius = px(style.radius.md);
        theme.radius_lg = px(style.radius.lg);
        theme.shadow = style.card_shadow.is_enabled();
        theme.focus_ring = style.show_focus_ring;
        theme.sheet.margin_top = px(style.spacing.titlebar_height);

        theme.font_family = ui_font;
        theme.mono_font_family = mono_font;
        theme.font_size = px(style.typography.body_px);
        theme.mono_font_size = px(style.typography.mono_px);
        theme.motion = motion_tokens;
    });

    if let Some(window) = window {
        window.refresh();
    }
}

/// Returns the active [`DesignPreset`] from [`NorelDesignState`], falling back cleanly to the
/// default `Precision` dark preset if called before [`init_norel_ui`].
#[must_use]
pub fn active_design_preset(cx: &App) -> DesignPreset {
    cx.try_global::<NorelDesignState>()
        .map(|state| state.preset.clone())
        .unwrap_or_else(|| DesignPreset::resolve_current(DesignConfig::default()))
}

/// Returns the active resolved CJK + Latin UI font family name.
#[must_use]
pub fn norel_ui_font(cx: &App) -> SharedString {
    cx.try_global::<NorelDesignState>()
        .map(|state| state.ui_font.clone())
        .unwrap_or_else(|| SharedString::from(".SystemUIFont"))
}

/// Returns the active resolved monospace font family name.
#[must_use]
pub fn norel_mono_font(cx: &App) -> SharedString {
    cx.try_global::<NorelDesignState>()
        .map(|state| state.mono_font.clone())
        .unwrap_or_else(|| SharedString::from("Consolas"))
}

fn resolve_fonts(stack: &FontStack, cx: &App) -> (SharedString, SharedString) {
    if let Some(existing) = cx.try_global::<NorelDesignState>()
        && existing.preset.style.fonts == *stack
    {
        return (existing.ui_font.clone(), existing.mono_font.clone());
    }

    // Fast-path OS-native fonts without calling `all_font_names()` synchronously on startup
    // (which enumerates hundreds of DirectWrite/CoreText families before first paint).
    #[cfg(target_os = "windows")]
    {
        let _ = cx;
        resolve_windows_fonts(*stack)
    }

    #[cfg(target_os = "macos")]
    {
        let _ = cx;
        let default_stack = FontStack::for_platform(norel_design::pal::PlatformKind::MacOs);
        let ui = if stack.ui_sans == default_stack.ui_sans || stack.ui_sans.is_empty() {
            ".AppleSystemUIFont"
        } else {
            stack.primary_ui_font()
        };
        let mono = if stack.monospace == default_stack.monospace || stack.monospace.is_empty() {
            "Menlo"
        } else {
            stack.primary_mono_font()
        };
        (SharedString::from(ui), SharedString::from(mono))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let installed = cx.text_system().all_font_names();
        let pick = |candidates: &[&'static str], fallback: &'static str| -> SharedString {
            candidates
                .iter()
                .copied()
                .find(|candidate| {
                    installed
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(candidate))
                })
                .map(SharedString::from)
                .unwrap_or_else(|| SharedString::from(fallback))
        };

        (
            pick(stack.ui_sans, ".SystemUIFont"),
            pick(stack.monospace, "DejaVu Sans Mono"),
        )
    }
}

/// Resolves Windows UI & monospace font families without synchronous DirectWrite enumeration.
///
/// Uses GPUI's native `".SystemUIFont"` (`SPI_GETICONTITLELOGFONT` -> `"Segoe UI"` on en-US,
/// native locale UI font elsewhere) for the default Windows [`FontStack`], while respecting
/// explicit caller-provided [`FontStack`] overrides.
#[cfg(any(target_os = "windows", test))]
fn resolve_windows_fonts(stack: FontStack) -> (SharedString, SharedString) {
    let default_stack = FontStack::for_platform(norel_design::pal::PlatformKind::Windows);
    let ui = if stack.ui_sans == default_stack.ui_sans || stack.ui_sans.is_empty() {
        ".SystemUIFont"
    } else {
        stack.primary_ui_font()
    };
    let mono = if stack.monospace == default_stack.monospace || stack.monospace.is_empty() {
        "Consolas"
    } else {
        stack.primary_mono_font()
    };
    (SharedString::from(ui), SharedString::from(mono))
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::preset::{PresetId, SeedColor};

    #[test]
    fn motion_tokens_project_both_presets_accurately() {
        let precision = DesignPreset::precision(ThemeMode::Dark);
        let p_motion = build_motion_tokens(&precision.motion);
        assert_eq!(
            p_motion.duration_fast,
            Duration::from_millis(u64::from(precision.motion.duration_fast_ms))
        );
        assert_eq!(
            p_motion.duration_normal,
            Duration::from_millis(u64::from(precision.motion.duration_normal_ms))
        );
        assert!(p_motion.spring_control.epsilon() < 0.01);
        assert!(
            (p_motion.spring_move.epsilon() - precision.motion.spring_move.epsilon).abs() < 1e-5
        );

        let tonal = DesignPreset::tonal(ThemeMode::Light, SeedColor::Indigo);
        let t_motion = build_motion_tokens(&tonal.motion);
        assert_eq!(tonal.id, PresetId::Tonal);
        assert!(t_motion.duration_normal > p_motion.duration_normal);
        assert_eq!(
            t_motion.duration_slow,
            Duration::from_millis(u64::from(tonal.motion.duration_slow_ms))
        );
    }

    #[test]
    fn reduce_motion_modes_map_one_to_one() {
        assert_eq!(
            map_reduce_motion(ReduceMotionMode::System),
            ReduceMotionPreference::System
        );
        assert_eq!(
            map_reduce_motion(ReduceMotionMode::Reduce),
            ReduceMotionPreference::Reduce
        );
        assert_eq!(
            map_reduce_motion(ReduceMotionMode::Allow),
            ReduceMotionPreference::Allow
        );
    }

    #[test]
    fn rgba_conversion_preserves_alpha() {
        let hsla = rgba_to_hsla(RgbaColor::rgba(0x38, 0x6A, 0xE0, 0x80));
        assert!((hsla.a - (128.0 / 255.0)).abs() < 0.01);
    }

    #[test]
    fn windows_default_font_uses_native_system_ui_and_respects_custom_override() {
        let default_win = FontStack::for_platform(norel_design::pal::PlatformKind::Windows);
        let (ui, mono) = resolve_windows_fonts(default_win);
        assert_eq!(ui.as_ref(), ".SystemUIFont");
        assert_eq!(mono.as_ref(), "Consolas");

        let custom = FontStack {
            ui_sans: &["Inter", "sans-serif"],
            monospace: &["Cascadia Mono", "Consolas"],
        };
        let (custom_ui, custom_mono) = resolve_windows_fonts(custom);
        assert_eq!(custom_ui.as_ref(), "Inter");
        assert_eq!(custom_mono.as_ref(), "Cascadia Mono");
    }
}
