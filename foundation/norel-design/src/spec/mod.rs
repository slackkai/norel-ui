//! Core design specification models covering style, motion, feedback,
//! interaction policies, HCT data/named palettes, and local [`NorelScope`] overrides.

pub mod backdrop_alpha;
pub mod behavior;
pub mod data_palette;
pub mod differentiation;
pub mod elevation;
pub mod focus;
pub mod scope;
pub mod style;

pub use backdrop_alpha::BackdropSurfaceAlpha;
pub use behavior::{
    CubicBezier, FeedbackSpec, InteractionPolicy, MotionSpec, NavStyle, ReduceMotionMode,
    SpringSpec,
};
pub use data_palette::{DataPalette, NamedPalette};
pub use differentiation::{
    BorderStyle, ButtonStyle, CardStyle, InputStyle, InteractionSignature, ShellLayoutKind,
    SwitchStyle,
};
pub use elevation::ShadowElevation;
pub use focus::{FocusRingKind, FocusRingSpec};
pub use scope::NorelScope;
pub use style::{
    ColorRoles, Density, RadiusTokens, SpacingTokens, StyleSpec, SurfaceLevel, SurfacePolicy,
    SurfaceTokens, ThemeMode, TypographyTokens,
};

/// Convenience alias for [`RadiusTokens`].
pub type RadiusScale = RadiusTokens;

/// Convenience alias for [`Density`].
pub type DensityScale = Density;
