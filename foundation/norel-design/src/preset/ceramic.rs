//! Full 8-dimension `Ceramic` preset resolver: warm matte stoneware & kiln-fired charcoal
//! islands, sculpted soft shadows with glaze highlight, 16px pebble radii, and pressed-glaze keys.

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

/// Resolves the complete 8-dimension `Ceramic` [`DesignPreset`].
pub(crate) fn resolve_ceramic(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::TonalElevation
    };

    let colors = resolve_ceramic_colors(config.mode, config.seed.color());
    let spacing = ceramic_spacing(density);
    let typography = ceramic_typography(density);
    let radius = ceramic_radius();
    let specular_rim_alpha = if config.mode.is_dark() { 0.10 } else { 0.70 };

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
        card_shadow: ShadowElevation::SoftSculpted,
        overlay_shadow: ShadowElevation::SoftSculpted,
        show_card_border: true,
        show_focus_ring: true,
        fonts: caps.platform.font_stack(),
        shell_layout: ShellLayoutKind::FloatingIsland,
        card_style: CardStyle::BorderlessTonal,
        button_style: ButtonStyle::RaisedKeycap,
        input_style: InputStyle::RecessedWell,
        switch_style: SwitchStyle::MaterialElastic,
        border_style: BorderStyle::Hairline,
        use_serif_headings: false,
        use_mono_ui: false,
        specular_rim_color: RgbaColor::from_hex(0xFF_FD_F8),
        specular_rim_alpha,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 140,
        duration_normal_ms: 220,
        duration_slow_ms: 320,
        easing_enter: CubicBezier::new(0.22, 1.0, 0.36, 1.0),
        easing_exit: CubicBezier::new(0.4, 0.0, 0.6, 1.0),
        easing_move: CubicBezier::new(0.3, 0.0, 0.1, 1.0),
        spring_control: SpringSpec::new(260, 0.86, 0.002),
        spring_move: SpringSpec::new(300, 0.88, 0.1),
        distance_short_px: 3.0,
        distance_medium_px: 8.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.05,
        pressed_opacity: 0.10,
        selected_opacity: 0.12,
        pressed_scale: 0.985,
        focus_ring_width_px: 2.0,
        use_state_layer_tint: true,
        ripple_enabled: false,
        ripple_duration_ms: 320,
        ripple_alpha: 0.08,
        elastic_switch_thumb: true,
        signature: InteractionSignature::PhysicalDetent,
        spotlight_radius_px: 160.0,
        spotlight_alpha: 0.0,
    };

    let interaction = InteractionPolicy {
        primary_modifier: caps.platform.primary_modifier(),
        window_controls_side: caps.platform.window_controls_side(),
        reduce_motion: config.reduce_motion,
        nav_style: NavStyle::TonalNavRail,
        min_hit_target_px: spacing.control_height,
        keyboard_focus_ring: true,
    };

    DesignPreset {
        id: PresetId::Ceramic,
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

fn ceramic_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 6.0,
        md: 10.0,
        lg: 16.0,
        xl: 22.0,
        card: 16.0,
        button: 12.0,
        pill: 999.0,
    }
}

fn ceramic_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 2.0,
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 24.0,
            control_height: 32.0,
            titlebar_height: 38.0,
            sidebar_width: 212.0,
            nav_rail_width: 72.0,
            sidebar_collapse_breakpoint: 800.0,
            list_row_height: 32.0,
            island_gap_px: 8.0,
        },
        Density::Standard => SpacingTokens {
            xxs: 3.0,
            xs: 6.0,
            sm: 10.0,
            md: 16.0,
            lg: 22.0,
            xl: 30.0,
            control_height: 36.0,
            titlebar_height: 42.0,
            sidebar_width: 224.0,
            nav_rail_width: 80.0,
            sidebar_collapse_breakpoint: 820.0,
            list_row_height: 36.0,
            island_gap_px: 10.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 4.0,
            xs: 8.0,
            sm: 12.0,
            md: 18.0,
            lg: 26.0,
            xl: 36.0,
            control_height: 40.0,
            titlebar_height: 46.0,
            sidebar_width: 236.0,
            nav_rail_width: 84.0,
            sidebar_collapse_breakpoint: 840.0,
            list_row_height: 40.0,
            island_gap_px: 12.0,
        },
    }
}

fn ceramic_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.0,
            subheading_px: 15.0,
            heading_px: 22.0,
            mono_px: 12.0,
            body_line_height: 1.52,
            heading_line_height: 1.20,
        },
        Density::Standard => TypographyTokens {
            caption_px: 12.0,
            body_px: 13.5,
            subheading_px: 16.0,
            heading_px: 24.0,
            mono_px: 12.5,
            body_line_height: 1.56,
            heading_line_height: 1.22,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.0,
            body_px: 14.0,
            subheading_px: 17.0,
            heading_px: 26.0,
            mono_px: 13.0,
            body_line_height: 1.60,
            heading_line_height: 1.24,
        },
    }
}

fn resolve_ceramic_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_hct = seed.to_hct();
    let h = seed_hct.get_hue();
    let c = seed_hct.get_chroma();
    let accent = TonalPalette::from_hue_and_chroma(h, c.clamp(24.0, 48.0));
    let secondary = TonalPalette::from_hue_and_chroma(h, 14.0);
    let clay = TonalPalette::from_hue_and_chroma(55.0, 28.0);

    match mode {
        ThemeMode::Light => ceramic_light_colors(seed, &accent, &secondary, &clay),
        ThemeMode::Dark | ThemeMode::Oled => {
            ceramic_dark_colors(mode, seed, &accent, &secondary, &clay)
        }
    }
}

