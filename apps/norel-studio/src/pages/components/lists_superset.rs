//! Six-language superset showcase for `NorelCombobox`, `NorelTableFrame` (`DataTable`),
//! and `NorelTreeFrame` (`Tree`) on `Components / Lists & Data Views`.

use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    App, AppContext as _, Context, Div, Entity, FontWeight as Fw, Hsla, IntoElement,
    ParentElement as _, SharedString, Styled as _, Window, div, px,
};
use norel_design::DesignPreset;
use norel_ui::upstream::{
    Column, ColumnSort, ComboboxState, DataTable, IndexPath, ListItem, SearchableVec,
    TableDelegate, TableState, Tree, TreeEntry, TreeItem, TreeState,
};
use norel_ui::{
    NorelBadge, NorelBadgeVariant as BV, NorelCombobox, NorelStatusBar, NorelTableFrame,
    NorelTreeFrame, active_design_preset, norel_mono_font,
};

use crate::pages::ListsEntities;
use crate::theme_ext::{control_size, render_section_label, rgba_hsla};

const AUDIT_SEED: [(&str, &str, &str, f32, &str); 8] = [
    ("norel-design", "0.4.0", "Stable", 98.4, "2h ago"),
    ("norel-ui", "0.4.0", "Stable", 96.8, "3h ago"),
    ("norel-studio", "0.4.0", "Active", 94.2, "1h ago"),
    ("palette-hct", "1.2.1", "LTS", 99.1, "2d ago"),
    ("motion-springs", "0.9.3", "Stable", 97.5, "5h ago"),
    ("keymap-core", "1.1.0", "LTS", 95.6, "1d ago"),
    ("surface-tokens", "2.0.0", "Canary", 92.8, "40m ago"),
    ("layout-grid", "1.4.2", "Stable", 96.0, "6h ago"),
];

const AUDIT_COLS: [(&str, &str, f32, bool); 5] = [
    ("package", "Package", 120.0, false),
    ("version", "Version", 68.0, false),
    ("channel", "Channel", 76.0, false),
    ("coverage", "Coverage", 74.0, true),
    ("updated", "Updated", 68.0, true),
];

/// Sortable multi-column delegate backing the Studio `DataTable` inside [`NorelTableFrame`].
pub struct StudioDataTableDelegate {
    order: Vec<usize>,
    columns: Vec<Column>,
}

impl Default for StudioDataTableDelegate {
    fn default() -> Self {
        Self::new()
    }
}

impl StudioDataTableDelegate {
    /// Creates the default release package audit dataset with five sortable columns.
    #[must_use]
    pub fn new() -> Self {
        let columns = AUDIT_COLS
            .into_iter()
            .map(|(k, n, w, r)| {
                let c = Column::new(k, n).width(px(w)).sortable();
                if r { c.text_right() } else { c }
            })
            .collect();
        Self {
            order: (0..AUDIT_SEED.len()).collect(),
            columns,
        }
    }

    fn sort_rows(&mut self, col_ix: usize, sort: ColumnSort) {
        for (i, col) in self.columns.iter_mut().enumerate() {
            let next = if i == col_ix {
                sort
            } else {
                ColumnSort::Default
            };
            col.sort = Some(next);
        }
        if matches!(sort, ColumnSort::Default) {
            self.order.sort_unstable();
            return;
        }
        let asc = matches!(sort, ColumnSort::Ascending);
        self.order.sort_by(|&ia, &ib| {
            let (a, b) = (AUDIT_SEED[ia], AUDIT_SEED[ib]);
            let ord = match col_ix {
                1 => a.1.cmp(b.1),
                2 => a.2.cmp(b.2),
                3 => a.3.total_cmp(&b.3),
                4 => a.4.cmp(b.4),
                _ => a.0.cmp(b.0),
            };
            (if asc { ord } else { ord.reverse() }).then_with(|| ia.cmp(&ib))
        });
    }
}

fn td_text(sz: f32, fg: Hsla, txt: impl Into<SharedString>) -> Div {
    div().text_size(px(sz)).text_color(fg).child(txt.into())
}

