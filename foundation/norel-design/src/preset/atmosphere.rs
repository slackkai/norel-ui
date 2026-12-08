//! Full 8-dimension `Atmosphere` preset resolver: native translucent Mica/Acrylic/Vibrancy
//! material hierarchy with frosted rim hairlines, diffused elevation, and safe `Opaque` fallback.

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

/// Resolves the complete 8-dimension `Atmosphere` [`DesignPreset`].
pub(crate) fn resolve_atmosphere(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::TonalElevation
    };

    let colors = resolve_atmosphere_colors(config.mode, config.seed.color());
    let spacing = atmosphere_spacing(density);
    let typography = atmosphere_typography(density);
    let radius = atmosphere_radius();
    let (specular_rim_color, specular_rim_alpha) =
        atmosphere_specular_rim(config.mode, resolved_backdrop.is_translucent());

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
        overlay_shadow: ShadowElevation::Floating,
        show_card_border: true,
        show_focus_ring: true,
        fonts: caps.platform.font_stack(),
        shell_layout: ShellLayoutKind::FloatingIsland,
        card_style: CardStyle::SpecularGlass,
        button_style: ButtonStyle::FrostedGlass,
        input_style: InputStyle::GlassField,
        switch_style: SwitchStyle::FrostedGlass,
        border_style: BorderStyle::Hairline,
        use_serif_headings: false,
        use_mono_ui: false,
        specular_rim_color,
        specular_rim_alpha,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 130,
        duration_normal_ms: 200,
        duration_slow_ms: 290,
        easing_enter: CubicBezier::new(0.12, 0.85, 0.22, 1.0),
        easing_exit: CubicBezier::new(0.32, 0.0, 0.84, 0.20),
        easing_move: CubicBezier::new(0.20, 0.0, 0.0, 1.0),
        spring_control: SpringSpec::new(200, 0.90, 0.002),
        spring_move: SpringSpec::new(240, 0.88, 0.1),
        distance_short_px: 4.0,
        distance_medium_px: 7.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.07,
        pressed_opacity: 0.12,
        selected_opacity: 0.15,
        pressed_scale: 0.99,
        focus_ring_width_px: 1.5,
        use_state_layer_tint: true,
        ripple_enabled: false,
        ripple_duration_ms: 300,
        ripple_alpha: 0.12,
        elastic_switch_thumb: false,
        signature: InteractionSignature::SpecularSpotlight,
        spotlight_radius_px: 136.0,
        spotlight_alpha: if config.mode.is_dark() { 0.18 } else { 0.24 },
    };

    let interaction = InteractionPolicy {
        primary_modifier: caps.platform.primary_modifier(),
        window_controls_side: caps.platform.window_controls_side(),
        reduce_motion: config.reduce_motion,
        nav_style: NavStyle::FloatingGlassRail,
        min_hit_target_px: spacing.control_height,
        keyboard_focus_ring: true,
    };

    DesignPreset {
        id: PresetId::Atmosphere,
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

const fn atmosphere_specular_rim(mode: ThemeMode, translucent: bool) -> (RgbaColor, f32) {
    match mode {
        ThemeMode::Light => (
            RgbaColor::from_hex(0xFF_FF_FF),
            if translucent { 0.82 } else { 0.78 },
        ),
        ThemeMode::Dark => (
            RgbaColor::from_hex(0xE6_EE_FF),
            if translucent { 0.22 } else { 0.16 },
        ),
        ThemeMode::Oled => (RgbaColor::from_hex(0xE6_EE_FF), 0.14),
    }
}

fn atmosphere_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 6.0,
        md: 10.0,
        lg: 14.0,
        xl: 18.0,
        card: 14.0,
        button: 10.0,
        pill: 999.0,
    }
}

fn atmosphere_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 3.0,
            xs: 5.0,
            sm: 9.0,
            md: 13.0,
            lg: 18.0,
            xl: 22.0,
            control_height: 30.0,
            titlebar_height: 36.0,
            sidebar_width: 196.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 30.0,
            island_gap_px: 8.0,
        },
        Density::Standard => SpacingTokens {
            xxs: 4.0,
            xs: 6.0,
            sm: 11.0,
            md: 16.0,
            lg: 20.0,
            xl: 26.0,
            control_height: 34.0,
            titlebar_height: 40.0,
            sidebar_width: 204.0,
            nav_rail_width: 56.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 34.0,
            island_gap_px: 8.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 4.0,
            xs: 8.0,
            sm: 13.0,
            md: 18.0,
            lg: 24.0,
            xl: 30.0,
            control_height: 38.0,
            titlebar_height: 42.0,
            sidebar_width: 216.0,
            nav_rail_width: 60.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 38.0,
            island_gap_px: 8.0,
        },
    }
}

fn atmosphere_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.0,
            body_px: 12.5,
            subheading_px: 14.5,
            heading_px: 18.0,
            mono_px: 12.0,
            body_line_height: 1.48,
            heading_line_height: 1.26,
        },
        Density::Standard => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.5,
            subheading_px: 15.0,
            heading_px: 19.0,
            mono_px: 12.5,
            body_line_height: 1.52,
            heading_line_height: 1.28,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.0,
            body_px: 14.0,
            subheading_px: 16.0,
            heading_px: 20.0,
            mono_px: 13.0,
            body_line_height: 1.56,
            heading_line_height: 1.30,
        },
    }
}

