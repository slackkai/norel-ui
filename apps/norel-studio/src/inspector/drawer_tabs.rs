//! Top right-drawer tab switcher (`Customize | Code & Contract`) and responsive drawer widths.

use gpui_kit::{
    Div, ParentElement as _, Pixels, Styled as _, div, prelude::FluentBuilder as _, px,
};
use norel_design::{DesignPreset, ShellLayoutKind};
use norel_ui::{NorelSegmentItem, NorelSegmentedControl};

use super::{InspectorAction, InspectorHandler, RightDrawerTab};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

/// Wide viewport width for the `Customize` tab (`viewport >= 1060px`).
pub const CUSTOMIZE_WIDTH_WIDE_PX: f32 = 284.0;
/// Compact viewport width for the `Customize` tab (`viewport < 1060px`).
pub const CUSTOMIZE_WIDTH_NARROW_PX: f32 = 272.0;
/// Breakpoint switching `Customize` between wide and narrow widths.
pub const CUSTOMIZE_BREAKPOINT_PX: f32 = 1060.0;

/// Wide viewport width for the `Code & Contract` tab (`viewport >= 1080px`).
pub const CODE_WIDTH_WIDE_PX: f32 = 360.0;
/// Compact viewport width for the `Code & Contract` tab (`viewport < 1080px`).
pub const CODE_WIDTH_NARROW_PX: f32 = 276.0;
/// Breakpoint switching `Code & Contract` between wide and narrow widths.
pub const CODE_BREAKPOINT_PX: f32 = 1080.0;

/// Computes the unified right-drawer width for the active [`RightDrawerTab`] and viewport width.
#[must_use]
pub fn drawer_width_for_viewport(tab: RightDrawerTab, viewport_w: Pixels) -> Pixels {
    let w = f32::from(viewport_w);
    match tab {
        RightDrawerTab::Customize => {
            if w < CUSTOMIZE_BREAKPOINT_PX {
                px(CUSTOMIZE_WIDTH_NARROW_PX)
            } else {
                px(CUSTOMIZE_WIDTH_WIDE_PX)
            }
        }
        RightDrawerTab::CodeAndContract => {
            if w >= CODE_BREAKPOINT_PX {
                px(CODE_WIDTH_WIDE_PX)
            } else {
                px(CODE_WIDTH_NARROW_PX)
            }
        }
    }
}

/// Renders the gliding full-width `[ Customize | Code & Contract ]` switcher directly below the
/// Inspector header.
pub(super) fn render_drawer_tabs(
    active_tab: RightDrawerTab,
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
        ShellLayoutKind::DockedGrid => Some(0.75),
        ShellLayoutKind::EditorialCanvas => Some(0.65),
        ShellLayoutKind::FloatingIsland => Some(if translucent {
            style.backdrop_alpha.border_alpha * 0.75
        } else {
            0.55
        }),
    };

    let selected = match active_tab {
        RightDrawerTab::Customize => "customize",
        RightDrawerTab::CodeAndContract => "code",
    };
    let items = vec![
        NorelSegmentItem::new("customize", "Customize"),
        NorelSegmentItem::new("code", "Code & Contract"),
    ];
    let switcher = NorelSegmentedControl::new("studio-inspector-drawer-tabs", items, selected)
        .small()
        .full_width(true)
        .on_change(move |value, window, cx| {
            let next = if value.as_ref() == "code" {
                RightDrawerTab::CodeAndContract
            } else {
                RightDrawerTab::Customize
            };
            on_action(InspectorAction::SetRightTab(next), window, cx);
        });

    div()
        .w_full()
        .min_w(px(0.0))
        .px(px(12.0))
        .py(px(8.0))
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
        .child(switcher)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawer_widths_match_slice4_viewport_breakpoints() {
        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::Customize, px(1200.0)),
            px(284.0)
        );
        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::Customize, px(1060.0)),
            px(284.0)
        );
        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::Customize, px(1059.0)),
            px(272.0)
        );
        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::Customize, px(720.0)),
            px(272.0)
        );

        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::CodeAndContract, px(1200.0)),
            px(360.0)
        );
        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::CodeAndContract, px(1080.0)),
            px(360.0)
        );
        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::CodeAndContract, px(1079.0)),
            px(276.0)
        );
        assert_eq!(
            drawer_width_for_viewport(RightDrawerTab::CodeAndContract, px(720.0)),
            px(276.0)
        );
    }
}