impl TableDelegate for StudioDataTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }
    fn rows_count(&self, _: &App) -> usize {
        self.order.len()
    }
    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns.get(col_ix).cloned().unwrap_or_default()
    }
    fn perform_sort(
        &mut self,
        c: usize,
        s: ColumnSort,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        self.sort_rows(c, s);
        cx.notify();
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let Some(&idx) = self.order.get(row_ix) else {
            return div().into_any_element();
        };
        let (pkg, ver, chan, cov, upd) = AUDIT_SEED[idx];
        let p = active_design_preset(cx);
        let (c, t) = (&p.style.colors, &p.style.typography);
        let (fg, muted) = (rgba_hsla(c.on_surface), rgba_hsla(c.on_surface_muted));
        let (m_px, mono) = ((t.mono_px - 0.5).max(11.0), norel_mono_font(cx));
        match col_ix {
            0 => {
                let d = td_text(t.body_px, fg, pkg).w_full().min_w(px(0.0));
                d.font_weight(Fw::MEDIUM).truncate().into_any_element()
            }
            1 => td_text(m_px, muted, ver)
                .font_family(mono)
                .into_any_element(),
            2 => {
                let v = match chan {
                    "Stable" => BV::Success,
                    "Active" => BV::Primary,
                    "Canary" => BV::Warning,
                    _ => BV::Outline,
                };
                NorelBadge::new(chan).small().variant(v).into_any_element()
            }
            3 => {
                let d = td_text(m_px, fg, format!("{cov:.1}%")).w_full();
                d.text_right().font_family(mono).into_any_element()
            }
            _ => {
                let d = td_text(t.caption_px, muted, upd).w_full();
                d.text_right().into_any_element()
            }
        }
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        let (pkg, ver, chan, cov, upd) = AUDIT_SEED[*self.order.get(row_ix)?];
        Some(match col_ix {
            0 => pkg.into(),
            1 => ver.into(),
            2 => chan.into(),
            3 => format!("{cov:.1}%").into(),
            4 => upd.into(),
            _ => return None,
        })
    }
}

/// Lazily creates the Studio [`TableState`] for [`StudioDataTableDelegate`].
pub fn build_studio_data_table(
    w: &mut Window,
    cx: &mut App,
) -> Entity<TableState<StudioDataTableDelegate>> {
    cx.new(|cx| {
        let s = TableState::new(StudioDataTableDelegate::new(), w, cx);
        let s = s.col_movable(false).col_resizable(true);
        s.sortable(true).row_selectable(true)
    })
}

fn dir(id: &str, open: bool, kids: impl IntoIterator<Item = TreeItem>) -> TreeItem {
    TreeItem::new(id.to_string(), id.to_string())
        .expanded(open)
        .children(kids)
}
fn leaves(pfx: &str, raw: &str) -> Vec<TreeItem> {
    raw.split('|')
        .enumerate()
        .map(|(i, l)| TreeItem::new(format!("{pfx}-{i}"), l.to_string()))
        .collect()
}

/// Lazily creates the expandable workspace architecture [`TreeState`].
pub fn build_studio_arch_tree(cx: &mut App) -> Entity<TreeState> {
    let sp = leaves(
        "sp",
        "style.rs · 8-Axis Tokens|data_palette.rs · HCT Palette|scope.rs · Composable Scope",
    );
    let pr = leaves(
        "pr",
        "builder.rs · Custom Builder|contrast.rs · Contrast Audit",
    );
    let ui = leaves(
        "ui",
        "overlays.rs · Dialog, Sheet, Popover|menu.rs · Dropdown Menu|picker.rs · Select & Combobox|\
         data_views.rs · Table & Tree Frames|chart_card.rs · Chart Cards|app.rs · Desktop Launcher",
    );
    let st = leaves(
        "st",
        "studio_shell · 6-Topology Shell|foundations · Tokens & Mixer|\
         components · Controls & Data|patterns · Reference Workspaces",
    );
    let col = TreeItem::new("d-col", "color.rs · HCT & WCAG");
    let design = dir(
        "norel-design",
        true,
        [col, dir("spec", true, sp), dir("preset", false, pr)],
    );
    let items = vec![
        design,
        dir("norel-ui", true, ui),
        dir("norel-studio", false, st),
    ];
    cx.new(|cx| TreeState::new(cx).items(items))
}

/// Lazily creates the multi-select searchable tag [`ComboboxState`].
pub fn build_studio_tag_combobox(
    w: &mut Window,
    cx: &mut App,
) -> Entity<ComboboxState<SearchableVec<SharedString>>> {
    let raw = "Design Tokens|Overlays|Data Views|Charts|Typography|Motion|Accessibility|Keymaps";
    let tags: Vec<SharedString> = raw.split('|').map(|s| s.to_string().into()).collect();
    cx.new(|cx| {
        let sel = vec![IndexPath::new(0), IndexPath::new(2)];
        let s = ComboboxState::new(SearchableVec::new(tags), sel, w, cx);
        s.multiple(true).searchable(true)
    })
}

