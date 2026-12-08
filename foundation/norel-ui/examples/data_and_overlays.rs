#![forbid(unsafe_code)]

use norel_ui::gpui_kit::component::{Icon, IconName as Ic, h_flex, v_flex};
use norel_ui::gpui_kit::{
    Anchor, AnyElement, App, AppContext as _, Context, Div, Entity, FontWeight as Fw,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use norel_ui::norel_design::pane::ToastLevel;
use norel_ui::norel_design::preset::{DesignConfig, DesignPreset, PresetId};
use norel_ui::norel_design::spec::{SurfaceLevel, ThemeMode};
use norel_ui::upstream::{
    AreaChart, BarChart, Column, DataTable, IndexPath, ListItem, Placement, ScrollableElement as _,
    SearchableVec, SelectState, TableDelegate, TableState, Tree, TreeEntry, TreeItem, TreeState,
};
use norel_ui::{
    NorelApp, NorelBadge, NorelBadgeVariant as Bv, NorelButton as Btn, NorelChartCard,
    NorelChartLegendItem as Leg, NorelDialog, NorelDropdownMenu, NorelMenuItem as Mi, NorelPopover,
    NorelRoot, NorelSegmentItem as Seg, NorelSegmentedControl, NorelSelect, NorelSheet,
    NorelStatusBar, NorelSurface, NorelTableFrame, NorelTitlebar, NorelTooltip, NorelTreeFrame,
    active_chart_palette, active_design_preset, active_surface_bg, apply_design_preset,
    detect_runtime_capabilities, norel_dialog_footer, rgba_to_hsla,
};

const ROWS: [[&str; 4]; 4] = [
    ["edge-router", "us-east", "4.1 ms", "Healthy"],
    ["theme-sync", "eu-west", "2.3 ms", "Healthy"],
    ["layout-gpu", "ap-east", "5.8 ms", "Nominal"],
    ["plot-cache", "us-east", "6.4 ms", "Warm"],
];
const TELEMETRY: [(&str, f64, f64); 6] = [
    ("09:00", 2.1, 4.8),
    ("10:00", 2.4, 5.3),
    ("11:00", 1.9, 4.1),
    ("12:00", 2.8, 6.2),
    ("13:00", 2.3, 5.0),
    ("14:00", 2.0, 4.4),
];
const CONTRAST_BARS: [(&str, f64, usize); 8] = [
    ("Prec", 11.2, 0),
    ("Tonal", 9.8, 1),
    ("Paper", 12.4, 2),
    ("Atmo", 10.6, 3),
    ("Tact", 11.9, 4),
    ("Swiss", 15.8, 5),
    ("Term", 16.9, 6),
    ("Ceram", 12.3, 7),
];

fn muted_text(text: impl Into<SharedString>, cx: &App) -> Div {
    let st = active_design_preset(cx).style;
    let c = rgba_to_hsla(st.colors.on_surface_muted);
    div()
        .text_size(px(st.typography.body_px))
        .text_color(c)
        .child(text.into())
}

fn split_row(left: impl IntoElement, right: impl IntoElement) -> Div {
    let r = h_flex().flex_wrap().items_stretch().w_full();
    r.gap(px(14.0)).child(left).child(right)
}

const fn mode_of(dark: bool) -> ThemeMode {
    if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

struct ServiceTableDelegate(Vec<Column>);

impl ServiceTableDelegate {
    fn new() -> Self {
        Self(vec![
            Column::new("name", "Service").width(px(120.0)),
            Column::new("region", "Region").width(px(84.0)),
            Column::new("p95", "p95").width(px(72.0)).text_right(),
            Column::new("status", "Status").width(px(84.0)),
        ])
    }
}

impl TableDelegate for ServiceTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.0.len()
    }
    fn rows_count(&self, _: &App) -> usize {
        ROWS.len()
    }
    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.0
            .get(col_ix)
            .cloned()
            .unwrap_or_else(|| Column::new("col", "Col"))
    }
    fn render_td(
        &mut self,
        r: usize,
        c: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let cell = ROWS
            .get(r)
            .and_then(|row| row.get(c))
            .copied()
            .unwrap_or("");
        let fg = rgba_to_hsla(active_design_preset(cx).style.colors.on_surface);
        div().w_full().text_color(fg).child(cell)
    }
}

