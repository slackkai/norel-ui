//! Full 8-dimension `Swiss` preset resolver: International Typographic Style / Swiss Grid
//! neo-brutalist language with 0px sharp geometry, 2px solid rules, and hard offset shadows.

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

/// Resolves the complete 8-dimension `Swiss` [`DesignPreset`].
pub(crate) fn resolve_swiss(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::Hairline
    };

    let colors = resolve_swiss_colors(config.mode, config.seed.color());
    let spacing = swiss_spacing(density);
    let typography = swiss_typography(density);
    let radius = swiss_radius();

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
        card_shadow: ShadowElevation::HardOffset,
        overlay_shadow: ShadowElevation::HardOffset,
        show_card_border: true,
        show_focus_ring: true,
        fonts: caps.platform.font_stack(),
        shell_layout: ShellLayoutKind::SwissGrid,
        card_style: CardStyle::HardOffsetCard,
        button_style: ButtonStyle::HardOffsetBlock,
        input_style: InputStyle::BoldGridBox,
        switch_style: SwitchStyle::BrutalistToggle,
        border_style: BorderStyle::BoldInk,
        use_serif_headings: false,
        use_mono_ui: false,
        specular_rim_color: RgbaColor::from_hex(0xFF_FF_FF),
        specular_rim_alpha: 0.0,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 70,
        duration_normal_ms: 110,
        duration_slow_ms: 170,
        easing_enter: CubicBezier::new(0.15, 1.0, 0.25, 1.0),
        easing_exit: CubicBezier::new(0.4, 0.0, 1.0, 1.0),
        easing_move: CubicBezier::new(0.2, 0.0, 0.0, 1.0),
        spring_control: SpringSpec::new(90, 1.0, 0.002),
        spring_move: SpringSpec::new(120, 1.0, 0.1),
        distance_short_px: 2.0,
        distance_medium_px: 4.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.08,
        pressed_opacity: 0.16,
        selected_opacity: 0.16,
        pressed_scale: 1.0,
        focus_ring_width_px: 2.0,
        use_state_layer_tint: false,
        ripple_enabled: false,
        ripple_duration_ms: 200,
        ripple_alpha: 0.12,
        elastic_switch_thumb: false,
        signature: InteractionSignature::HardOffsetPress,
        spotlight_radius_px: 128.0,
        spotlight_alpha: 0.0,
    };

    let interaction = InteractionPolicy {
        primary_modifier: caps.platform.primary_modifier(),
        window_controls_side: caps.platform.window_controls_side(),
        reduce_motion: config.reduce_motion,
        nav_style: NavStyle::GridIndex,
        min_hit_target_px: spacing.control_height,
        keyboard_focus_ring: true,
    };

    DesignPreset {
        id: PresetId::Swiss,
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

fn swiss_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 0.0,
        md: 0.0,
        lg: 2.0,
        xl: 2.0,
        card: 0.0,
        button: 0.0,
        pill: 999.0,
    }
}

fn swiss_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 2.0,
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 22.0,
            control_height: 30.0,
            titlebar_height: 36.0,
            sidebar_width: 204.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 30.0,
            island_gap_px: 0.0,
        },
        Density::Standard => SpacingTokens {
            xxs: 3.0,
            xs: 6.0,
            sm: 10.0,
            md: 16.0,
            lg: 20.0,
            xl: 28.0,
            control_height: 34.0,
            titlebar_height: 40.0,
            sidebar_width: 216.0,
            nav_rail_width: 56.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 34.0,
            island_gap_px: 0.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 4.0,
            xs: 8.0,
            sm: 12.0,
            md: 18.0,
            lg: 24.0,
            xl: 32.0,
            control_height: 38.0,
            titlebar_height: 44.0,
            sidebar_width: 228.0,
            nav_rail_width: 60.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 38.0,
            island_gap_px: 0.0,
        },
    }
}

fn swiss_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.0,
            body_px: 13.0,
            subheading_px: 15.0,
            heading_px: 22.0,
            mono_px: 12.0,
            body_line_height: 1.45,
            heading_line_height: 1.15,
        },
        Density::Standard => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.5,
            subheading_px: 16.0,
            heading_px: 24.0,
            mono_px: 12.5,
            body_line_height: 1.48,
            heading_line_height: 1.15,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.0,
            body_px: 14.0,
            subheading_px: 17.0,
            heading_px: 26.0,
            mono_px: 13.0,
            body_line_height: 1.52,
            heading_line_height: 1.18,
        },
    }
}

fn resolve_swiss_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_hct = seed.to_hct();
    let accent_palette = TonalPalette::from_hue_and_chroma(
        seed_hct.get_hue(),
        seed_hct.get_chroma().clamp(44.0, 72.0),
    );
    let secondary_palette = TonalPalette::from_hue_and_chroma(seed_hct.get_hue(), 16.0);
    let tertiary_palette =
        TonalPalette::from_hue_and_chroma((seed_hct.get_hue() + 120.0) % 360.0, 36.0);

    match mode {
        ThemeMode::Light => {
            swiss_light_colors(seed, &accent_palette, &secondary_palette, &tertiary_palette)
        }
        ThemeMode::Dark | ThemeMode::Oled => swiss_dark_colors(
            mode,
            seed,
            &accent_palette,
            &secondary_palette,
            &tertiary_palette,
        ),
    }
}

