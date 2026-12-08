//! Components / Layout Primitives page showcasing responsive `NorelSplitLayout`,
//! translucent-safe `NorelInsetFrame`, nested 5-level `NorelSurface` + `NorelScope` pyramid,
//! and borderless `Accordion::bordered(false)` + `Alert` + solid `Separator`.

use gpui_kit::component::separator::Separator;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px, uniform_list,
};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{
    NARROW_PATTERN_BREAKPOINT_PX, NorelInsetFrame, NorelSplitLayout, NorelStableSlot, NorelSurface,
    ScrollbarVisibility, norel_slim_scrollbar,
};

use super::layout_desktop::render_layout_desktop_section;
use super::layout_sections::{render_accordion_and_alerts_section, render_surface_pyramid_section};
use crate::pages::{DemoAction, DemoActionHandler, DockEntities, StudioDemoState};
use crate::theme_ext::{
    color_with_alpha, control_size, render_page_header, render_section_label, rgba_hsla,
};

const INSET_DEMO_ROW_COUNT: usize = 24;

/// Renders the `Components / Layout Primitives` page.
pub fn render_layout_primitives(
    preset: &DesignPreset,
    state: &StudioDemoState,
    dock: &DockEntities,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Layout Primitives",
            "Eight-language NorelDockSkin workspace, responsive NorelSplitLayout, translucent-safe NorelInsetFrame, 5-level NorelSurface + NorelScope pyramid, NorelAccordion, Alert, and Separator.",
            preset,
        ))
        .child(render_layout_desktop_section(
            preset,
            state,
            dock,
            mono_font,
            on_action.clone(),
        ))
        .child(render_split_layout_section(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_inset_frame_section(preset, state, mono_font))
        .child(Separator::horizontal().label("Surface Hierarchy & Disclosures"))
        .child(render_surface_pyramid_section(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_accordion_and_alerts_section(
            preset,
            state,
            mono_font,
            on_action,
        ))
}

fn render_split_layout_section(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let narrow_mode_label = if state.layout_stack_narrow {
        "Narrow: stack primary over secondary"
    } else {
        "Narrow: focus primary pane only"
    };

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(render_section_label(
                    "NorelSplitLayout (Horizontal & Vertical)",
                    preset,
                ))
                .child(
                    NorelStableSlot::label(
                        narrow_mode_label,
                        [
                            "Narrow: stack primary over secondary",
                            "Narrow: focus primary pane only",
                        ],
                    )
                    .end()
                    .text_size(px(11.0))
                    .font_family(mono_font.clone())
                    .text_color(rgba_hsla(colors.on_surface_muted)),
                ),
        )
        .child(
            Switch::new("layout-narrow-stack-toggle")
                .with_size(size)
                .checked(state.layout_stack_narrow)
                .label("Stack panes vertically below 680px")
                .on_change(move |v, window, cx| {
                    on_action(DemoAction::ToggleLayoutStackNarrow(*v), window, cx)
                }),
        )
        .child(build_horizontal_split_demo(
            preset,
            state.layout_stack_narrow,
            mono_font,
        ))
        .child(build_vertical_split_demo(preset, mono_font))
}

fn build_horizontal_split_demo(
    preset: &DesignPreset,
    stack_when_narrow: bool,
    mono_font: &SharedString,
) -> NorelSplitLayout {
    NorelSplitLayout::horizontal(
        "layout-demo-horizontal-split",
        render_split_pane_card(
            SurfaceLevel::Low,
            IconName::PanelLeft,
            "Primary Navigation Pane",
            "Resizable left pane (primary_min = 140px). Drag handle to inspect live resizing.",
            preset,
            mono_font,
            "min 140px",
        ),
        render_split_pane_card(
            SurfaceLevel::Default,
            IconName::LayoutDashboard,
            "Secondary Workspace Stage",
            "Adapts automatically below 680px so 720×520 windows stay 0px clipped.",
            preset,
            mono_font,
            "min 160px",
        ),
    )
    .primary_size(px(210.0))
    .primary_min(px(140.0))
    .secondary_min(px(160.0))
    .collapse_below(NARROW_PATTERN_BREAKPOINT_PX)
    .stack_when_narrow(stack_when_narrow)
    .w_full()
    .h(px(204.0))
}

