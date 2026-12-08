//! Showcase cards for `NorelBadge`, interactive `NorelChip`, `NorelAvatar`, and `NorelListRow`
//! on the `Components / Lists & Data Views` page.

use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{
    AvatarSize, AvatarStatus, NorelAvatar, NorelBadge, NorelBadgeVariant, NorelButton, NorelChip,
    NorelDivider, NorelListRow, NorelSurface,
};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{render_section_label, rgba_hsla};

const FILTER_CHIPS: [(&str, IconName); 4] = [
    ("Core Primitives", IconName::Frame),
    ("Form Controls", IconName::Settings2),
    ("Data Display", IconName::LayoutDashboard),
    ("Feedback", IconName::Bell),
];

const DEMO_ROWS: [(&str, &str, &str, NorelBadgeVariant, AvatarStatus); 4] = [
    (
        "Lin Wei",
        "Design Systems · Color & Contrast Calibration",
        "Lead",
        NorelBadgeVariant::Primary,
        AvatarStatus::Online,
    ),
    (
        "Marcus Klein",
        "Hardware Language · Anodized Chassis & Detent",
        "Active",
        NorelBadgeVariant::Success,
        AvatarStatus::Online,
    ),
    (
        "Sora Takahashi",
        "Typography · Editorial Serif & Swiss Grid",
        "Review",
        NorelBadgeVariant::Warning,
        AvatarStatus::Away,
    ),
    (
        "Elena Vance",
        "Motion Physics · Interruptible Spring Curves",
        "Busy",
        NorelBadgeVariant::Neutral,
        AvatarStatus::Busy,
    ),
];

/// Renders `NorelBadge` (6 variants + dot + icon) and interactive `NorelChip` (filter + removable tags).
pub(super) fn render_badges_and_chips_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "NorelBadge & Interactive NorelChip",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .gap(px(12.0))
                        .child(render_badges_rows(preset))
                        .child(NorelDivider::horizontal())
                        .child(render_chips_rows(preset, state, on_action)),
                ),
        )
}

fn render_badges_rows(preset: &DesignPreset) -> Div {
    let colors = &preset.style.colors;
    let mut variants_row = h_flex().w_full().flex_wrap().items_center().gap(px(8.0));
    for variant in NorelBadgeVariant::ALL {
        variants_row = variants_row.child(NorelBadge::new(variant.label()).variant(variant));
    }

    let decorated_row = h_flex()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(NorelBadge::new("Online").success().dot(true))
        .child(NorelBadge::new("Queued").warning().dot(true))
        .child(NorelBadge::new("Degraded").danger().dot(true))
        .child(NorelBadge::new("Signal").primary().small().dot(true))
        .child(
            NorelBadge::new("Verified")
                .success()
                .icon(IconName::CircleCheck),
        )
        .child(
            NorelBadge::new("Release 2.0")
                .primary()
                .icon(IconName::Star),
        )
        .child(NorelBadge::new("Audit").outline().icon(IconName::Info));

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(colors.on_surface))
                .child("NorelBadge (6 Semantic Variants, Status Dots & Icons)"),
        )
        .child(variants_row)
        .child(decorated_row)
}

