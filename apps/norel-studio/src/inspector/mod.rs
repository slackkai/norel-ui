//! Collapsible right-hand Design System Inspector implementing `slice1-contracts.md` §3.2
//! and `slice2-general-ui-contracts.md` §5.2 across all 6 `ShellLayoutKind` worlds.

mod backdrop_section;
mod code_contract;
mod code_contract_views;
mod controls;
mod drawer_tabs;
mod sections;
mod seed_section;
mod state;

use std::rc::Rc;

use gpui_kit::component::input::InputState;
use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, Div, Entity, FontWeight, IntoElement as _, ParentElement as _, Pixels,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::{
    BackdropCapability, BackdropFallbackReason, Density, DesignPreset, PresetId, ReduceMotionMode,
    RgbaColor, SeedColor, ShellLayoutKind, SurfaceLevel, ThemeMode,
};
use norel_ui::{NorelButton, NorelSmoothScroll, island_box_shadows};

pub use code_contract::{
    refresh_code_contract_cache, select_code_component, sync_code_contract_for_page,
    toggle_show_all_components,
};
pub use drawer_tabs::drawer_width_for_viewport;
pub use state::{
    CodeContractState, CodeExportTab, CodeView, InspectorState, RightDrawerTab,
    parse_custom_seed_hex,
};

use crate::theme_ext::{color_with_alpha, resolve_specular_rim, rgba_hsla, specular_rim_overlay};

/// Unidirectional actions emitted by Inspector controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorAction {
    SetPreset(PresetId),
    SetSeed(SeedColor),
    ApplyCustomSeedHex(RgbaColor),
    SetMode(ThemeMode),
    SetBackdrop(BackdropCapability),
    SetDensity(Density),
    SetReduceMotion(ReduceMotionMode),
    ToggleExportDrawer,
    SetExportTab(CodeExportTab),
    CopyExport,
    SetRightTab(RightDrawerTab),
    ToggleShowAllComponents,
    SelectCodeComponent(&'static str),
    SetCodeView(CodeView),
    CopyCodeContract,
    ResetDefaults,
    ClosePanel,
}

/// Callback type for Inspector mutations.
pub type InspectorHandler = Rc<dyn Fn(InspectorAction, &mut Window, &mut App)>;

/// Read-only render properties for [`render_inspector`].
pub struct InspectorRenderProps<'a> {
    pub state: &'a InspectorState,
    pub preset: &'a DesignPreset,
    pub custom_seed_input: &'a Entity<InputState>,
    pub effective_backdrop: BackdropCapability,
    pub fallback_reason: BackdropFallbackReason,
    pub mono_font: &'a SharedString,
    pub serif_font: &'a SharedString,
    pub width: Pixels,
    pub effective_reduced_motion: bool,
    pub page_slug: &'static str,
    pub page_label: &'static str,
}

/// Renders the right-hand collapsible Design System Inspector pane adapted to the active
/// [`ShellLayoutKind`].
pub fn render_inspector(props: InspectorRenderProps<'_>, on_action: InspectorHandler) -> Div {
    let preset = props.preset;
    let translucent = props.effective_backdrop.is_translucent();
    let top = v_flex()
        .w_full()
        .min_w(px(0.0))
        .child(render_inspector_header(
            preset,
            props.serif_font,
            translucent,
            on_action.clone(),
        ))
        .child(drawer_tabs::render_drawer_tabs(
            props.state.right_tab,
            preset,
            translucent,
            on_action.clone(),
        ));

    let (body, footer) = match props.state.right_tab {
        RightDrawerTab::Customize => (
            render_inspector_body(&props, translucent, on_action.clone()).into_any_element(),
            render_inspector_footer(preset, translucent, on_action),
        ),
        RightDrawerTab::CodeAndContract => (
            code_contract::render_code_contract_body(&props, on_action.clone()).into_any_element(),
            code_contract::render_code_contract_footer(props.state, preset, translucent, on_action),
        ),
    };

    wrap_inspector_shell(preset, props.width, translucent, top, body, footer)
}

