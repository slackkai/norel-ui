//! Full 8-dimension `Tactile` preset resolver: Dieter Rams / Braun / Teenage Engineering
//! anodized warm-aluminum (Light) and charcoal (Dark/OLED) hardware language.

use material_colors::palette::TonalPalette;

use crate::color::RgbaColor;
use crate::pal::PlatformCapabilities;
use crate::preset::{DesignConfig, DesignPreset, PresetId};
use crate::spec::{
    BackdropSurfaceAlpha, BorderStyle, ButtonStyle, CardStyle, ColorRoles, CubicBezier,
    DataPalette, Density, FeedbackSpec, InputStyle, InteractionPolicy, InteractionSignature,
    MotionSpec, NamedPalette, NavStyle, RadiusTokens, ShadowElevation, ShellLayoutKind,
    SpacingTokens, SpringSpec, StyleSpec, SurfacePolicy, SurfaceTokens, SwitchStyle, ThemeMode,
    TypographyTokens,
};

/// Resolves the complete 8-dimension `Tactile` [`DesignPreset`].
pub(crate) fn resolve_tactile(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::Hairline
    };

    let colors = resolve_tactile_colors(config.mode, config.seed.color());
    let spacing = tactile_spacing(density);
    let typography = tactile_typography(density);
    let radius = tactile_radius();
    let specular_rim_alpha = if config.mode.is_dark() { 0.14 } else { 0.72 };

    let style = StyleSpec {
        mode: config.mode,
        density,
        surface_policy,
        resolved_backdrop,
        backdrop_alpha,
        colors,
        radius,
        spacing,
        typography,
        card_shadow: ShadowElevation::Subtle,
        overlay_shadow: ShadowElevation::Medium,
        show_card_border: true,
        show_focus_ring: true,
        fonts: caps.platform.font_stack(),
        shell_layout: ShellLayoutKind::HardwareChassis,
        card_style: CardStyle::BeveledChassis,
        button_style: ButtonStyle::RaisedKeycap,
        input_style: InputStyle::RecessedWell,
        switch_style: SwitchStyle::HardwareRocker,
        border_style: BorderStyle::BeveledChassis,
        use_serif_headings: false,
        use_mono_ui: false,
        specular_rim_color: RgbaColor::from_hex(0xFF_FF_FF),
        specular_rim_alpha,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 90,
        duration_normal_ms: 140,
        duration_slow_ms: 210,
        easing_enter: CubicBezier::new(0.18, 0.95, 0.28, 1.0),
        easing_exit: CubicBezier::new(0.4, 0.0, 1.0, 1.0),
        easing_move: CubicBezier::new(0.2, 0.0, 0.0, 1.0),
        spring_control: SpringSpec::new(110, 1.0, 0.002),
        spring_move: SpringSpec::new(150, 1.0, 0.1),
        distance_short_px: 2.0,
        distance_medium_px: 5.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.07,
        pressed_opacity: 0.14,
        selected_opacity: 0.14,
        pressed_scale: 1.0,
        focus_ring_width_px: 1.5,
        use_state_layer_tint: false,
        ripple_enabled: false,
        ripple_duration_ms: 240,
        ripple_alpha: 0.10,
        elastic_switch_thumb: false,
        signature: InteractionSignature::PhysicalDetent,
        spotlight_radius_px: 128.0,
        spotlight_alpha: 0.0,
    };

    let interaction = InteractionPolicy {
        primary_modifier: caps.platform.primary_modifier(),
        window_controls_side: caps.platform.window_controls_side(),
        reduce_motion: config.reduce_motion,
        nav_style: NavStyle::HardwareRail,
        min_hit_target_px: spacing.control_height,
        keyboard_focus_ring: true,
    };

    DesignPreset {
        id: PresetId::Tactile,
        config,
        capabilities: caps,
        style,
        motion,
        feedback,
        interaction,
        custom_name: None,
        custom_slug: None,
    }
}