fn ceramic_light_colors(
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    clay: &TonalPalette,
) -> ColorRoles {
    let outline_variant = RgbaColor::from_hex(0xDC_D4_CA);
    ColorRoles {
        surfaces: SurfaceTokens {
            surface: RgbaColor::from_hex(0xEC_E7_E0),
            surface_container_lowest: RgbaColor::from_hex(0xFD_FC_FA),
            surface_container_low: RgbaColor::from_hex(0xF6_F3_EE),
            surface_container: RgbaColor::from_hex(0xFB_F9_F6),
            surface_container_high: RgbaColor::from_hex(0xFF_FE_FC),
            surface_container_highest: RgbaColor::from_hex(0xE4_DE_D5),
        },
        on_surface: RgbaColor::from_hex(0x2A_25_21),
        on_surface_muted: RgbaColor::from_hex(0x62_5A_52),
        outline: RgbaColor::from_hex(0x85_7A_6F),
        outline_variant,
        primary: RgbaColor::from_material_rgb(accent.tone(40)),
        on_primary: RgbaColor::from_hex(0xFF_FF_FF),
        primary_container: RgbaColor::from_material_rgb(accent.tone(90)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(12)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(91)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(16)),
        tertiary_container: RgbaColor::from_material_rgb(clay.tone(91)),
        on_tertiary_container: RgbaColor::from_material_rgb(clay.tone(16)),
        danger: RgbaColor::from_hex(0xB0_35_2B),
        on_danger: RgbaColor::from_hex(0xFF_FF_FF),
        danger_container: RgbaColor::from_hex(0xF8_E1_DC),
        on_danger_container: RgbaColor::from_hex(0x5A_17_10),
        success: RgbaColor::from_hex(0x2F_6B_4A),
        on_success: RgbaColor::from_hex(0xFF_FF_FF),
        success_container: RgbaColor::from_hex(0xDF_EE_E3),
        on_success_container: RgbaColor::from_hex(0x12_38_24),
        warning: RgbaColor::from_hex(0x8C_5A_12),
        on_warning: RgbaColor::from_hex(0xFF_FF_FF),
        warning_container: RgbaColor::from_hex(0xF6_EA_D3),
        on_warning_container: RgbaColor::from_hex(0x4A_2E_05),
        inverse_surface: RgbaColor::from_hex(0x2A_25_21),
        inverse_on_surface: RgbaColor::from_hex(0xF6_F3_EE),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(80)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x2A_25_21_52),
        data: DataPalette::from_seed(seed, ThemeMode::Light, outline_variant),
        named: NamedPalette::for_mode(ThemeMode::Light),
    }
}

fn ceramic_dark_colors(
    mode: ThemeMode,
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    clay: &TonalPalette,
) -> ColorRoles {
    let surfaces = if mode.is_oled() {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x00_00_00),
            surface_container_lowest: RgbaColor::from_hex(0x00_00_00),
            surface_container_low: RgbaColor::from_hex(0x0E_0D_0C),
            surface_container: RgbaColor::from_hex(0x14_13_12),
            surface_container_high: RgbaColor::from_hex(0x1C_1A_18),
            surface_container_highest: RgbaColor::from_hex(0x27_24_1F),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x1A_19_18),
            surface_container_lowest: RgbaColor::from_hex(0x14_13_12),
            surface_container_low: RgbaColor::from_hex(0x21_1F_1D),
            surface_container: RgbaColor::from_hex(0x24_22_20),
            surface_container_high: RgbaColor::from_hex(0x2C_2A_27),
            surface_container_highest: RgbaColor::from_hex(0x36_33_2F),
        }
    };
    let outline_variant = if mode.is_oled() {
        RgbaColor::from_hex(0x34_30_2C)
    } else {
        RgbaColor::from_hex(0x3D_39_35)
    };

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_hex(0xEF_EA_E3),
        on_surface_muted: RgbaColor::from_hex(0xB4_AB_A1),
        outline: RgbaColor::from_hex(0x8A_80_76),
        outline_variant,
        primary: RgbaColor::from_material_rgb(accent.tone(76)),
        on_primary: RgbaColor::from_material_rgb(accent.tone(14)),
        primary_container: RgbaColor::from_material_rgb(accent.tone(28)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(92)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(26)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(90)),
        tertiary_container: RgbaColor::from_material_rgb(clay.tone(26)),
        on_tertiary_container: RgbaColor::from_material_rgb(clay.tone(90)),
        danger: RgbaColor::from_hex(0xF2_98_8C),
        on_danger: RgbaColor::from_hex(0x3A_0B_06),
        danger_container: RgbaColor::from_hex(0x4E_1E_18),
        on_danger_container: RgbaColor::from_hex(0xFA_DA_D4),
        success: RgbaColor::from_hex(0x8C_CF_A5),
        on_success: RgbaColor::from_hex(0x0B_29_18),
        success_container: RgbaColor::from_hex(0x1E_3E_2B),
        on_success_container: RgbaColor::from_hex(0xCF_EB_D9),
        warning: RgbaColor::from_hex(0xE9_BE_78),
        on_warning: RgbaColor::from_hex(0x2E_1D_03),
        warning_container: RgbaColor::from_hex(0x47_36_1A),
        on_warning_container: RgbaColor::from_hex(0xF8_E5_C2),
        inverse_surface: RgbaColor::from_hex(0xEF_EA_E3),
        inverse_on_surface: RgbaColor::from_hex(0x2A_25_21),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(40)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x00_00_00_99),
        data: DataPalette::from_seed(seed, mode, outline_variant),
        named: NamedPalette::for_mode(mode),
    }
}
