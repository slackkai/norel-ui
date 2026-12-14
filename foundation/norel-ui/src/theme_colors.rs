//! Semantic color role projection from `norel-design` [`ColorRoles`] into upstream
//! `gpui-component` [`ThemeColor`].

use gpui_kit::component::ThemeColor;
use gpui_kit::{App, Hsla};
use norel_design::color::RgbaColor;
use norel_design::spec::{CardStyle, ColorRoles, DataPalette, NorelScope, StyleSpec};

use crate::scope::with_scoped_preset;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

/// Eight-series HCT data-visualization palette projected into GPUI [`Hsla`] tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NorelDataPalette {
    /// Eight perceptually separated categorical series colors.
    pub series: [Hsla; 8],
    /// Upward / positive financial delta color (`ThemeColor::chart_bullish`).
    pub bullish: Hsla,
    /// Downward / negative financial delta color (`ThemeColor::chart_bearish`).
    pub bearish: Hsla,
    /// Subtle structural chart gridline color (`ThemeColor::chart_grid`).
    pub grid: Hsla,
}

/// Alias for [`NorelDataPalette`] tailored for chart cards and plots.
pub type NorelChartPalette = NorelDataPalette;

impl NorelDataPalette {
    /// Converts a pure-Rust [`DataPalette`] into GPUI [`Hsla`] colors.
    #[must_use]
    pub fn from_data_palette(data: &DataPalette) -> Self {
        Self {
            series: data.series.map(rgba_to_hsla),
            bullish: rgba_to_hsla(data.bullish),
            bearish: rgba_to_hsla(data.bearish),
            grid: rgba_to_hsla(data.grid),
        }
    }

    /// Returns the categorical series color at `idx`, wrapping modulo `8` (never panics).
    #[must_use]
    pub const fn series(&self, idx: usize) -> Hsla {
        self.series[idx % 8]
    }

    /// Returns the series color at `idx` (modulo `8`) with clamped alpha in `0.0..=1.0`.
    #[must_use]
    pub fn series_alpha(&self, idx: usize, alpha: f32) -> Hsla {
        self.series[idx % 8].alpha(alpha.clamp(0.0, 1.0))
    }
}

/// Returns the active global preset's [`NorelDataPalette`].
#[must_use]
pub fn active_data_palette(cx: &App) -> NorelDataPalette {
    active_data_palette_for_scope(None, cx)
}

/// Alias for [`active_data_palette`] for chart builders.
#[must_use]
pub fn active_chart_palette(cx: &App) -> NorelDataPalette {
    active_data_palette(cx)
}

/// Returns the [`NorelDataPalette`] resolved for an optional local [`NorelScope`].
#[must_use]
pub fn active_data_palette_for_scope(scope: Option<&NorelScope>, cx: &App) -> NorelDataPalette {
    with_scoped_preset(scope, cx, |resolved| {
        NorelDataPalette::from_data_palette(&resolved.preset().style.colors.data)
    })
}

pub(crate) fn project_theme_colors(out: &mut ThemeColor, style: &StyleSpec) {
    let (roles, is_dark) = (&style.colors, style.mode.is_dark());
    let tint = if is_dark {
        RgbaColor::from_hex(0xFF_FF_FF)
    } else {
        RgbaColor::from_hex(0x00_00_00)
    };
    project_surface_and_accent(out, roles, is_dark, tint);
    project_chrome_and_lists(out, roles, style.card_style, is_dark, tint);
    project_status_triplets(out, roles, tint);
    project_data_and_named_palettes(out, roles);
}

fn switch_track_rgba(roles: &ColorRoles, is_dark: bool) -> RgbaColor {
    let s = roles.surfaces;
    if !is_dark {
        s.surface.blend(roles.on_surface_muted, 0.42)
    } else {
        let lift = if roles.on_primary.relative_luminance() < 0.2 {
            0.35
        } else {
            0.25
        };
        s.surface_container_highest
            .blend(roles.on_surface_muted, lift)
    }
}

fn mix_state(base: RgbaColor, overlay: RgbaColor, amount: f32) -> Hsla {
    rgba_to_hsla(base.blend(overlay, amount))
}

