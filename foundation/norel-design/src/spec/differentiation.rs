//! Structural differentiation enums giving `Precision`, `Tonal`, `Paper`, `Atmosphere`,
//! `Tactile`, and `Swiss` distinct spatial topology, widget geometry, and interaction physics.

use serde::{Deserialize, Serialize};

/// Top-level workspace shell topology dictated by the active [`crate::preset::DesignPreset`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellLayoutKind {
    /// Precision: edge-to-edge 0px-gap docked panes separated by crisp 1px hairlines.
    #[default]
    DockedGrid,
    /// Tonal: borderless tonal surface zones paired with an 80px vertical rail.
    TonalBlocks,
    /// Paper: calm borderless warm canvas, serif page headers, 820px reading measure.
    EditorialCanvas,
    /// Atmosphere: Mica-breathing bed with 8px-inset floating rounded glass Stage & Inspector islands.
    FloatingIsland,
    /// Tactile: 6px anodized chassis seams paired with 1px beveled instrument panel frames.
    HardwareChassis,
    /// Swiss: 0px-gap architectural grid divided by bold 2px solid ink structural rules.
    SwissGrid,
}

impl ShellLayoutKind {
    /// All six structural shell topologies in canonical preset order.
    pub const ALL: [Self; 6] = [
        Self::DockedGrid,
        Self::TonalBlocks,
        Self::EditorialCanvas,
        Self::FloatingIsland,
        Self::HardwareChassis,
        Self::SwissGrid,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::DockedGrid => "Docked Grid",
            Self::TonalBlocks => "Tonal Blocks",
            Self::EditorialCanvas => "Editorial Canvas",
            Self::FloatingIsland => "Floating Island",
            Self::HardwareChassis => "Hardware Chassis",
            Self::SwissGrid => "Swiss Grid",
        }
    }
}

/// Visual paradigm for card and section containers (`NorelSurface`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardStyle {
    /// Precision: 4-sided 1px hairline box, sharp 6px radius, no shadow.
    #[default]
    HairlineBox,
    /// Tonal: borderless 5-level tonal fill, 20px radius, subtle ambient shadow.
    BorderlessTonal,
    /// Paper: unboxed editorial sheet — top & bottom 1px warm ink rules only, zero side walls.
    EditorialRule,
    /// Atmosphere: translucent frosted glass, 14px radius, 1px luminous top specular rim + shadow.
    SpecularGlass,
    /// Tactile: 8px matte module plate with 1px top aluminum highlight bevel and 2px dark bottom lip.
    BeveledChassis,
    /// Swiss: 0px sharp rectangle with 2px solid ink border and 3px,3px zero-blur hard offset shadow.
    HardOffsetCard,
}

impl CardStyle {
    /// All six card paradigms in canonical preset order.
    pub const ALL: [Self; 6] = [
        Self::HairlineBox,
        Self::BorderlessTonal,
        Self::EditorialRule,
        Self::SpecularGlass,
        Self::BeveledChassis,
        Self::HardOffsetCard,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::HairlineBox => "Hairline Box",
            Self::BorderlessTonal => "Borderless Tonal",
            Self::EditorialRule => "Editorial Rule",
            Self::SpecularGlass => "Specular Glass",
            Self::BeveledChassis => "Beveled Chassis",
            Self::HardOffsetCard => "Hard Offset Card",
        }
    }
}

/// Visual and geometric paradigm for action buttons (`NorelButton`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonStyle {
    /// Precision: 4px corners, crisp 1px borders, compact technical footprint.
    #[default]
    SharpOutlined,
    /// Tonal: 999px full pill, borderless tonal container fills, ripple + spring bounce.
    TonalPill,
    /// Paper: 4px editorial ink stamp / 1px ink outline / underline-reveal ghost.
    InkStamp,
    /// Atmosphere: 10px frosted glass fill + 1px luminous top specular rim + reveal spotlight.
    FrostedGlass,
    /// Tactile: 6px raised hardware keycap with 1px top highlight and 2px dark bottom lip.
    RaisedKeycap,
    /// Swiss: 0px 2px solid-bordered block with 3px hard offset shadow that shifts on press.
    HardOffsetBlock,
}