fn build_workspace_tree(cx: &mut App) -> Entity<TreeState> {
    let node = |id, lbl| TreeItem::new(id, lbl);
    let design = node("design", "norel-design").expanded(true).children([
        node("pal", "spec/data_palette.rs"),
        node("bld", "preset/builder.rs"),
    ]);
    let ui = node("ui", "norel-ui").expanded(true).children([
        node("ov", "src/overlays.rs"),
        node("dv", "src/data_views.rs"),
        node("cc", "src/chart_card.rs"),
    ]);
    let root = node("foundation", "foundation")
        .expanded(true)
        .children([design, ui]);
    let apps = node("apps", "apps").child(node("studio", "norel-studio"));
    cx.new(|cx| TreeState::new(cx).items(vec![root, apps]))
}

fn open_demo_dialog(window: &mut Window, cx: &mut App) {
    let dlg = NorelDialog::new("Confirm Deployment")
        .subtitle("Eight-language modal dialog via NorelRoot")
        .width(px(430.0))
        .body(|_, cx| {
            let p = active_design_preset(cx);
            let msg = format!("Active: {} ({}).", p.display_name(), p.style.mode.label());
            muted_text(msg, cx)
        })
        .footer(|_, _| {
            let c = Btn::new("dlg-c").label("Cancel").outline();
            let c = c.on_click(|_, w, cx| NorelRoot::close_dialog(w, cx));
            let ok = Btn::new("dlg-ok").label("Confirm").primary();
            let ok = ok.on_click(|_, w, cx| {
                NorelRoot::close_dialog(w, cx);
                NorelRoot::push_toast(ToastLevel::Success, "Queued", "Confirmed.", w, cx);
            });
            norel_dialog_footer([c.into_any_element(), ok.into_any_element()])
        });
    dlg.open(window, cx);
}

fn open_demo_sheet(window: &mut Window, cx: &mut App) {
    let sheet = NorelSheet::new("Runtime Inspector")
        .placement(Placement::Right)
        .size(px(350.0))
        .body(|_, cx| {
            let p = active_design_preset(cx);
            let b = NorelBadge::new(p.display_name().to_owned()).primary();
            let card = NorelSurface::panel().p(px(12.0)).child(b);
            let note = muted_text("Swiss 2px leading edge + directional shadow.", cx);
            v_flex().gap(px(10.0)).child(note).child(card)
        })
        .footer(|_, _| {
            let close = Btn::new("sh-c").label("Close").primary();
            let close = close.on_click(|_, w, cx| NorelRoot::close_sheet(w, cx));
            norel_dialog_footer([close.into_any_element()])
        });
    sheet.open(window, cx);
}

struct DataAndOverlaysView {
    select_state: Entity<SelectState<SearchableVec<SharedString>>>,
    table_state: Entity<TableState<ServiceTableDelegate>>,
    tree_state: Entity<TreeState>,
    auto_refresh: bool,
    dark_mode: bool,
    status: SharedString,
}