fn resolve_atmosphere_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_hct = seed.to_hct();
    let accent_palette = TonalPalette::from_hue_and_chroma(
        seed_hct.get_hue(),
        seed_hct.get_chroma().clamp(26.0, 48.0),
    );
    let secondary_palette = TonalPalette::from_hue_and_chroma(seed_hct.get_hue(), 16.0);
    let tertiary_palette =
        TonalPalette::from_hue_and_chroma((seed_hct.get_hue() + 50.0) % 360.0, 22.0);

    match mode {
        ThemeMode::Light => {
            atmosphere_light_colors(seed, &accent_palette, &secondary_palette, &tertiary_palette)
        }
        ThemeMode::Dark | ThemeMode::Oled => atmosphere_dark_colors(
            mode,
            seed,
            &accent_palette,
            &secondary_palette,
            &tertiary_palette,
        ),
    }
}

fn atmosphere_light_colors(
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    tertiary: &TonalPalette,
) -> ColorRoles {
    let outline_variant = RgbaColor::from_hex(0xD6_DE_E9);
    ColorRoles {
        surfaces: SurfaceTokens {
            surface: RgbaColor::from_hex(0xE7_ED_F5),
            surface_container_lowest: RgbaColor::from_hex(0xDC_E4_F0),
            surface_container_low: RgbaColor::from_hex(0xF2_F5_FA),
            surface_container: RgbaColor::from_hex(0xF8_FA_FD),
            surface_container_high: RgbaColor::from_hex(0xFF_FF_FF),
            surface_container_highest: RgbaColor::from_hex(0xFF_FF_FF),
        },
        on_surface: RgbaColor::from_hex(0x14_18_21),
        on_surface_muted: RgbaColor::from_hex(0x42_4B_5B),
        outline: RgbaColor::from_hex(0xBF_C9_D8),
        outline_variant,
        primary: RgbaColor::from_material_rgb(accent.tone(40)),
        on_primary: RgbaColor::from_hex(0xFF_FF_FF),
        primary_container: RgbaColor::from_material_rgb(accent.tone(91)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(18)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(91)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(18)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(91)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(18)),
        danger: RgbaColor::from_hex(0xBE_34_38),
        on_danger: RgbaColor::from_hex(0xFF_FF_FF),
        danger_container: RgbaColor::from_hex(0xFC_E9_EA),
        on_danger_container: RgbaColor::from_hex(0x6D_16_19),
        success: RgbaColor::from_hex(0x1E_72_47),
        on_success: RgbaColor::from_hex(0xFF_FF_FF),
        success_container: RgbaColor::from_hex(0xE4_F4_EB),
        on_success_container: RgbaColor::from_hex(0x10_44_29),
        warning: RgbaColor::from_hex(0x94_5B_10),
        on_warning: RgbaColor::from_hex(0xFF_FF_FF),
        warning_container: RgbaColor::from_hex(0xFA_F0_DC),
        on_warning_container: RgbaColor::from_hex(0x56_32_06),
        inverse_surface: RgbaColor::from_hex(0x1A_1E_28),
        inverse_on_surface: RgbaColor::from_hex(0xEE_F2_F7),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(76)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x0E_13_1D_52),
        data: DataPalette::from_seed(seed, ThemeMode::Light, outline_variant),
        named: NamedPalette::for_mode(ThemeMode::Light),
    }
}

fn atmosphere_dark_colors(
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
            surface_container_low: RgbaColor::from_hex(0x0B_0F_17),
            surface_container: RgbaColor::from_hex(0x12_17_22),
            surface_container_high: RgbaColor::from_hex(0x19_20_2E),
            surface_container_highest: RgbaColor::from_hex(0x22_2B_3C),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x10_14_1D),
            surface_container_lowest: RgbaColor::from_hex(0x0B_0E_15),
            surface_container_low: RgbaColor::from_hex(0x17_1C_27),
            surface_container: RgbaColor::from_hex(0x1D_23_30),
            surface_container_high: RgbaColor::from_hex(0x24_2B_3B),
            surface_container_highest: RgbaColor::from_hex(0x2C_34_47),
        }
    };

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_hex(0xF0_F3_F8),
        on_surface_muted: RgbaColor::from_hex(0xB4_BE_CF),
        outline: RgbaColor::from_hex(0x3B_44_57),
        outline_variant: RgbaColor::from_hex(0x2B_32_42),
        primary: RgbaColor::from_material_rgb(accent.tone(74)),
        on_primary: RgbaColor::from_material_rgb(accent.tone(12)),
        primary_container: RgbaColor::from_material_rgb(accent.tone(24)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(92)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(24)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(90)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(24)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(90)),
        danger: RgbaColor::from_hex(0xEB_7A_7D),
        on_danger: RgbaColor::from_hex(0x26_07_08),
        danger_container: RgbaColor::from_hex(0x40_1A_1D),
        on_danger_container: RgbaColor::from_hex(0xFA_CB_D0),
        success: RgbaColor::from_hex(0x5D_C2_8C),
        on_success: RgbaColor::from_hex(0x072616),
        success_container: RgbaColor::from_hex(0x15_37_26),
        on_success_container: RgbaColor::from_hex(0xBC_EF_D3),
        warning: RgbaColor::from_hex(0xE6_AE_52),
        on_warning: RgbaColor::from_hex(0x26_17_03),
        warning_container: RgbaColor::from_hex(0x3B_2A_11),
        on_warning_container: RgbaColor::from_hex(0xF7_DF_B2),
        inverse_surface: RgbaColor::from_hex(0xEE_F2_F7),
        inverse_on_surface: RgbaColor::from_hex(0x15_18_20),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(40)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x00_00_00_8A),
        data: DataPalette::from_seed(seed, mode, RgbaColor::from_hex(0x2B_32_42)),
        named: NamedPalette::for_mode(mode),
    }
}