impl ButtonStyle {
    /// All six button paradigms in canonical preset order.
    pub const ALL: [Self; 6] = [
        Self::SharpOutlined,
        Self::TonalPill,
        Self::InkStamp,
        Self::FrostedGlass,
        Self::RaisedKeycap,
        Self::HardOffsetBlock,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SharpOutlined => "Sharp Outlined",
            Self::TonalPill => "Tonal Pill",
            Self::InkStamp => "Ink Stamp",
            Self::FrostedGlass => "Frosted Glass",
            Self::RaisedKeycap => "Raised Keycap",
            Self::HardOffsetBlock => "Hard Offset Block",
        }
    }

    /// Canonical button corner radius in logical pixels for cross-preset mixing.
    #[must_use]
    pub const fn canonical_radius_px(self) -> f32 {
        match self {
            Self::SharpOutlined | Self::InkStamp => 4.0,
            Self::TonalPill => 999.0,
            Self::FrostedGlass => 10.0,
            Self::RaisedKeycap => 6.0,
            Self::HardOffsetBlock => 0.0,
        }
    }
}

/// Visual and geometric paradigm for single-line text input frames (`NorelInputFrame`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputStyle {
    /// Precision: 4px recessed box with crisp 1px hairline border.
    #[default]
    CrispBox,
    /// Tonal: 999px borderless filled tonal pill with 2px focus ring.
    FilledPill,
    /// Paper: transparent boxless field with bottom-only 1px -> 2px warm ink rule.
    UnderlineRule,
    /// Atmosphere: 10px translucent frosted glass well + 1px luminous top sheen.
    GlassField,
    /// Tactile: 6px machined recessed well with 1px top inner shadow and subtle bottom rim reflection.
    RecessedWell,
    /// Swiss: 0px 2px solid ink box with 2px accent hard-offset shadow on focus.
    BoldGridBox,
}

impl InputStyle {
    /// All six input frame paradigms in canonical preset order.
    pub const ALL: [Self; 6] = [
        Self::CrispBox,
        Self::FilledPill,
        Self::UnderlineRule,
        Self::GlassField,
        Self::RecessedWell,
        Self::BoldGridBox,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CrispBox => "Crisp Box",
            Self::FilledPill => "Filled Pill",
            Self::UnderlineRule => "Underline Rule",
            Self::GlassField => "Glass Field",
            Self::RecessedWell => "Recessed Well",
            Self::BoldGridBox => "Bold Grid Box",
        }
    }
}

/// Track and thumb geometry/motion paradigm for toggle switches (`NorelSwitch`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SwitchStyle {
    /// Precision: 34x18px crisp mechanical 4px-radius track + 12x12px chamfered thumb.
    #[default]
    MechanicalCompact,
    /// Tonal: 52x30px M3 pill track + elastic morphing/stretching thumb + check icon.
    MaterialElastic,
    /// Paper: 40x22px hollow 1.5px warm ink outline track + circular ink dot thumb.
    EditorialInk,
    /// Atmosphere: 44x24px frosted glass track + 1px top specular rim + luminous pearl thumb.
    FrostedGlass,
    /// Tactile: 44x22px rectangular rocker switch with 20x16px beveled keycap and 5px signal LED.
    HardwareRocker,
    /// Swiss: 42x22px 0px 2px-bordered track with 14x14px square block thumb and hard offset shadow.
    BrutalistToggle,
}

impl SwitchStyle {
    /// All six switch paradigms in canonical preset order.
    pub const ALL: [Self; 6] = [
        Self::MechanicalCompact,
        Self::MaterialElastic,
        Self::EditorialInk,
        Self::FrostedGlass,
        Self::HardwareRocker,
        Self::BrutalistToggle,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MechanicalCompact => "Mechanical Compact",
            Self::MaterialElastic => "Material Elastic",
            Self::EditorialInk => "Editorial Ink",
            Self::FrostedGlass => "Frosted Glass",
            Self::HardwareRocker => "Hardware Rocker",
            Self::BrutalistToggle => "Brutalist Toggle",
        }
    }
}