fn project_surface_and_accent(
    out: &mut ThemeColor,
    roles: &ColorRoles,
    is_dark: bool,
    tint: RgbaColor,
) {
    let s = roles.surfaces;

    out.background = rgba_to_hsla(s.surface);
    out.foreground = rgba_to_hsla(roles.on_surface);
    out.muted = rgba_to_hsla(s.surface_container_low);
    out.muted_foreground = rgba_to_hsla(roles.on_surface_muted);
    out.border = rgba_to_hsla(roles.outline_variant);
    out.input = rgba_to_hsla(roles.outline);
    out.ring = rgba_to_hsla(roles.primary);
    out.caret = rgba_to_hsla(roles.primary);
    out.selection = color_with_alpha(roles.primary, if is_dark { 0.24 } else { 0.18 });

    out.primary = rgba_to_hsla(roles.primary);
    out.primary_foreground = rgba_to_hsla(roles.on_primary);
    out.primary_hover = mix_state(roles.primary, tint, 0.10);
    out.primary_active = mix_state(roles.primary, tint, 0.18);

    out.secondary = rgba_to_hsla(s.surface_container);
    out.secondary_foreground = rgba_to_hsla(roles.on_surface);
    out.secondary_hover = rgba_to_hsla(s.surface_container_high);
    out.secondary_active = rgba_to_hsla(s.surface_container_highest);

    out.accent = rgba_to_hsla(roles.secondary_container);
    out.accent_foreground = rgba_to_hsla(roles.on_secondary_container);
    out.accordion = rgba_to_hsla(s.surface_container_low);
    out.group_box = rgba_to_hsla(s.surface_container);
    out.group_box_foreground = rgba_to_hsla(roles.on_surface);

    out.button = rgba_to_hsla(s.surface_container);
    out.button_foreground = rgba_to_hsla(roles.on_surface);
    out.button_hover = rgba_to_hsla(s.surface_container_high);
    out.button_active = rgba_to_hsla(s.surface_container_highest);

    out.button_primary = out.primary;
    out.button_primary_foreground = out.primary_foreground;
    out.button_primary_hover = out.primary_hover;
    out.button_primary_active = out.primary_active;

    out.button_secondary = rgba_to_hsla(roles.secondary_container);
    out.button_secondary_foreground = rgba_to_hsla(roles.on_secondary_container);
    out.button_secondary_hover = mix_state(roles.secondary_container, tint, 0.08);
    out.button_secondary_active = mix_state(roles.secondary_container, tint, 0.15);
}

