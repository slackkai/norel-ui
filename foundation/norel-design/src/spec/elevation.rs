//! Discrete shadow elevation depth tokens.

use serde::{Deserialize, Serialize};

/// Discrete shadow elevation depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShadowElevation {
    /// No drop shadow (flat hairline design).
    None,
    /// Soft ambient lift for tonal cards.
    Subtle,
    /// Standard elevated popovers / dropdowns.
    Medium,
    /// High floating modals, dialogs, and command palettes.
    Floating,
    /// Zero-blur crisp offset block shadow (`offset(3px, 3px), blur 0px`) for `Swiss` / neo-brutalism.
    HardOffset,
    /// Dual-layer warm ambient shadow + 1px inset top glaze highlight (`Ceramic`).
    SoftSculpted,
}

impl ShadowElevation {
    /// All six discrete shadow elevation depths.
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Subtle,
        Self::Medium,
        Self::Floating,
        Self::HardOffset,
        Self::SoftSculpted,
    ];

    /// Returns `true` when any shadow is drawn.
    #[must_use]
    pub const fn is_enabled(self) -> bool {
        !matches!(self, Self::None)
    }

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Subtle => "Subtle",
            Self::Medium => "Medium",
            Self::Floating => "Floating",
            Self::HardOffset => "Hard Offset",
            Self::SoftSculpted => "Soft Sculpted",
        }
    }
}
