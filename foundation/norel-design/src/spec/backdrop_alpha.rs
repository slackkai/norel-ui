//! Per-tier surface alpha multipliers for translucent compositor backdrops.

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::pal::BackdropCapability;
use crate::spec::differentiation::CardStyle;
use crate::spec::style::{SurfaceLevel, ThemeMode};

const fn default_island_alpha() -> f32 {
    1.0
}

/// Per-tier surface alpha multipliers applied ONLY when an active translucent backdrop is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BackdropSurfaceAlpha {
    /// Root outer window bed (`SurfaceLevel::Canvas`). Opaque: `1.0`, Mica: `0.24`, Acrylic: `0.28`.
    pub canvas: f32,
    /// Titlebar & `FloatingGlassRail` chrome (`SurfaceLevel::Low`/`Lowest`). Opaque: `1.0`, Mica: `0.16`, Acrylic: `0.18`.
    pub chrome: f32,
    /// Floating main stage & inspector glass islands. Opaque: `1.0`, Mica: `0.42`, Acrylic: `0.48`.
    #[serde(default = "default_island_alpha")]
    pub island: f32,
    /// Standard `SpecularGlass` cards (`SurfaceLevel::Default`). Opaque: `1.0`, Mica: `0.58`, Acrylic: `0.62`.
    pub card: f32,
    /// Elevated popovers/modals/active controls (`SurfaceLevel::High`/`Highest`). Opaque: `1.0`, Mica: `0.78`, Acrylic: `0.80`.
    pub elevated: f32,
    /// Delicate outer frosted rim hairline opacity (`0.42` Mica / `0.46` Acrylic / `1.0` Opaque).
    pub border_alpha: f32,
    /// Curved 1px luminous top specular rim alpha (`0.22` Mica / `0.26` Acrylic / `0.0` non-glass Opaque).
    #[serde(default)]
    pub specular_rim_alpha: f32,
}

impl BackdropSurfaceAlpha {
    /// Fully opaque surface ladder (`1.0` across all rungs and borders, `0.0` specular rim).
    pub const OPAQUE: Self = Self {
        canvas: 1.0,
        chrome: 1.0,
        island: 1.0,
        card: 1.0,
        elevated: 1.0,
        border_alpha: 1.0,
        specular_rim_alpha: 0.0,
    };

    /// Windows 11 Mica / MicaAlt translucent alpha ladder calibrated to let desktop tint breathe.
    pub const MICA: Self = Self {
        canvas: 0.24,
        chrome: 0.16,
        island: 0.42,
        card: 0.58,
        elevated: 0.78,
        border_alpha: 0.42,
        specular_rim_alpha: 0.22,
    };

    /// Acrylic / macOS Vibrancy translucent alpha ladder.
    pub const ACRYLIC: Self = Self {
        canvas: 0.28,
        chrome: 0.18,
        island: 0.48,
        card: 0.62,
        elevated: 0.80,
        border_alpha: 0.46,
        specular_rim_alpha: 0.26,
    };

    /// Maps a resolved [`BackdropCapability`] to its calibrated alpha ladder.
    #[must_use]
    pub const fn for_backdrop(backdrop: BackdropCapability) -> Self {
        match backdrop {
            BackdropCapability::Opaque => Self::OPAQUE,
            BackdropCapability::Mica | BackdropCapability::MicaAlt => Self::MICA,
            BackdropCapability::Acrylic | BackdropCapability::Vibrancy => Self::ACRYLIC,
        }
    }

    /// Resolves the alpha multiplier (`0.0..=1.0`) for `level`.
    #[must_use]
    pub const fn alpha_for_level(self, level: SurfaceLevel) -> f32 {
        match level {
            SurfaceLevel::Canvas => self.canvas,
            SurfaceLevel::Lowest | SurfaceLevel::Low => self.chrome,
            SurfaceLevel::Default => self.card,
            SurfaceLevel::High | SurfaceLevel::Highest => self.elevated,
        }
    }
}

impl Default for BackdropSurfaceAlpha {
    fn default() -> Self {
        Self::OPAQUE
    }
}

/// Canonical `(specular_rim_color, specular_rim_alpha)` for a [`CardStyle`], [`ThemeMode`],
/// and active translucency state (shared by `NorelScope` and `DesignPresetBuilder`).
#[must_use]
pub(crate) const fn specular_rim_for_card_style(
    card_style: CardStyle,
    mode: ThemeMode,
    translucent: bool,
) -> (RgbaColor, f32) {
    match card_style {
        CardStyle::SpecularGlass => match mode {
            ThemeMode::Light => (
                RgbaColor::from_hex(0xFF_FF_FF),
                if translucent { 0.82 } else { 0.78 },
            ),
            ThemeMode::Dark => (
                RgbaColor::from_hex(0xE6_EE_FF),
                if translucent { 0.22 } else { 0.16 },
            ),
            ThemeMode::Oled => (RgbaColor::from_hex(0xE6_EE_FF), 0.14),
        },
        CardStyle::BeveledChassis => (
            RgbaColor::from_hex(0xFF_FF_FF),
            if mode.is_dark() { 0.14 } else { 0.72 },
        ),
        CardStyle::HairlineBox
        | CardStyle::BorderlessTonal
        | CardStyle::EditorialRule
        | CardStyle::HardOffsetCard => (RgbaColor::from_hex(0xFF_FF_FF), 0.0),
    }
}
