//! Single-source-of-truth projection from `norel-design` [`DesignPreset`] into
//! `gpui-component::Theme`, `Theme::motion`, `gpui-base` reduced motion, and [`NorelDesignState`].

use std::time::Duration;

use gpui_kit::base::{Easing, ReduceMotionPreference, Spring, set_reduce_motion_preference};
use gpui_kit::component::{
    MotionTokens, Size, Theme, ThemeMode as ComponentThemeMode, scroll::ScrollbarMode,
};
use gpui_kit::{App, Global, Hsla, SharedString, Window, px, rems, rgba};
use norel_design::color::RgbaColor;
use norel_design::pal::{BackdropCapability, BackdropFallbackReason, PlatformCapabilities};
use norel_design::preset::{DesignConfig, DesignPreset};
use norel_design::spec::{
    CubicBezier, Density, MotionSpec, ReduceMotionMode, SpringSpec, StyleSpec, SurfaceLevel,
    ThemeMode,
};

use crate::backdrop::{apply_window_backdrop, resolve_window_backdrop};
use crate::theme_colors::project_theme_colors;
use crate::theme_fonts::{
    default_mono_fallback, default_serif_fallback, default_ui_fallback, resolve_fonts,
    select_ui_font,
};

#[path = "theme_shadows.rs"]
mod shadows;

