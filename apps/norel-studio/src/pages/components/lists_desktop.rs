//! Heavy-desktop `NorelDiffFrame`, `NorelPagination`, and `NorelAccordion` FAQ showcase for
//! `Components / Lists & Data Views`.

use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{Div, Entity, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::upstream::DiffState;
use norel_ui::{
    NorelAccordion, NorelAccordionItem, NorelDiffFrame, NorelDivider, NorelPagination, NorelSurface,
};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{render_section_label, rgba_hsla};

const TOTAL_DESKTOP_PAGES: usize = 12;

const FAQ_ITEMS: [(IconName, &str, &str); 3] = [
    (
        IconName::Frame,
        "How does NorelDiffFrame adapt across all eight design languages?",
        "The outer card reuses NorelSurface chrome with a concentric inset, mono file header, semantic change badges, and a gliding Split or Unified control.",
    ),
    (
        IconName::Menu,
        "How does NorelPagination keep keyboard navigation accessible?",
        "It wraps a semantic navigation landmark around native NorelButton cells so Tab, Enter, and Space work directly and the active page inherits every button language.",
    ),
    (
        IconName::Settings2,
        "Does NorelAccordion keep idle CPU at zero when settled?",
        "Yes. Section disclosure animates only during user toggles and settles cleanly with no background timers or polling.",
    ),
];

/// Renders pagination, diff viewer, and accordion FAQ sections on `Lists & Data Views`.
pub(super) fn render_lists_desktop_section(
    preset: &DesignPreset,
    state: &StudioDemoState,
    diff: &Entity<DiffState>,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(preset.style.spacing.lg))
        .child(render_pagination_card(
            preset,
            state.lists_desktop_page,
            mono_font,
            on_action.clone(),
        ))
        .child(NorelDivider::horizontal().label("Code Diff & Accordion"))
        .child(render_diff_section(preset, diff))
        .child(render_faq_section(preset, state.lists_faq_open, on_action))
}

fn render_pagination_card(
    preset: &DesignPreset,
    current_page: usize,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let h_full = on_action.clone();
    let h_compact = on_action;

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
                .child(render_section_label("NorelPagination", preset))
                .child(
                    div()
                        .font_family(mono_font.clone())
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!("Page {current_page} of {TOTAL_DESKTOP_PAGES}")),
                ),
        )
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .flex_wrap()
                        .justify_between()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            NorelPagination::new("lists-desktop-pagination")
                                .current_page(current_page)
                                .total_pages(TOTAL_DESKTOP_PAGES)
                                .visible_pages(5)
                                .aria_label("Audit dataset pages")
                                .on_change(move |page, window, cx| {
                                    h_full(DemoAction::SetDesktopPage(page), window, cx)
                                }),
                        )
                        .child(
                            NorelPagination::new("lists-desktop-pagination-compact")
                                .current_page(current_page)
                                .total_pages(TOTAL_DESKTOP_PAGES)
                                .compact(true)
                                .aria_label("Compact dataset pages")
                                .on_change(move |page, window, cx| {
                                    h_compact(DemoAction::SetDesktopPage(page), window, cx)
                                }),
                        ),
                ),
        )
}

fn render_diff_section(preset: &DesignPreset, diff: &Entity<DiffState>) -> Div {
    let colors = &preset.style.colors;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_section_label(
            "NorelDiffFrame (Split & Unified)",
            preset,
        ))
        .child(NorelDiffFrame::new(diff).body_height(px(300.0)))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(
                    "Switch between Split and Unified layouts live; the Layout workspace dock editor keeps its own Unified state so code reads at full line length in narrow panes.",
                ),
        )
}

fn render_faq_section(
    preset: &DesignPreset,
    open_flags: [bool; 3],
    on_action: DemoActionHandler,
) -> Div {
    let caption_px = px(preset.style.typography.caption_px);
    let muted = rgba_hsla(preset.style.colors.on_surface_muted);

    let mut accordion = NorelAccordion::new("lists-desktop-faq")
        .multiple(false)
        .on_toggle(move |open, window, cx| {
            let next = [open.contains(&0), open.contains(&1), open.contains(&2)];
            on_action(DemoAction::SetListsFaqOpen(next), window, cx);
        });

    for (ix, (icon, question, answer)) in FAQ_ITEMS.into_iter().enumerate() {
        accordion = accordion.item(
            NorelAccordionItem::new(question)
                .icon(icon)
                .open(open_flags[ix])
                .child(div().text_size(caption_px).text_color(muted).child(answer)),
        );
    }

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_section_label("NorelAccordion (FAQ)", preset))
        .child(accordion)
}
