//! Visual style tokens: mode, density, 5-level surface ladder, semantic color roles,
//! radii, spacing, typography, shadows, and resolved [`StyleSpec`].

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::pal::{BackdropCapability, FontStack, PlatformKind};
pub use crate::spec::backdrop_alpha::BackdropSurfaceAlpha;
use crate::spec::data_palette::{DataPalette, NamedPalette};
use crate::spec::differentiation::{
    BorderStyle, ButtonStyle, CardStyle, InputStyle, ShellLayoutKind, SwitchStyle,
};

/// Global appearance mode including pure-black OLED support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    /// Daylight light mode.
    Light,
    /// Low-glare dark mode.
    #[default]
    Dark,
    /// Pure-black (`#000000`) OLED dark mode.
    Oled,
}

impl ThemeMode {
    /// Returns `true` for [`ThemeMode::Dark`] and [`ThemeMode::Oled`].
    #[must_use]
    pub const fn is_dark(self) -> bool {
        !matches!(self, Self::Light)
    }

    /// Returns `true` only for [`ThemeMode::Oled`].
    #[must_use]
    pub const fn is_oled(self) -> bool {
        matches!(self, Self::Oled)
    }

    /// Cycles `Light -> Dark -> Oled -> Light`.
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Oled,
            Self::Oled => Self::Light,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::Oled => "OLED",
        }
    }

    /// Parses `"light"`, `"dark"`, or `"oled"` case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "oled" => Some(Self::Oled),
            _ => None,
        }
    }
}

/// Interactive sizing and whitespace density preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    /// High information density for pro desktop tools (`28px` controls).
    #[default]
    Compact,
    /// Balanced modern desktop density (`34px` controls).
    Standard,
    /// Roomier touch/accessibility-friendly density (`38px` controls).
    Comfortable,
}

impl Density {
    /// Cycles `Compact -> Standard -> Comfortable -> Compact`.
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Compact => Self::Standard,
            Self::Standard => Self::Comfortable,
            Self::Comfortable => Self::Compact,
        }
    }

    /// Platform-appropriate baseline density.
    #[must_use]
    pub const fn default_for_platform(platform: PlatformKind) -> Self {
        if platform.is_touch_first() {
            Self::Comfortable
        } else {
            Self::Compact
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
            Self::Comfortable => "Comfortable",
        }
    }

    /// Parses `"compact"`, `"standard"`, or `"comfortable"` case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "compact" => Some(Self::Compact),
            "standard" => Some(Self::Standard),
            "comfortable" => Some(Self::Comfortable),
            _ => None,
        }
    }
}

/// How surfaces establish visual hierarchy against adjacent containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfacePolicy {
    /// Flat neutral canvas separated by crisp `1px` hairline dividers (`Precision`).
    Hairline,
    /// Borderless 5-level tonal container fills with gentle elevation (`Tonal`).
    TonalElevation,
    /// Compositor-backed backdrop translucency with safe opaque fallback (`Atmosphere`).
    TranslucentBackdrop,
}

impl SurfacePolicy {
    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hairline => "Hairline",
            Self::TonalElevation => "Tonal Elevation",
            Self::TranslucentBackdrop => "Translucent Backdrop",
        }
    }
}

/// Named rung on the 5-level surface elevation ladder plus base canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceLevel {
    /// Root window canvas (`surface`).
    #[default]
    Canvas,
    /// Lowest-emphasis recessed or pure-background container (`surface_container_lowest`).
    Lowest,
    /// Low-emphasis sidebar / chrome container (`surface_container_low`).
    Low,
    /// Standard card / panel container (`surface_container`).
    Default,
    /// Elevated dialog / popover / input surface (`surface_container_high`).
    High,
    /// Highest-emphasis chip / hover / active surface (`surface_container_highest`).
    Highest,
}

/// 5-level Material/desktop surface elevation ladder plus base canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceTokens {
    /// Root window workspace canvas.
    pub surface: RgbaColor,
    /// Lowest container rung (deepest well in Dark, pure white in Light).
    pub surface_container_lowest: RgbaColor,
    /// Low container rung (sidebar, titlebar chrome, inset sections).
    pub surface_container_low: RgbaColor,
    /// Standard container rung (cards, sheets, panes).
    pub surface_container: RgbaColor,
    /// High container rung (modals, popovers, selected cards).
    pub surface_container_high: RgbaColor,
    /// Highest container rung (pressed/elevated controls, chips, tooltips).
    pub surface_container_highest: RgbaColor,
}

