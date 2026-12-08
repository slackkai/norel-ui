//! Full 8-dimension `Tonal` preset resolver powered by `material-colors 0.5.0`
//! (`SchemeTonalSpot` HCT 5-level tonal surface containers + OLED pure-black override).

use material_colors::blend::harmonize;
use material_colors::color::Rgb as MaterialRgb;
use material_colors::hct::Hct;
use material_colors::palette::TonalPalette;
use material_colors::scheme::Scheme;
use material_colors::scheme::variant::SchemeTonalSpot;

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

const BASE_SUCCESS_RGB: MaterialRgb = MaterialRgb::new(0x2B, 0x8A, 0x57);
const BASE_WARNING_RGB: MaterialRgb = MaterialRgb::new(0xB8, 0x7A, 0x14);

/// Resolves the complete 8-dimension `Tonal` [`DesignPreset`].
pub(crate) fn resolve_tonal(config: DesignConfig, caps: PlatformCapabilities) -> DesignPreset {
    let density = config.effective_density();
    let (resolved_backdrop, _) = caps.explain_backdrop(config.requested_backdrop, config.mode);
    let backdrop_alpha = BackdropSurfaceAlpha::for_backdrop(resolved_backdrop);
    let surface_policy = if resolved_backdrop.is_translucent() {
        SurfacePolicy::TranslucentBackdrop
    } else {
        SurfacePolicy::TonalElevation
    };

    let colors = resolve_tonal_colors(config.mode, config.seed.color());
    let spacing = tonal_spacing(density);
    let typography = tonal_typography(density);
    let radius = tonal_radius();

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
        show_card_border: false,
        show_focus_ring: true,
        fonts: caps.platform.font_stack(),
        shell_layout: ShellLayoutKind::TonalBlocks,
        card_style: CardStyle::BorderlessTonal,
        button_style: ButtonStyle::TonalPill,
        input_style: InputStyle::FilledPill,
        switch_style: SwitchStyle::MaterialElastic,
        border_style: BorderStyle::None,
        use_serif_headings: false,
        use_mono_ui: false,
        specular_rim_color: RgbaColor::from_hex(0xFF_FF_FF),
        specular_rim_alpha: 0.0,
    };

    let motion = MotionSpec {
        duration_instant_ms: 0,
        duration_fast_ms: 140,
        duration_normal_ms: 220,
        duration_slow_ms: 320,
        easing_enter: CubicBezier::new(0.05, 0.7, 0.1, 1.0),
        easing_exit: CubicBezier::new(0.3, 0.0, 0.8, 0.15),
        easing_move: CubicBezier::new(0.2, 0.0, 0.0, 1.0),
        spring_control: SpringSpec::new(240, 0.80, 0.002),
        spring_move: SpringSpec::new(280, 0.80, 0.1),
        distance_short_px: 4.0,
        distance_medium_px: 8.0,
    };

    let feedback = FeedbackSpec {
        hover_opacity: 0.08,
        pressed_opacity: 0.12,
        selected_opacity: 0.16,
        pressed_scale: 0.985,
        focus_ring_width_px: 2.0,
        use_state_layer_tint: true,
        ripple_enabled: true,
        ripple_duration_ms: 380,
        ripple_alpha: 0.16,
        elastic_switch_thumb: true,
        signature: InteractionSignature::ElasticRipple,
        spotlight_radius_px: 128.0,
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
        id: PresetId::Tonal,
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

fn tonal_radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        sm: 8.0,
        md: 12.0,
        lg: 18.0,
        xl: 24.0,
        card: 20.0,
        button: 999.0,
        pill: 999.0,
    }
}

fn tonal_spacing(density: Density) -> SpacingTokens {
    match density {
        Density::Compact => SpacingTokens {
            xxs: 3.0,
            xs: 6.0,
            sm: 10.0,
            md: 14.0,
            lg: 18.0,
            xl: 24.0,
            control_height: 30.0,
            titlebar_height: 38.0,
            sidebar_width: 212.0,
            nav_rail_width: 72.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 32.0,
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
            sidebar_width: 224.0,
            nav_rail_width: 80.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 36.0,
            island_gap_px: 0.0,
        },
        Density::Comfortable => SpacingTokens {
            xxs: 4.0,
            xs: 8.0,
            sm: 14.0,
            md: 18.0,
            lg: 24.0,
            xl: 32.0,
            control_height: 38.0,
            titlebar_height: 44.0,
            sidebar_width: 236.0,
            nav_rail_width: 84.0,
            sidebar_collapse_breakpoint: 760.0,
            list_row_height: 40.0,
            island_gap_px: 0.0,
        },
    }
}

fn tonal_typography(density: Density) -> TypographyTokens {
    match density {
        Density::Compact => TypographyTokens {
            caption_px: 11.0,
            body_px: 13.0,
            subheading_px: 14.5,
            heading_px: 18.5,
            mono_px: 12.5,
            body_line_height: 1.5,
            heading_line_height: 1.28,
        },
        Density::Standard => TypographyTokens {
            caption_px: 11.5,
            body_px: 13.5,
            subheading_px: 15.5,
            heading_px: 20.0,
            mono_px: 13.0,
            body_line_height: 1.55,
            heading_line_height: 1.3,
        },
        Density::Comfortable => TypographyTokens {
            caption_px: 12.0,
            body_px: 14.0,
            subheading_px: 16.5,
            heading_px: 21.0,
            mono_px: 13.5,
            body_line_height: 1.58,
            heading_line_height: 1.3,
        },
    }
}