/// Primary tactile and visual micro-interaction signature (`NorelFeedbackLayer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionSignature {
    /// Precision: instant crisp 1px active/hover outline frame; zero ripple, scale, or glow.
    #[default]
    MechanicalCrisp,
    /// Tonal: click-origin Ink Ripple + underdamped spring press compression/rebound.
    ElasticRipple,
    /// Paper: calm 2px bottom ink-underline reveal + quiet opacity wash fade.
    InkCrossFade,
    /// Atmosphere: cursor-tracking radial Fluent Reveal spotlight + near-cursor border rim brighten.
    SpecularSpotlight,
    /// Tactile: event-driven physical depression detent and mechanical latch (0% idle CPU).
    PhysicalDetent,
    /// Swiss: event-driven high-contrast outline/invert hover and hard-shadow press shift (0% idle CPU).
    HardOffsetPress,
}

impl InteractionSignature {
    /// All six interaction signatures in canonical preset order.
    pub const ALL: [Self; 6] = [
        Self::MechanicalCrisp,
        Self::ElasticRipple,
        Self::InkCrossFade,
        Self::SpecularSpotlight,
        Self::PhysicalDetent,
        Self::HardOffsetPress,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MechanicalCrisp => "Mechanical Crisp",
            Self::ElasticRipple => "Elastic Ripple",
            Self::InkCrossFade => "Ink Cross-Fade",
            Self::SpecularSpotlight => "Specular Spotlight",
            Self::PhysicalDetent => "Physical Detent",
            Self::HardOffsetPress => "Hard Offset Press",
        }
    }
}

/// Structural container border paradigm independent of `PresetId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BorderStyle {
    /// Borderless tonal elevation (`Tonal`).
    None,
    /// Crisp 1px `outline_variant` hairline (`Precision`, `Atmosphere`).
    #[default]
    Hairline,
    /// Horizontal top/bottom editorial ink rules (`Paper`).
    EditorialRule,
    /// 1px strong `outline` + top aluminum highlight bevel & dark bottom lip (`Tactile`).
    BeveledChassis,
    /// Bold 2px solid high-contrast `outline` ink frame (`Swiss`).
    BoldInk,
}

