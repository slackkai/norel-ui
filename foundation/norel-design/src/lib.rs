#![forbid(unsafe_code)]
//! Zero-UI pure-Rust design system kernel for Norel.
//!
//! Consolidates color math (`material-colors 0.5.0` HCT interop), platform abstraction
//! and capability degradation (`pal`, `paths`), the 8-dimension design specification
//! (`spec`), complete `Precision` and `Tonal` presets (`preset`), logical keybindings
//! (`keymap`), and loosely coupled workspace pane contracts (`pane`).
//!
//! Guaranteed zero GPUI / OS-FFI dependencies so all four targets
//! (Windows, macOS, Linux, Android) remain continuously compilable.

pub mod color;
pub mod keymap;
pub mod pal;
pub mod pane;
pub mod paths;
pub mod preset;
pub mod spec;

pub use color::{ColorParseError, RgbaColor};
pub use keymap::{
    CommandDescriptor, CommandId, CommandRegistry, KeyChord, KeyModifiers, LogicalKey,
};
pub use pal::{
    BackdropCapability, FontStack, PlatformCapabilities, PlatformKind, PrimaryModifier,
    WINDOWS_MICA_MIN_BUILD, WindowControlsSide,
};
pub use pane::{
    IntentQueue, PaneDescriptor, PaneId, PaneIdGenerator, PaneMeta, ToastLevel, WorkspaceIntent,
};
pub use paths::{AppPaths, PalError, ScopedAppPaths, StandardAppPaths};
pub use preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
pub use spec::{
    ColorRoles, CubicBezier, Density, FeedbackSpec, InteractionPolicy, MotionSpec, NavStyle,
    NorelScope, RadiusTokens, ReduceMotionMode, ShadowElevation, SpacingTokens, SpringSpec,
    StyleSpec, SurfaceLevel, SurfacePolicy, SurfaceTokens, ThemeMode, TypographyTokens,
};