pub use crate::theme_colors::{
    NorelChartPalette, NorelDataPalette, active_chart_palette, active_data_palette,
    active_data_palette_for_scope,
};
pub use shadows::{
    hard_offset_box_shadow, island_box_shadows, shadow_box_shadows, soft_sculpted_overlay_shadows,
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

pub(crate) const MIN_TEXT_CONTRAST: f64 = 4.5;

/// Keep passing tokens intact. Otherwise mix toward the preferred ink just enough
/// to pass against the supplied solid surface, including the foreground's alpha.
#[must_use]
pub(crate) fn ensure_contrast(
    fg: RgbaColor,
    bg: RgbaColor,
    target: RgbaColor,
    min_ratio: f64,
) -> RgbaColor {
    let passes = |color: RgbaColor| color.composite_over(bg).contrast_ratio(bg) >= min_ratio;
    if passes(fg) {
        return fg;
    }
    let black = RgbaColor::from_hex(0x00_00_00);
    let white = RgbaColor::from_hex(0xFF_FF_FF);
    let fallback = if passes(target) {
        target
    } else if bg.contrast_ratio(black) >= bg.contrast_ratio(white) {
        black
    } else {
        white
    };
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..8 {
        let mid = (low + high) * 0.5;
        if passes(fg.blend(fallback, mid)) {
            high = mid;
        } else {
            low = mid;
        }
    }
    fg.blend(fallback, high)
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
        crate::editor::palette::project(theme, &style);

        theme.radius = px(style.radius.md);
        theme.radius_lg = px(style.radius.lg);
        theme.shadow = style.card_shadow.is_enabled();
        theme.focus_ring = style.show_focus_ring;
        theme.sheet.margin_top = px(style.spacing.titlebar_height);
        theme.notification.margins.top = px(style.spacing.titlebar_height + 16.0);
        theme.list.active_highlight = true;
        theme.scrollbar_mode = ScrollbarMode::Scrolling;

        theme.font_family = select_ui_font(style.use_mono_ui, &ui_font, &mono_font);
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

/// Convenience helper switching to a built-in [`norel_design::preset::PresetId`] and [`ThemeMode`]
/// using live runtime capabilities and applying all 6 channels in one call (eliminating repeated
/// `DesignConfig::for_preset` + `detect_runtime_capabilities` + `DesignPreset::resolve` glue).
pub fn switch_design_preset(
    id: norel_design::preset::PresetId,
    mode: ThemeMode,
    window: Option<&mut Window>,
    cx: &mut App,
) {
    let mut cfg = DesignConfig::for_preset(id);
    cfg.mode = mode;
    let preset = DesignPreset::resolve(cfg, crate::backdrop::detect_runtime_capabilities(cx));
    apply_design_preset(preset, window, cx);
}

/// Synchronizes backdrop appearance across all currently open GPUI windows (for multi-window apps
/// switching themes or presets from one window).
pub fn sync_all_windows_backdrop(cx: &mut App) {
    let preset = active_design_preset(cx);
    let handles: Vec<_> = cx.windows();
    for handle in handles {
        let _ = handle.update(cx, |_, window, _| {
            let _ = apply_window_backdrop(&preset, window);
        });
    }
}

/// Runs `f` against the active global [`DesignPreset`] and effective [`BackdropCapability`]
/// without cloning [`DesignPreset`] when [`NorelDesignState`] is initialized.
pub(crate) fn with_active_design_state<R>(
    cx: &App,
    f: impl FnOnce(&DesignPreset, BackdropCapability) -> R,
) -> R {
    if let Some(state) = cx.try_global::<NorelDesignState>() {
        f(&state.preset, state.effective_backdrop)
    } else {
        let fallback = DesignPreset::resolve_current(DesignConfig::default());
        f(&fallback, BackdropCapability::Opaque)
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
    with_active_design_state(cx, |preset, backdrop| {
        resolve_surface_bg(&preset.style, level, backdrop)
    })
}

/// Returns the effective background color for a `FloatingIsland` stage/inspector container
/// (`backdrop_alpha.island` when translucent, strictly opaque `a = 255` when opaque).
#[must_use]
pub fn active_island_bg(cx: &App) -> RgbaColor {
    with_active_design_state(cx, |preset, backdrop| {
        resolve_island_bg(&preset.style, backdrop)
    })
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

/// Returns the active resolved platform CJK + Latin sans-serif UI font family name,
/// ignoring [`StyleSpec::use_mono_ui`].
#[must_use]
pub fn norel_sans_font(cx: &App) -> SharedString {
    cx.try_global::<NorelDesignState>()
        .map(|state| state.ui_font.clone())
        .unwrap_or_else(|| SharedString::from(default_ui_fallback()))
}

/// Returns the active effective UI font family name: [`norel_mono_font`] when the active preset
/// enables `use_mono_ui`, otherwise [`norel_sans_font`].
#[must_use]
pub fn norel_ui_font(cx: &App) -> SharedString {
    cx.try_global::<NorelDesignState>()
        .map(|state| {
            select_ui_font(
                state.preset.style.use_mono_ui,
                &state.ui_font,
                &state.mono_font,
            )
        })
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

#[must_use]
pub(crate) fn select_heading_font(
    style: &StyleSpec,
    sans_font: &SharedString,
    mono_font: &SharedString,
    serif_font: &SharedString,
) -> SharedString {
    if style.use_serif_headings {
        serif_font.clone()
    } else {
        select_ui_font(style.use_mono_ui, sans_font, mono_font)
    }
}

/// Returns [`norel_serif_font`] when `preset.style.use_serif_headings` is `true`, otherwise
/// [`norel_ui_font`] (which resolves to monospace when `use_mono_ui` is enabled).
#[must_use]
pub fn active_heading_font(cx: &App) -> SharedString {
    if let Some(state) = cx.try_global::<NorelDesignState>() {
        return select_heading_font(
            &state.preset.style,
            &state.ui_font,
            &state.mono_font,
            &state.serif_font,
        );
    }
    let fallback = DesignPreset::resolve_current(DesignConfig::default());
    let sans = SharedString::from(default_ui_fallback());
    let mono = SharedString::from(default_mono_fallback());
    let serif = SharedString::from(default_serif_fallback());
    select_heading_font(&fallback.style, &sans, &mono, &serif)
}

#[cfg(test)]
#[path = "theme_bridge_tests.rs"]
mod tests;