fn project_chrome_and_lists(
    out: &mut ThemeColor,
    roles: &ColorRoles,
    card_style: CardStyle,
    is_dark: bool,
    tint: RgbaColor,
) {
    let s = roles.surfaces;

    out.sidebar = rgba_to_hsla(s.surface_container_low);
    out.sidebar_foreground = rgba_to_hsla(roles.on_surface);
    out.sidebar_border = rgba_to_hsla(roles.outline_variant);
    out.sidebar_accent = rgba_to_hsla(roles.secondary_container);
    out.sidebar_accent_foreground = rgba_to_hsla(roles.on_secondary_container);
    out.sidebar_primary = rgba_to_hsla(roles.primary);
    out.sidebar_primary_foreground = rgba_to_hsla(roles.on_primary);

    out.popover = rgba_to_hsla(s.surface_container_high);
    out.popover_foreground = rgba_to_hsla(roles.on_surface);

    out.list = rgba_to_hsla(s.surface);
    out.list_even = rgba_to_hsla(s.surface_container_lowest);
    out.list_head = rgba_to_hsla(s.surface_container_low);
    out.list_hover = rgba_to_hsla(s.surface_container_high);
    out.list_active = rgba_to_hsla(roles.secondary_container);
    out.list_active_border = rgba_to_hsla(roles.primary);
    out.list_highlight_foreground = rgba_to_hsla(roles.primary);

    out.table = out.list;
    out.table_even = out.list_even;
    out.table_head = out.list_head;
    out.table_head_foreground = rgba_to_hsla(roles.on_surface_muted);
    out.table_foot = out.list_head;
    out.table_foot_foreground = rgba_to_hsla(roles.on_surface_muted);
    out.table_hover = out.list_hover;
    out.table_active = out.list_active;
    out.table_active_border = out.list_active_border;
    out.table_row_border = if card_style == CardStyle::BorderlessTonal {
        color_with_alpha(roles.outline_variant, 0.50)
    } else {
        rgba_to_hsla(roles.outline_variant)
    };

    out.tab = rgba_to_hsla(s.surface_container_low);
    out.tab_foreground = rgba_to_hsla(roles.on_surface_muted);
    out.tab_active = rgba_to_hsla(s.surface_container_highest);
    out.tab_active_foreground = rgba_to_hsla(roles.on_surface);
    out.tab_bar = rgba_to_hsla(s.surface_container_low);
    out.tab_bar_segmented = rgba_to_hsla(s.surface_container);

    out.title_bar = rgba_to_hsla(s.surface_container_low);
    out.title_bar_border = rgba_to_hsla(roles.outline_variant);
    out.status_bar = rgba_to_hsla(s.surface_container_low);
    out.status_bar_border = rgba_to_hsla(roles.outline_variant);
    out.description_list_label = rgba_to_hsla(s.surface_container_low);
    out.description_list_label_foreground = rgba_to_hsla(roles.on_surface_muted);
    out.window_border = rgba_to_hsla(roles.outline_variant);
    out.overlay = rgba_to_hsla(roles.overlay_scrim);

    out.switch = rgba_to_hsla(switch_track_rgba(roles, is_dark));
    out.switch_thumb = rgba_to_hsla(roles.on_primary);
    out.slider_bar = rgba_to_hsla(roles.primary);
    out.slider_thumb = rgba_to_hsla(roles.on_primary);
    out.progress_bar = rgba_to_hsla(roles.primary);

    out.scrollbar = color_with_alpha(s.surface_container_low, 0.0);
    // Quiet at rest (slim overlay only reveals while scrolling), clearly legible when dragged.
    out.scrollbar_thumb = color_with_alpha(roles.on_surface_muted, 0.22);
    out.scrollbar_thumb_hover = color_with_alpha(roles.on_surface_muted, 0.45);
    out.skeleton = rgba_to_hsla(s.surface_container_high);
    out.drag_border = rgba_to_hsla(roles.primary);
    out.drop_target = color_with_alpha(roles.primary, 0.16);

    out.link = rgba_to_hsla(roles.primary);
    out.link_hover = mix_state(roles.primary, tint, 0.12);
    out.link_active = mix_state(roles.primary, tint, 0.20);
}

fn project_status_triplets(out: &mut ThemeColor, roles: &ColorRoles, tint: RgbaColor) {
    macro_rules! set_group {
        ($base:ident, $fg:ident, $hov:ident, $act:ident,
         $bb:ident, $bfg:ident, $bhov:ident, $bact:ident => $bg_rgb:expr, $fg_rgb:expr) => {{
            out.$base = rgba_to_hsla($bg_rgb);
            out.$fg = rgba_to_hsla($fg_rgb);
            out.$hov = mix_state($bg_rgb, tint, 0.10);
            out.$act = mix_state($bg_rgb, tint, 0.18);
            (out.$bb, out.$bfg, out.$bhov, out.$bact) = (out.$base, out.$fg, out.$hov, out.$act);
        }};
    }
    set_group!(danger, danger_foreground, danger_hover, danger_active, button_danger, button_danger_foreground, button_danger_hover, button_danger_active => roles.danger, roles.on_danger);
    set_group!(success, success_foreground, success_hover, success_active, button_success, button_success_foreground, button_success_hover, button_success_active => roles.success, roles.on_success);
    set_group!(warning, warning_foreground, warning_hover, warning_active, button_warning, button_warning_foreground, button_warning_hover, button_warning_active => roles.warning, roles.on_warning);
    set_group!(info, info_foreground, info_hover, info_active, button_info, button_info_foreground, button_info_hover, button_info_active => roles.primary, roles.on_primary);
}

