//! Eight-language titlebar preset switcher and compact dropdown picker helpers shared by
//! [`super::chrome`].

use std::rc::Rc;

use gpui_kit::component::{IconName, h_flex};
use gpui_kit::{
    App, BoxShadow, Div, FontWeight, Hsla, InteractiveElement as _, MouseButton,
    ParentElement as _, SharedString, Stateful, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{DesignPreset, KeyChord, PresetId, ShadowElevation, ShellLayoutKind};
use norel_ui::{
    NorelButton, NorelDropdownMenu, NorelMenuItem, NorelStableSlot, hard_offset_box_shadow,
    shadow_box_shadows,
};

use crate::theme_ext::{color_with_alpha, resolve_specular_rim, rgba_hsla, specular_rim_overlay};

/// Compact horizontal padding per inline preset tab so all 8 languages leave generous drag space.
const SWITCHER_TAB_PAD_X_PX: f32 = 5.5;
const COMPACT_PICKER_MIN_WIDTH_PX: f32 = 210.0;

#[allow(dead_code)]
type PresetSelectHandler = Rc<dyn Fn(PresetId, &mut Window, &mut App)>;

pub(super) struct SwitcherChrome {
    pub layout: ShellLayoutKind,
    pub translucent: bool,
    pub rim: Hsla,
    pub shadows: Vec<BoxShadow>,
    pub serif: Option<SharedString>,
}

#[allow(dead_code)] // Replaced by `render_compact_preset_picker` when `chrome.rs` is updated.
pub(super) fn style_compact_cycle_btn(
    btn: Stateful<Div>,
    slot: NorelStableSlot,
    preset: &DesignPreset,
    translucent: bool,
) -> Stateful<Div> {
    let style = &preset.style;
    let colors = &style.colors;
    let rim = resolve_specular_rim(style);
    let shadows = shadow_box_shadows(ShadowElevation::Subtle, style.mode.is_dark());
    match style.shell_layout {
        ShellLayoutKind::DockedGrid => btn
            .rounded(px(4.0))
            .bg(rgba_hsla(colors.primary_container))
            .border_1()
            .border_color(rgba_hsla(colors.primary))
            .text_color(rgba_hsla(colors.on_primary_container))
            .child(slot),
        ShellLayoutKind::TonalBlocks => btn
            .rounded(px(style.radius.pill))
            .bg(rgba_hsla(colors.primary))
            .text_color(rgba_hsla(colors.on_primary))
            .child(slot),
        ShellLayoutKind::EditorialCanvas => btn
            .text_size(px(12.5))
            .border_b_2()
            .border_color(rgba_hsla(colors.primary))
            .text_color(rgba_hsla(colors.on_surface))
            .child(slot),
        ShellLayoutKind::FloatingIsland => btn
            .relative()
            .rounded(px(10.0))
            .bg(color_with_alpha(
                colors.primary_container,
                if translucent { 0.82 } else { 1.0 },
            ))
            .border_1()
            .border_color(color_with_alpha(colors.primary, 0.72))
            .shadow(shadows)
            .text_color(rgba_hsla(colors.on_primary_container))
            .child(slot)
            .child(specular_rim_overlay(9.0, rim)),
        ShellLayoutKind::HardwareChassis => btn
            .relative()
            .gap(px(5.0))
            .rounded(px(6.0))
            .bg(rgba_hsla(colors.surfaces.surface_container_high))
            .border_1()
            .border_color(rgba_hsla(colors.outline))
            .shadow(shadows)
            .text_color(rgba_hsla(colors.on_surface))
            .child(
                div()
                    .flex_shrink_0()
                    .w(px(5.0))
                    .h(px(5.0))
                    .rounded(px(999.0))
                    .bg(rgba_hsla(colors.primary)),
            )
            .child(slot)
            .child(specular_rim_overlay(5.0, rim)),
        ShellLayoutKind::SwissGrid => {
            let outline = rgba_hsla(colors.outline);
            btn.bg(rgba_hsla(colors.inverse_surface))
                .border_2()
                .border_color(outline)
                .shadow(vec![hard_offset_box_shadow(2.0, outline)])
                .text_color(rgba_hsla(colors.inverse_on_surface))
                .child(slot)
        }
    }
}

/// Formats the platform-aware `CyclePreset` (`Primary+Shift+P`) shortcut label for menu badges.
fn cycle_preset_shortcut_label(preset: &DesignPreset) -> String {
    KeyChord::primary_shift('p').format_for_platform(preset.capabilities.platform)
}

/// Builds the 8 built-in language entries plus separator and keyboard-cycle item for the compact
/// titlebar preset dropdown.
#[allow(dead_code)]
fn build_preset_picker_items(
    preset: &DesignPreset,
    active_preset: PresetId,
    on_preset: impl Fn(PresetId, &mut Window, &mut App) + 'static,
) -> Vec<NorelMenuItem> {
    let on_preset: PresetSelectHandler = Rc::new(on_preset);
    let mut items = Vec::with_capacity(PresetId::ALL.len() + 2);
    for id in PresetId::ALL {
        let cb = Rc::clone(&on_preset);
        let checked = !preset.is_custom() && id == active_preset;
        items.push(
            NorelMenuItem::action(id.label())
                .checked(checked)
                .on_click(move |window, cx| cb(id, window, cx)),
        );
    }
    let next_preset = active_preset.cycle();
    items.push(NorelMenuItem::separator());
    items.push(
        NorelMenuItem::action("Cycle Next Preset")
            .shortcut(cycle_preset_shortcut_label(preset))
            .on_click(move |window, cx| on_preset(next_preset, window, cx)),
    );
    items
}

/// Renders the compact `< FULL_PRESET_BAR_MIN_WIDTH_PX` titlebar preset picker backed by
/// [`NorelDropdownMenu`] so 1 click reaches all 8 design languages even at `720x520`.
#[allow(dead_code)] // Wired into `chrome.rs::render_compact_preset_cycle` by `studio-drawer-s4`.
pub(super) fn render_compact_preset_picker(
    preset: &DesignPreset,
    active_preset: PresetId,
    on_preset: impl Fn(PresetId, &mut Window, &mut App) + 'static,
) -> Div {
    let trigger = NorelButton::new("titlebar-preset-picker-trigger")
        .outline()
        .xsmall()
        .aria_label("Select design preset")
        .stable_label(
            preset.display_name().to_owned(),
            PresetId::ALL.map(PresetId::label),
        )
        .trailing_icon(IconName::ChevronDown);

    let menu = NorelDropdownMenu::new("titlebar-preset-picker-menu")
        .min_width(px(COMPACT_PICKER_MIN_WIDTH_PX))
        .trigger(trigger)
        .items(build_preset_picker_items(preset, active_preset, on_preset));

    h_flex()
        .items_center()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(menu)
}

pub(super) fn switcher_outer_bar(preset: &DesignPreset, chrome: &SwitcherChrome) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let border_a = if chrome.translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };

    match chrome.layout {
        ShellLayoutKind::DockedGrid => h_flex()
            .p(px(2.0))
            .gap(px(1.0))
            .rounded(px(4.0))
            .bg(rgba_hsla(colors.surfaces.surface_container_lowest))
            .border_1()
            .border_color(rgba_hsla(colors.outline_variant)),
        ShellLayoutKind::TonalBlocks => h_flex()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(px(style.radius.pill))
            .bg(rgba_hsla(colors.surfaces.surface_container_high)),
        ShellLayoutKind::EditorialCanvas => h_flex().gap(px(4.0)).px(px(2.0)).items_center(),
        ShellLayoutKind::FloatingIsland => h_flex()
            .relative()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(px(10.0))
            .bg(color_with_alpha(
                colors.surfaces.surface_container,
                if chrome.translucent { 0.34 } else { 0.72 },
            ))
            .border_1()
            .border_color(color_with_alpha(colors.outline_variant, border_a)),
        ShellLayoutKind::HardwareChassis => h_flex()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(px(6.0))
            .bg(rgba_hsla(colors.surfaces.surface_container_lowest))
            .border_1()
            .border_color(rgba_hsla(colors.outline)),
        ShellLayoutKind::SwissGrid => h_flex()
            .bg(rgba_hsla(colors.surfaces.surface))
            .border_2()
            .border_color(rgba_hsla(colors.outline)),
    }
}

