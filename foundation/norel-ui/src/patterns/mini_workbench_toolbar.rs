//! Top filter toolbar and action strip for [`super::MiniWorkbench`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{IconName, Sizable as _};
use gpui_kit::{
    Context, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::mini_workbench::MiniWorkbench;
use super::mini_workbench_data::FilterTab;
use crate::button::NorelButtonSize;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::switch::NorelSwitch;
use crate::tabs::{NorelTabItem, NorelTabs, TabStyle};
use crate::theme_bridge::{density_control_size, norel_mono_font, rgba_to_hsla};

pub(super) fn render_toolbar(
    wb: &MiniWorkbench,
    preset: &DesignPreset,
    narrow: bool,
    cx: &mut Context<MiniWorkbench>,
) -> impl IntoElement + use<> {
    let ctrl_size = density_control_size(preset.style.density);
    let tab_items = vec![
        NorelTabItem::new(FilterTab::All.id(), "All Events"),
        NorelTabItem::new(FilterTab::Alerts.id(), "Warnings & Errors"),
        NorelTabItem::new(FilterTab::Pinned.id(), "Pinned"),
    ];
    let tab_bar = NorelTabs::new("wb-filter-tabs", tab_items, wb.active_tab().id())
        .tab_style(TabStyle::Auto)
        .size(NorelButtonSize::Auto)
        .on_select(cx.listener(|this, id: &SharedString, _, cx| {
            this.set_filter_tab(FilterTab::from_id(id.as_ref()), cx);
        }));

    let actions = render_toolbar_actions(wb, ctrl_size, narrow, cx);
    let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
    let border = rgba_to_hsla(preset.style.colors.outline_variant);
    let mono_font = norel_mono_font(cx);
    let total = wb.total_rows();
    let max_sample = format!("{total} / {total} · 9999 scrolls");

    NorelSurface::new(SurfaceLevel::Low)
        .rounded_none()
        .w_full()
        .px(px(12.0))
        .py(px(8.0))
        .border_b_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(tab_bar)
                .child(actions),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(160.0))
                        .child(Input::new(wb.search_input()).with_size(ctrl_size)),
                )
                .child(
                    NorelStableSlot::label(
                        format!(
                            "{:5} / {} · {} scrolls",
                            wb.filtered_len(),
                            total,
                            wb.background_scroll_events()
                        ),
                        [max_sample.as_str(), "10000 / 10000 · 9999 scrolls"],
                    )
                    .end()
                    .font_family(mono_font)
                    .text_size(px(11.0))
                    .text_color(muted),
                ),
        )
}

fn render_toolbar_actions(
    wb: &MiniWorkbench,
    ctrl_size: gpui_kit::component::Size,
    narrow: bool,
    cx: &mut Context<MiniWorkbench>,
) -> impl IntoElement + use<> {
    let entity = cx.entity();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .when(narrow, |this| {
            this.child(
                Button::new("wb-narrow-detail")
                    .with_size(ctrl_size)
                    .outline()
                    .icon(IconName::PanelRightOpen)
                    .label("Detail")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_inspector_sheet(window, cx);
                    })),
            )
        })
        .child(
            NorelSwitch::new("wb-pinned-only-switch")
                .checked(wb.active_tab() == FilterTab::Pinned)
                .label("Pinned Only")
                .on_change(move |checked, _, _, cx| {
                    entity.update(cx, |this, cx| {
                        let next = if checked {
                            FilterTab::Pinned
                        } else {
                            FilterTab::All
                        };
                        this.set_filter_tab(next, cx);
                    });
                }),
        )
        .child(
            Button::new("wb-new-task")
                .with_size(ctrl_size)
                .primary()
                .icon(IconName::Plus)
                .label("New Task")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_action_dialog(window, cx);
                })),
        )
        .when(!narrow, |this| {
            this.child(
                Button::new("wb-settings-sheet")
                    .with_size(ctrl_size)
                    .outline()
                    .icon(IconName::Settings2)
                    .label("Settings Sheet")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_inspector_sheet(window, cx);
                    })),
            )
        })
        .child(
            Button::new("wb-push-toast")
                .with_size(ctrl_size)
                .ghost()
                .icon(IconName::Bell)
                .label("Notify")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.notify_stream_status(window, cx);
                })),
        )
}
