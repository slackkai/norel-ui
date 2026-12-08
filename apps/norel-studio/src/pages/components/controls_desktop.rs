//! Heavy-desktop `NorelCalendarFrame`, `NorelDatePicker`, `NorelTimeField`, `NorelColorPicker`,
//! and `NorelRating` showcase for `Components / Controls & Inputs`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{Div, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, RgbaColor, SurfaceLevel};
use norel_ui::{
    NorelBadge, NorelCalendarFrame, NorelColorPicker, NorelDatePicker, NorelField, NorelRating,
    NorelSurface, NorelTimeField,
};

use crate::pages::{DateTimeColorEntities, DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{render_section_label, rgba_hsla};

const MAX_DESKTOP_RATING: usize = 5;

/// Renders the `Date, Time & Color` card (plus live `NorelRating`) on `Controls & Inputs`.
pub(super) fn render_controls_desktop_section(
    preset: &DesignPreset,
    state: &StudioDemoState,
    desktop: &DateTimeColorEntities,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let featured = vec![
        rgba_hsla(RgbaColor::rgb(0x33, 0x66, 0xCC)),
        rgba_hsla(colors.primary),
        rgba_hsla(colors.success),
        rgba_hsla(colors.warning),
        rgba_hsla(colors.danger),
    ];

    let header = h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .child(render_section_label("Date, Time & Color", preset))
        .child(
            div()
                .font_family(mono_font.clone())
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child("Calendar · Pickers · Rating"),
        );

    let calendar_col = div().flex_shrink_0().max_w_full().min_w(px(0.0)).child(
        NorelCalendarFrame::new(&desktop.calendar)
            .title("Release window")
            .number_of_months(1),
    );

    let fields_col = render_pickers_and_rating_col(
        preset,
        state.controls_rating,
        desktop,
        featured,
        mono_font,
        on_action,
    );

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(header)
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .gap(px(16.0))
                        .w_full()
                        .min_w(px(0.0))
                        .child(calendar_col)
                        .child(fields_col),
                ),
        )
}

fn render_pickers_and_rating_col(
    preset: &DesignPreset,
    rating: usize,
    desktop: &DateTimeColorEntities,
    featured: Vec<gpui_kit::Hsla>,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;

    let date_field = NorelField::new(
        "Target date",
        NorelDatePicker::new(&desktop.date)
            .placeholder("Pick a date")
            .cleanable(true)
            .w_full(),
    )
    .helper("Enter or Space opens the popup; Delete clears.");

    let time_field = NorelField::new(
        "Cutoff time (24h)",
        NorelTimeField::new(&desktop.time).invalid(false).w_full(),
    )
    .helper("Arrow keys move across segments and adjust values.");

    let color_picker = NorelColorPicker::new(&desktop.color)
        .label("Accent color")
        .featured_colors(featured)
        .contrast_pill(true)
        .w_full();

    let rating_row = h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .justify_between()
        .items_end()
        .gap(px(10.0))
        .child(
            NorelRating::new("controls-desktop-rating")
                .label("Release readiness")
                .value(rating)
                .max(MAX_DESKTOP_RATING)
                .on_change(move |value, window, cx| {
                    on_action(DemoAction::SetDesktopRating(value), window, cx)
                }),
        )
        .child(
            h_flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(mono_font.clone())
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child("Score"),
                )
                .child(
                    NorelBadge::new(format!("{rating} / {MAX_DESKTOP_RATING}"))
                        .small()
                        .primary(),
                ),
        );

    v_flex()
        .flex_1()
        .min_w(px(236.0))
        .gap(px(12.0))
        .child(date_field)
        .child(time_field)
        .child(color_picker)
        .child(rating_row)
}
