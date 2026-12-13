//! Shared GPUI color conversion, density sizing, and 8-language typographic helpers for Studio.

use gpui_kit::component::{IconName, Size, h_flex, v_flex};
use gpui_kit::{
    App, Div, FontWeight, Hsla, IntoElement, ParentElement as _, Pixels, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, ViewElement, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{Density, DesignPreset, PresetId, RgbaColor, ShellLayoutKind, StyleSpec};
use norel_ui::norel_serif_font;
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

/// Cycles through all 8 built-in Norel [`PresetId`] variants in canonical display order.
#[must_use]
pub const fn next_preset(current: PresetId) -> PresetId {
    current.cycle()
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
        StudioPage::Foundations(FoundationsPage::StylesAndMaterials) => {
            IconName::GalleryVerticalEnd
        }
        StudioPage::Foundations(FoundationsPage::TypographyAndDensity) => IconName::ALargeSmall,
        StudioPage::Foundations(FoundationsPage::MotionAndFeedback) => IconName::Play,
        StudioPage::Components(ComponentsPage::ControlsAndInputs) => IconName::Settings2,
        StudioPage::Components(ComponentsPage::NavigationAndTabs) => IconName::Frame,
        StudioPage::Components(ComponentsPage::ListsAndData) => IconName::Menu,
        StudioPage::Components(ComponentsPage::OverlaysAndFeedback) => IconName::Bell,
        StudioPage::Components(ComponentsPage::LayoutPrimitives) => IconName::PanelLeft,
        StudioPage::Patterns(PatternsPage::MiniWorkbench) => IconName::LayoutDashboard,
        StudioPage::Patterns(PatternsPage::Settings) => IconName::Settings,
        StudioPage::Patterns(PatternsPage::Files) => IconName::FolderOpen,
        StudioPage::Patterns(PatternsPage::Chat) => IconName::Bot,
        StudioPage::Patterns(PatternsPage::Editor) => IconName::SquareTerminal,
        StudioPage::Patterns(PatternsPage::Graph) => IconName::Network,
        StudioPage::Patterns(PatternsPage::Markdown) => IconName::FileText,
        StudioPage::Patterns(PatternsPage::Workspace) => IconName::PanelRight,
        StudioPage::Patterns(PatternsPage::Knowledge) => IconName::BookOpen,
    }
}

/// Adaptive Studio page header morphing across all 8 presets' [`ShellLayoutKind`] worlds: editorial serif
/// rules on `Paper`, machined anodized header seams on `Tactile`, bold `2px` ink rules and
/// extra-bold geometric headings on `Swiss`, and crisp sans headers across `Precision`, `Tonal`,
/// and `Atmosphere`.
pub struct PageHeader {
    title: SharedString,
    subtitle: SharedString,
    heading_px: f32,
    body_px: f32,
    on_surface: RgbaColor,
    on_surface_muted: RgbaColor,
    outline: RgbaColor,
    outline_variant: RgbaColor,
    use_serif_headings: bool,
    shell_layout: ShellLayoutKind,
}

impl IntoElement for PageHeader {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_editorial =
            self.use_serif_headings || self.shell_layout == ShellLayoutKind::EditorialCanvas;
        let is_hardware = self.shell_layout == ShellLayoutKind::HardwareChassis;
        let is_swiss = self.shell_layout == ShellLayoutKind::SwissGrid;
        let serif_font = is_editorial.then(|| norel_serif_font(cx));
        let gap_px = match self.shell_layout {
            ShellLayoutKind::DockedGrid => 3.0,
            ShellLayoutKind::EditorialCanvas => 6.0,
            ShellLayoutKind::SwissGrid => 5.0,
            ShellLayoutKind::TonalBlocks
            | ShellLayoutKind::FloatingIsland
            | ShellLayoutKind::HardwareChassis => 4.0,
        };
        let title_weight = match self.shell_layout {
            ShellLayoutKind::FloatingIsland => FontWeight::MEDIUM,
            ShellLayoutKind::DockedGrid
            | ShellLayoutKind::TonalBlocks
            | ShellLayoutKind::EditorialCanvas => FontWeight::SEMIBOLD,
            ShellLayoutKind::HardwareChassis => FontWeight::BOLD,
            ShellLayoutKind::SwissGrid => FontWeight::EXTRA_BOLD,
        };

        v_flex()
            .gap(px(gap_px))
            .min_w(px(0.0))
            .when(is_editorial, |this| {
                this.pb(px(12.0))
                    .border_b_1()
                    .border_color(color_with_alpha(self.outline_variant, 0.78))
            })
            .when(is_hardware, |this| {
                this.pb(px(10.0))
                    .border_b_1()
                    .border_color(rgba_hsla(self.outline_variant))
            })
            .when(is_swiss, |this| {
                this.pb(px(10.0))
                    .border_b_2()
                    .border_color(rgba_hsla(self.outline))
            })
            .child(
                div()
                    .text_size(px(self.heading_px))
                    .font_weight(title_weight)
                    .when_some(serif_font, |this, font| this.font_family(font))
                    .text_color(rgba_hsla(self.on_surface))
                    .truncate()
                    .child(self.title),
            )
            .child(
                div()
                    .text_size(px(self.body_px))
                    .text_color(rgba_hsla(self.on_surface_muted))
                    .child(self.subtitle),
            )
    }
}

