//! Motion, micro-feedback, accessibility interaction policy, navigation style,
//! and local [`NorelScope`] override contracts.

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::pal::{PrimaryModifier, WindowControlsSide};
use crate::spec::style::{Density, SurfaceLevel, SurfacePolicy};

/// Normalized cubic-bezier easing parameters `(x1, y1, x2, y2)` matching
/// `gpui_base::Easing::cubic_bezier`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl CubicBezier {
    /// Creates a new cubic-bezier curve specification.
    #[must_use]
    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }
}

/// Analytic damped spring specification matching `gpui_base::Spring`
/// (`Spring::new(Duration::from_millis(response_ms)).with_damping(damping_ratio).with_epsilon(epsilon)`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringSpec {
    /// Characteristic response duration in milliseconds.
    pub response_ms: u32,
    /// Damping ratio (`1.0` = critically damped / zero overshoot; `0.80` = light lively bounce).
    pub damping_ratio: f32,
    /// Settling epsilon threshold (unit-appropriate: `< 0.01` normalized, `0.1` pixels).
    pub epsilon: f32,
}

impl SpringSpec {
    /// Creates a new [`SpringSpec`].
    #[must_use]
    pub const fn new(response_ms: u32, damping_ratio: f32, epsilon: f32) -> Self {
        Self {
            response_ms,
            damping_ratio,
            epsilon,
        }
    }
}

/// Complete motion specification projected directly into `gpui_component::Theme::motion`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotionSpec {
    /// Zero-duration instant transition (`0ms`).
    pub duration_instant_ms: u32,
    /// Fast state transition (`100ms` Precision / `140ms` Tonal).
    pub duration_fast_ms: u32,
    /// Standard entrance/exit duration (`150ms` Precision / `220ms` Tonal).
    pub duration_normal_ms: u32,
    /// Slow layout/modal emphasis duration (`220ms` Precision / `320ms` Tonal).
    pub duration_slow_ms: u32,
    /// Entrance easing curve.
    pub easing_enter: CubicBezier,
    /// Exit easing curve.
    pub easing_exit: CubicBezier,
    /// Layout movement easing curve.
    pub easing_move: CubicBezier,
    /// Spring governing switches, toggles, and compact controls (normalized `0..=1`).
    pub spring_control: SpringSpec,
    /// Spring governing tab indicators, nav-rail capsules, and layout slides (pixels).
    pub spring_move: SpringSpec,
    /// Short translation distance in logical pixels.
    pub distance_short_px: f32,
    /// Medium translation distance in logical pixels.
    pub distance_medium_px: f32,
}

impl MotionSpec {
    /// Short distance converted to `rem` units (assuming `16px = 1rem`).
    #[must_use]
    pub fn distance_short_rems(self) -> f32 {
        self.distance_short_px / 16.0
    }

    /// Medium distance converted to `rem` units (assuming `16px = 1rem`).
    #[must_use]
    pub fn distance_medium_rems(self) -> f32 {
        self.distance_medium_px / 16.0
    }
}

const fn default_ripple_duration_ms() -> u16 {
    380
}

const fn default_ripple_alpha() -> f32 {
    0.16
}

/// Hover, press, selection state-layer, ink ripple, elastic switch, and focus feedback specification.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FeedbackSpec {
    /// State-layer alpha on pointer hover (`0.0..=1.0`).
    pub hover_opacity: f32,
    /// State-layer alpha while pressed (`0.0..=1.0`).
    pub pressed_opacity: f32,
    /// State-layer alpha for selected/active items (`0.0..=1.0`).
    pub selected_opacity: f32,
    /// Subtle active press scale (`1.0` flat Precision / `0.985` tactile Tonal).
    pub pressed_scale: f32,
    /// Keyboard focus ring stroke width in logical pixels.
    pub focus_ring_width_px: f32,
    /// Whether hover/selection layers tint toward `primary` (`true` for Tonal).
    pub use_state_layer_tint: bool,
    /// Whether pointer-origin ink ripple feedback is enabled (`false` Precision / `true` Tonal).
    pub ripple_enabled: bool,
    /// Click-origin ink ripple expansion and fade duration in milliseconds.
    #[serde(default = "default_ripple_duration_ms")]
    pub ripple_duration_ms: u16,
    /// Peak translucent alpha (`0.0..=1.0`) for active click-origin ink ripples.
    #[serde(default = "default_ripple_alpha")]
    pub ripple_alpha: f32,
    /// Whether `NorelSwitch` uses Material 3 elastic thumb morphing + velocity stretch
    /// (`false` compact Precision / `true` elastic Tonal).
    #[serde(default)]
    pub elastic_switch_thumb: bool,
}

/// Application reduced-motion preference mapping 1:1 to `gpui_base::ReduceMotionPreference`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReduceMotionMode {
    /// Follow OS accessibility preference automatically.
    #[default]
    System,
    /// Force reduced motion regardless of OS preference.
    Reduce,
    /// Allow full motion regardless of OS preference.
    Allow,
}