fn project_data_and_named_palettes(out: &mut ThemeColor, roles: &ColorRoles) {
    let (d, n, h) = (&roles.data, &roles.named, rgba_to_hsla);
    (
        out.chart_1,
        out.chart_2,
        out.chart_3,
        out.chart_4,
        out.chart_5,
    ) = (
        h(d.series[0]),
        h(d.series[1]),
        h(d.series[2]),
        h(d.series[3]),
        h(d.series[4]),
    );
    (out.chart_bullish, out.chart_bearish, out.chart_grid) =
        (h(d.bullish), h(d.bearish), h(d.grid));
    (out.red, out.red_light) = (h(n.red), h(n.red_light));
    (out.green, out.green_light) = (h(n.green), h(n.green_light));
    (out.blue, out.blue_light) = (h(n.blue), h(n.blue_light));
    (out.yellow, out.yellow_light) = (h(n.yellow), h(n.yellow_light));
    (out.magenta, out.magenta_light) = (h(n.magenta), h(n.magenta_light));
    (out.cyan, out.cyan_light) = (h(n.cyan), h(n.cyan_light));
}

#[cfg(test)]
mod tests {
    use gpui_kit::hsla;
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    fn six_presets(mode: ThemeMode) -> [DesignPreset; 6] {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        [
            DesignPreset::precision(mode),
            DesignPreset::tonal(mode, SeedColor::Indigo),
            DesignPreset::paper(mode),
            DesignPreset::atmosphere(mode, win11),
            DesignPreset::tactile(mode),
            DesignPreset::swiss(mode),
        ]
    }

    macro_rules! check_all_140_fields {
        ($colors:expr, $sentinel:expr, $preset:expr, $mode:expr; $($field:ident),+ $(,)?) => {{
            $($colors.$field = $sentinel;)+
            project_theme_colors($colors, &$preset.style);
            let mut count = 0usize;
            $(
                assert_ne!(
                    $colors.$field, $sentinel,
                    "{:?} {:?}: ThemeColor::{} stayed at sentinel",
                    $preset.id, $mode, stringify!($field)
                );
                count += 1;
            )+
            count
        }};
    }

