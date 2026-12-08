//! Nested 5-level `NorelSurface` + `NorelScope` pyramid, borderless `Accordion`,
//! semantic `Alert`, and solid `Separator` sections for `Components / Layout Primitives`.

use gpui_kit::component::accordion::Accordion;
use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::Button;
use gpui_kit::component::separator::Separator;
use gpui_kit::component::{IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelStableSlot, NorelSurface};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{button_radius, control_size, render_section_label, rgba_hsla};

/// Finds the single accordion index toggled between `current` and upstream `next_open`.
#[must_use]
pub(super) fn find_toggled_accordion_index(
    current: &[bool; 3],
    next_open: &[usize],
) -> Option<usize> {
    (0..current.len()).find(|&idx| next_open.contains(&idx) != current[idx])
}

/// Renders the nested 5-level `NorelSurface` + live `NorelScope` override pyramid.
pub(super) fn render_surface_pyramid_section(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_pyramid_controls(preset, state, mono_font, on_action))
        .child(render_nested_pyramid_tree(preset, state, mono_font))
}

fn render_pyramid_controls(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let radius = button_radius(preset);

    h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .child(render_section_label(
            "Nested 5-Level NorelSurface & NorelScope Pyramid",
            preset,
        ))
        .child(
            h_flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    NorelStableSlot::label(
                        state.layout_nested_scope_label(),
                        [
                            "Inherited Preset",
                            "Hairline · 4px",
                            "Tonal · 18px",
                            "Accent Rim · 12px",
                        ],
                    )
                    .end()
                    .text_size(px(11.0))
                    .font_family(mono_font.clone())
                    .text_color(rgba_hsla(colors.primary)),
                )
                .child(
                    Button::new("layout-cycle-nested-scope-btn")
                        .outline()
                        .with_size(size)
                        .rounded(radius)
                        .icon(IconName::RefreshCw)
                        .label("Cycle Scope")
                        .on_click(move |_, window, cx| {
                            on_action(DemoAction::CycleLayoutNestedScope, window, cx)
                        }),
                ),
        )
}

fn render_nested_pyramid_tree(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let scope = state.layout_nested_scope(colors.primary);

    let level5 = NorelSurface::new(SurfaceLevel::Highest)
        .card()
        .scope(scope)
        .w_full()
        .p(px(10.0))
        .child(render_pyramid_header(
            "Level 5 · Highest (Scoped)",
            colors.surfaces.surface_container_highest.to_hex_rgb(),
            preset,
            mono_font,
        ));

    let level4 = wrap_pyramid_tier(
        SurfaceLevel::High,
        Some(scope),
        "Level 4 · High (Scoped)",
        colors.surfaces.surface_container_high.to_hex_rgb(),
        level5,
        preset,
        mono_font,
    );
    let level3 = wrap_pyramid_tier(
        SurfaceLevel::Default,
        None,
        "Level 3 · Default",
        colors.surfaces.surface_container.to_hex_rgb(),
        level4,
        preset,
        mono_font,
    );
    let level2 = wrap_pyramid_tier(
        SurfaceLevel::Low,
        None,
        "Level 2 · Low",
        colors.surfaces.surface_container_low.to_hex_rgb(),
        level3,
        preset,
        mono_font,
    );
    wrap_pyramid_tier(
        SurfaceLevel::Lowest,
        None,
        "Level 1 · Lowest (Outer Well)",
        colors.surfaces.surface_container_lowest.to_hex_rgb(),
        level2,
        preset,
        mono_font,
    )
}

fn wrap_pyramid_tier(
    level: SurfaceLevel,
    scope: Option<norel_design::NorelScope>,
    title: &'static str,
    hex: String,
    inner: NorelSurface,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> NorelSurface {
    let mut surface = NorelSurface::new(level).card().w_full().p(px(10.0));
    if let Some(s) = scope {
        surface = surface.scope(s);
    }
    surface.child(
        v_flex()
            .w_full()
            .min_w(px(0.0))
            .gap(px(8.0))
            .child(render_pyramid_header(title, hex, preset, mono_font))
            .child(inner),
    )
}

fn render_pyramid_header(
    label: &'static str,
    hex: String,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    h_flex()
        .w_full()
        .min_w(px(0.0))
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba_hsla(colors.on_surface))
                .truncate()
                .child(label),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(11.0))
                .font_family(mono_font.clone())
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(hex),
        )
}