impl SurfaceTokens {
    /// Resolves a [`SurfaceLevel`] rung to its [`RgbaColor`].
    #[must_use]
    pub const fn at(self, level: SurfaceLevel) -> RgbaColor {
        match level {
            SurfaceLevel::Canvas => self.surface,
            SurfaceLevel::Lowest => self.surface_container_lowest,
            SurfaceLevel::Low => self.surface_container_low,
            SurfaceLevel::Default => self.surface_container,
            SurfaceLevel::High => self.surface_container_high,
            SurfaceLevel::Highest => self.surface_container_highest,
        }
    }
}

/// Complete semantic color role set powering both `norel-ui` and `gpui-component::Theme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorRoles {
    /// 5-level surface container ladder + base canvas.
    pub surfaces: SurfaceTokens,
    /// Primary high-contrast foreground text on surfaces.
    pub on_surface: RgbaColor,
    /// Secondary muted foreground text / metadata on surfaces.
    pub on_surface_muted: RgbaColor,
    /// Strong interactive/focused border color.
    pub outline: RgbaColor,
    /// Subtle structural hairline divider color.
    pub outline_variant: RgbaColor,
    /// Primary brand/accent fill.
    pub primary: RgbaColor,
    /// High-contrast foreground on `primary`.
    pub on_primary: RgbaColor,
    /// Tonal primary container fill (active pills, highlighted chips, cards).
    pub primary_container: RgbaColor,
    /// High-contrast foreground on `primary_container`.
    pub on_primary_container: RgbaColor,
    /// Secondary tonal container fill (navigation rail indicator, secondary pills).
    pub secondary_container: RgbaColor,
    /// High-contrast foreground on `secondary_container`.
    pub on_secondary_container: RgbaColor,
    /// Tertiary tonal container fill (complementary accents/badges).
    pub tertiary_container: RgbaColor,
    /// High-contrast foreground on `tertiary_container`.
    pub on_tertiary_container: RgbaColor,
    /// Destructive/error, positive/success, and caution/warning semantic role triplets.
    pub danger: RgbaColor,
    pub on_danger: RgbaColor,
    pub danger_container: RgbaColor,
    pub on_danger_container: RgbaColor,
    pub success: RgbaColor,
    pub on_success: RgbaColor,
    pub success_container: RgbaColor,
    pub on_success_container: RgbaColor,
    pub warning: RgbaColor,
    pub on_warning: RgbaColor,
    pub warning_container: RgbaColor,
    pub on_warning_container: RgbaColor,
    /// High-contrast inverted surface (tooltips, snackbars).
    pub inverse_surface: RgbaColor,
    /// Text painted on `inverse_surface`.
    pub inverse_on_surface: RgbaColor,
    /// Accent action color on `inverse_surface`.
    pub inverse_primary: RgbaColor,
    /// Translucent modal backdrop scrim.
    pub overlay_scrim: RgbaColor,
    /// 8-series categorical HCT data-visualization palette plus financial & grid tokens.
    #[serde(default)]
    pub data: DataPalette,
    /// Mode-aware 6-hue base + light named palette.
    #[serde(default)]
    pub named: NamedPalette,
}

/// Corner radius scale in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RadiusTokens {
    /// Square (`0px`).
    pub none: f32,
    /// Small controls, status badges, inline chips.
    pub sm: f32,
    /// Inputs, list rows, menu items.
    pub md: f32,
    /// Dialogs, popovers, sheets.
    pub lg: f32,
    /// Large hero panels or floating sheets.
    pub xl: f32,
    /// Default card container corner radius (`6px` Precision / `20px` Tonal / `2px` Paper / `14px` Atmosphere / `8px` Tactile / `0px` Swiss).
    pub card: f32,
    /// Default button corner radius (`4px` Precision / `999px` pill Tonal / `4px` Paper / `10px` Atmosphere / `6px` Tactile / `0px` Swiss).
    pub button: f32,
    /// Full pill rounding (`999px`).
    pub pill: f32,
}

/// Logical-pixel spacing and sizing rhythm tokens.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpacingTokens {
    /// Micro gap.
    pub xxs: f32,
    /// Tight inline gap.
    pub xs: f32,
    /// Small padding/gap.
    pub sm: f32,
    /// Standard section padding.
    pub md: f32,
    /// Large view/card padding.
    pub lg: f32,
    /// Extra-large separation.
    pub xl: f32,
    /// Standard button/input hit-target height.
    pub control_height: f32,
    /// Custom frameless titlebar height.
    pub titlebar_height: f32,
    /// Expanded navigation sidebar width.
    pub sidebar_width: f32,
    /// Collapsed / Tonal vertical navigation rail width.
    pub nav_rail_width: f32,
    /// Window width below which expanded sidebars auto-collapse.
    pub sidebar_collapse_breakpoint: f32,
    /// Virtual list / menu item row height.
    pub list_row_height: f32,
    /// Outer inset gap in logical pixels (`8.0` Atmosphere, `4-8` Tactile chassis, `0.0` others).
    #[serde(default)]
    pub island_gap_px: f32,
}

