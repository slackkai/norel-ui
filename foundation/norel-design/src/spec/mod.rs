//! Core design specification models covering style, motion, feedback,
//! interaction policies, and local [`NorelScope`] overrides.

pub mod behavior;
pub mod style;

pub use behavior::{
    CubicBezier, FeedbackSpec, InteractionPolicy, MotionSpec, NavStyle, NorelScope,
    ReduceMotionMode, SpringSpec,
};
pub use style::{
    ColorRoles, Density, RadiusTokens, ShadowElevation, SpacingTokens, StyleSpec, SurfaceLevel,
    SurfacePolicy, SurfaceTokens, ThemeMode, TypographyTokens,
};
