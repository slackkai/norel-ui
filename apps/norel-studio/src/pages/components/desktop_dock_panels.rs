//! Dockable panel implementations and workspace seeding for the Studio `NorelDockSkin` showcase.

use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Div, Entity, EventEmitter, FocusHandle, Focusable,
    IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};
use norel_design::DesignPreset;
use norel_ui::upstream::{
    BasePanel, DiffState, DockArea, DockLayout, DockPlacement, Panel, PanelEvent, panel_handle,
};
use norel_ui::{
    NorelBadge, NorelBadgeVariant as BV, NorelDiffFrame, active_design_preset, norel_mono_font,
};

use crate::theme_ext::{color_with_alpha, rgba_hsla};

const EXPLORER_FILES: [(&str, IconName, bool); 4] = [
    ("src/theme/tokens.rs", IconName::FileText, true),
    ("src/workspace/layout.rs", IconName::FileText, false),
    ("src/app/shell.rs", IconName::FileText, false),
    ("norel.toml", IconName::Settings, false),
];

const OUTPUT_LOGS: [(&str, &str, BV); 3] = [
    ("OK", "tokens resolved across 6 channels", BV::Success),
    ("OK", "contrast gate 192/192 passed", BV::Success),
    ("INFO", "settled idle cpu 0.00%", BV::Primary),
];

/// Logical role of a panel mounted inside the Studio `NorelDockSkin` demo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockDemoKind {
    Explorer,
    Editor,
    Preview,
    Inspector,
    Output,
}

impl DockDemoKind {
    const fn meta(self) -> (&'static str, &'static str) {
        match self {
            Self::Explorer => ("studio-dock-explorer", "Explorer"),
            Self::Editor => ("studio-dock-editor", "Editor"),
            Self::Preview => ("studio-dock-preview", "Preview"),
            Self::Inspector => ("studio-dock-inspector", "Inspector"),
            Self::Output => ("studio-dock-output", "Output"),
        }
    }
}

/// Interactive dockable panel for the Studio `Layout Primitives` workspace showcase.
pub struct StudioDockPanel {
    kind: DockDemoKind,
    focus: FocusHandle,
    diff: Option<Entity<DiffState>>,
}

impl StudioDockPanel {
    fn new(kind: DockDemoKind, diff: Option<Entity<DiffState>>, cx: &mut Context<Self>) -> Self {
        Self {
            kind,
            focus: cx.focus_handle(),
            diff,
        }
    }
}

impl EventEmitter<PanelEvent> for StudioDockPanel {}

impl Focusable for StudioDockPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl BasePanel for StudioDockPanel {
    fn panel_name(&self) -> &'static str {
        self.kind.meta().0
    }
}

impl Panel for StudioDockPanel {
    fn tab_name(&self, _cx: &App) -> Option<SharedString> {
        Some(self.kind.meta().1.into())
    }

    fn title(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.kind.meta().1
    }

    fn inner_padding(&self, _cx: &App) -> bool {
        // Explorer paints its own edge-to-edge row highlights; every other panel takes the
        // skin's token inset so content aligns with its header label.
        !matches!(self.kind, DockDemoKind::Explorer)
    }
}

impl Render for StudioDockPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let mono = norel_mono_font(cx);
        match self.kind {
            DockDemoKind::Explorer => render_explorer_panel(&preset, &mono).into_any_element(),
            DockDemoKind::Editor => render_editor_panel(self.diff.as_ref(), &preset),
            DockDemoKind::Preview => render_preview_panel(&preset, &mono).into_any_element(),
            DockDemoKind::Inspector => render_inspector_panel(&preset, &mono).into_any_element(),
            DockDemoKind::Output => render_output_panel(&preset, &mono).into_any_element(),
        }
    }
}

fn mono_line(
    mono: &SharedString,
    size_px: f32,
    color: gpui_kit::Hsla,
    text: impl Into<SharedString>,
) -> Div {
    div()
        .min_w(px(0.0))
        .truncate()
        .font_family(mono.clone())
        .text_size(px(size_px))
        .text_color(color)
        .child(text.into())
}

fn render_explorer_panel(preset: &DesignPreset, mono: &SharedString) -> Div {
    let st = &preset.style;
    let colors = &st.colors;
    let sz = st.typography.caption_px;
    // Rows inset by `xs` with `md - xs` inner padding so every file icon lines up exactly with
    // the `Explorer` title-bar label (`spacing.md`) while the highlight keeps a soft gutter.
    let (gutter, row_px) = (st.spacing.xs, (st.spacing.md - st.spacing.xs).max(4.0));
    let mut list = v_flex()
        .size_full()
        .min_w(px(0.0))
        .p(px(gutter))
        .gap(px(st.spacing.xxs));
    for (path, icon, active) in EXPLORER_FILES {
        let fg = rgba_hsla(if active {
            colors.on_surface
        } else {
            colors.on_surface_muted
        });
        let mut row = h_flex()
            .w_full()
            .min_w(px(0.0))
            .items_center()
            .gap(px(st.spacing.xs + 2.0))
            .px(px(row_px))
            .py(px(st.spacing.xs))
            .rounded(px(st.radius.sm));
        if active {
            row = row.bg(color_with_alpha(colors.primary, 0.14));
        }
        list = list.child(
            row.child(Icon::new(icon).xsmall().text_color(fg))
                .child(mono_line(mono, sz, fg, path).flex_1()),
        );
    }
    list
}

