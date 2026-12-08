//! Full 8-dimension `Precision` preset resolver (pro desktop tools: IDE / Git / Terminal / Agent).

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

/// Resolves the complete 8-dimension `Precision` [`DesignPreset`].
pub(crate) fn resolve_precision(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::Hairline
    };

    let colors = resolve_precision_colors(config.mode, config.seed.color());
    let spacing = precision_spacing(density);
    let typography = precision_typography(density);
    let radius = precision_radius();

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
        shell_layout: ShellLayoutKind::DockedGrid,
        card_style: CardStyle::HairlineBox,
        button_style: ButtonStyle::SharpOutlined,
        input_style: InputStyle::CrispBox,
        switch_style: SwitchStyle::MechanicalCompact,
        border_style: BorderStyle::Hairline,
        use_serif_headings: false,
        use_mono_ui: false,
        specular_rim_color: RgbaColor::from_hex(0xFF_FF_FF),
        specular_rim_alpha: 0.0,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 100,
        duration_normal_ms: 150,
        duration_slow_ms: 220,
        easing_enter: CubicBezier::new(0.16, 1.0, 0.3, 1.0),
        easing_exit: CubicBezier::new(0.4, 0.0, 1.0, 1.0),
        easing_move: CubicBezier::new(0.2, 0.0, 0.0, 1.0),
        spring_control: SpringSpec::new(150, 1.0, 0.002),
        spring_move: SpringSpec::new(180, 1.0, 0.1),
        distance_short_px: 3.0,
        distance_medium_px: 6.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.06,
        pressed_opacity: 0.11,
        selected_opacity: 0.12,
        pressed_scale: 1.0,
        focus_ring_width_px: 1.5,
        use_state_layer_tint: false,
        ripple_enabled: false,
        ripple_duration_ms: 260,
        ripple_alpha: 0.10,
        elastic_switch_thumb: false,
        signature: InteractionSignature::MechanicalCrisp,
        spotlight_radius_px: 128.0,
        spotlight_alpha: 0.0,
    };

    let interaction = InteractionPolicy {
        primary_modifier: caps.platform.primary_modifier(),
        window_controls_side: caps.platform.window_controls_side(),
        reduce_motion: config.reduce_motion,
        nav_style: NavStyle::ExpandedSidebar,
        min_hit_target_px: spacing.control_height,
        keyboard_focus_ring: true,
    };

    DesignPreset {
        id: PresetId::Precision,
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

fn precision_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 2.0,
        md: 4.0,
        lg: 6.0,
        xl: 8.0,
        card: 6.0,
        button: 4.0,
        pill: 999.0,
    }
}

fn precision_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 2.0,
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 20.0,
            control_height: 28.0,
            titlebar_height: 32.0,
            sidebar_width: 196.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 28.0,
            island_gap_px: 0.0,
        },
        Density::Standard => SpacingTokens {
            xxs: 3.0,
            xs: 6.0,
            sm: 10.0,
            md: 14.0,
            lg: 18.0,
            xl: 24.0,
            control_height: 32.0,
            titlebar_height: 36.0,
            sidebar_width: 206.0,
            nav_rail_width: 56.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 32.0,
            island_gap_px: 0.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 4.0,
            xs: 6.0,
            sm: 12.0,
            md: 16.0,
            lg: 20.0,
            xl: 28.0,
            control_height: 36.0,
            titlebar_height: 38.0,
            sidebar_width: 216.0,
            nav_rail_width: 60.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 36.0,
            island_gap_px: 0.0,
        },
    }
}

fn precision_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.0,
            body_px: 12.5,
            subheading_px: 14.0,
            heading_px: 17.0,
            mono_px: 12.0,
            body_line_height: 1.45,
            heading_line_height: 1.25,
        },
        Density::Standard => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.0,
            subheading_px: 14.5,
            heading_px: 17.5,
            mono_px: 12.5,
            body_line_height: 1.48,
            heading_line_height: 1.25,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.0,
            body_px: 13.5,
            subheading_px: 15.5,
            heading_px: 18.5,
            mono_px: 13.0,
            body_line_height: 1.5,
            heading_line_height: 1.28,
        },
    }
}

fn resolve_precision_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_hct = seed.to_hct();
    let accent_palette = TonalPalette::from_hue_and_chroma(
        seed_hct.get_hue(),
        seed_hct.get_chroma().clamp(28.0, 52.0),
    );
    let secondary_palette = TonalPalette::from_hue_and_chroma(seed_hct.get_hue(), 14.0);
    let tertiary_palette =
        TonalPalette::from_hue_and_chroma((seed_hct.get_hue() + 55.0) % 360.0, 22.0);

    match mode {
        ThemeMode::Light => {
            precision_light_colors(seed, &accent_palette, &secondary_palette, &tertiary_palette)
        }
        ThemeMode::Dark | ThemeMode::Oled => precision_dark_colors(
            mode,
            seed,
            &accent_palette,
            &secondary_palette,
            &tertiary_palette,
        ),
    }
}