pub(super) fn render_switcher_tab(
    ix: usize,
    id: PresetId,
    selected: bool,
    preset: &DesignPreset,
    chrome: &SwitcherChrome,
) -> Stateful<Div> {
    let colors = &preset.style.colors;
    let fg_hover = rgba_hsla(colors.on_surface);
    let hover_bg = color_with_alpha(
        colors.on_surface,
        if chrome.layout == ShellLayoutKind::FloatingIsland {
            0.08
        } else {
            0.06
        },
    );
    let muted = rgba_hsla(colors.on_surface_muted);
    let base = div()
        .id(("titlebar-preset", ix))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_size(px(11.5))
        .child(preset_tab_slot(id.label(), selected, chrome.serif.clone()));

    match chrome.layout {
        ShellLayoutKind::DockedGrid => base
            .h(px(22.0))
            .px(px(SWITCHER_TAB_PAD_X_PX))
            .rounded(px(2.5))
            .text_color(if selected {
                rgba_hsla(colors.on_primary_container)
            } else {
                muted
            })
            .when(selected, |d| {
                d.bg(rgba_hsla(colors.primary_container))
                    .border_1()
                    .border_color(rgba_hsla(colors.primary))
            })
            .when(!selected, |d| {
                d.hover(move |s| s.bg(hover_bg).text_color(fg_hover))
            }),
        ShellLayoutKind::TonalBlocks => base
            .h(px(24.0))
            .px(px(SWITCHER_TAB_PAD_X_PX))
            .rounded(px(preset.style.radius.pill))
            .text_color(if selected {
                rgba_hsla(colors.on_primary)
            } else {
                muted
            })
            .when(selected, |d| d.bg(rgba_hsla(colors.primary)))
            .when(!selected, |d| {
                d.hover(move |s| s.bg(hover_bg).text_color(fg_hover))
            }),
        ShellLayoutKind::EditorialCanvas => base
            .h(px(26.0))
            .px(px(5.0))
            .text_size(px(12.0))
            .text_color(if selected { fg_hover } else { muted })
            .when(selected, |d| {
                d.border_b_2().border_color(rgba_hsla(colors.primary))
            })
            .when(!selected, |d| {
                d.pb(px(2.0)).hover(move |s| s.text_color(fg_hover))
            }),
        ShellLayoutKind::FloatingIsland => {
            render_glass_switcher_tab(base, selected, preset, chrome, muted, hover_bg, fg_hover)
        }
        ShellLayoutKind::HardwareChassis => {
            render_chassis_switcher_tab(base, selected, preset, chrome, muted, hover_bg, fg_hover)
        }
        ShellLayoutKind::SwissGrid => {
            let outline = rgba_hsla(colors.outline);
            let swiss_hover = rgba_hsla(colors.surfaces.surface_container_high);
            base.h(px(23.0))
                .px(px(SWITCHER_TAB_PAD_X_PX))
                .when(ix > 0, |d| d.border_l_1().border_color(outline))
                .text_color(if selected {
                    rgba_hsla(colors.inverse_on_surface)
                } else {
                    fg_hover
                })
                .when(selected, |d| d.bg(rgba_hsla(colors.inverse_surface)))
                .when(!selected, |d| d.hover(move |s| s.bg(swiss_hover)))
        }
    }
}

