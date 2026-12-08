//! Full 8-dimension `Terminal` preset resolver: monospace command studio with
//! phosphor-tinted neutral slate, 0-2px chamfers, block-cursor pills, and instant crisp feedback.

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

struct TerminalPalettes {
    n: TonalPalette,
    nv: TonalPalette,
    accent: TonalPalette,
    secondary: TonalPalette,
    amber: TonalPalette,
}

/// Resolves the complete 8-dimension `Terminal` [`DesignPreset`].
pub(crate) fn resolve_terminal(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::Hairline
    };

    let colors = resolve_terminal_colors(config.mode, config.seed.color());
    let spacing = terminal_spacing(density);
    let typography = terminal_typography(density);
    let radius = terminal_radius();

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
        use_mono_ui: true,
        specular_rim_color: RgbaColor::from_hex(0xFF_FF_FF),
        specular_rim_alpha: 0.0,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 50,
        duration_normal_ms: 80,
        duration_slow_ms: 120,
        easing_enter: CubicBezier::new(0.2, 0.0, 0.0, 1.0),
        easing_exit: CubicBezier::new(0.4, 0.0, 1.0, 1.0),
        easing_move: CubicBezier::new(0.25, 0.0, 0.0, 1.0),
        spring_control: SpringSpec::new(80, 1.0, 0.002),
        spring_move: SpringSpec::new(110, 1.0, 0.1),
        distance_short_px: 1.0,
        distance_medium_px: 3.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.10,
        pressed_opacity: 0.18,
        selected_opacity: 0.16,
        pressed_scale: 1.0,
        focus_ring_width_px: 2.0,
        use_state_layer_tint: false,
        ripple_enabled: false,
        ripple_duration_ms: 160,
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
        nav_style: NavStyle::GridIndex,
        min_hit_target_px: spacing.control_height,
        keyboard_focus_ring: true,
    };

    DesignPreset {
        id: PresetId::Terminal,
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

fn terminal_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 0.0,
        md: 2.0,
        lg: 2.0,
        xl: 4.0,
        card: 2.0,
        button: 2.0,
        pill: 2.0,
    }
}

fn terminal_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 2.0,
            xs: 4.0,
            sm: 6.0,
            md: 10.0,
            lg: 14.0,
            xl: 20.0,
            control_height: 28.0,
            titlebar_height: 32.0,
            sidebar_width: 212.0,
            nav_rail_width: 48.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 24.0,
            island_gap_px: 0.0,
        },
        Density::Standard => SpacingTokens {
            xxs: 2.0,
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 24.0,
            control_height: 30.0,
            titlebar_height: 34.0,
            sidebar_width: 224.0,
            nav_rail_width: 52.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 28.0,
            island_gap_px: 0.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 3.0,
            xs: 6.0,
            sm: 10.0,
            md: 14.0,
            lg: 20.0,
            xl: 28.0,
            control_height: 34.0,
            titlebar_height: 38.0,
            sidebar_width: 236.0,
            nav_rail_width: 56.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 32.0,
            island_gap_px: 0.0,
        },
    }
}

fn terminal_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.0,
            body_px: 12.5,
            subheading_px: 13.5,
            heading_px: 18.0,
            mono_px: 12.5,
            body_line_height: 1.50,
            heading_line_height: 1.25,
        },
        Density::Standard => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.0,
            subheading_px: 14.0,
            heading_px: 20.0,
            mono_px: 13.0,
            body_line_height: 1.52,
            heading_line_height: 1.25,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.0,
            body_px: 13.5,
            subheading_px: 15.0,
            heading_px: 22.0,
            mono_px: 13.5,
            body_line_height: 1.55,
            heading_line_height: 1.28,
        },
    }
}

fn resolve_terminal_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_hct = seed.to_hct();
    let h = seed_hct.get_hue();
    let c = seed_hct.get_chroma();
    let palettes = TerminalPalettes {
        n: TonalPalette::from_hue_and_chroma(h, 6.0),
        nv: TonalPalette::from_hue_and_chroma(h, 12.0),
        accent: TonalPalette::from_hue_and_chroma(h, c.clamp(40.0, 72.0)),
        secondary: TonalPalette::from_hue_and_chroma(h, 14.0),
        amber: TonalPalette::from_hue_and_chroma(75.0, 40.0),
    };

    match mode {
        ThemeMode::Light => terminal_light_colors(seed, &palettes),
        ThemeMode::Dark | ThemeMode::Oled => terminal_dark_colors(mode, seed, &palettes),
    }
}