/// Font size and line-height scale in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TypographyTokens {
    /// Small caption / metadata size.
    pub caption_px: f32,
    /// Primary body copy size.
    pub body_px: f32,
    /// Section subheading size.
    pub subheading_px: f32,
    /// Page heading size.
    pub heading_px: f32,
    /// Monospace code / log size.
    pub mono_px: f32,
    /// Line-height multiplier for body copy.
    pub body_line_height: f32,
    /// Line-height multiplier for headings.
    pub heading_line_height: f32,
}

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
}

impl ShadowElevation {
    /// Returns `true` when any shadow is drawn.
    #[must_use]
    pub const fn is_enabled(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// Complete resolved visual style specification for a [`crate::preset::DesignPreset`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct StyleSpec {
    /// Active light/dark/OLED mode.
    pub mode: ThemeMode,
    /// Effective density.
    pub density: Density,
    /// Surface separation strategy.
    pub surface_policy: SurfacePolicy,
    /// Safe resolved window backdrop after capability degradation.
    pub resolved_backdrop: BackdropCapability,
    /// Surface alpha ladder synced to `resolved_backdrop` (`OPAQUE` whenever `resolved_backdrop == Opaque`).
    pub backdrop_alpha: BackdropSurfaceAlpha,
    /// Complete semantic color roles + 5-level surface ladder.
    pub colors: ColorRoles,
    /// Corner radius tokens.
    pub radius: RadiusTokens,
    /// Spacing and sizing rhythm tokens.
    pub spacing: SpacingTokens,
    /// Typography sizing scale.
    pub typography: TypographyTokens,
    /// Default shadow elevation for cards/panels.
    pub card_shadow: ShadowElevation,
    /// Shadow elevation for floating modals/popovers.
    pub overlay_shadow: ShadowElevation,
    /// Whether standard cards draw a `1px` `outline_variant` border.
    pub show_card_border: bool,
    /// Whether focused controls draw an exterior focus ring.
    pub show_focus_ring: bool,
    /// Ordered CJK + Latin platform font fallback stacks.
    #[serde(skip)]
    pub fonts: FontStack,
    /// Top-level spatial shell topology.
    pub shell_layout: ShellLayoutKind,
    /// Default card container visual paradigm.
    pub card_style: CardStyle,
    /// Default button geometry and surface paradigm.
    pub button_style: ButtonStyle,
    /// Default single-line input frame paradigm.
    pub input_style: InputStyle,
    /// Default toggle switch geometry and motion paradigm.
    pub switch_style: SwitchStyle,
    /// Structural container border paradigm independent of `PresetId`.
    #[serde(default)]
    pub border_style: BorderStyle,
    /// `true` ONLY for `Paper` (renders page headings, titlebar, and TOC headers in serif).
    pub use_serif_headings: bool,
    /// Luminous top/outer rim highlight color (`Atmosphere` glass & `Tactile` aluminum bevel).
    pub specular_rim_color: RgbaColor,
    /// Effective 1px luminous top specular rim alpha (`0.0` flat; `Atmosphere` & `Tactile`).
    pub specular_rim_alpha: f32,
}

impl StyleSpec {
    /// Returns the surface color at `level` with `backdrop_alpha` applied when `translucent` is true,
    /// or fully opaque (`a = 255`) when `translucent` is false.
    #[must_use]
    pub fn surface_bg_for_backdrop(&self, level: SurfaceLevel, translucent: bool) -> RgbaColor {
        let base = self.colors.surfaces.at(level);
        if !translucent {
            return base.with_alpha(255);
        }
        let alpha = self.backdrop_alpha.alpha_for_level(level).clamp(0.0, 1.0);
        let alpha_byte = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        base.with_alpha(alpha_byte)
    }

    /// Returns the surface color for a `FloatingIsland` stage/inspector glass container:
    /// uses `SurfaceLevel::Low` base with `backdrop_alpha.island` when translucent, or solid `a = 255` when opaque.
    #[must_use]
    pub fn island_bg_for_backdrop(&self, translucent: bool) -> RgbaColor {
        let base = self.colors.surfaces.at(SurfaceLevel::Low);
        if !translucent {
            return base.with_alpha(255);
        }
        let alpha = self.backdrop_alpha.island.clamp(0.0, 1.0);
        let alpha_byte = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        base.with_alpha(alpha_byte)
    }
}