fn render_chips_rows(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let mut filter_row = h_flex().w_full().flex_wrap().items_center().gap(px(8.0));
    for (idx, (label, icon)) in FILTER_CHIPS.into_iter().enumerate() {
        let selected = state.lists_chip_selected.get(idx).copied().unwrap_or(false);
        let handler = on_action.clone();
        filter_row = filter_row.child(
            NorelChip::new(("lists-filter-chip", idx), label)
                .icon(icon)
                .selected(selected)
                .on_click(move |_, window, cx| {
                    handler(DemoAction::ToggleListsChipSelected(idx), window, cx)
                }),
        );
    }

    let reset_handler = on_action.clone();
    let mut tags_row = h_flex().w_full().flex_wrap().items_center().gap(px(8.0));
    if state.lists_chip_tags.is_empty() {
        tags_row = tags_row.child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child("All removable tags cleared — click Reset to restore."),
        );
    } else {
        for (idx, tag) in state.lists_chip_tags.iter().enumerate() {
            let tag_remove: SharedString = tag.clone();
            let handler = on_action.clone();
            tags_row = tags_row.child(
                NorelChip::new(("lists-tag-chip", idx), tag.clone())
                    .variant(NorelBadgeVariant::Primary)
                    .on_remove(move |_, window, cx| {
                        handler(
                            DemoAction::RemoveListsChipTag(tag_remove.clone()),
                            window,
                            cx,
                        )
                    }),
            );
        }
    }
    tags_row = tags_row.child(
        NorelButton::new("lists-chip-reset-btn")
            .outline()
            .xsmall()
            .icon(IconName::RefreshCw)
            .label("Reset")
            .on_click(move |_, window, cx| {
                reset_handler(DemoAction::ResetListsChipTags, window, cx)
            }),
    );

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(colors.on_surface))
                .child("NorelChip (Multi-Select Filters & Removable Tags)"),
        )
        .child(filter_row)
        .child(tags_row)
}

/// Renders `NorelAvatar` (4 sizes, initials, 4 statuses, 6-style geometry) and interactive
/// `NorelListRow` items side by side.
pub(super) fn render_avatars_and_list_rows_card(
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
        .child(render_avatar_showcase_card(preset, mono_font))
        .child(render_list_rows_showcase_card(preset, state, on_action))
}

fn render_avatar_showcase_card(preset: &DesignPreset, mono_font: &SharedString) -> NorelSurface {
    let colors = &preset.style.colors;
    let size_samples = [
        (AvatarSize::XSmall, "Lin Wei"),
        (AvatarSize::Small, "Ada Lovelace"),
        (AvatarSize::Medium, "林清"),
        (AvatarSize::Large, "Dieter Rams"),
    ];

    let mut sizes_row = h_flex().w_full().flex_wrap().items_end().gap(px(12.0));
    for (sz, name) in size_samples {
        sizes_row = sizes_row.child(
            v_flex()
                .items_center()
                .gap(px(4.0))
                .child(NorelAvatar::new(name).size(sz))
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!("{} {:.0}px", sz.label(), sz.pixels())),
                ),
        );
    }

    let mut status_row = h_flex().w_full().flex_wrap().items_center().gap(px(12.0));
    for (status, name) in [
        (AvatarStatus::Online, "Lin Wei"),
        (AvatarStatus::Busy, "Elena Vance"),
        (AvatarStatus::Away, "Sora Takahashi"),
        (AvatarStatus::Offline, "Max Bill"),
    ] {
        status_row = status_row.child(
            v_flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    NorelAvatar::new(name)
                        .size(AvatarSize::Medium)
                        .status(status),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(status.label()),
                ),
        );
    }

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(250.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(12.0))
                .child(render_section_label(
                    "NorelAvatar (Sizes, Initials & Status)",
                    preset,
                ))
                .child(sizes_row)
                .child(NorelDivider::horizontal())
                .child(status_row)
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!(
                            "Shape follows active {} geometry (circle, rounded square, chamfer, or 0px ink frame).",
                            preset.style.card_style.label()
                        )),
                ),
        )
}

fn render_list_rows_showcase_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let mut rows = v_flex().w_full().min_w(px(0.0)).gap(px(6.0));
    for (idx, (name, subtitle, badge_label, badge_variant, status)) in
        DEMO_ROWS.into_iter().enumerate()
    {
        let selected = state.lists_selected_row == idx;
        let handler = on_action.clone();
        rows = rows.child(
            NorelListRow::new(("lists-demo-row", idx), name)
                .subtitle(subtitle)
                .leading(
                    NorelAvatar::new(name)
                        .size(AvatarSize::Small)
                        .status(status),
                )
                .trailing(NorelBadge::new(badge_label).variant(badge_variant).small())
                .selected(selected)
                .on_click(move |_, window, cx| {
                    handler(DemoAction::SelectListsDemoRow(idx), window, cx)
                }),
        );
    }

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(260.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(render_section_label(
                    "NorelListRow (Interactive Selection)",
                    preset,
                ))
                .child(rows),
        )
}