fn swiss_light_colors(
    seed: RgbaColor,
    accent: &TonalPalette,
    secondary: &TonalPalette,
    tertiary: &TonalPalette,
) -> ColorRoles {
    let outline_variant = RgbaColor::from_hex(0x26_26_2B);
    ColorRoles {
        surfaces: SurfaceTokens {
            surface: RgbaColor::from_hex(0xFF_FF_FF),
            surface_container_lowest: RgbaColor::from_hex(0xFF_FF_FF),
            surface_container_low: RgbaColor::from_hex(0xF5_F5_F5),
            surface_container: RgbaColor::from_hex(0xFF_FF_FF),
            surface_container_high: RgbaColor::from_hex(0xEF_EF_EF),
            surface_container_highest: RgbaColor::from_hex(0xE5_E5_E5),
        },
        on_surface: RgbaColor::from_hex(0x0E_0E_10),
        on_surface_muted: RgbaColor::from_hex(0x4A_4A_52),
        outline: RgbaColor::from_hex(0x0E_0E_10),
        outline_variant,
        primary: RgbaColor::from_material_rgb(accent.tone(40)),
        on_primary: RgbaColor::from_hex(0xFF_FF_FF),
        primary_container: RgbaColor::from_material_rgb(accent.tone(92)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(14)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(92)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(16)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(92)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(16)),
        danger: RgbaColor::from_hex(0xC4_1E_1E),
        on_danger: RgbaColor::from_hex(0xFF_FF_FF),
        danger_container: RgbaColor::from_hex(0xFD_E8_E8),
        on_danger_container: RgbaColor::from_hex(0x66_0D_0D),
        success: RgbaColor::from_hex(0x13_6B_3A),
        on_success: RgbaColor::from_hex(0xFF_FF_FF),
        success_container: RgbaColor::from_hex(0xE3_F5_EB),
        on_success_container: RgbaColor::from_hex(0x09_3D_20),
        warning: RgbaColor::from_hex(0x8F_52_00),
        on_warning: RgbaColor::from_hex(0xFF_FF_FF),
        warning_container: RgbaColor::from_hex(0xFD_F1_DC),
        on_warning_container: RgbaColor::from_hex(0x4F_2C_00),
        inverse_surface: RgbaColor::from_hex(0x0E_0E_10),
        inverse_on_surface: RgbaColor::from_hex(0xFF_FF_FF),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(76)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x0E_0E_10_66),
        data: DataPalette::from_seed(seed, ThemeMode::Light, outline_variant),
        named: NamedPalette::for_mode(ThemeMode::Light),
    }
}

fn swiss_dark_colors(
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
            surface_container_low: RgbaColor::from_hex(0x0D_0D_10),
            surface_container: RgbaColor::from_hex(0x121216),
            surface_container_high: RgbaColor::from_hex(0x1B_1B_21),
            surface_container_highest: RgbaColor::from_hex(0x25_25_2D),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x0E_0E_10),
            surface_container_lowest: RgbaColor::from_hex(0x08_08_0A),
            surface_container_low: RgbaColor::from_hex(0x15_15_18),
            surface_container: RgbaColor::from_hex(0x19_19_1D),
            surface_container_high: RgbaColor::from_hex(0x22_22_27),
            surface_container_highest: RgbaColor::from_hex(0x2C_2C_33),
        }
    };

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_hex(0xF7_F7_F4),
        on_surface_muted: RgbaColor::from_hex(0xB2_B2_BC),
        outline: RgbaColor::from_hex(0xE8_E8_E2),
        outline_variant: RgbaColor::from_hex(0x8A_8A_94),
        primary: RgbaColor::from_material_rgb(accent.tone(70)),
        on_primary: RgbaColor::from_material_rgb(accent.tone(12)),
        primary_container: RgbaColor::from_material_rgb(accent.tone(24)),
        on_primary_container: RgbaColor::from_material_rgb(accent.tone(94)),
        secondary_container: RgbaColor::from_material_rgb(secondary.tone(24)),
        on_secondary_container: RgbaColor::from_material_rgb(secondary.tone(92)),
        tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(24)),
        on_tertiary_container: RgbaColor::from_material_rgb(tertiary.tone(92)),
        danger: RgbaColor::from_hex(0xFF_73_73),
        on_danger: RgbaColor::from_hex(0x26_04_04),
        danger_container: RgbaColor::from_hex(0x47_15_15),
        on_danger_container: RgbaColor::from_hex(0xFF_D4_D4),
        success: RgbaColor::from_hex(0x57_CC_88),
        on_success: RgbaColor::from_hex(0x05_26_13),
        success_container: RgbaColor::from_hex(0x12_38_23),
        on_success_container: RgbaColor::from_hex(0xC4_F2_D7),
        warning: RgbaColor::from_hex(0xF0_B4_46),
        on_warning: RgbaColor::from_hex(0x29_18_00),
        warning_container: RgbaColor::from_hex(0x42_2C_0B),
        on_warning_container: RgbaColor::from_hex(0xFC_E4_B3),
        inverse_surface: RgbaColor::from_hex(0xF7_F7_F4),
        inverse_on_surface: RgbaColor::from_hex(0x0E_0E_10),
        inverse_primary: RgbaColor::from_material_rgb(accent.tone(40)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x00_00_00_99),
        data: DataPalette::from_seed(seed, mode, RgbaColor::from_hex(0x8A_8A_94)),
        named: NamedPalette::for_mode(mode),
    }
}
