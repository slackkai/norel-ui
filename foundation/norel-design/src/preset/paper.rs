//! Full 8-dimension `Paper` preset resolver: warm paper & carbon ink,
//! reading-first typography (`14.5px`, line-height `1.65`), and calm zero-overshoot motion.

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

/// Resolves the complete 8-dimension `Paper` [`DesignPreset`].
pub(crate) fn resolve_paper(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::Hairline
    };

    let colors = resolve_paper_colors(config.mode, config.seed.color());
    let spacing = paper_spacing(density);
    let typography = paper_typography(density);
    let radius = paper_radius();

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
        card_shadow: ShadowElevation::None,
        overlay_shadow: ShadowElevation::Medium,
        show_card_border: true,
        show_focus_ring: true,
        fonts: caps.platform.font_stack(),
        shell_layout: ShellLayoutKind::EditorialCanvas,
        card_style: CardStyle::EditorialRule,
        button_style: ButtonStyle::InkStamp,
        input_style: InputStyle::UnderlineRule,
        switch_style: SwitchStyle::EditorialInk,
        border_style: BorderStyle::EditorialRule,
        use_serif_headings: true,
        use_mono_ui: false,
        specular_rim_color: RgbaColor::from_hex(0xFF_FF_FF),
        specular_rim_alpha: 0.0,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 140,
        duration_normal_ms: 210,
        duration_slow_ms: 300,
        easing_enter: CubicBezier::new(0.20, 0.90, 0.25, 1.0),
        easing_exit: CubicBezier::new(0.35, 0.0, 0.85, 1.0),
        easing_move: CubicBezier::new(0.22, 0.0, 0.0, 1.0),
        spring_control: SpringSpec::new(210, 1.0, 0.002),
        spring_move: SpringSpec::new(240, 1.0, 0.1),
        distance_short_px: 3.0,
        distance_medium_px: 6.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.05,
        pressed_opacity: 0.09,
        selected_opacity: 0.11,
        pressed_scale: 1.0,
        focus_ring_width_px: 1.5,
        use_state_layer_tint: false,
        ripple_enabled: false,
        ripple_duration_ms: 280,
        ripple_alpha: 0.10,
        elastic_switch_thumb: false,
        signature: InteractionSignature::InkCrossFade,
        spotlight_radius_px: 128.0,
        spotlight_alpha: 0.0,
    };

    let interaction = InteractionPolicy {
        primary_modifier: caps.platform.primary_modifier(),
        window_controls_side: caps.platform.window_controls_side(),
        reduce_motion: config.reduce_motion,
        nav_style: NavStyle::EditorialNav,
        min_hit_target_px: spacing.control_height,
        keyboard_focus_ring: true,
    };

    DesignPreset {
        id: PresetId::Paper,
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

fn paper_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 2.0,
        md: 4.0,
        lg: 6.0,
        xl: 8.0,
        card: 2.0,
        button: 4.0,
        pill: 999.0,
    }
}

fn paper_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 3.0,
            xs: 6.0,
            sm: 10.0,
            md: 14.0,
            lg: 18.0,
            xl: 24.0,
            control_height: 30.0,
            titlebar_height: 40.0,
            sidebar_width: 200.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 30.0,
            island_gap_px: 0.0,
        },
        Density::Standard => SpacingTokens {
            xxs: 4.0,
            xs: 8.0,
            sm: 12.0,
            md: 16.0,
            lg: 22.0,
            xl: 28.0,
            control_height: 34.0,
            titlebar_height: 42.0,
            sidebar_width: 208.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 34.0,
            island_gap_px: 0.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 4.0,
            xs: 8.0,
            sm: 14.0,
            md: 20.0,
            lg: 26.0,
            xl: 34.0,
            control_height: 36.0,
            titlebar_height: 44.0,
            sidebar_width: 212.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 34.0,
            island_gap_px: 0.0,
        },
    }
}

fn paper_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.5,
            subheading_px: 15.5,
            heading_px: 20.0,
            mono_px: 12.5,
            body_line_height: 1.55,
            heading_line_height: 1.28,
        },
        Density::Standard => TypographyTokens {
            caption_px: 12.0,
            body_px: 14.0,
            subheading_px: 16.0,
            heading_px: 22.0,
            mono_px: 13.0,
            body_line_height: 1.60,
            heading_line_height: 1.30,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.5,
            body_px: 14.5,
            subheading_px: 17.0,
            heading_px: 24.0,
            mono_px: 13.5,
            body_line_height: 1.65,
            heading_line_height: 1.32,
        },
    }
}

fn resolve_paper_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_hct = seed.to_hct();
    let accent_palette = TonalPalette::from_hue_and_chroma(
        seed_hct.get_hue(),
        seed_hct.get_chroma().clamp(24.0, 44.0),
    );
    let secondary_palette = TonalPalette::from_hue_and_chroma(seed_hct.get_hue(), 12.0);
    let tertiary_palette =
        TonalPalette::from_hue_and_chroma((seed_hct.get_hue() + 45.0) % 360.0, 18.0);

    match mode {
        ThemeMode::Light => {
            paper_light_colors(seed, &accent_palette, &secondary_palette, &tertiary_palette)
        }
        ThemeMode::Dark | ThemeMode::Oled => paper_dark_colors(
            mode,
            seed,
            &accent_palette,
            &secondary_palette,
            &tertiary_palette,
        ),
    }
}

