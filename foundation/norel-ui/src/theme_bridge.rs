//! Single-source-of-truth projection from `norel-design` [`DesignPreset`] into
//! `gpui-component::Theme`, `Theme::motion`, `gpui-base` reduced motion, and [`NorelDesignState`].

use std::time::Duration;

use gpui_kit::base::{Easing, ReduceMotionPreference, Spring, set_reduce_motion_preference};
use gpui_kit::component::{
    MotionTokens, Size, Theme, ThemeMode as ComponentThemeMode, scroll::ScrollbarMode,
};
use gpui_kit::{App, BoxShadow, Global, Hsla, SharedString, Window, point, px, rems, rgba};
use norel_design::color::RgbaColor;
use norel_design::pal::{BackdropCapability, BackdropFallbackReason, PlatformCapabilities};
use norel_design::preset::{DesignConfig, DesignPreset};
use norel_design::spec::{
    CubicBezier, Density, MotionSpec, ReduceMotionMode, ShadowElevation, SpringSpec, StyleSpec,
    SurfaceLevel, ThemeMode,
};

use crate::backdrop::{apply_window_backdrop, resolve_window_backdrop};
use crate::theme_colors::project_theme_colors;
use crate::theme_fonts::{
    default_mono_fallback, default_serif_fallback, default_ui_fallback, resolve_fonts,
};

pub use crate::theme_colors::{
    NorelChartPalette, NorelDataPalette, active_chart_palette, active_data_palette,
    active_data_palette_for_scope,
};