fn tactile_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 3.0,
        md: 6.0,
        lg: 8.0,
        xl: 10.0,
        card: 8.0,
        button: 6.0,
        pill: 999.0,
    }
}

fn tactile_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 2.0,
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 20.0,
            control_height: 30.0,
            titlebar_height: 34.0,
            sidebar_width: 198.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 28.0,
            island_gap_px: 4.0,
        },
        Density::Standard => SpacingTokens {
            xxs: 3.0,
            xs: 6.0,
            sm: 10.0,
            md: 14.0,
            lg: 18.0,
            xl: 24.0,
            control_height: 34.0,
            titlebar_height: 38.0,
            sidebar_width: 208.0,
            nav_rail_width: 54.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 32.0,
            island_gap_px: 6.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 4.0,
            xs: 8.0,
            sm: 12.0,
            md: 16.0,
            lg: 22.0,
            xl: 28.0,
            control_height: 38.0,
            titlebar_height: 42.0,
            sidebar_width: 220.0,
            nav_rail_width: 58.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 36.0,
            island_gap_px: 8.0,
        },
    }
}

fn tactile_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.0,
            body_px: 12.5,
            subheading_px: 14.5,
            heading_px: 18.0,
            mono_px: 12.0,
            body_line_height: 1.45,
            heading_line_height: 1.22,
        },
        Density::Standard => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.0,
            subheading_px: 15.0,
            heading_px: 19.0,
            mono_px: 12.5,
            body_line_height: 1.48,
            heading_line_height: 1.24,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.0,
            body_px: 13.5,
            subheading_px: 16.0,
            heading_px: 20.0,
            mono_px: 13.0,
            body_line_height: 1.52,
            heading_line_height: 1.26,
        },
    }
}

fn resolve_tactile_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_hct = seed.to_hct();
    let accent_palette = TonalPalette::from_hue_and_chroma(
        seed_hct.get_hue(),
        seed_hct.get_chroma().clamp(36.0, 68.0),
    );
    let secondary_palette = TonalPalette::from_hue_and_chroma(seed_hct.get_hue(), 14.0);
    let tertiary_palette =
        TonalPalette::from_hue_and_chroma((seed_hct.get_hue() + 48.0) % 360.0, 26.0);

    match mode {
        ThemeMode::Light => {
            tactile_light_colors(seed, &accent_palette, &secondary_palette, &tertiary_palette)
        }
        ThemeMode::Dark | ThemeMode::Oled => tactile_dark_colors(
            mode,
            seed,
            &accent_palette,
            &secondary_palette,
            &tertiary_palette,
        ),
    }
}

fn tactile_light_colors(
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    tertiary: &TonalPalette,
) -> ColorRoles {
    let outline_variant = RgbaColor::from_hex(0xC6_C2_B9);
    ColorRoles {
        surfaces: SurfaceTokens {
            surface: RgbaColor::from_hex(0xEA_E8_E3),
            surface_container_lowest: RgbaColor::from_hex(0xDB_D7_D0),
            surface_container_low: RgbaColor::from_hex(0xE2_DF_D9),
            surface_container: RgbaColor::from_hex(0xF3_F1_EC),
            surface_container_high: RgbaColor::from_hex(0xF9_F8_F4),
            surface_container_highest: RgbaColor::from_hex(0xFF_FF_FF),
        },
        on_surface: RgbaColor::from_hex(0x1B_1C_1E),
        on_surface_muted: RgbaColor::from_hex(0x52_54_5A),
        outline: RgbaColor::from_hex(0x8D_8A_82),
        outline_variant,
        primary: RgbaColor::from_material_rgb(accent.tone(42)),
        on_primary: RgbaColor::from_hex(0xFF_FF_FF),
        primary_container: RgbaColor::from_material_rgb(accent.tone(90)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(16)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(90)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(18)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(90)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(18)),
        danger: RgbaColor::from_hex(0xB8_2E_22),
        on_danger: RgbaColor::from_hex(0xFF_FF_FF),
        danger_container: RgbaColor::from_hex(0xFC_E8_E6),
        on_danger_container: RgbaColor::from_hex(0x6B_14_0C),
        success: RgbaColor::from_hex(0x1E_6F_42),
        on_success: RgbaColor::from_hex(0xFF_FF_FF),
        success_container: RgbaColor::from_hex(0xE3_F3_EA),
        on_success_container: RgbaColor::from_hex(0x0E_42_25),
        warning: RgbaColor::from_hex(0x91_56_09),
        on_warning: RgbaColor::from_hex(0xFF_FF_FF),
        warning_container: RgbaColor::from_hex(0xFA_F0_DC),
        on_warning_container: RgbaColor::from_hex(0x52_2F_03),
        inverse_surface: RgbaColor::from_hex(0x1C_1D_20),
        inverse_on_surface: RgbaColor::from_hex(0xF2_F0_EB),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(76)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x14_15_18_54),
        data: DataPalette::from_seed(seed, ThemeMode::Light, outline_variant),
        named: NamedPalette::for_mode(ThemeMode::Light),
    }
}