fn resolve_tonal_colors(mode: ThemeMode, seed: RgbaColor) -> ColorRoles {
    let seed_rgb = seed.to_material_rgb();
    let is_dark = mode.is_dark();
    // Contrast level 0.15 preserves Material You's calm tonal feel while guaranteeing
    // WCAG AA (>= 4.5:1) legibility on `on_surface_variant` across all curated seeds.
    let tonal_spot = SchemeTonalSpot::new(Hct::new(seed_rgb), is_dark, Some(0.15));
    let neutral_palette = tonal_spot.scheme.neutral_palette;
    let scheme = Scheme::from(tonal_spot.scheme);

    let surfaces = if mode.is_oled() {
        SurfaceTokens {
            surface: RgbaColor::from_hex(0x00_00_00),
            surface_container_lowest: RgbaColor::from_hex(0x00_00_00),
            surface_container_low: RgbaColor::from_material_rgb(neutral_palette.tone(6)),
            surface_container: RgbaColor::from_material_rgb(neutral_palette.tone(10)),
            surface_container_high: RgbaColor::from_material_rgb(neutral_palette.tone(14)),
            surface_container_highest: RgbaColor::from_material_rgb(neutral_palette.tone(19)),
        }
    } else {
        SurfaceTokens {
            surface: RgbaColor::from_material_rgb(scheme.surface),
            surface_container_lowest: RgbaColor::from_material_rgb(scheme.surface_container_lowest),
            surface_container_low: RgbaColor::from_material_rgb(scheme.surface_container_low),
            surface_container: RgbaColor::from_material_rgb(scheme.surface_container),
            surface_container_high: RgbaColor::from_material_rgb(scheme.surface_container_high),
            surface_container_highest: RgbaColor::from_material_rgb(
                scheme.surface_container_highest,
            ),
        }
    };

    let (success, on_success, success_container, on_success_container) =
        harmonized_status_roles(BASE_SUCCESS_RGB, seed_rgb, is_dark);
    let (warning, on_warning, warning_container, on_warning_container) =
        harmonized_status_roles(BASE_WARNING_RGB, seed_rgb, is_dark);

    let scrim_alpha = if is_dark { 0x8F } else { 0x52 };
    let overlay_scrim = RgbaColor::from_material_rgb(scheme.scrim).with_alpha(scrim_alpha);
    let outline_variant = RgbaColor::from_material_rgb(scheme.outline_variant);

    ColorRoles {
        surfaces,
        on_surface: RgbaColor::from_material_rgb(scheme.on_surface),
        on_surface_muted: RgbaColor::from_material_rgb(scheme.on_surface_variant),
        outline: RgbaColor::from_material_rgb(scheme.outline),
        outline_variant,
        primary: RgbaColor::from_material_rgb(scheme.primary),
        on_primary: RgbaColor::from_material_rgb(scheme.on_primary),
        primary_container: RgbaColor::from_material_rgb(scheme.primary_container),
        on_primary_container: RgbaColor::from_material_rgb(scheme.on_primary_container),
        secondary_container: RgbaColor::from_material_rgb(scheme.secondary_container),
        on_secondary_container: RgbaColor::from_material_rgb(scheme.on_secondary_container),
        tertiary_container: RgbaColor::from_material_rgb(scheme.tertiary_container),
        on_tertiary_container: RgbaColor::from_material_rgb(scheme.on_tertiary_container),
        danger: RgbaColor::from_material_rgb(scheme.error),
        on_danger: RgbaColor::from_material_rgb(scheme.on_error),
        danger_container: RgbaColor::from_material_rgb(scheme.error_container),
        on_danger_container: RgbaColor::from_material_rgb(scheme.on_error_container),
        success,
        on_success,
        success_container,
        on_success_container,
        warning,
        on_warning,
        warning_container,
        on_warning_container,
        inverse_surface: RgbaColor::from_material_rgb(scheme.inverse_surface),
        inverse_on_surface: RgbaColor::from_material_rgb(scheme.inverse_on_surface),
        inverse_primary: RgbaColor::from_material_rgb(scheme.inverse_primary),
        overlay_scrim,
        data: DataPalette::from_seed(seed, mode, outline_variant),
        named: NamedPalette::for_mode(mode),
    }
}

fn harmonized_status_roles(
    base: MaterialRgb,
    seed: MaterialRgb,
    is_dark: bool,
) -> (RgbaColor, RgbaColor, RgbaColor, RgbaColor) {
    let harmonized = harmonize(base, seed);
    let palette = TonalPalette::from_hct(Hct::new(harmonized));
    if is_dark {
        (
            RgbaColor::from_material_rgb(palette.tone(80)),
            RgbaColor::from_material_rgb(palette.tone(20)),
            RgbaColor::from_material_rgb(palette.tone(30)),
            RgbaColor::from_material_rgb(palette.tone(90)),
        )
    } else {
        (
            RgbaColor::from_material_rgb(palette.tone(40)),
            RgbaColor::from_material_rgb(palette.tone(100)),
            RgbaColor::from_material_rgb(palette.tone(90)),
            RgbaColor::from_material_rgb(palette.tone(10)),
        )
    }
}