fn render_arch_tree_row(
    ix: usize,
    entry: &TreeEntry,
    sel: bool,
    mono: &SharedString,
    cx: &App,
) -> ListItem {
    let p = active_design_preset(cx);
    let c = &p.style.colors;
    let folder = entry.is_folder();
    let (fg, muted) = (rgba_hsla(c.on_surface), rgba_hsla(c.on_surface_muted));
    let pri = rgba_hsla(c.primary);
    use IconName as IN;
    let (chev_ic, ic, ic_fg, wt) = match (folder, entry.is_expanded()) {
        (true, true) => (Some(IN::ChevronDown), IN::FolderOpen, pri, Fw::MEDIUM),
        (true, false) => (Some(IN::ChevronRight), IN::Folder, pri, Fw::MEDIUM),
        _ => (None, IN::FileText, muted, Fw::NORMAL),
    };
    let chev = match chev_ic {
        Some(n) => Icon::new(n)
            .size(px(12.0))
            .text_color(muted)
            .into_any_element(),
        None => div().size(px(12.0)).flex_shrink_0().into_any_element(),
    };
    let text_fg = if sel || folder { fg } else { muted };
    let text = td_text(
        p.style.typography.caption_px + 0.5,
        text_fg,
        entry.item().label.clone(),
    );
    let text = text.flex_1().min_w(px(0.0));
    let text = text.font_weight(wt).font_family(mono.clone()).truncate();
    let mut row = h_flex().w_full().min_w(px(0.0));
    row = row.items_center().gap(px(6.0)).child(chev);
    row = row
        .child(Icon::new(ic).size(px(14.0)).text_color(ic_fg))
        .child(text);
    let indent = px(8.0 + (entry.depth() as f32) * 14.0);
    let item = ListItem::new(("studio-arch-tree-row", ix)).pl(indent);
    item.pr(px(8.0)).py(px(4.0)).child(row)
}

/// Renders the `NorelCombobox`, `NorelTableFrame` (`DataTable`), and `NorelTreeFrame` (`Tree`)
/// showcase section with narrow-viewport wrapping.
pub(super) fn render_superset_data_and_tree_section(
    preset: &DesignPreset,
    entities: &ListsEntities,
    mono_font: &SharedString,
) -> Div {
    let size = control_size(preset.style.density);
    let tree_mono = mono_font.clone();
    let combo = NorelCombobox::new(&entities.tag_combobox).with_size(size);
    let combo = combo.cleanable(true).highlight_matches(true);
    let combo = combo
        .placeholder("Select workspace tags...")
        .search_placeholder("Filter tags...");
    let hint_txt =
        "Multi-select picker, sortable table, and expandable tree in the active language.";
    let hint = td_text(
        preset.style.typography.caption_px,
        rgba_hsla(preset.style.colors.on_surface_muted),
        hint_txt,
    );
    let slot = div()
        .w(px(280.0))
        .max_w_full()
        .min_w(px(200.0))
        .child(combo);
    let mut tag_bar = h_flex().w_full().min_w(px(0.0));
    tag_bar = tag_bar.flex_wrap().items_center().gap(px(10.0));
    tag_bar = tag_bar.child(slot).child(hint.flex_1().min_w(px(180.0)));
    let dt = DataTable::new(&entities.data_table)
        .bordered(false)
        .stripe(true);
    let bar = NorelStatusBar::new()
        .leading("8 packages")
        .trailing("Click headers to sort");
    let table = NorelTableFrame::from_data_table(dt.with_size(size)).title("Release Package Audit");
    let table = table
        .subtitle("Sortable multi-column grid with live badges")
        .count_badge("8 packages");
    let table = table.body_height(px(240.0)).footer(bar);
    let table = table.flex_1().flex_basis(px(424.0)).max_w_full();
    let tree = Tree::new(&entities.arch_tree, move |ix, e, sel, _, cx| {
        render_arch_tree_row(ix, e, sel, &tree_mono, cx)
    });
    let tree_frame = NorelTreeFrame::new(tree).title("Workspace Architecture");
    let tree_frame = tree_frame
        .subtitle("Expandable crate and module tree")
        .count_badge("3 crates");
    let tree_frame = tree_frame.body_height(px(240.0)).flex_1();
    let tree_frame = tree_frame.flex_basis(px(260.0)).max_w_full();
    let split = div().flex().flex_wrap().w_full();
    let split = split.min_w(px(0.0)).gap(px(12.0));
    let split = split.child(table).child(tree_frame);
    let hdr = render_section_label("Combobox, Data Table & Architecture Tree", preset);
    let mut out = v_flex().w_full().min_w(px(0.0)).gap(px(10.0));
    out = out.child(hdr).child(tag_bar).child(split);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_data_table_delegate_sorts_deterministically() {
        let mut d = StudioDataTableDelegate::new();
        assert_eq!((d.order.len(), d.columns.len()), (8, 5));
        d.sort_rows(3, ColumnSort::Descending);
        assert!(
            d.order
                .windows(2)
                .all(|w| AUDIT_SEED[w[0]].3 >= AUDIT_SEED[w[1]].3)
        );
        assert_eq!(AUDIT_SEED[d.order[0]].0, "palette-hct");
        d.sort_rows(0, ColumnSort::Ascending);
        assert!(
            d.order
                .windows(2)
                .all(|w| AUDIT_SEED[w[0]].0 <= AUDIT_SEED[w[1]].0)
        );
        d.sort_rows(0, ColumnSort::Default);
        assert_eq!(d.order[0], 0);
    }
}