/// Renders borderless `Accordion::bordered(false)`, semantic `Alert`s, and solid `Separator`s.
pub(super) fn render_accordion_and_alerts_section(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(render_borderless_accordion_card(
            preset,
            state.layout_accordion_open,
            mono_font,
            on_action,
        ))
        .child(render_alerts_and_separators_card(preset, mono_font))
}

fn render_borderless_accordion_card(
    preset: &DesignPreset,
    open_flags: [bool; 3],
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let caption_px = px(preset.style.typography.caption_px);
    let muted = rgba_hsla(colors.on_surface_muted);

    let accordion = Accordion::new("layout-borderless-accordion")
        .bordered(false)
        .multiple(true)
        .with_size(size)
        .item(|item| {
            item.icon(IconName::Frame)
                .title("Why Accordion::bordered(false)?")
                .open(open_flags[0])
                .child(div().text_size(caption_px).text_color(muted).child(
                    "Upstream Accordion defaults to bordered(true), which chains rounded + overflow_hidden (permanent FastRoundedClip). Passing .bordered(false) delegates framing to NorelSurface with zero clip overhead.",
                ))
        })
        .item(|item| {
            item.icon(IconName::GalleryVerticalEnd)
                .title("Translucent-Safe Structural Inset")
                .open(open_flags[1])
                .child(div().text_size(caption_px).text_color(muted).child(
                    "NorelInsetFrame separates scrollports from rounded corners via vertical inset padding instead of opaque corner masks, preserving Mica and Acrylic backdrops cleanly.",
                ))
        })
        .item(|item| {
            item.icon(IconName::PanelLeft)
                .title("720×520 Zero-Clipping Guarantee")
                .open(open_flags[2])
                .child(div().text_size(caption_px).text_color(muted).child(
                    "NorelSplitLayout observes container width and collapses horizontal splits below 680px while min_w(0) and flex_wrap keep all rows unclipped.",
                ))
        })
        .on_toggle_click(move |next_open, window, cx| {
            if let Some(idx) = find_toggled_accordion_index(&open_flags, next_open) {
                on_action(DemoAction::ToggleLayoutAccordion(idx), window, cx);
            }
        });

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(270.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(render_section_label("Borderless Accordion", preset))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(11.0))
                                .font_family(mono_font.clone())
                                .text_color(muted)
                                .child(".bordered(false)"),
                        ),
                )
                .child(accordion),
        )
}

fn render_alerts_and_separators_card(
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let muted = rgba_hsla(colors.on_surface_muted);

    let meta_strip = h_flex()
        .w_full()
        .min_w(px(0.0))
        .h(px(22.0))
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(11.0))
                .font_family(mono_font.clone())
                .text_color(muted)
                .child("Separator::vertical()"),
        )
        .child(Separator::vertical())
        .child(
            div()
                .text_size(px(11.0))
                .font_family(mono_font.clone())
                .text_color(muted)
                .truncate()
                .child("Solid rules only · zero vector cache"),
        );

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(270.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(render_section_label(
                    "Semantic Alerts & Solid Separators",
                    preset,
                ))
                .child(
                    Alert::info(
                        "layout-alert-info",
                        "Surface alpha ladders apply only when effective backdrop is translucent.",
                    )
                    .title("Backdrop Hygiene")
                    .with_size(size),
                )
                .child(
                    Alert::success(
                        "layout-alert-success",
                        "All 4 presets pass WCAG AAA body and AA muted contrast checks.",
                    )
                    .title("Contrast Verified")
                    .with_size(size),
                )
                .child(
                    Alert::warning(
                        "layout-alert-warning",
                        "Narrow viewports (< 680px) collapse horizontal splits automatically.",
                    )
                    .title("Responsive Breakpoint")
                    .with_size(size),
                )
                .child(Separator::horizontal())
                .child(meta_strip),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accordion_toggle_detector_identifies_changed_index_and_ignores_body_clicks() {
        let current = [true, false, false];
        assert_eq!(find_toggled_accordion_index(&current, &[0, 1]), Some(1));
        assert_eq!(find_toggled_accordion_index(&current, &[]), Some(0));
        assert_eq!(find_toggled_accordion_index(&current, &[0, 2]), Some(2));
        // Clicking inside an already-open panel preserves `open_indices == current`.
        assert_eq!(find_toggled_accordion_index(&current, &[0]), None);
    }
}