impl DataAndOverlaysView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let vec = SearchableVec::new(vec![
            SharedString::from("All Regions"),
            SharedString::from("us-east-1"),
            SharedString::from("eu-west-1"),
            SharedString::from("ap-east-1"),
        ]);
        Self {
            select_state: cx.new(|cx| SelectState::new(vec, Some(IndexPath::new(0)), window, cx)),
            table_state: cx.new(|cx| TableState::new(ServiceTableDelegate::new(), window, cx)),
            tree_state: build_workspace_tree(cx),
            auto_refresh: true,
            dark_mode: active_design_preset(cx).style.mode.is_dark(),
            status: "Switch presets to morph overlays, pickers, tables, trees, and charts.".into(),
        }
    }

    fn apply_preset(&mut self, id: PresetId, window: &mut Window, cx: &mut Context<Self>) {
        let mode = mode_of(self.dark_mode);
        let mut cfg = DesignConfig::for_preset(id);
        cfg.mode = mode;
        let preset = DesignPreset::resolve(cfg, detect_runtime_capabilities(cx));
        apply_design_preset(preset, Some(window), cx);
        self.status = format!("Active preset: {} ({})", id.label(), mode.label()).into();
        cx.notify();
    }

    fn render_popover() -> NorelPopover {
        let trig = Btn::new("btn-pop").label("Popover").outline();
        let pop = NorelPopover::new("demo-pop").anchor(Anchor::BottomLeft);
        pop.offset(px(6.0)).trigger(trig).content(|_, _, cx| {
            let hdr = div().font_weight(Fw::SEMIBOLD).child("NorelPopover");
            let msg = muted_text("Zero paint_path floating surface.", cx);
            let box_el = v_flex().gap(px(4.0)).w(px(210.0)).p(px(12.0));
            box_el.child(hdr).child(msg)
        })
    }

    fn render_menu(&self, cx: &mut Context<Self>) -> NorelDropdownMenu {
        let (wc, wr) = (cx.entity().downgrade(), cx.entity().downgrade());
        let trig = Btn::new("btn-menu").label("Actions").outline();
        let trig = trig.trailing_icon(Ic::ChevronDown);
        let refresh = Mi::action("Auto-Refresh")
            .shortcut("Ctrl+R")
            .checked(self.auto_refresh);
        let refresh = refresh.on_click(move |_, cx| {
            let _ = wc.update(cx, |v, cx| {
                v.auto_refresh = !v.auto_refresh;
                cx.notify();
            });
        });
        let toast = Mi::action("Push Toast").icon(Ic::Bell).shortcut("Ctrl+T");
        let toast = toast.on_click(|w, cx| {
            NorelRoot::push_toast(ToastLevel::Info, "Menu", "Auto-dismissed.", w, cx);
        });
        let reset = Mi::action("Reset Filters")
            .danger(true)
            .on_click(move |_, cx| {
                let _ = wr.update(cx, |v, cx| {
                    v.status = "Filters reset.".into();
                    cx.notify();
                });
            });
        let items = [
            Mi::section("Telemetry"),
            refresh,
            toast,
            Mi::separator(),
            reset,
        ];
        let menu = NorelDropdownMenu::new("demo-menu").anchor(Anchor::BottomLeft);
        menu.trigger(trig).items(items)
    }

    fn render_controls_strip(&self, cx: &mut Context<Self>) -> NorelSurface {
        let preset = active_design_preset(cx);
        let segs = PresetId::ALL
            .into_iter()
            .map(|p| Seg::new(p.label(), p.label()))
            .collect();
        let (ws, wm) = (cx.entity().downgrade(), cx.entity().downgrade());
        let sw = NorelSegmentedControl::new("do-presets", segs, preset.id.label()).small();
        let sw = sw.full_width(false).on_change(move |val, w, cx| {
            if let Some(p) = PresetId::ALL
                .into_iter()
                .find(|p| p.label() == val.as_ref())
            {
                let _ = ws.update(cx, |v, cx| v.apply_preset(p, w, cx));
            }
        });
        let lbl = if self.dark_mode {
            "Light Mode"
        } else {
            "Dark Mode"
        };
        let mode_btn = Btn::new("do-mode").label(lbl).small().secondary();
        let mode_btn = mode_btn.on_click(move |_, w, cx| {
            let _ = wm.update(cx, |v, cx| {
                v.dark_mode = !v.dark_mode;
                v.apply_preset(active_design_preset(cx).id, w, cx);
            });
        });
        let dlg = Btn::new("btn-dlg").label("Dialog").primary();
        let dlg = dlg.on_click(|_, w, cx| open_demo_dialog(w, cx));
        let sh = Btn::new("btn-sh").label("Sheet").secondary();
        let sh = sh.on_click(|_, w, cx| open_demo_sheet(w, cx));
        let tip = div()
            .id("demo-tip")
            .tooltip(|w, cx| NorelTooltip::new("Eight-language NorelTooltip").build(w, cx))
            .child(Btn::new("btn-tip").label("Hover Tooltip").ghost());
        let sel = NorelSelect::new(&self.select_state)
            .placeholder("Region")
            .w(px(156.0));
        let top = h_flex().flex_wrap().items_center().justify_between();
        let bar = h_flex().flex_wrap().items_center().gap(px(8.0));
        let bar = bar.child(dlg).child(sh).child(Self::render_popover());
        let bar = bar.child(self.render_menu(cx)).child(tip).child(sel);
        let panel = NorelSurface::panel().flex().flex_col();
        panel
            .gap(px(10.0))
            .p(px(14.0))
            .child(top.gap(px(8.0)).child(sw).child(mode_btn))
            .child(bar)
    }

    fn render_data_row(&self) -> Div {
        let dt = DataTable::new(&self.table_state)
            .bordered(false)
            .stripe(true);
        let bar = NorelStatusBar::new()
            .leading(self.status.clone())
            .trailing("0 FastRoundedClip");
        let table = NorelTableFrame::from_data_table(dt).title("Live Services");
        let table = table.count_badge("4").body_height(px(192.0)).footer(bar);
        let tree_el = Tree::new(&self.tree_state, |ix, e: &TreeEntry, selected, _, cx| {
            let ic = if e.is_folder() { Ic::Folder } else { Ic::File };
            let fg = rgba_to_hsla(active_design_preset(cx).style.colors.on_surface);
            let lbl = div().text_color(fg).child(e.item().label.clone());
            let row = h_flex()
                .items_center()
                .gap(px(6.0))
                .child(Icon::new(ic).size(px(14.0)));
            let indent = px((e.depth() as f32) * 14.0);
            ListItem::new(ix)
                .selected(selected)
                .pl(indent)
                .child(row.child(lbl))
        });
        let tree = NorelTreeFrame::new(tree_el)
            .title("Workspace Tree")
            .count_badge("8 nodes");
        split_row(
            table.flex_1().min_w(px(300.0)),
            tree.body_height(px(192.0)).flex_1().min_w(px(280.0)),
        )
    }

    fn render_charts_row(&self, cx: &App) -> Div {
        let pal = active_chart_palette(cx);
        let area = AreaChart::new(TELEMETRY)
            .id("demo-area")
            .appear(false)
            .x(|p| p.0);
        let area = area
            .y(|p| p.2)
            .stroke(pal.series(1))
            .fill(pal.series_alpha(1, 0.20));
        let area = area
            .natural()
            .name("p95 ms")
            .y(|p| p.1)
            .stroke(pal.series(0));
        let area = area
            .fill(pal.series_alpha(0, 0.28))
            .natural()
            .name("p50 ms");
        let bars = BarChart::new(CONTRAST_BARS)
            .id("demo-bars")
            .appear(false)
            .band(|b| b.0);
        let bars = bars
            .value(|b| b.1)
            .fill(move |b, _, _, _| pal.series(b.2))
            .name("AAA Ratio");
        let card = |t, ch: AnyElement, m, d, dv, leg| {
            let c = NorelChartCard::new(t, ch)
                .metric(m)
                .delta(d, dv)
                .legend(leg);
            c.chart_height(px(172.0)).flex_1().min_w(px(300.0))
        };
        let l1 = vec![
            Leg::series(0, "p50").value("2.2 ms"),
            Leg::series(1, "p95").value("4.9 ms"),
        ];
        let l2 = vec![
            Leg::series(0, "Precision"),
            Leg::series(2, "Paper"),
            Leg::series(5, "Swiss"),
        ];
        let c1 = card(
            "Frame Telemetry",
            area.into_any_element(),
            "2.2 ms",
            "0.00% idle CPU",
            Bv::Success,
            l1,
        );
        let c2 = card(
            "Contrast Headroom",
            bars.into_any_element(),
            "11.9 : 1",
            "All >= 7.0 AAA",
            Bv::Primary,
            l2,
        );
        split_row(c1, c2)
    }
}

impl Render for DataAndOverlaysView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
        let fg = rgba_to_hsla(active_design_preset(cx).style.colors.on_surface);
        let stack = v_flex()
            .w_full()
            .gap(px(14.0))
            .child(self.render_controls_strip(cx));
        let stack = stack
            .child(self.render_data_row())
            .child(self.render_charts_row(cx));
        let body = div().id("do-scroll").flex_1().min_h(px(0.0));
        let body = body.overflow_y_scrollbar().p(px(16.0)).child(stack);
        let bar = NorelTitlebar::new("Norel Data & Overlays").subtitle("Slice 3 Superset Showcase");
        v_flex()
            .id("do-root")
            .size_full()
            .bg(bg)
            .text_color(fg)
            .child(bar)
            .child(body)
    }
}

fn main() {
    let app = NorelApp::new("Norel Data & Overlays").window_size(px(1220.0), px(820.0));
    app.run(DataAndOverlaysView::new);
}