fn build_vertical_split_demo(preset: &DesignPreset, mono_font: &SharedString) -> NorelSplitLayout {
    NorelSplitLayout::vertical(
        "layout-demo-vertical-split",
        render_split_pane_card(
            SurfaceLevel::Default,
            IconName::FileText,
            "Top Editor Canvas",
            "Vertical resizable primary pane (primary_min = 76px).",
            preset,
            mono_font,
            "Axis::Vertical",
        ),
        render_split_pane_card(
            SurfaceLevel::Lowest,
            IconName::SquareTerminal,
            "Bottom Diagnostics Drawer",
            "Recessed SurfaceLevel::Lowest console drawer separated by drag sash.",
            preset,
            mono_font,
            "min 72px",
        ),
    )
    .primary_size(px(108.0))
    .primary_min(px(76.0))
    .secondary_min(px(72.0))
    .w_full()
    .h(px(196.0))
}

fn render_split_pane_card(
    level: SurfaceLevel,
    icon: IconName,
    title: &'static str,
    description: &'static str,
    preset: &DesignPreset,
    mono_font: &SharedString,
    tag: &'static str,
) -> NorelSurface {
    let colors = &preset.style.colors;
    NorelSurface::new(level)
        .card()
        .size_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .p(px(12.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(6.0))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            h_flex()
                                .min_w(px(0.0))
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    Icon::new(icon)
                                        .small()
                                        .text_color(rgba_hsla(colors.primary)),
                                )
                                .child(
                                    div()
                                        .text_size(px(preset.style.typography.body_px))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba_hsla(colors.on_surface))
                                        .truncate()
                                        .child(title),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(11.0))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child(tag),
                        ),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(description),
                ),
        )
}

fn render_inset_frame_section(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let fg = rgba_hsla(colors.on_surface);
    let muted = rgba_hsla(colors.on_surface_muted);
    let scrollport = build_inset_scrollport(preset, state, mono_font);

    let header = h_flex()
        .w_full()
        .min_w(px(0.0))
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(8.0))
        .child(
            div()
                .text_size(px(preset.style.typography.body_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .truncate()
                .child("NorelInsetFrame Scrollable Container"),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(11.0))
                .font_family(mono_font.clone())
                .text_color(muted)
                .child(format!(
                    "card_r={:.0}px · 0 FastRoundedClip",
                    preset.style.radius.card
                )),
        );

    let footer = div()
        .w_full()
        .min_w(px(0.0))
        .px(px(12.0))
        .py(px(6.0))
        .text_size(px(preset.style.typography.caption_px))
        .text_color(muted)
        .truncate()
        .child(
            "Uses vertical structural padding instead of opaque corner masks; 100% Mica/Acrylic compatible.",
        );

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_section_label(
            "NorelInsetFrame (Translucent-Safe Scroll Framing)",
            preset,
        ))
        .child(
            NorelInsetFrame::new(SurfaceLevel::Default)
                .w_full()
                .header(header)
                .footer(footer)
                .child(scrollport),
        )
}

fn build_inset_scrollport(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let row_height = px(preset.style.spacing.list_row_height);
    let body_px = px(preset.style.typography.body_px);
    let mono_px = px((preset.style.typography.mono_px - 1.0).max(11.0));
    let fg = rgba_hsla(colors.on_surface);
    let muted = rgba_hsla(colors.on_surface_muted);
    let divider = color_with_alpha(colors.outline_variant, 0.35);
    let row_mono = mono_font.clone();

    let rows = uniform_list(
        "layout-inset-frame-list",
        INSET_DEMO_ROW_COUNT,
        move |range, _, _| {
            range
                .map(|ix| {
                    let row_num = ix + 1;
                    let content = h_flex()
                        .flex_1()
                        .w_full()
                        .min_w(px(0.0))
                        .px(px(12.0))
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            NorelStableSlot::label(format!("INSET-{row_num:02}"), ["INSET-00"])
                                .start()
                                .text_size(mono_px)
                                .font_family(row_mono.clone())
                                .text_color(muted),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_size(body_px)
                                .text_color(fg)
                                .truncate()
                                .child(
                                    "Translucent-safe scroll row — clear of rounded card corners",
                                ),
                        );
                    let mut row = v_flex()
                        .w_full()
                        .h(row_height)
                        .min_w(px(0.0))
                        .child(content);
                    if row_num < INSET_DEMO_ROW_COUNT {
                        row = row.child(div().mx(px(12.0)).h(px(1.0)).bg(divider));
                    }
                    row
                })
                .collect()
        },
    )
    .w_full()
    .h(px(172.0))
    .track_scroll(&state.layout_inset_scroll);

    let slim_sb = norel_slim_scrollbar(
        &state.layout_inset_scroll,
        ScrollbarVisibility::Auto,
        &preset.style,
    );

    div()
        .relative()
        .w_full()
        .h(px(172.0))
        .min_w(px(0.0))
        .overflow_hidden()
        .child(rows)
        .when_some(slim_sb, |this, sb| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .child(sb.id("layout-inset-scrollbar").viewport_from_layout()),
            )
        })
}