fn render_glass_switcher_tab(
    base: Stateful<Div>,
    selected: bool,
    preset: &DesignPreset,
    chrome: &SwitcherChrome,
    muted: Hsla,
    hover_bg: Hsla,
    fg_hover: Hsla,
) -> Stateful<Div> {
    let colors = &preset.style.colors;
    base.when(selected, |d| d.relative())
        .h(px(23.0))
        .px(px(SWITCHER_TAB_PAD_X_PX))
        .rounded(px(8.0))
        .text_color(if selected {
            rgba_hsla(colors.on_primary_container)
        } else {
            muted
        })
        .when(selected, |d| {
            d.bg(color_with_alpha(
                colors.primary_container,
                if chrome.translucent { 0.82 } else { 1.0 },
            ))
            .border_1()
            .border_color(color_with_alpha(colors.primary, 0.72))
            .shadow(chrome.shadows.clone())
            .child(specular_rim_overlay(7.0, chrome.rim))
        })
        .when(!selected, |d| {
            d.hover(move |s| s.bg(hover_bg).text_color(fg_hover))
        })
}

fn render_chassis_switcher_tab(
    base: Stateful<Div>,
    selected: bool,
    preset: &DesignPreset,
    chrome: &SwitcherChrome,
    muted: Hsla,
    hover_bg: Hsla,
    fg_hover: Hsla,
) -> Stateful<Div> {
    let colors = &preset.style.colors;
    base.when(selected, |d| d.relative())
        .h(px(22.0))
        .px(px(SWITCHER_TAB_PAD_X_PX))
        .rounded(px(4.0))
        .text_color(if selected { fg_hover } else { muted })
        .when(selected, |d| {
            d.bg(rgba_hsla(colors.surfaces.surface_container_high))
                .border_1()
                .border_color(rgba_hsla(colors.outline))
                .shadow(chrome.shadows.clone())
                .child(specular_rim_overlay(3.0, chrome.rim))
                .child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left(px(5.0))
                        .right(px(5.0))
                        .h(px(2.0))
                        .bg(rgba_hsla(colors.primary)),
                )
        })
        .when(!selected, |d| {
            d.hover(move |s| s.bg(hover_bg).text_color(fg_hover))
        })
}