fn tactile_dark_colors(
    mode: ThemeMode,
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    tertiary: &TonalPalette,
) -> ColorRoles {
    let surfaces = if mode.is_oled() {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x00_00_00),
            surface_container_lowest: RgbaColor::from_hex(0x00_00_00),
            surface_container_low: RgbaColor::from_hex(0x10_11_14),
            surface_container: RgbaColor::from_hex(0x18_1A_1E),
            surface_container_high: RgbaColor::from_hex(0x22_25_2A),
            surface_container_highest: RgbaColor::from_hex(0x2C_30_37),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x1C_1D_20),
            surface_container_lowest: RgbaColor::from_hex(0x14_15_18),
            surface_container_low: RgbaColor::from_hex(0x23_25_29),
            surface_container: RgbaColor::from_hex(0x2A2D32),
            surface_container_high: RgbaColor::from_hex(0x33_37_3D),
            surface_container_highest: RgbaColor::from_hex(0x3E_42_4A),
        }
    };

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_hex(0xF0_EF_EA),
        on_surface_muted: RgbaColor::from_hex(0xA6_A8_B0),
        outline: RgbaColor::from_hex(0x5C_60_6A),
        outline_variant: RgbaColor::from_hex(0x3D_41_4A),
        primary: RgbaColor::from_material_rgb(accent.tone(68)),
        on_primary: RgbaColor::from_material_rgb(accent.tone(12)),
        primary_container: RgbaColor::from_material_rgb(accent.tone(24)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(92)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(24)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(90)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(24)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(90)),
        danger: RgbaColor::from_hex(0xEF_7D_72),
        on_danger: RgbaColor::from_hex(0x2B_08_05),
        danger_container: RgbaColor::from_hex(0x45_1D_1A),
        on_danger_container: RgbaColor::from_hex(0xFC_D2_CE),
        success: RgbaColor::from_hex(0x5C_C4_89),
        on_success: RgbaColor::from_hex(0x072916),
        success_container: RgbaColor::from_hex(0x16_38_26),
        on_success_container: RgbaColor::from_hex(0xC2_EE_D6),
        warning: RgbaColor::from_hex(0xE5_AC_48),
        on_warning: RgbaColor::from_hex(0x2B_1A_02),
        warning_container: RgbaColor::from_hex(0x3E_2C_10),
        on_warning_container: RgbaColor::from_hex(0xF7_E1_B5),
        inverse_surface: RgbaColor::from_hex(0xEC_EA_E4),
        inverse_on_surface: RgbaColor::from_hex(0x18_19_1C),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(42)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x00_00_00_8A),
        data: DataPalette::from_seed(seed, mode, RgbaColor::from_hex(0x3D_41_4A)),
        named: NamedPalette::for_mode(mode),
    }
}