/// Renders a crisp, preset-adaptive page header with zero badge spam.
#[must_use]
pub fn render_page_header(title: &str, subtitle: &str, preset: &DesignPreset) -> PageHeader {
    let style = &preset.style;
    PageHeader {
        title: title.to_string().into(),
        subtitle: subtitle.to_string().into(),
        heading_px: style.typography.heading_px,
        body_px: style.typography.body_px,
        on_surface: style.colors.on_surface,
        on_surface_muted: style.colors.on_surface_muted,
        outline: style.colors.outline,
        outline_variant: style.colors.outline_variant,
        use_serif_headings: style.use_serif_headings,
        shell_layout: style.shell_layout,
    }
}

/// Adaptive section label morphing typographic accent and font family across all 8 design presets.
pub struct SectionLabel {
    label: SharedString,
    caption_px: f32,
    on_surface: RgbaColor,
    on_surface_muted: RgbaColor,
    outline: RgbaColor,
    primary: RgbaColor,
    use_serif_headings: bool,
    shell_layout: ShellLayoutKind,
    style: StyleRefinement,
}

impl IntoElement for SectionLabel {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

impl Styled for SectionLabel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SectionLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut el = match self.shell_layout {
            ShellLayoutKind::DockedGrid => div()
                .pl(px(6.0))
                .border_l_2()
                .border_color(color_with_alpha(self.primary, 0.72))
                .text_size(px(self.caption_px))
                .font_weight(FontWeight::BOLD)
                .text_color(rgba_hsla(self.on_surface_muted))
                .child(self.label),
            ShellLayoutKind::TonalBlocks => div()
                .text_size(px(self.caption_px + 0.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(self.primary))
                .child(self.label),
            ShellLayoutKind::EditorialCanvas => div()
                .when(self.use_serif_headings, |this| {
                    this.font_family(norel_serif_font(cx))
                })
                .text_size(px(self.caption_px + 1.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(self.on_surface))
                .child(self.label),
            ShellLayoutKind::FloatingIsland => div()
                .text_size(px(self.caption_px))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba_hsla(self.on_surface_muted))
                .child(self.label),
            ShellLayoutKind::HardwareChassis => h_flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .flex_shrink_0()
                        .w(px(5.0))
                        .h(px(5.0))
                        .rounded(px(999.0))
                        .bg(rgba_hsla(self.primary)),
                )
                .child(
                    div()
                        .text_size(px(self.caption_px))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgba_hsla(self.on_surface))
                        .child(self.label),
                ),
            ShellLayoutKind::SwissGrid => div()
                .pb(px(4.0))
                .border_b_2()
                .border_color(rgba_hsla(self.outline))
                .text_size(px(self.caption_px + 1.0))
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_color(rgba_hsla(self.on_surface))
                .child(self.label.to_uppercase()),
        };
        el.style().refine(&self.style);
        el
    }
}

/// Renders a preset-adaptive section header above a card or token group.
#[must_use]
pub fn render_section_label(label: &str, preset: &DesignPreset) -> SectionLabel {
    let style = &preset.style;
    SectionLabel {
        label: label.to_string().into(),
        caption_px: style.typography.caption_px,
        on_surface: style.colors.on_surface,
        on_surface_muted: style.colors.on_surface_muted,
        outline: style.colors.outline,
        primary: style.colors.primary,
        use_serif_headings: style.use_serif_headings,
        shell_layout: style.shell_layout,
        style: StyleRefinement::default(),
    }
}

/// Resolves the luminous 1px top specular rim highlight color for `Atmosphere` glass chrome.
#[must_use]
pub fn resolve_specular_rim(style: &StyleSpec) -> Hsla {
    let (rgb, alpha) = if style.specular_rim_alpha > 0.0 {
        (style.specular_rim_color, style.specular_rim_alpha)
    } else if style.mode.is_dark() {
        (RgbaColor::from_hex(0xE6_EE_FF), 0.18)
    } else {
        (RgbaColor::from_hex(0xFF_FF_FF), 0.78)
    };
    color_with_alpha(rgb, alpha)
}

/// Renders a zero-pointer-interception curved `1px` top specular rim overlay inside a `.relative()`
/// frosted glass container.
#[must_use]
pub fn specular_rim_overlay(inner_radius_px: f32, rim_color: Hsla) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(inner_radius_px.max(0.0)))
        .border_t_1()
        .border_color(rim_color)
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