fn terminal_light_colors(seed: RgbaColor, p: &TerminalPalettes) -> ColorRoles {
    let outline_variant = RgbaColor::from_material_rgb(p.nv.tone(78));
    ColorRoles {
        surfaces: SurfaceTokens {
            surface: RgbaColor::from_material_rgb(p.n.tone(96)),
            surface_container_lowest: RgbaColor::from_hex(0xFF_FF_FF),
            surface_container_low: RgbaColor::from_material_rgb(p.n.tone(93)),
            surface_container: RgbaColor::from_material_rgb(p.n.tone(98)),
            surface_container_high: RgbaColor::from_material_rgb(p.n.tone(91)),
            surface_container_highest: RgbaColor::from_material_rgb(p.n.tone(87)),
        },
        on_surface: RgbaColor::from_material_rgb(p.nv.tone(8)),
        on_surface_muted: RgbaColor::from_material_rgb(p.nv.tone(33)),
        outline: RgbaColor::from_material_rgb(p.nv.tone(29)),
        outline_variant,
        primary: RgbaColor::from_material_rgb(p.accent.tone(36)),
        on_primary: RgbaColor::from_hex(0xFF_FF_FF),
        primary_container: RgbaColor::from_material_rgb(p.accent.tone(90)),
        on_primary_container: RgbaColor::from_material_rgb(p.accent.tone(12)),
        secondary_container: RgbaColor::from_material_rgb(p.secondary.tone(90)),
        on_secondary_container: RgbaColor::from_material_rgb(p.secondary.tone(14)),
        tertiary_container: RgbaColor::from_material_rgb(p.amber.tone(90)),
        on_tertiary_container: RgbaColor::from_material_rgb(p.amber.tone(14)),
        danger: RgbaColor::from_hex(0xB3_26_1E),
        on_danger: RgbaColor::from_hex(0xFF_FF_FF),
        danger_container: RgbaColor::from_hex(0xFB_E4_E1),
        on_danger_container: RgbaColor::from_hex(0x5C_0E_0A),
        success: RgbaColor::from_hex(0x13_69_3A),
        on_success: RgbaColor::from_hex(0xFF_FF_FF),
        success_container: RgbaColor::from_hex(0xDD_F3_E5),
        on_success_container: RgbaColor::from_hex(0x08_39_1E),
        warning: RgbaColor::from_hex(0x8A_50_00),
        on_warning: RgbaColor::from_hex(0xFF_FF_FF),
        warning_container: RgbaColor::from_hex(0xFB_EF_D6),
        on_warning_container: RgbaColor::from_hex(0x4A_2B_00),
        inverse_surface: RgbaColor::from_material_rgb(p.n.tone(6)),
        inverse_on_surface: RgbaColor::from_material_rgb(p.accent.tone(90)),
        inverse_primary: RgbaColor::from_material_rgb(p.accent.tone(80)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x0A_1A_10_59),
        data: DataPalette::from_seed(seed, ThemeMode::Light, outline_variant),
        named: NamedPalette::for_mode(ThemeMode::Light),
    }
}

fn terminal_dark_colors(mode: ThemeMode, seed: RgbaColor, p: &TerminalPalettes) -> ColorRoles {
    let surfaces = if mode.is_oled() {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x00_00_00),
            surface_container_lowest: RgbaColor::from_hex(0x00_00_00),
            surface_container_low: RgbaColor::from_material_rgb(p.n.tone(2)),
            surface_container: RgbaColor::from_material_rgb(p.n.tone(4)),
            surface_container_high: RgbaColor::from_material_rgb(p.n.tone(8)),
            surface_container_highest: RgbaColor::from_material_rgb(p.n.tone(13)),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_material_rgb(p.n.tone(3)),
            surface_container_lowest: RgbaColor::from_material_rgb(p.n.tone(2)),
            surface_container_low: RgbaColor::from_material_rgb(p.n.tone(5)),
            surface_container: RgbaColor::from_material_rgb(p.n.tone(6)),
            surface_container_high: RgbaColor::from_material_rgb(p.n.tone(11)),
            surface_container_highest: RgbaColor::from_material_rgb(p.n.tone(16)),
        }
    };
    let outline_variant =
        RgbaColor::from_material_rgb(p.nv.tone(if mode.is_oled() { 18 } else { 21 }));

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_material_rgb(p.nv.tone(94)),
        on_surface_muted: RgbaColor::from_material_rgb(p.nv.tone(68)),
        outline: RgbaColor::from_material_rgb(p.nv.tone(54)),
        outline_variant,
        primary: RgbaColor::from_material_rgb(p.accent.tone(74)),
        on_primary: RgbaColor::from_material_rgb(p.accent.tone(10)),
        primary_container: RgbaColor::from_material_rgb(p.accent.tone(24)),
        on_primary_container: RgbaColor::from_material_rgb(p.accent.tone(92)),
        secondary_container: RgbaColor::from_material_rgb(p.secondary.tone(22)),
        on_secondary_container: RgbaColor::from_material_rgb(p.secondary.tone(90)),
        tertiary_container: RgbaColor::from_material_rgb(p.amber.tone(24)),
        on_tertiary_container: RgbaColor::from_material_rgb(p.amber.tone(90)),
        danger: RgbaColor::from_hex(0xFF_7A_70),
        on_danger: RgbaColor::from_hex(0x2B_05_03),
        danger_container: RgbaColor::from_hex(0x4A_15_12),
        on_danger_container: RgbaColor::from_hex(0xFF_D6_D1),
        success: RgbaColor::from_hex(0x4A_DE_80),
        on_success: RgbaColor::from_hex(0x03_23_0F),
        success_container: RgbaColor::from_hex(0x0F_3A_21),
        on_success_container: RgbaColor::from_hex(0xC6_F6_D6),
        warning: RgbaColor::from_hex(0xF2_B8_4B),
        on_warning: RgbaColor::from_hex(0x2A_18_00),
        warning_container: RgbaColor::from_hex(0x40_30_0D),
        on_warning_container: RgbaColor::from_hex(0xFC_E6_B5),
        inverse_surface: RgbaColor::from_material_rgb(p.nv.tone(94)),
        inverse_on_surface: RgbaColor::from_material_rgb(p.n.tone(8)),
        inverse_primary: RgbaColor::from_material_rgb(p.accent.tone(36)),
        overlay_scrim: RgbaColor::from_hex_alpha(0x00_00_00_A6),
        data: DataPalette::from_seed(seed, mode, outline_variant),
        named: NamedPalette::for_mode(mode),
    }
}