fn render_inspector_body(
    props: &InspectorRenderProps<'_>,
    translucent: bool,
    on_action: InspectorHandler,
) -> NorelSmoothScroll {
    let state = props.state;
    let preset = props.preset;
    let serif = props.serif_font;

    // Plain non-rounded clip container inside `NorelSmoothScroll` so `FloatingIsland` and
    // `HardwareChassis` never chain `.rounded().overflow_hidden()`.
    NorelSmoothScroll::new("studio-inspector-scroll")
        .flex_1()
        .w_full()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .px(px(12.0))
                .py(px(14.0))
                .gap(px(14.0))
                .child(sections::render_preset_section(
                    state,
                    preset,
                    serif,
                    on_action.clone(),
                ))
                .child(seed_section::render_seed_section(
                    state,
                    preset,
                    props.custom_seed_input,
                    props.mono_font,
                    serif,
                    on_action.clone(),
                ))
                .child(sections::render_mode_section(
                    state,
                    preset,
                    serif,
                    on_action.clone(),
                ))
                .child(backdrop_section::render_backdrop_section(
                    state,
                    preset,
                    props.effective_backdrop,
                    props.fallback_reason,
                    props.mono_font,
                    serif,
                    on_action.clone(),
                ))
                .child(sections::render_density_section(
                    state,
                    preset,
                    serif,
                    on_action.clone(),
                ))
                .child(sections::render_motion_section(
                    state,
                    preset,
                    props.effective_reduced_motion,
                    serif,
                    on_action.clone(),
                ))
                .child(sections::render_export_section(
                    state,
                    preset,
                    props.mono_font,
                    serif,
                    translucent,
                    on_action,
                )),
        )
}

fn wrap_inspector_shell(
    preset: &DesignPreset,
    width: Pixels,
    translucent: bool,
    header: Div,
    body: AnyElement,
    footer: Div,
) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let border_alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let base = v_flex()
        .w(width)
        .min_w(width)
        .max_w(width)
        .h_full()
        .min_h(px(0.0));

    match style.shell_layout {
        ShellLayoutKind::DockedGrid => base
            .bg(rgba_hsla(
                style.surface_bg_for_backdrop(SurfaceLevel::Low, translucent),
            ))
            .border_l_1()
            .border_color(color_with_alpha(colors.outline_variant, border_alpha))
            .overflow_hidden()
            .child(header)
            .child(body)
            .child(footer),
        ShellLayoutKind::TonalBlocks => base
            .bg(rgba_hsla(
                style.surface_bg_for_backdrop(SurfaceLevel::Low, translucent),
            ))
            .overflow_hidden()
            .child(header)
            .child(body)
            .child(footer),
        ShellLayoutKind::EditorialCanvas => base
            .bg(rgba_hsla(
                style.surface_bg_for_backdrop(SurfaceLevel::Canvas, translucent),
            ))
            .border_l_1()
            .border_color(color_with_alpha(colors.outline_variant, 0.55))
            .overflow_hidden()
            .child(header)
            .child(body)
            .child(footer),
        ShellLayoutKind::FloatingIsland => wrap_floating_island_inspector(
            base,
            preset,
            translucent,
            border_alpha,
            header,
            body,
            footer,
        ),
        ShellLayoutKind::HardwareChassis => {
            wrap_hardware_chassis_inspector(base, preset, translucent, header, body, footer)
        }
        ShellLayoutKind::SwissGrid => base
            .bg(rgba_hsla(
                style.surface_bg_for_backdrop(SurfaceLevel::Canvas, translucent),
            ))
            .border_l_2()
            .border_color(rgba_hsla(colors.outline))
            .overflow_hidden()
            .child(header)
            .child(body)
            .child(footer),
    }
}

fn wrap_floating_island_inspector(
    base: Div,
    preset: &DesignPreset,
    translucent: bool,
    border_alpha: f32,
    header: Div,
    body: AnyElement,
    footer: Div,
) -> Div {
    let style = &preset.style;
    let island_bg = rgba_hsla(style.island_bg_for_backdrop(translucent));
    let border = color_with_alpha(style.colors.outline_variant, border_alpha);
    let rim = resolve_specular_rim(style);
    let shadows = island_box_shadows(style);
    // Structural Inset Framing: outer 14px rounded glass island has NO `.overflow_hidden()`.
    base.relative()
        .rounded(px(14.0))
        .bg(island_bg)
        .border_1()
        .border_color(border)
        .shadow(shadows)
        .child(header)
        .child(body)
        .child(footer)
        .child(specular_rim_overlay(13.0, rim))
}

