//! Shared GPUI color conversion, density sizing, and clean typographic helpers for Studio.

use gpui_kit::component::{IconName, Size, h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, Pixels, SharedString, Styled as _, div, px};
use norel_design::{Density, DesignPreset};
pub use norel_ui::{color_with_alpha, rgba_to_hsla as rgba_hsla};

use crate::cli::{ComponentsPage, FoundationsPage, PatternsPage, StudioPage};

/// Maps Norel [`Density`] to upstream `gpui-component` control [`Size`].
#[must_use]
pub const fn control_size(density: Density) -> Size {
    match density {
        Density::Compact => Size::Small,
        Density::Standard => Size::Medium,
        Density::Comfortable => Size::Large,
    }
}

/// Returns the active button corner radius from `preset`.
#[must_use]
pub fn button_radius(preset: &DesignPreset) -> Pixels {
    px(preset.style.radius.button)
}

/// Returns the WCAG 2.1 contrast grade string for a contrast ratio.
#[must_use]
pub fn wcag_grade(ratio: f64) -> &'static str {
    if ratio >= 7.0 {
        "AAA"
    } else if ratio >= 4.5 {
        "AA"
    } else if ratio >= 3.0 {
        "AA Large"
    } else {
        "Low"
    }
}

/// Returns the bundled Lucide icon for each [`StudioPage`].
#[must_use]
pub const fn page_icon(page: StudioPage) -> IconName {
    match page {
        StudioPage::Foundations(FoundationsPage::ColorsAndElevation) => IconName::Palette,
        StudioPage::Foundations(FoundationsPage::TypographyAndDensity) => IconName::ALargeSmall,
        StudioPage::Foundations(FoundationsPage::MotionAndFeedback) => IconName::Play,
        StudioPage::Components(ComponentsPage::ControlsAndInputs) => IconName::Settings2,
        StudioPage::Components(ComponentsPage::NavigationAndTabs) => IconName::Frame,
        StudioPage::Components(ComponentsPage::OverlaysAndFeedback) => IconName::Bell,
        StudioPage::Patterns(PatternsPage::MiniWorkbench) => IconName::LayoutDashboard,
        StudioPage::Patterns(PatternsPage::Settings) => IconName::Settings,
        StudioPage::Patterns(PatternsPage::Files) => IconName::FolderOpen,
        StudioPage::Patterns(PatternsPage::Chat) => IconName::Bot,
        StudioPage::Patterns(PatternsPage::Knowledge) => IconName::BookOpen,
    }
}

/// Renders a crisp, restrained page header with zero badge spam.
pub fn render_page_header(title: &str, subtitle: &str, preset: &DesignPreset) -> Div {
    let colors = &preset.style.colors;
    let typo = &preset.style.typography;
    v_flex()
        .gap(px(4.0))
        .min_w(px(0.0))
        .child(
            div()
                .text_size(px(typo.heading_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(colors.on_surface))
                .truncate()
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(typo.body_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(subtitle.to_string()),
        )
}

/// Renders a subtle section header above a card or token group.
pub fn render_section_label(label: &str, preset: &DesignPreset) -> Div {
    let colors = &preset.style.colors;
    div()
        .text_size(px(preset.style.typography.caption_px))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgba_hsla(colors.on_surface_muted))
        .child(label.to_string())
}

/// Renders a cleanly aligned key-value readout row.
pub fn render_kv_row(
    label: &str,
    value: impl Into<SharedString>,
    preset: &DesignPreset,
    mono: bool,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let typo = &preset.style.typography;
    let mut val_el = div()
        .text_size(px(if mono { typo.mono_px } else { typo.body_px }))
        .text_color(rgba_hsla(colors.on_surface))
        .truncate()
        .child(value.into());
    if mono {
        val_el = val_el.font_family(mono_font.clone());
    }

    h_flex()
        .w_full()
        .min_w(px(0.0))
        .justify_between()
        .items_center()
        .gap(px(12.0))
        .py(px(5.0))
        .border_b_1()
        .border_color(color_with_alpha(colors.outline_variant, 0.55))
        .child(
            div()
                .text_size(px(typo.body_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .flex_shrink_0()
                .child(label.to_string()),
        )
        .child(div().min_w(px(0.0)).overflow_hidden().child(val_el))
}
