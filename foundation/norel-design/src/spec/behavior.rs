//! Motion, micro-feedback, accessibility interaction policy, and navigation style contracts.

use serde::{Deserialize, Serialize};

use crate::pal::{PrimaryModifier, WindowControlsSide};
use crate::spec::differentiation::InteractionSignature;
pub use crate::spec::scope::NorelScope;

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

const fn default_spotlight_radius_px() -> f32 {
    128.0
}

const fn default_spotlight_alpha() -> f32 {
    0.16
}

/// Hover, press, selection state-layer, ink ripple, elastic switch, spotlight, and focus feedback specification.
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
    /// Primary tactile/visual interaction signature for `NorelFeedbackLayer` & `NorelButton`.
    #[serde(default)]
    pub signature: InteractionSignature,
    /// Cursor-tracking radial spotlight radius in logical pixels (`SpecularSpotlight`).
    #[serde(default = "default_spotlight_radius_px")]
    pub spotlight_radius_px: f32,
    /// Peak radial spotlight alpha (`0.0..=0.45`; Atmosphere Dark `0.18`, Light `0.24`, others `0.0`).
    #[serde(default = "default_spotlight_alpha")]
    pub spotlight_alpha: f32,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavStyle {
    /// Crisp expanded desktop sidebar with thin vertical accent bar (`Precision`).
    #[default]
    ExpandedSidebar,
    /// Compact vertical navigation rail with spring-animated pill indicator (`Tonal`).
    TonalNavRail,
    /// Borderless warm-paper editorial table of contents with ink bookmark notch (`Paper`).
    EditorialNav,
    /// Mica-breathing inset rail with frosted glass active capsule & spotlight hover (`Atmosphere`).
    FloatingGlassRail,
    /// Anodized hardware instrument rail with recessed active well & 6px signal LED (`Tactile`).
    HardwareRail,
    /// 2px-ruled architectural index with monospace `01/02` numbering & inverted active block (`Swiss`).
    GridIndex,
}

impl NavStyle {
    /// All six navigation presentations in canonical preset order.
    pub const ALL: [Self; 6] = [
        Self::ExpandedSidebar,
        Self::TonalNavRail,
        Self::EditorialNav,
        Self::FloatingGlassRail,
        Self::HardwareRail,
        Self::GridIndex,
    ];

    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ExpandedSidebar => "Expanded Sidebar",
            Self::TonalNavRail => "Tonal Nav Rail",
            Self::EditorialNav => "Editorial TOC",
            Self::FloatingGlassRail => "Floating Glass Rail",
            Self::HardwareRail => "Hardware Rail",
            Self::GridIndex => "Grid Index",
        }
    }

    /// `true` for sidebars that can collapse into an icon rail on narrow viewports
    /// (`ExpandedSidebar`, `EditorialNav`, `FloatingGlassRail`, `HardwareRail`, `GridIndex`);
    /// `false` for `TonalNavRail`.
    #[must_use]
    pub const fn supports_collapse(self) -> bool {
        !matches!(self, Self::TonalNavRail)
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