fn wrap_hardware_chassis_inspector(
    base: Div,
    preset: &DesignPreset,
    translucent: bool,
    header: Div,
    body: AnyElement,
    footer: Div,
) -> Div {
    let style = &preset.style;
    let rim = resolve_specular_rim(style);
    let lip_alpha = if style.mode.is_dark() { 0.42 } else { 0.22 };
    let bottom_lip = color_with_alpha(RgbaColor::from_hex(0x0A_0B_0E), lip_alpha);
    let shadows = island_box_shadows(style);
    // Structural Inset Framing: outer 8px beveled chassis panel has NO `.overflow_hidden()`.
    base.relative()
        .rounded(px(8.0))
        .bg(rgba_hsla(
            style.surface_bg_for_backdrop(SurfaceLevel::Low, translucent),
        ))
        .border_1()
        .border_color(rgba_hsla(style.colors.outline))
        .shadow(shadows)
        .child(header)
        .child(body)
        .child(footer)
        .child(specular_rim_overlay(7.0, rim))
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(7.0))
                .border_b_2()
                .border_color(bottom_lip),
        )
}

fn render_inspector_header(
    preset: &DesignPreset,
    serif_font: &SharedString,
    translucent: bool,
    on_action: InspectorHandler,
) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let is_editorial =
        style.use_serif_headings || style.shell_layout == ShellLayoutKind::EditorialCanvas;
    let is_swiss = style.shell_layout == ShellLayoutKind::SwissGrid;
    let is_hardware = style.shell_layout == ShellLayoutKind::HardwareChassis;
    let divider_alpha = match style.shell_layout {
        ShellLayoutKind::TonalBlocks
        | ShellLayoutKind::HardwareChassis
        | ShellLayoutKind::SwissGrid => None,
        ShellLayoutKind::DockedGrid => Some(0.85),
        ShellLayoutKind::EditorialCanvas => Some(0.72),
        ShellLayoutKind::FloatingIsland => Some(if translucent {
            style.backdrop_alpha.border_alpha * 0.85
        } else {
            0.65
        }),
    };
    let title_weight = match style.shell_layout {
        ShellLayoutKind::HardwareChassis => FontWeight::BOLD,
        ShellLayoutKind::SwissGrid => FontWeight::EXTRA_BOLD,
        _ => FontWeight::SEMIBOLD,
    };

    h_flex()
        .w_full()
        .h(px(38.0))
        .px(px(12.0))
        .justify_between()
        .items_center()
        .when_some(divider_alpha, |this, alpha| {
            this.border_b_1()
                .border_color(color_with_alpha(colors.outline_variant, alpha))
        })
        .when(is_hardware, |this| {
            this.border_b_1().border_color(rgba_hsla(colors.outline))
        })
        .when(is_swiss, |this| {
            this.border_b_2().border_color(rgba_hsla(colors.outline))
        })
        .child(
            div()
                .text_size(px(if is_editorial {
                    15.0
                } else {
                    style.typography.body_px
                }))
                .font_weight(title_weight)
                .when(is_editorial, |d| d.font_family(serif_font.clone()))
                .text_color(rgba_hsla(colors.on_surface))
                .child(if is_swiss { "INSPECTOR" } else { "Inspector" }),
        )
        .child(
            NorelButton::new("inspector-close-btn")
                .ghost()
                .xsmall()
                .icon(IconName::WindowClose)
                .aria_label("Close inspector")
                .on_click(move |_, window, cx| on_action(InspectorAction::ClosePanel, window, cx)),
        )
}

fn render_inspector_footer(
    preset: &DesignPreset,
    translucent: bool,
    on_action: InspectorHandler,
) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let is_hardware = style.shell_layout == ShellLayoutKind::HardwareChassis;
    let is_swiss = style.shell_layout == ShellLayoutKind::SwissGrid;
    let divider_alpha = match style.shell_layout {
        ShellLayoutKind::TonalBlocks
        | ShellLayoutKind::HardwareChassis
        | ShellLayoutKind::SwissGrid => None,
        ShellLayoutKind::DockedGrid => Some(0.85),
        ShellLayoutKind::EditorialCanvas => Some(0.65),
        ShellLayoutKind::FloatingIsland => Some(if translucent {
            style.backdrop_alpha.border_alpha * 0.85
        } else {
            0.65
        }),
    };

    div()
        .w_full()
        .px(px(12.0))
        .py(px(10.0))
        .when_some(divider_alpha, |this, alpha| {
            this.border_t_1()
                .border_color(color_with_alpha(colors.outline_variant, alpha))
        })
        .when(is_hardware, |this| {
            this.border_t_1().border_color(rgba_hsla(colors.outline))
        })
        .when(is_swiss, |this| {
            this.border_t_2().border_color(rgba_hsla(colors.outline))
        })
        .child(
            NorelButton::new("inspector-reset-btn")
                .w_full()
                .small()
                .outline()
                .label("Reset to Preset Defaults")
                .on_click(move |_, window, cx| {
                    on_action(InspectorAction::ResetDefaults, window, cx)
                }),
        )
}