/// Global design-system state synchronized alongside `gpui_component::Theme`.
#[derive(Clone, Debug)]
pub struct NorelDesignState {
    /// Currently active 8-dimension resolved preset.
    pub preset: DesignPreset,
    /// Detected installed CJK + Latin primary UI font family.
    pub ui_font: SharedString,
    /// Detected installed monospace font family.
    pub mono_font: SharedString,
    /// Resolved editorial serif heading font family (`"Georgia"` on Windows, `"New York"` on macOS).
    pub serif_font: SharedString,
    /// Effective window backdrop after host capability and live OS polarity reconciliation.
    pub effective_backdrop: BackdropCapability,
    /// Diagnostic reason explaining why a translucent backdrop degraded to `Opaque`, if any.
    pub backdrop_fallback_reason: BackdropFallbackReason,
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

/// Returns a crisp zero-blur neo-brutalist offset shadow (`offset(offset_px, offset_px)`).
#[must_use]
pub fn hard_offset_box_shadow(offset_px: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(offset_px), px(offset_px)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

/// Maps a [`ShadowElevation`] rung into GPUI [`BoxShadow`] layers.
#[must_use]
pub fn shadow_box_shadows(elevation: ShadowElevation, is_dark: bool) -> Vec<BoxShadow> {
    let base = RgbaColor::from_hex(0x00_00_00);
    let scale = if is_dark { 1.45 } else { 1.0 };
    let layer = |alpha: f32, y: f32, blur: f32| BoxShadow {
        color: color_with_alpha(base, alpha * scale),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.0),
        inset: false,
    };
    match elevation {
        ShadowElevation::None => Vec::new(),
        ShadowElevation::Subtle => vec![layer(0.08, 2.0, 8.0)],
        ShadowElevation::Medium => vec![layer(0.14, 4.0, 14.0), layer(0.06, 1.0, 3.0)],
        ShadowElevation::Floating => vec![layer(0.22, 12.0, 30.0), layer(0.10, 2.0, 6.0)],
        ShadowElevation::HardOffset => {
            let color = if is_dark {
                color_with_alpha(RgbaColor::from_hex(0xD8_D8_D2), 0.88)
            } else {
                rgba_to_hsla(RgbaColor::from_hex(0x0E_0E_10))
            };
            vec![hard_offset_box_shadow(3.0, color)]
        }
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
/// 5. Installed CJK+Latin UI, monospace, and editorial serif typography tokens
/// 6. Upstream `Theme::motion` (`MotionTokens`)
pub fn apply_design_preset(preset: DesignPreset, window: Option<&mut Window>, cx: &mut App) {
    let (ui_font, mono_font, serif_font) = resolve_fonts(&preset.style.fonts, cx);
    let (effective_backdrop, backdrop_fallback_reason) = match window.as_deref() {
        Some(win) => resolve_window_backdrop(&preset, win.appearance()),
        None => preset
            .capabilities
            .explain_backdrop(preset.config.requested_backdrop, preset.style.mode),
    };

    cx.set_global(NorelDesignState {
        preset: preset.clone(),
        ui_font: ui_font.clone(),
        mono_font: mono_font.clone(),
        serif_font,
        effective_backdrop,
        backdrop_fallback_reason,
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
        project_theme_colors(&mut theme.colors, &style);

        theme.radius = px(style.radius.md);
        theme.radius_lg = px(style.radius.lg);
        theme.shadow = style.card_shadow.is_enabled();
        theme.focus_ring = style.show_focus_ring;
        theme.sheet.margin_top = px(style.spacing.titlebar_height);
        theme.notification.margins.top = px(style.spacing.titlebar_height + 16.0);
        theme.list.active_highlight = true;
        theme.scrollbar_mode = ScrollbarMode::Scrolling;

        theme.font_family = ui_font;
        theme.mono_font_family = mono_font;
        theme.font_size = px(style.typography.body_px);
        theme.mono_font_size = px(style.typography.mono_px);
        theme.motion = motion_tokens;
    });

    if let Some(window) = window {
        let (effective, reason) = apply_window_backdrop(&preset, window);
        let state = cx.global_mut::<NorelDesignState>();
        state.effective_backdrop = effective;
        state.backdrop_fallback_reason = reason;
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

/// Returns the active effective [`BackdropCapability`] and [`BackdropFallbackReason`].
#[must_use]
pub fn active_backdrop_status(cx: &App) -> (BackdropCapability, BackdropFallbackReason) {
    cx.try_global::<NorelDesignState>()
        .map(|state| (state.effective_backdrop, state.backdrop_fallback_reason))
        .unwrap_or((
            BackdropCapability::Opaque,
            BackdropFallbackReason::ExplicitOpaque,
        ))
}

/// Returns the effective surface background color for `level`: translucent RGBA ONLY when
/// `active_backdrop_status(cx).0.is_translucent()`, otherwise strictly opaque (`a = 255`).
#[must_use]
pub fn active_surface_bg(level: SurfaceLevel, cx: &App) -> RgbaColor {
    let preset = active_design_preset(cx);
    let (effective_backdrop, _) = active_backdrop_status(cx);
    resolve_surface_bg(&preset.style, level, effective_backdrop)
}

/// Returns the effective background color for a `FloatingIsland` stage/inspector container
/// (`backdrop_alpha.island` when translucent, strictly opaque `a = 255` when opaque).
#[must_use]
pub fn active_island_bg(cx: &App) -> RgbaColor {
    let preset = active_design_preset(cx);
    let (effective_backdrop, _) = active_backdrop_status(cx);
    resolve_island_bg(&preset.style, effective_backdrop)
}

#[must_use]
fn resolve_surface_bg(
    style: &StyleSpec,
    level: SurfaceLevel,
    effective_backdrop: BackdropCapability,
) -> RgbaColor {
    style.surface_bg_for_backdrop(level, effective_backdrop.is_translucent())
}

#[must_use]
fn resolve_island_bg(style: &StyleSpec, effective_backdrop: BackdropCapability) -> RgbaColor {
    style.island_bg_for_backdrop(effective_backdrop.is_translucent())
}

/// Returns the active resolved CJK + Latin UI font family name.
#[must_use]
pub fn norel_ui_font(cx: &App) -> SharedString {
    cx.try_global::<NorelDesignState>()
        .map(|state| state.ui_font.clone())
        .unwrap_or_else(|| SharedString::from(default_ui_fallback()))
}

/// Returns the active resolved monospace font family name.
#[must_use]
pub fn norel_mono_font(cx: &App) -> SharedString {
    cx.try_global::<NorelDesignState>()
        .map(|state| state.mono_font.clone())
        .unwrap_or_else(|| SharedString::from(default_mono_fallback()))
}

/// Returns the resolved editorial serif heading font family (`"Georgia"` on Windows,
/// `"New York"` on macOS).
#[must_use]
pub fn norel_serif_font(cx: &App) -> SharedString {
    cx.try_global::<NorelDesignState>()
        .map(|state| state.serif_font.clone())
        .unwrap_or_else(|| SharedString::from(default_serif_fallback()))
}

/// Returns [`norel_serif_font`] when `preset.style.use_serif_headings` is `true`, otherwise
/// [`norel_ui_font`].
#[must_use]
pub fn active_heading_font(cx: &App) -> SharedString {
    let preset = active_design_preset(cx);
    if preset.style.use_serif_headings {
        norel_serif_font(cx)
    } else {
        norel_ui_font(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::preset::{PresetId, SeedColor};

    #[test]
    fn motion_tokens_project_all_presets_accurately() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let presets = [
            (
                DesignPreset::precision(ThemeMode::Dark),
                PresetId::Precision,
            ),
            (
                DesignPreset::tonal(ThemeMode::Light, SeedColor::Indigo),
                PresetId::Tonal,
            ),
            (DesignPreset::paper(ThemeMode::Light), PresetId::Paper),
            (
                DesignPreset::atmosphere(ThemeMode::Dark, win11),
                PresetId::Atmosphere,
            ),
            (DesignPreset::tactile(ThemeMode::Light), PresetId::Tactile),
            (DesignPreset::swiss(ThemeMode::Light), PresetId::Swiss),
        ];
        for (preset, expected_id) in &presets {
            let tokens = build_motion_tokens(&preset.motion);
            assert_eq!(preset.id, *expected_id);
            assert_eq!(
                tokens.duration_fast,
                Duration::from_millis(u64::from(preset.motion.duration_fast_ms))
            );
            assert_eq!(
                tokens.duration_normal,
                Duration::from_millis(u64::from(preset.motion.duration_normal_ms))
            );
            assert_eq!(
                tokens.duration_slow,
                Duration::from_millis(u64::from(preset.motion.duration_slow_ms))
            );
            assert!(tokens.spring_control.epsilon() < 0.01);
            assert!(
                (tokens.spring_move.epsilon() - preset.motion.spring_move.epsilon).abs() < 1e-5
            );
        }
        assert!(
            build_motion_tokens(&presets[1].0.motion).duration_normal
                > build_motion_tokens(&presets[0].0.motion).duration_normal
        );
    }

    #[test]
    fn resolve_surface_and_island_bg_preserve_backdrop_invariants() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let atmosphere = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        assert!(
            resolve_surface_bg(
                &atmosphere.style,
                SurfaceLevel::Canvas,
                BackdropCapability::Mica
            )
            .a < 255
        );
        assert_eq!(
            resolve_surface_bg(
                &atmosphere.style,
                SurfaceLevel::Canvas,
                BackdropCapability::Opaque
            )
            .a,
            255
        );

        let mica_island = resolve_island_bg(&atmosphere.style, BackdropCapability::Mica);
        let opaque_island = resolve_island_bg(&atmosphere.style, BackdropCapability::Opaque);
        assert!(mica_island.a < 255);
        assert_eq!(opaque_island.a, 255);
        assert_eq!(
            opaque_island,
            atmosphere
                .style
                .colors
                .surfaces
                .at(SurfaceLevel::Low)
                .with_alpha(255)
        );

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

        let hsla = rgba_to_hsla(RgbaColor::rgba(0x38, 0x6A, 0xE0, 0x80));
        assert!((hsla.a - (128.0 / 255.0)).abs() < 0.01);
    }

    #[test]
    fn paper_enables_serif_headings_exclusively_and_hard_offset_shadow_is_zero_blur() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let presets = [
            DesignPreset::precision(ThemeMode::Dark),
            DesignPreset::tonal(ThemeMode::Light, SeedColor::Indigo),
            DesignPreset::paper(ThemeMode::Light),
            DesignPreset::atmosphere(ThemeMode::Dark, win11),
            DesignPreset::tactile(ThemeMode::Light),
            DesignPreset::swiss(ThemeMode::Light),
        ];
        for preset in &presets {
            assert_eq!(
                preset.style.use_serif_headings,
                preset.id == PresetId::Paper
            );
        }

        let light = shadow_box_shadows(ShadowElevation::HardOffset, false);
        let dark = shadow_box_shadows(ShadowElevation::HardOffset, true);
        assert_eq!((light.len(), dark.len()), (1, 1));
        assert_eq!(light[0].offset, point(px(3.0), px(3.0)));
        assert_eq!(light[0].blur_radius, px(0.0));
        assert!((light[0].color.a - 1.0).abs() < 1e-4);
        assert!((dark[0].color.a - 0.88).abs() < 0.02);
    }
}
