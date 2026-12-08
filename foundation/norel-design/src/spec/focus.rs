//! Token-driven keyboard focus ring specification (`FocusRingKind`, `FocusRingSpec`).
//!
//! Resolved strictly from [`BorderStyle`], [`CardStyle`], [`StyleSpec`], and [`FeedbackSpec`]
//! with zero `PresetId` branching so custom presets and [`crate::spec::NorelScope`] overrides
//! inherit coherent, WCAG 2.2 compliant (`>= 2px`, `>= 3.0:1`) keyboard focus rings.

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::spec::behavior::FeedbackSpec;
use crate::spec::differentiation::{BorderStyle, CardStyle};
use crate::spec::style::StyleSpec;

/// Alpha byte (`round(0.35 * 255)`) for [`FocusRingKind::LuminousHalo`] outer glow.
const LUMINOUS_HALO_ALPHA: u8 = 89;

/// Visual focus ring grammar derived from structural border and card tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusRingKind {
    /// Zero-blur crisp double-line ink ring with surface gap (`Swiss`).
    InkDouble,
    /// Hardware accent lock ring with 1px surface gap (`Tactile`).
    HardwareLock,
    /// Primary perimeter ring plus soft 4px luminous outer halo (`Atmosphere`).
    LuminousHalo,
    /// Editorial ink perimeter ring with 1px warm paper gap (`Paper`).
    EditorialInk,
    /// Soft offset primary ring following pill/pebble curvature (`Tonal`, `Ceramic`).
    SoftOffset,
    /// Tight 1px-gap perimeter outline (`Precision`, `Terminal`) — the surface gap keeps
    /// the ring visible on `Primary`-filled buttons and checked switches.
    CrispPerimeter,
}

impl FocusRingKind {
    /// All six focus ring grammars in resolution priority order.
    pub const ALL: [Self; 6] = [
        Self::InkDouble,
        Self::HardwareLock,
        Self::LuminousHalo,
        Self::EditorialInk,
        Self::SoftOffset,
        Self::CrispPerimeter,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::InkDouble => "Ink Double",
            Self::HardwareLock => "Hardware Lock",
            Self::LuminousHalo => "Luminous Halo",
            Self::EditorialInk => "Editorial Ink",
            Self::SoftOffset => "Soft Offset",
            Self::CrispPerimeter => "Crisp Perimeter",
        }
    }

    /// Token-only resolution (ZERO `PresetId`), evaluated top-down.
    #[must_use]
    pub const fn resolve(border: BorderStyle, card: CardStyle) -> Self {
        if matches!(border, BorderStyle::BoldInk) || matches!(card, CardStyle::HardOffsetCard) {
            Self::InkDouble
        } else if matches!(border, BorderStyle::BeveledChassis)
            || matches!(card, CardStyle::BeveledChassis)
        {
            Self::HardwareLock
        } else if matches!(card, CardStyle::SpecularGlass) {
            Self::LuminousHalo
        } else if matches!(border, BorderStyle::EditorialRule)
            || matches!(card, CardStyle::EditorialRule)
        {
            Self::EditorialInk
        } else if matches!(border, BorderStyle::None) || matches!(card, CardStyle::BorderlessTonal)
        {
            Self::SoftOffset
        } else {
            Self::CrispPerimeter
        }
    }
}

/// Complete pure-Rust focus ring token bundle projected by UI crates and audited by contracts.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct FocusRingSpec {
    /// Resolved focus ring grammar.
    pub kind: FocusRingKind,
    /// Primary ring stroke color.
    pub color: RgbaColor,
    /// Ring stroke width in logical pixels (clamped to `>= 2.0` per WCAG 2.2 Focus Appearance).
    pub width_px: f32,
    /// Separation gap between the focused element and the ring stroke in logical pixels.
    pub offset_px: f32,
    /// Optional opaque gap fill color painted between the control edge and the exterior ring.
    pub gap_color: Option<RgbaColor>,
    /// Optional luminous outer glow color (`LuminousHalo`).
    pub halo_color: Option<RgbaColor>,
    /// Outer halo blur radius in logical pixels (`0.0` when no halo).
    pub halo_blur_px: f32,
    /// Outer halo spread radius in logical pixels (`0.0` when no halo).
    pub halo_spread_px: f32,
}

impl FocusRingSpec {
    /// Resolves a complete [`FocusRingSpec`] purely from `style` and `feedback` tokens.
    #[must_use]
    pub fn resolve(style: &StyleSpec, feedback: &FeedbackSpec) -> Self {
        let kind = FocusRingKind::resolve(style.border_style, style.card_style);
        let width_px = feedback.focus_ring_width_px.max(2.0);
        let c = &style.colors;
        let surface = c.surfaces.surface;
        let (color, offset_px, gap_color, halo_color, halo_blur_px, halo_spread_px) = match kind {
            FocusRingKind::InkDouble => (c.outline, 2.0, Some(surface), None, 0.0, 0.0),
            FocusRingKind::HardwareLock => (c.primary, 1.0, Some(surface), None, 0.0, 0.0),
            FocusRingKind::LuminousHalo => (
                c.primary,
                0.0,
                None,
                Some(c.primary.with_alpha(LUMINOUS_HALO_ALPHA)),
                4.0,
                2.0,
            ),
            FocusRingKind::EditorialInk => (c.on_surface, 1.0, Some(surface), None, 0.0, 0.0),
            FocusRingKind::SoftOffset => (c.primary, 2.0, Some(surface), None, 0.0, 0.0),
            FocusRingKind::CrispPerimeter => (c.primary, 1.0, Some(surface), None, 0.0, 0.0),
        };
        Self {
            kind,
            color,
            width_px,
            offset_px,
            gap_color,
            halo_color,
            halo_blur_px,
            halo_spread_px,
        }
    }

    /// Computes WCAG 2.1 contrast ratio of the focus ring stroke against `bg`.
    #[must_use]
    pub fn contrast_against(&self, bg: RgbaColor) -> f64 {
        self.color.composite_over(bg).contrast_ratio(bg)
    }
}
