#![forbid(unsafe_code)]

use norel_ui::gpui_kit::component::{h_flex, v_flex};
use norel_ui::gpui_kit::{
    App, AppContext as _, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString, Styled as _,
    Window, div, px,
};
use norel_ui::norel_design::color::RgbaColor;
use norel_ui::norel_design::preset::{DesignConfig, DesignPreset, PresetId};
use norel_ui::norel_design::spec::{SurfaceLevel, ThemeMode};
use norel_ui::upstream::{
    BasePanel, ColorPickerState, DatePickerState, DiffMode, DiffState, DockArea, DockLayout,
    DockPlacement, Panel, PanelEvent, ScrollableElement as _, TimeFieldState, panel_handle,
};
use norel_ui::{
    CyclePreset, CycleThemeMode, NorelApp, NorelBadge, NorelColorPicker, NorelDatePicker,
    NorelDiffFrame, NorelDockFrame, NorelDockHandle, NorelDockSkin, NorelField, NorelPagination,
    NorelRating, NorelSegmentItem, NorelSegmentedControl, NorelSurface, NorelSwitch,
    NorelTimeField, NorelTitlebar, active_design_preset, active_heading_font, active_surface_bg,
    apply_design_preset, detect_runtime_capabilities, norel_mono_font, rgba_to_hsla,
};

const DEMO_PATCH: &str = "\
--- a/foundation/norel-ui/src/lib.rs
+++ b/foundation/norel-ui/src/lib.rs
@@ -14,3 +14,6 @@
 pub mod chart_card;
-//! Complete 6-language Norel UI component library.
+pub mod color_picker;
+pub mod datetime;
+pub mod diff_view;
+pub mod dock_skin;
 pub mod divider;
";
const FILES: [&str; 5] = [
    "src/lib.rs",
    "src/dock_skin.rs",
    "src/diff_view.rs",
    "src/datetime.rs",
    "src/extras.rs",
];

fn caption(text: &'static str, cx: &App) -> Div {
    let st = active_design_preset(cx).style;
    let d = div().text_size(px(st.typography.caption_px));
    let d = d.font_weight(FontWeight::SEMIBOLD);
    d.text_color(rgba_to_hsla(st.colors.on_surface_muted))
        .child(text)
}

fn field(label: &'static str, control: impl IntoElement) -> NorelField {
    // Library field typography, matching `NorelColorPicker` / `NorelRating` captions.
    NorelField::new(label, control)
}

enum PanelKind {
    Explorer,
    Diff(Entity<DiffState>),
    Notes,
}

impl PanelKind {
    const fn meta(&self) -> (&'static str, &'static str) {
        match self {
            Self::Explorer => ("example-explorer", "Explorer"),
            Self::Diff(_) => ("example-diff", "Diff"),
            Self::Notes => ("example-notes", "Notes"),
        }
    }
}

struct ExamplePanel {
    kind: PanelKind,
    focus: FocusHandle,
}

impl EventEmitter<PanelEvent> for ExamplePanel {}
impl Focusable for ExamplePanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl BasePanel for ExamplePanel {
    fn panel_name(&self) -> &'static str {
        self.kind.meta().0
    }
}
impl Panel for ExamplePanel {
    fn tab_name(&self, _: &App) -> Option<SharedString> {
        Some(self.kind.meta().1.into())
    }
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.kind.meta().1
    }
    fn inner_padding(&self, _: &App) -> bool {
        false
    }
}

impl Render for ExamplePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (c, ty) = (&preset.style.colors, &preset.style.typography);
        let (fg, muted) = (rgba_to_hsla(c.on_surface), rgba_to_hsla(c.on_surface_muted));
        match &self.kind {
            PanelKind::Explorer => {
                let mono = norel_mono_font(cx);
                let rows = FILES.iter().map(|p| {
                    let r = div().font_family(mono.clone()).text_size(px(ty.mono_px));
                    r.text_color(fg).truncate().child(*p)
                });
                let col = v_flex().size_full().p(px(10.0)).gap(px(6.0));
                col.child(caption("FILES", cx)).children(rows)
            }
            PanelKind::Diff(diff) => {
                // Editor pane: the card fills the pane height instead of leaving a dead band.
                let frame = NorelDiffFrame::new(diff).title("src/lib.rs");
                let frame = frame.fill_height(true);
                v_flex().size_full().p(px(10.0)).child(frame)
            }
            PanelKind::Notes => {
                let h = div().font_family(active_heading_font(cx));
                let h = h.text_size(px(ty.subheading_px)).text_color(fg);
                let h = h.font_weight(FontWeight::SEMIBOLD);
                let h = h.child(format!("{} Workspace", preset.display_name()));
                let copy = div().text_size(px(ty.body_px)).text_color(muted);
                let msg = "Drag tabs, resize the left dock, and switch all 8 languages above.";
                let col = v_flex().size_full().p(px(12.0)).gap(px(8.0));
                col.child(h).child(copy.child(msg))
            }
        }
    }
}