fn paper_light_colors(
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    tertiary: &TonalPalette,
) -> ColorRoles {
    let outline_variant = RgbaColor::from_hex(0xDF_D7_C9);
    ColorRoles {
        surfaces: SurfaceTokens {
            surface: RgbaColor::from_hex(0xFA_F7_F1),
            surface_container_lowest: RgbaColor::from_hex(0xFF_FD_F9),
            surface_container_low: RgbaColor::from_hex(0xF4_EF_E6),
            surface_container: RgbaColor::from_hex(0xED_E7_DC),
            surface_container_high: RgbaColor::from_hex(0xE5_DD_D0),
            surface_container_highest: RgbaColor::from_hex(0xDC_D3_C4),
        },
        on_surface: RgbaColor::from_hex(0x23_1F_1A),
        on_surface_muted: RgbaColor::from_hex(0x5F_57_4D),
        outline: RgbaColor::from_hex(0xC7_BD_AE),
        outline_variant,
        primary: RgbaColor::from_material_rgb(accent.tone(38)),
        on_primary: RgbaColor::from_hex(0xFF_FD_F9),
        primary_container: RgbaColor::from_material_rgb(accent.tone(91)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(18)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(91)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(18)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(91)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(18)),
        danger: RgbaColor::from_hex(0xA8_32_2D),
        on_danger: RgbaColor::from_hex(0xFF_FD_F9),
        danger_container: RgbaColor::from_hex(0xFB_EA_E8),
        on_danger_container: RgbaColor::from_hex(0x691916),
        success: RgbaColor::from_hex(0x23_6B_43),
        on_success: RgbaColor::from_hex(0xFF_FD_F9),
        success_container: RgbaColor::from_hex(0xE5_F2_EA),
        on_success_container: RgbaColor::from_hex(0x11_41_27),
        warning: RgbaColor::from_hex(0x8E_57_10),
        on_warning: RgbaColor::from_hex(0xFF_FD_F9),
        warning_container: RgbaColor::from_hex(0xF9_EE_DB),
        on_warning_container: RgbaColor::from_hex(0x54_32_07),
        inverse_surface: RgbaColor::from_hex(0x26_22_1D),
        inverse_on_surface: RgbaColor::from_hex(0xF5_F0_E6),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(76)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x1C_18_14_52),
        data: DataPalette::from_seed(seed, ThemeMode::Light, outline_variant),
        named: NamedPalette::for_mode(ThemeMode::Light),
    }
}

fn paper_dark_colors(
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
            surface_container_low: RgbaColor::from_hex(0x10_0E_0C),
            surface_container: RgbaColor::from_hex(0x17_15_12),
            surface_container_high: RgbaColor::from_hex(0x20_1D_18),
            surface_container_highest: RgbaColor::from_hex(0x2A_25_1F),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x18_16_13),
            surface_container_lowest: RgbaColor::from_hex(0x12_10_0E),
            surface_container_low: RgbaColor::from_hex(0x1F_1C_18),
            surface_container: RgbaColor::from_hex(0x26_22_1D),
            surface_container_high: RgbaColor::from_hex(0x2E_29_23),
            surface_container_highest: RgbaColor::from_hex(0x37_31_2A),
        }
    };

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_hex(0xEF_EA_E0),
        on_surface_muted: RgbaColor::from_hex(0xAC_A3_95),
        outline: RgbaColor::from_hex(0x4A_43_3A),
        outline_variant: RgbaColor::from_hex(0x34_2F_29),
        primary: RgbaColor::from_material_rgb(accent.tone(74)),
        on_primary: RgbaColor::from_material_rgb(accent.tone(12)),
        primary_container: RgbaColor::from_material_rgb(accent.tone(24)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(92)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(24)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(90)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(24)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(90)),
        danger: RgbaColor::from_hex(0xE8_7A_73),
        on_danger: RgbaColor::from_hex(0x24_07_06),
        danger_container: RgbaColor::from_hex(0x43_1C_1A),
        on_danger_container: RgbaColor::from_hex(0xFA_D0_CD),
        success: RgbaColor::from_hex(0x5C_B8_82),
        on_success: RgbaColor::from_hex(0x0A_29_18),
        success_container: RgbaColor::from_hex(0x17_38_26),
        on_success_container: RgbaColor::from_hex(0xC2_EB_D2),
        warning: RgbaColor::from_hex(0xDD_A5_4C),
        on_warning: RgbaColor::from_hex(0x2B_1B_04),
        warning_container: RgbaColor::from_hex(0x3D_2C_11),
        on_warning_container: RgbaColor::from_hex(0xF7_DF_B2),
        inverse_surface: RgbaColor::from_hex(0xF5_F0_E6),
        inverse_on_surface: RgbaColor::from_hex(0x23_1F_1A),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(38)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x00_00_00_8A),
        data: DataPalette::from_seed(seed, mode, RgbaColor::from_hex(0x34_2F_29)),
        named: NamedPalette::for_mode(mode),
    }
}