fn render_editor_panel(diff: Option<&Entity<DiffState>>, preset: &DesignPreset) -> AnyElement {
    if let Some(state) = diff {
        // Fills the padded editor pane edge to edge (no dead band under short hunks).
        NorelDiffFrame::new(state)
            .title("Patch")
            .fill_height(true)
            .into_any_element()
    } else {
        v_flex()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .child(
                div()
                    .text_size(px(preset.style.typography.caption_px))
                    .text_color(rgba_hsla(preset.style.colors.on_surface_muted))
                    .child("No diff loaded"),
            )
            .into_any_element()
    }
}

fn render_preview_panel(preset: &DesignPreset, mono: &SharedString) -> Div {
    let st = &preset.style;
    let colors = &st.colors;
    let muted = rgba_hsla(colors.on_surface_muted);
    let metrics = format!(
        "radius.card={:.0}px  spacing.md={:.0}px",
        st.radius.card, st.spacing.md
    );
    v_flex()
        .size_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(st.typography.subheading_px))
                .text_color(rgba_hsla(colors.on_surface))
                .child(format!("Live Language: {}", preset.display_name())),
        )
        .child(
            div()
                .text_size(px(st.typography.caption_px))
                .text_color(muted)
                .child("Drag any tab onto an edge to split or rearrange panels across docks."),
        )
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap(px(6.0))
                .child(NorelBadge::new(st.card_style.label()).small().primary())
                .child(NorelBadge::new(st.button_style.label()).small().neutral())
                .child(NorelBadge::new(st.mode.label()).small().neutral()),
        )
        .child(mono_line(mono, st.typography.caption_px, muted, metrics))
}

fn render_inspector_panel(preset: &DesignPreset, mono: &SharedString) -> Div {
    let st = &preset.style;
    let colors = &st.colors;
    let sz = st.typography.caption_px;
    let (fg, muted) = (
        rgba_hsla(colors.on_surface),
        rgba_hsla(colors.on_surface_muted),
    );
    let rows: [(&str, SharedString); 4] = [
        ("Preset", preset.display_name().to_owned().into()),
        ("Mode", st.mode.label().into()),
        ("Density", st.density.label().into()),
        ("Card", st.card_style.label().into()),
    ];
    let mut col = v_flex().size_full().min_w(px(0.0)).gap(px(st.spacing.sm));
    for (key, value) in rows {
        col = col.child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .items_center()
                .justify_between()
                .gap(px(st.spacing.sm))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(sz))
                        .text_color(muted)
                        .child(key),
                )
                .child(mono_line(mono, sz, fg, value)),
        );
    }
    col
}

fn render_output_panel(preset: &DesignPreset, mono: &SharedString) -> Div {
    let st = &preset.style;
    let muted = rgba_hsla(st.colors.on_surface_muted);
    let sz = st.typography.caption_px;
    let mut col = v_flex().size_full().min_w(px(0.0)).gap(px(st.spacing.xs));
    for (tag, msg, variant) in OUTPUT_LOGS {
        col = col.child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .items_center()
                .gap(px(st.spacing.sm))
                .child(NorelBadge::new(tag).small().variant(variant))
                .child(mono_line(mono, sz, muted, msg).flex_1()),
        );
    }
    col
}

/// Seeds the Studio `DockArea` with Left Explorer, Center Editor + Preview tabs, Right Inspector,
/// and Bottom Output docks.
pub fn seed_studio_dock(
    area: &Entity<DockArea>,
    diff: &Entity<DiffState>,
    window: &mut Window,
    cx: &mut App,
) {
    let mk = |kind, d, cx: &mut App| cx.new(|cx| StudioDockPanel::new(kind, d, cx));
    let editor = mk(DockDemoKind::Editor, Some(diff.clone()), cx);
    let preview = mk(DockDemoKind::Preview, None, cx);
    let center = DockLayout::h_split().child(
        DockLayout::tabs()
            .panel_view(panel_handle(editor), cx)
            .panel_view(panel_handle(preview), cx),
        None,
    );
    // Side docks sized so `src/workspace/layout.rs`-class paths and `Card: Borderless Tonal`
    // rows breathe, while the `Unified` editor keeps ~55% of the frame for code.
    let docks = [
        (DockPlacement::Left, DockDemoKind::Explorer, 184.0),
        (DockPlacement::Right, DockDemoKind::Inspector, 204.0),
        (DockPlacement::Bottom, DockDemoKind::Output, 144.0),
    ]
    .map(|(placement, kind, size)| {
        let panel = mk(kind, None, cx);
        let layout = DockLayout::tabs().panel_view(panel_handle(panel), cx);
        (placement, layout, px(size))
    });

    area.update(cx, |dock, cx| {
        dock.set_center(center, window, cx);
        for (placement, layout, size) in docks {
            dock.set_dock(placement, layout, window, cx);
            dock.set_dock_size(placement, size, window, cx);
        }
    });
}