struct DesktopWorkspaceView {
    focus: FocusHandle,
    dock_area: Entity<DockArea>,
    dock_handle: NorelDockHandle,
    date: Entity<DatePickerState>,
    time: Entity<TimeFieldState>,
    color: Entity<ColorPickerState>,
    rating: usize,
    page: usize,
    dark_mode: bool,
}

impl DesktopWorkspaceView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let diff = NorelDiffFrame::state_from_patch(DEMO_PATCH, DiffMode::Split, cx)
            .unwrap_or_else(|_| cx.new(|cx| DiffState::new(Vec::new(), cx)));
        let (dock_area, dock_handle) =
            NorelDockSkin::dock_area("desktop-workspace-dock", Some(1), None, window, cx);
        let left_p = cx.new(|cx| ExamplePanel {
            kind: PanelKind::Explorer,
            focus: cx.focus_handle(),
        });
        let diff_p = cx.new(|cx| ExamplePanel {
            kind: PanelKind::Diff(diff),
            focus: cx.focus_handle(),
        });
        let notes_p = cx.new(|cx| ExamplePanel {
            kind: PanelKind::Notes,
            focus: cx.focus_handle(),
        });
        dock_area.update(cx, |area, cx| {
            let left = DockLayout::tabs().panel_view(panel_handle(left_p), cx);
            area.set_dock(DockPlacement::Left, left, window, cx);
            area.set_dock_size(DockPlacement::Left, px(185.0), window, cx);
            let center = DockLayout::tabs().panel_view(panel_handle(diff_p), cx);
            let center = center.panel_view(panel_handle(notes_p), cx).active_index(0);
            area.set_center(center, window, cx);
        });
        let accent = rgba_to_hsla(RgbaColor::rgb(0x33, 0x66, 0xCC));
        Self {
            focus,
            dock_area,
            dock_handle,
            date: cx.new(|cx| DatePickerState::new(window, cx)),
            time: cx.new(|cx| TimeFieldState::new(window, cx)),
            color: cx.new(|cx| ColorPickerState::new(window, cx).default_value(accent)),
            rating: 4,
            page: 3,
            dark_mode: active_design_preset(cx).style.mode.is_dark(),
        }
    }

    fn apply_preset(&mut self, id: PresetId, window: &mut Window, cx: &mut Context<Self>) {
        let mut cfg = DesignConfig::for_preset(id);
        cfg.mode = if self.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let preset = DesignPreset::resolve(cfg, detect_runtime_capabilities(cx));
        apply_design_preset(preset, Some(window), cx);
        cx.notify();
    }

    fn render_header(&self, preset: &DesignPreset, cx: &mut Context<Self>) -> NorelSurface {
        let (c, ty) = (&preset.style.colors, &preset.style.typography);
        let segs = PresetId::ALL
            .into_iter()
            .map(|p| NorelSegmentItem::new(p.label(), p.label()));
        let (wp, wd) = (cx.entity().downgrade(), cx.entity().downgrade());
        let sw = NorelSegmentedControl::new("ws-presets", segs.collect(), preset.id.label());
        let sw = sw.small().on_change(move |val, w, cx| {
            let found = PresetId::ALL
                .into_iter()
                .find(|p| p.label() == val.as_ref());
            if let Some(id) = found {
                let _ = wp.update(cx, |v, cx| v.apply_preset(id, w, cx));
            }
        });
        let dark = NorelSwitch::new("ws-dark-mode")
            .checked(self.dark_mode)
            .label("Dark");
        let dark = dark.on_change(move |next, _, w, cx| {
            let _ = wd.update(cx, |v, cx| {
                v.dark_mode = next;
                v.apply_preset(active_design_preset(cx).id, w, cx);
            });
        });
        let title = div()
            .font_family(active_heading_font(cx))
            .text_size(px(ty.heading_px));
        let title = title.font_weight(FontWeight::BOLD);
        let title = title
            .text_color(rgba_to_hsla(c.on_surface))
            .child("Desktop Workspace");
        let row = h_flex().flex_wrap().items_center().justify_between();
        let row = row.gap(px(12.0)).child(title).child(sw).child(dark);
        NorelSurface::panel().card().p(px(14.0)).child(row)
    }

    fn render_side_column(&self, preset: &DesignPreset, cx: &mut Context<Self>) -> NorelSurface {
        let (wr, wp) = (cx.entity().downgrade(), cx.entity().downgrade());
        let rating = NorelRating::new("ws-rating")
            .label("Build quality")
            .value(self.rating);
        let rating = rating.on_change(move |n, _, cx| {
            let _ = wr.update(cx, |v, cx| {
                v.rating = n;
                cx.notify();
            });
        });
        let pages = NorelPagination::new("ws-pages")
            .current_page(self.page)
            .total_pages(12);
        let pages = pages.on_change(move |n, _, cx| {
            let _ = wp.update(cx, |v, cx| {
                v.page = n;
                cx.notify();
            });
        });
        let badge = NorelBadge::new(preset.display_name()).primary().small();
        let hdr = h_flex().items_center().justify_between();
        let hdr = hdr.child(caption("DESKTOP CONTROLS", cx)).child(badge);
        let date = NorelDatePicker::new(&self.date)
            .placeholder("Pick a date")
            .cleanable(true);
        let time = NorelTimeField::new(&self.time).invalid(false);
        let color = NorelColorPicker::new(&self.color)
            .label("Accent swatch")
            .contrast_pill(true);
        let card = NorelSurface::panel().card().w(px(320.0)).flex_none();
        let card = card.flex().flex_col().gap(px(14.0)).p(px(16.0));
        card.child(hdr)
            .child(field("Release date", date))
            .child(field("Deploy window", time))
            .child(color)
            .child(rating)
            .child(field("Results page", pages))
    }
}

