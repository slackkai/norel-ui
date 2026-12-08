#![forbid(unsafe_code)]
//! Zero-UI pure-Rust design system kernel for Norel.
//!
//! Consolidates color math (`material-colors 0.5.0` HCT interop), platform abstraction
//! and capability degradation (`pal`, `paths`), the 8-dimension design specification
//! (`spec`), complete `Precision`, `Tonal`, `Paper`, `Atmosphere`, `Tactile`, and `Swiss`
//! presets plus programmable [`DesignPresetBuilder`] (`preset`), logical keybindings
//! (`keymap`), and workspace pane contracts (`pane`).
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
    BackdropCapability, BackdropFallbackReason, FontStack, PlatformCapabilities, PlatformKind,
    PrimaryModifier, WINDOWS_MICA_MIN_BUILD, WindowControlsSide,
};
pub use pane::{
    IntentQueue, PaneDescriptor, PaneId, PaneIdGenerator, PaneMeta, ToastLevel, WorkspaceIntent,
};
pub use paths::{AppPaths, PalError, ScopedAppPaths, StandardAppPaths};
pub use preset::{
    ContrastIssue, ContrastReport, DesignConfig, DesignPreset, DesignPresetBuilder, PresetId,
    SeedColor,
};
pub use spec::{
    BackdropSurfaceAlpha, BorderStyle, ButtonStyle, CardStyle, ColorRoles, CubicBezier,
    DataPalette, Density, DensityScale, FeedbackSpec, InputStyle, InteractionPolicy,
    InteractionSignature, MotionSpec, NamedPalette, NavStyle, NorelScope, RadiusScale,
    RadiusTokens, ReduceMotionMode, ShadowElevation, ShellLayoutKind, SpacingTokens, SpringSpec,
    StyleSpec, SurfaceLevel, SurfacePolicy, SurfaceTokens, SwitchStyle, ThemeMode,
    TypographyTokens,
};