impl ReduceMotionMode {
    /// Cycles `System -> Reduce -> Allow -> System`.
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::System => Self::Reduce,
            Self::Reduce => Self::Allow,
            Self::Allow => Self::System,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Reduce => "Reduce",
            Self::Allow => "Allow",
        }
    }
}

/// Primary navigation shell presentation dictated by the active [`crate::preset::DesignPreset`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavStyle {
    /// Crisp expanded desktop sidebar with thin vertical accent bar (`Precision`).
    ExpandedSidebar,
    /// Compact vertical navigation rail with spring-animated pill indicator (`Tonal`).
    TonalNavRail,
}

impl NavStyle {
    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ExpandedSidebar => "Expanded Sidebar",
            Self::TonalNavRail => "Tonal Nav Rail",
        }
    }
}

/// Cross-platform keyboard, hit-target, navigation, and accessibility policy.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InteractionPolicy {
    /// Platform primary shortcut modifier (`Cmd` on macOS, `Ctrl` elsewhere).
    pub primary_modifier: PrimaryModifier,
    /// Titlebar window caption button placement (`Left`, `Right`, `Hidden`).
    pub window_controls_side: WindowControlsSide,
    /// Effective reduced-motion preference.
    pub reduce_motion: ReduceMotionMode,
    /// Navigation shell chrome presentation.
    pub nav_style: NavStyle,
    /// Minimum accessible hit-target height in logical pixels.
    pub min_hit_target_px: f32,
    /// Whether visible keyboard focus rings are enabled.
    pub keyboard_focus_ring: bool,
}

/// Explicit local scope overrides for Norel-owned containers and controls
/// (e.g. `NorelSurface`, `NorelNavRail`).
///
/// Honors the 4-tier override priority:
/// `Global DesignPreset -> Local NorelScope -> Component Defaults -> Instance Styled`.
/// Upstream `gpui-component` controls remain driven by global `Theme` plus instance overrides.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct NorelScope {
    /// Override surface separation policy for this subtree.
    pub surface_policy: Option<SurfacePolicy>,
    /// Override surface elevation rung for this container.
    pub surface_level: Option<SurfaceLevel>,
    /// Override local control density.
    pub density: Option<Density>,
    /// Override corner radius in logical pixels.
    pub radius_override: Option<f32>,
    /// Override whether a `1px` hairline border is painted.
    pub show_border: Option<bool>,
    /// Override primary accent tint locally.
    pub accent_override: Option<RgbaColor>,
    /// Override click-origin ink ripple feedback locally.
    #[serde(default)]
    pub ripple_enabled: Option<bool>,
    /// Override elastic M3 switch thumb morphing locally.
    #[serde(default)]
    pub elastic_switch_thumb: Option<bool>,
}

impl NorelScope {
    /// Creates an empty scope that inherits everything from the global [`crate::preset::DesignPreset`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            surface_policy: None,
            surface_level: None,
            density: None,
            radius_override: None,
            show_border: None,
            accent_override: None,
            ripple_enabled: None,
            elastic_switch_thumb: None,
        }
    }

    /// Returns `true` when no local overrides are configured.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.surface_policy.is_none()
            && self.surface_level.is_none()
            && self.density.is_none()
            && self.radius_override.is_none()
            && self.show_border.is_none()
            && self.accent_override.is_none()
            && self.ripple_enabled.is_none()
            && self.elastic_switch_thumb.is_none()
    }

    /// Overrides the surface separation policy.
    #[must_use]
    pub const fn with_surface_policy(mut self, policy: SurfacePolicy) -> Self {
        self.surface_policy = Some(policy);
        self
    }

    /// Overrides the surface elevation level.
    #[must_use]
    pub const fn with_surface_level(mut self, level: SurfaceLevel) -> Self {
        self.surface_level = Some(level);
        self
    }

    /// Overrides local density.
    #[must_use]
    pub const fn with_density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    /// Overrides corner radius in logical pixels.
    #[must_use]
    pub const fn with_radius(mut self, radius_px: f32) -> Self {
        self.radius_override = Some(radius_px);
        self
    }

    /// Explicitly enables or suppresses hairline borders.
    #[must_use]
    pub const fn with_border(mut self, show_border: bool) -> Self {
        self.show_border = Some(show_border);
        self
    }

    /// Overrides the accent color locally.
    #[must_use]
    pub const fn with_accent(mut self, accent: RgbaColor) -> Self {
        self.accent_override = Some(accent);
        self
    }

    /// Locally enables or disables click-origin ink ripple feedback.
    #[must_use]
    pub const fn with_ripple(mut self, enabled: bool) -> Self {
        self.ripple_enabled = Some(enabled);
        self
    }

    /// Locally enables or disables M3 elastic switch thumb morphing.
    #[must_use]
    pub const fn with_elastic_switch(mut self, enabled: bool) -> Self {
        self.elastic_switch_thumb = Some(enabled);
        self
    }
}