impl Focusable for DesktopWorkspaceView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for DesktopWorkspaceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
        let fg = rgba_to_hsla(preset.style.colors.on_surface);
        let h = self.dock_handle.clone();
        let close_sw = NorelSwitch::new("ws-dock-close")
            .checked(h.close_buttons())
            .label("Close");
        let close_sw = close_sw.on_change(move |on, _, _, cx| h.set_close_buttons(on, cx));
        let frame = NorelDockFrame::new(&self.dock_area)
            .title("Workspace")
            .toolbar(close_sw);
        let dock = div()
            .flex_1()
            .min_w(px(480.0))
            .child(frame.body_height(px(440.0)));
        let ws = h_flex().flex_wrap().items_start().gap(px(14.0));
        let ws = ws.child(dock).child(self.render_side_column(&preset, cx));
        let body = v_flex().id("ws-scroll").flex_1().min_h(px(0.0));
        let body = body.overflow_y_scrollbar().p(px(16.0)).gap(px(14.0));
        let body = body.child(self.render_header(&preset, cx)).child(ws);
        let root = v_flex().id("ws-root").key_context("DesktopWorkspace");
        let root = root
            .track_focus(&self.focus)
            .size_full()
            .bg(bg)
            .text_color(fg);
        let bar = NorelTitlebar::new("Norel Desktop Workspace").subtitle("Heavy Desktop Kit");
        root.on_action(cx.listener(|v, _: &CyclePreset, w, cx| {
            v.apply_preset(active_design_preset(cx).id.cycle(), w, cx);
        }))
        .on_action(cx.listener(|v, _: &CycleThemeMode, w, cx| {
            v.dark_mode = !v.dark_mode;
            v.apply_preset(active_design_preset(cx).id, w, cx);
        }))
        .child(bar)
        .child(body)
    }
}

fn main() {
    NorelApp::new("Norel Desktop Workspace").run(DesktopWorkspaceView::new);
}