fn precision_light_colors(
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    tertiary: &TonalPalette,
) -> ColorRoles {
    let outline_variant = RgbaColor::from_hex(0xE3_E6_EC);
    ColorRoles {
        surfaces: SurfaceTokens {
            surface: RgbaColor::from_hex(0xFF_FF_FF),
            surface_container_lowest: RgbaColor::from_hex(0xFF_FF_FF),
            surface_container_low: RgbaColor::from_hex(0xF6_F7_F9),
            surface_container: RgbaColor::from_hex(0xF1_F3_F6),
            surface_container_high: RgbaColor::from_hex(0xEA_ED_F2),
            surface_container_highest: RgbaColor::from_hex(0xE2_E6_ED),
        },
        on_surface: RgbaColor::from_hex(0x18_1A_1F),
        on_surface_muted: RgbaColor::from_hex(0x5E_66_75),
        outline: RgbaColor::from_hex(0xCB_D1_DC),
        outline_variant,
        primary: RgbaColor::from_material_rgb(accent.tone(42)),
        on_primary: RgbaColor::from_hex(0xFF_FF_FF),
        primary_container: RgbaColor::from_material_rgb(accent.tone(92)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(18)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(92)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(20)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(92)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(20)),
        danger: RgbaColor::from_hex(0xC2_36_36),
        on_danger: RgbaColor::from_hex(0xFF_FF_FF),
        danger_container: RgbaColor::from_hex(0xFC_E9_E9),
        on_danger_container: RgbaColor::from_hex(0x6E1616),
        success: RgbaColor::from_hex(0x1F_75_47),
        on_success: RgbaColor::from_hex(0xFF_FF_FF),
        success_container: RgbaColor::from_hex(0xE5_F5_EC),
        on_success_container: RgbaColor::from_hex(0x10_48_29),
        warning: RgbaColor::from_hex(0x98_5D_10),
        on_warning: RgbaColor::from_hex(0xFF_FF_FF),
        warning_container: RgbaColor::from_hex(0xFA_F0_DE),
        on_warning_container: RgbaColor::from_hex(0x56_33_06),
        inverse_surface: RgbaColor::from_hex(0x1D_21_29),
        inverse_on_surface: RgbaColor::from_hex(0xED_F0_F5),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(76)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x0F_14_1E_52),
        data: DataPalette::from_seed(seed, ThemeMode::Light, outline_variant),
        named: NamedPalette::for_mode(ThemeMode::Light),
    }
}

fn precision_dark_colors(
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
            surface_container_low: RgbaColor::from_hex(0x0B_0D_11),
            surface_container: RgbaColor::from_hex(0x11_14_19),
            surface_container_high: RgbaColor::from_hex(0x18_1C_23),
            surface_container_highest: RgbaColor::from_hex(0x20_25_2E),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x11_13_17),
            surface_container_lowest: RgbaColor::from_hex(0x0D_0F_12),
            surface_container_low: RgbaColor::from_hex(0x16_19_1F),
            surface_container: RgbaColor::from_hex(0x1B_1F_27),
            surface_container_high: RgbaColor::from_hex(0x21_26_30),
            surface_container_highest: RgbaColor::from_hex(0x29_2F_3B),
        }
    };

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_hex(0xE6_E9_EF),
        on_surface_muted: RgbaColor::from_hex(0x90_99_AA),
        outline: RgbaColor::from_hex(0x35_3C_4A),
        outline_variant: RgbaColor::from_hex(0x26_2B_35),
        primary: RgbaColor::from_material_rgb(accent.tone(48)),
        on_primary: RgbaColor::from_hex(0xFF_FF_FF),
        primary_container: RgbaColor::from_material_rgb(accent.tone(24)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(92)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(24)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(90)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(24)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(90)),
        danger: RgbaColor::from_hex(0xC9_42_42),
        on_danger: RgbaColor::from_hex(0xFF_FF_FF),
        danger_container: RgbaColor::from_hex(0x3D_1A_1C),
        on_danger_container: RgbaColor::from_hex(0xF8_C7_C7),
        success: RgbaColor::from_hex(0x25_80_51),
        on_success: RgbaColor::from_hex(0xFF_FF_FF),
        success_container: RgbaColor::from_hex(0x15_36_25),
        on_success_container: RgbaColor::from_hex(0xB8_EB_CF),
        warning: RgbaColor::from_hex(0x9C_67_14),
        on_warning: RgbaColor::from_hex(0xFF_FF_FF),
        warning_container: RgbaColor::from_hex(0x39_29_11),
        on_warning_container: RgbaColor::from_hex(0xF3_D8_A8),
        inverse_surface: RgbaColor::from_hex(0xED_F0_F5),
        inverse_on_surface: RgbaColor::from_hex(0x18_1A_1F),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(42)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x00_00_00_8A),
        data: DataPalette::from_seed(seed, mode, RgbaColor::from_hex(0x26_2B_35)),
        named: NamedPalette::for_mode(mode),
    }
}
