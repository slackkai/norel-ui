//! Heavy-desktop `NorelDockSkin` + `NorelDockFrame` showcase for `Components / Layout Primitives`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{Div, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::DesignPreset;
use norel_ui::{NorelDockFrame, NorelSwitch};

use crate::pages::{DemoAction, DemoActionHandler, DockEntities, StudioDemoState};
use crate::theme_ext::{render_section_label, rgba_hsla};

/// Renders the `Desktop Workspace — NorelDockSkin` section on `Layout Primitives`.
pub(super) fn render_layout_desktop_section(
    preset: &DesignPreset,
    state: &StudioDemoState,
    dock: &DockEntities,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let close_label = if state.dock_close_buttons {
        "tab close: on"
    } else {
        "tab close: off"
    };

    let header = h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .child(render_section_label(
            "Desktop Workspace — NorelDockSkin",
            preset,
        ))
        .child(
            h_flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .font_family(mono_font.clone())
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(close_label),
                )
                .child(
                    NorelSwitch::new("layout-dock-close-buttons")
                        .checked(state.dock_close_buttons)
                        .label("Close buttons")
                        .on_change(move |visible, _, window, cx| {
                            on_action(DemoAction::ToggleDockCloseButtons(visible), window, cx)
                        }),
                ),
        );

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(header)
        .child(
            NorelDockFrame::new(&dock.dock)
                .title("Workspace")
                .body_height(px(480.0)),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(
                    "Switch tabs with Left, Right, Home, or End, drag tabs onto edges to dock, or toggle regions from the frame header.",
                ),
        )
}