fn preset_tab_slot(
    label: &'static str,
    selected: bool,
    serif_font: Option<SharedString>,
) -> NorelStableSlot {
    let mut text = div()
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .whitespace_nowrap()
        .child(label);
    if let Some(ref font) = serif_font {
        text = text.font_family(font.clone());
    }
    let mut slot = NorelStableSlot::new(text, [label])
        .center()
        .font_weight(FontWeight::SEMIBOLD);
    if let Some(font) = serif_font {
        slot = slot.font_family(font);
    }
    slot
}

#[cfg(test)]
mod tests {
    use norel_design::{DesignConfig, PlatformCapabilities, PlatformKind};

    use super::*;

    #[test]
    fn compact_preset_picker_builds_all_eight_presets_plus_cycle_hint() {
        let win_caps = PlatformCapabilities::for_platform(PlatformKind::Windows);
        let mac_caps = PlatformCapabilities::for_platform(PlatformKind::MacOs);
        let ceramic = DesignPreset::resolve(DesignConfig::for_preset(PresetId::Ceramic), win_caps);
        let terminal =
            DesignPreset::resolve(DesignConfig::for_preset(PresetId::Terminal), mac_caps);

        let items = build_preset_picker_items(&ceramic, PresetId::Ceramic, |_, _, _| {});
        assert_eq!(items.len(), PresetId::ALL.len() + 2);
        assert_eq!(PresetId::ALL.len(), 8);
        assert_eq!(cycle_preset_shortcut_label(&ceramic), "Ctrl+Shift+P");
        assert_eq!(cycle_preset_shortcut_label(&terminal), "⇧⌘P");
        assert!((SWITCHER_TAB_PAD_X_PX - 5.5).abs() < 1e-6);
    }
}