    #[test]
    fn project_theme_colors_syncs_all_140_fields_and_data_palette() {
        let sentinel = hsla(0.1234, 0.9876, 0.5432, 0.7654);
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            for preset in &six_presets(mode) {
                let mut colors = ThemeColor::default();
                let checked = check_all_140_fields!(
                    &mut colors, sentinel, preset, mode;
                    accent, accent_foreground, accordion, background, border, button,
                    button_active, button_foreground, button_hover, button_danger,
                    button_danger_active, button_danger_foreground, button_danger_hover,
                    button_info, button_info_active, button_info_foreground, button_info_hover,
                    button_primary, button_primary_active, button_primary_foreground,
                    button_primary_hover, button_secondary, button_secondary_active,
                    button_secondary_foreground, button_secondary_hover, button_success,
                    button_success_active, button_success_foreground, button_success_hover,
                    button_warning, button_warning_active, button_warning_foreground,
                    button_warning_hover, group_box, group_box_foreground, caret, chart_1,
                    chart_2, chart_3, chart_4, chart_5, chart_bullish, chart_bearish, chart_grid,
                    danger, danger_active, danger_foreground, danger_hover, description_list_label,
                    description_list_label_foreground, drag_border, drop_target, foreground, info,
                    info_active, info_foreground, info_hover, input, link, link_active, link_hover,
                    list, list_active, list_active_border, list_even, list_head, list_hover,
                    list_highlight_foreground, muted, muted_foreground, popover,
                    popover_foreground, primary, primary_active, primary_foreground, primary_hover,
                    progress_bar, ring, scrollbar, scrollbar_thumb, scrollbar_thumb_hover,
                    secondary, secondary_active, secondary_foreground, secondary_hover, selection,
                    sidebar, sidebar_accent, sidebar_accent_foreground, sidebar_border,
                    sidebar_foreground, sidebar_primary, sidebar_primary_foreground, skeleton,
                    slider_bar, slider_thumb, success, success_foreground, success_hover,
                    success_active, switch, switch_thumb, tab, tab_active, tab_active_foreground,
                    tab_bar, tab_bar_segmented, tab_foreground, table, table_active,
                    table_active_border, table_even, table_head, table_head_foreground, table_foot,
                    table_foot_foreground, table_hover, table_row_border, title_bar,
                    title_bar_border, status_bar, status_bar_border, warning, warning_active,
                    warning_hover, warning_foreground, overlay, window_border, red, red_light,
                    green, green_light, blue, blue_light, yellow, yellow_light, magenta,
                    magenta_light, cyan, cyan_light,
                );
                assert_eq!(checked, 140);
                if preset.style.card_style == CardStyle::BorderlessTonal {
                    assert!((colors.table_row_border.a - 0.50).abs() < 0.02);
                } else {
                    assert!(colors.table_row_border.a > 0.95);
                }
                let pal = NorelDataPalette::from_data_palette(&preset.style.colors.data);
                assert_eq!(colors.chart_1, pal.series(0));
                assert_eq!(pal.series(0), pal.series(8));
                assert_eq!(pal.series(3), pal.series(11));
                assert!((pal.series_alpha(2, 0.35).a - 0.35).abs() < 1e-4);
                assert!((pal.series_alpha(2, 1.5).a - 1.0).abs() < 1e-4);
                assert_eq!(colors.chart_bullish, pal.bullish);
                assert_eq!(colors.chart_bearish, pal.bearish);
                assert_eq!(colors.chart_grid, pal.grid);
            }
        }
    }

    #[test]
    fn switch_track_contrasts_with_thumb_and_card_across_all_presets_and_modes() {
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            for preset in &six_presets(mode) {
                let roles = &preset.style.colors;
                let mut colors = ThemeColor::default();
                project_theme_colors(&mut colors, &preset.style);
                assert_ne!(colors.switch, colors.switch_thumb);
                let track = switch_track_rgba(roles, mode.is_dark());
                assert!(track.contrast_ratio(roles.on_primary) >= 1.8);
                assert!(track.contrast_ratio(roles.surfaces.surface_container) >= 1.4);
            }
        }
    }

    #[test]
    fn scoped_data_palette_borrows_when_unchanged_and_resolves_local_mode_and_colors() {
        use norel_design::pal::BackdropCapability;

        use crate::scope::resolve_scoped_design;

        let light = DesignPreset::precision(ThemeMode::Light);
        let dark = DesignPreset::precision(ThemeMode::Dark);
        let oled = DesignPreset::precision(ThemeMode::Oled);
        let paper_dark = DesignPreset::paper(ThemeMode::Dark);
        let light_pal = NorelDataPalette::from_data_palette(&light.style.colors.data);

        let radius_only = NorelScope::new().with_radius(8.0);
        for scope in [None, Some(&radius_only)] {
            let resolved = resolve_scoped_design(&light, BackdropCapability::Opaque, scope);
            assert!(resolved.is_borrowed());
            assert_eq!(
                NorelDataPalette::from_data_palette(&resolved.preset().style.colors.data),
                light_pal
            );
        }

        let dark_scope = NorelScope::new().with_mode(ThemeMode::Dark);
        let dark_resolved =
            resolve_scoped_design(&light, BackdropCapability::Opaque, Some(&dark_scope));
        let dark_pal =
            NorelDataPalette::from_data_palette(&dark_resolved.preset().style.colors.data);
        assert_eq!(
            dark_pal,
            NorelDataPalette::from_data_palette(&dark.style.colors.data)
        );
        assert_ne!(dark_pal, light_pal);

        let oled_scope = NorelScope::new().with_mode(ThemeMode::Oled);
        let oled_resolved =
            resolve_scoped_design(&light, BackdropCapability::Opaque, Some(&oled_scope));
        assert_eq!(
            NorelDataPalette::from_data_palette(&oled_resolved.preset().style.colors.data),
            NorelDataPalette::from_data_palette(&oled.style.colors.data)
        );

        let color_scope = NorelScope::new().with_colors(paper_dark.style.colors);
        let color_resolved =
            resolve_scoped_design(&light, BackdropCapability::Opaque, Some(&color_scope));
        assert_eq!(
            NorelDataPalette::from_data_palette(&color_resolved.preset().style.colors.data),
            NorelDataPalette::from_data_palette(&paper_dark.style.colors.data)
        );
    }
}
