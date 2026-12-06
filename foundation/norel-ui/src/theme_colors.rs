//! Semantic color role projection from `norel-design` [`ColorRoles`] into upstream
//! `gpui-component` [`ThemeColor`].

use gpui_kit::Hsla;
use gpui_kit::component::ThemeColor;
use norel_design::color::RgbaColor;
use norel_design::spec::ColorRoles;

use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

pub(crate) fn project_theme_colors(out: &mut ThemeColor, roles: &ColorRoles, is_dark: bool) {
    let tint = if is_dark {
        RgbaColor::from_hex(0xFF_FF_FF)
    } else {
        RgbaColor::from_hex(0x00_00_00)
    };
    project_surface_and_accent(out, roles, is_dark, tint);
    project_chrome_and_lists(out, roles, tint);
    project_status_triplets(out, roles, tint);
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
    out.selection = color_with_alpha(roles.primary, if is_dark { 0.34 } else { 0.22 });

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

fn project_chrome_and_lists(out: &mut ThemeColor, roles: &ColorRoles, tint: RgbaColor) {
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
    out.table_row_border = rgba_to_hsla(roles.outline_variant);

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
    out.overlay = rgba_to_hsla(roles.overlay_scrim);

    out.switch = rgba_to_hsla(s.surface_container_highest);
    out.switch_thumb = rgba_to_hsla(roles.on_primary);
    out.slider_bar = rgba_to_hsla(roles.primary);
    out.slider_thumb = rgba_to_hsla(roles.on_primary);
    out.progress_bar = rgba_to_hsla(roles.primary);

    out.scrollbar = color_with_alpha(s.surface_container_low, 0.0);
    out.scrollbar_thumb = color_with_alpha(roles.on_surface_muted, 0.34);
    out.scrollbar_thumb_hover = color_with_alpha(roles.on_surface_muted, 0.56);
    out.skeleton = rgba_to_hsla(s.surface_container_high);
    out.drag_border = rgba_to_hsla(roles.primary);
    out.drop_target = color_with_alpha(roles.primary, 0.16);

    out.link = rgba_to_hsla(roles.primary);
    out.link_hover = mix_state(roles.primary, tint, 0.12);
    out.link_active = mix_state(roles.primary, tint, 0.20);
}

fn project_status_triplets(out: &mut ThemeColor, roles: &ColorRoles, tint: RgbaColor) {
    out.danger = rgba_to_hsla(roles.danger);
    out.danger_foreground = rgba_to_hsla(roles.on_danger);
    out.danger_hover = mix_state(roles.danger, tint, 0.10);
    out.danger_active = mix_state(roles.danger, tint, 0.18);
    out.button_danger = out.danger;
    out.button_danger_foreground = out.danger_foreground;
    out.button_danger_hover = out.danger_hover;
    out.button_danger_active = out.danger_active;

    out.success = rgba_to_hsla(roles.success);
    out.success_foreground = rgba_to_hsla(roles.on_success);
    out.success_hover = mix_state(roles.success, tint, 0.10);
    out.success_active = mix_state(roles.success, tint, 0.18);
    out.button_success = out.success;
    out.button_success_foreground = out.success_foreground;
    out.button_success_hover = out.success_hover;
    out.button_success_active = out.success_active;

    out.warning = rgba_to_hsla(roles.warning);
    out.warning_foreground = rgba_to_hsla(roles.on_warning);
    out.warning_hover = mix_state(roles.warning, tint, 0.10);
    out.warning_active = mix_state(roles.warning, tint, 0.18);
    out.button_warning = out.warning;
    out.button_warning_foreground = out.warning_foreground;
    out.button_warning_hover = out.warning_hover;
    out.button_warning_active = out.warning_active;

    out.info = rgba_to_hsla(roles.primary);
    out.info_foreground = rgba_to_hsla(roles.on_primary);
    out.info_hover = mix_state(roles.primary, tint, 0.10);
    out.info_active = mix_state(roles.primary, tint, 0.18);
    out.button_info = out.info;
    out.button_info_foreground = out.info_foreground;
    out.button_info_hover = out.info_hover;
    out.button_info_active = out.info_active;
}