impl BorderStyle {
    /// All five structural container border paradigms.
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::Hairline,
        Self::EditorialRule,
        Self::BeveledChassis,
        Self::BoldInk,
    ];

    /// Short human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Hairline => "Hairline",
            Self::EditorialRule => "Editorial Rule",
            Self::BeveledChassis => "Beveled Chassis",
            Self::BoldInk => "Bold Ink",
        }
    }

    /// Canonical border style aligned with a [`CardStyle`].
    #[must_use]
    pub const fn for_card_style(card: CardStyle) -> Self {
        match card {
            CardStyle::HairlineBox | CardStyle::SpecularGlass => Self::Hairline,
            CardStyle::BorderlessTonal => Self::None,
            CardStyle::EditorialRule => Self::EditorialRule,
            CardStyle::BeveledChassis => Self::BeveledChassis,
            CardStyle::HardOffsetCard => Self::BoldInk,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{BackdropSurfaceAlpha, FeedbackSpec, NavStyle, NorelScope, SpacingTokens};

    fn assert_enum_metadata<T>(variants: &[T], expected_len: usize, label_fn: fn(T) -> &'static str)
    where
        T: Copy + Eq + std::fmt::Debug + serde::Serialize + serde::de::DeserializeOwned,
    {
        assert_eq!(variants.len(), expected_len);
        for &variant in variants {
            assert!(!label_fn(variant).is_empty());
            let round_trip = serde_json::to_string(&variant)
                .ok()
                .and_then(|json| serde_json::from_str::<T>(&json).ok());
            assert_eq!(round_trip, Some(variant));
        }
    }

    #[test]
    fn differentiation_enums_and_nav_style_have_complete_metadata() {
        assert_enum_metadata(&ShellLayoutKind::ALL, 6, ShellLayoutKind::label);
        assert_enum_metadata(&CardStyle::ALL, 6, CardStyle::label);
        assert_enum_metadata(&ButtonStyle::ALL, 6, ButtonStyle::label);
        assert_enum_metadata(&InputStyle::ALL, 6, InputStyle::label);
        assert_enum_metadata(&SwitchStyle::ALL, 6, SwitchStyle::label);
        assert_enum_metadata(&InteractionSignature::ALL, 6, InteractionSignature::label);
        assert_enum_metadata(&BorderStyle::ALL, 5, BorderStyle::label);
        assert_enum_metadata(&NavStyle::ALL, 6, NavStyle::label);
        assert_eq!(BorderStyle::default(), BorderStyle::Hairline);
        assert_eq!(NavStyle::default(), NavStyle::ExpandedSidebar);
        assert!(!NavStyle::TonalNavRail.supports_collapse());
        for (nav, label) in [
            (NavStyle::ExpandedSidebar, "Expanded Sidebar"),
            (NavStyle::EditorialNav, "Editorial TOC"),
            (NavStyle::FloatingGlassRail, "Floating Glass Rail"),
            (NavStyle::HardwareRail, "Hardware Rail"),
            (NavStyle::GridIndex, "Grid Index"),
        ] {
            assert!(nav.supports_collapse() && nav.label() == label);
        }
        assert_eq!(NavStyle::TonalNavRail.label(), "Tonal Nav Rail");
    }

    #[test]
    fn scope_builders_and_legacy_phase1_json_deserialize_safely() {
        assert!(NorelScope::new().is_empty());
        let scope = NorelScope::new()
            .with_ripple(true)
            .with_elastic_switch(false)
            .with_card_style(CardStyle::EditorialRule)
            .with_switch_style(SwitchStyle::EditorialInk)
            .with_interaction_signature(InteractionSignature::InkCrossFade);
        assert!(!scope.is_empty());
        assert_eq!(scope.card_style, Some(CardStyle::EditorialRule));
        assert_eq!(scope.switch_style, Some(SwitchStyle::EditorialInk));
        assert_eq!(
            scope.interaction_signature,
            Some(InteractionSignature::InkCrossFade)
        );

        let legacy_feedback = r#"{
            "hover_opacity":0.06,"pressed_opacity":0.11,"selected_opacity":0.12,
            "pressed_scale":1.0,"focus_ring_width_px":1.5,"use_state_layer_tint":false,"ripple_enabled":false
        }"#;
        let decoded: Result<FeedbackSpec, _> = serde_json::from_str(legacy_feedback);
        assert!(decoded.is_ok());
        if let Ok(spec) = decoded {
            assert!(!spec.ripple_enabled && !spec.elastic_switch_thumb);
            assert_eq!(spec.ripple_duration_ms, 380);
            assert!((spec.ripple_alpha - 0.16).abs() < 1e-6);
            assert_eq!(spec.signature, InteractionSignature::MechanicalCrisp);
            assert!((spec.spotlight_radius_px - 128.0).abs() < 1e-6);
            assert!((spec.spotlight_alpha - 0.16).abs() < 1e-6);
        }

        assert_eq!(
            serde_json::from_str::<NorelScope>(r#"{"show_border":true}"#).ok(),
            Some(NorelScope::new().with_border(true))
        );
        let legacy_alpha =
            r#"{"canvas":0.72,"chrome":0.62,"card":0.82,"elevated":0.90,"border_alpha":0.55}"#;
        let decoded_alpha: Result<BackdropSurfaceAlpha, _> = serde_json::from_str(legacy_alpha);
        assert!(decoded_alpha.is_ok());
        if let Ok(alpha) = decoded_alpha {
            assert!((alpha.island - 1.0).abs() < 1e-6 && alpha.specular_rim_alpha.abs() < 1e-6);
        }
        let legacy_spacing = r#"{"xxs":2.0,"xs":4.0,"sm":8.0,"md":12.0,"lg":16.0,"xl":20.0,"control_height":28.0,"titlebar_height":32.0,"sidebar_width":196.0,"nav_rail_width":52.0,"sidebar_collapse_breakpoint":760.0,"list_row_height":28.0}"#;
        let decoded_spacing: Result<SpacingTokens, _> = serde_json::from_str(legacy_spacing);
        assert!(decoded_spacing.is_ok());
        if let Ok(spacing) = decoded_spacing {
            assert!(spacing.island_gap_px.abs() < 1e-6);
        }
    }
}
