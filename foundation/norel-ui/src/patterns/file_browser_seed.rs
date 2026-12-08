//! Deterministic workspace tree generator, snippets, and pure-logic tests for
//! [`super::FileBrowserPattern`].

use gpui_kit::SharedString;

use super::file_browser_catalog::{TIMESTAMPS, WORKSPACE_GROUPS};
use super::file_browser_data::{FileKind, FileNode};

impl FileNode {
    /// Convenience constructor for a caller-supplied folder node.
    #[must_use]
    pub fn folder(
        id: usize,
        parent: Option<usize>,
        name: impl Into<SharedString>,
        full_path: impl Into<SharedString>,
    ) -> Self {
        Self {
            id,
            parent,
            name: name.into(),
            full_path: full_path.into(),
            is_dir: true,
            kind: FileKind::Folder,
            size_bytes: 0,
            size_label: SharedString::from("—"),
            modified_order: 0,
            modified_label: SharedString::from("—"),
            line_count: 0,
            child_count: 0,
            snippet: SharedString::from("// Directory container"),
            children: Vec::new(),
        }
    }

    /// Convenience constructor for a caller-supplied file node.
    #[must_use]
    pub fn file(
        id: usize,
        parent: Option<usize>,
        name: impl Into<SharedString>,
        full_path: impl Into<SharedString>,
        size_bytes: u64,
        modified_label: impl Into<SharedString>,
        snippet: impl Into<SharedString>,
    ) -> Self {
        let name = name.into();
        let kind = FileKind::from_filename(name.as_ref());
        let snippet = snippet.into();
        let line_count = snippet.lines().count().max(1) as u32;
        Self {
            id,
            parent,
            name,
            full_path: full_path.into(),
            is_dir: false,
            kind,
            size_bytes,
            size_label: format_size(size_bytes),
            modified_order: id as u32,
            modified_label: modified_label.into(),
            line_count,
            child_count: 0,
            snippet,
            children: Vec::new(),
        }
    }
}

pub(super) fn normalize_custom_nodes(mut nodes: Vec<FileNode>) -> Vec<FileNode> {
    if nodes.is_empty() {
        nodes.push(FileNode::folder(0, None, "workspace", "workspace"));
    } else if !(nodes[0].is_dir && nodes[0].parent.is_none()) {
        let mut shifted = Vec::with_capacity(nodes.len() + 1);
        shifted.push(FileNode::folder(0, None, "workspace", "workspace"));
        for mut node in nodes {
            node.id = node.id.saturating_add(1);
            node.parent = Some(node.parent.map_or(0, |p| p.saturating_add(1)));
            for child in &mut node.children {
                *child = child.saturating_add(1);
            }
            shifted.push(node);
        }
        nodes = shifted;
    }
    let len = nodes.len();
    for (ix, node) in nodes.iter_mut().enumerate() {
        node.id = ix;
        node.children.retain(|&c| c < len && c != ix);
    }
    for ix in 0..len {
        if let Some(parent) = nodes[ix].parent
            && parent < len
            && parent != ix
            && !nodes[parent].children.contains(&ix)
        {
            nodes[parent].children.push(ix);
        }
    }
    for id in (0..len).rev() {
        if !nodes[id].is_dir {
            continue;
        }
        let kids = nodes[id].children.clone();
        nodes[id].child_count = kids.len();
        if nodes[id].size_bytes == 0 && !kids.is_empty() {
            let total: u64 = kids
                .iter()
                .map(|&cid| nodes[cid].size_bytes)
                .fold(0, u64::saturating_add);
            nodes[id].size_bytes = total;
            nodes[id].size_label = format_size(total);
        }
    }
    nodes
}

pub(super) fn build_workspace_nodes() -> Vec<FileNode> {
    let mut nodes = vec![make_dir_node(0, None, "workspace", "workspace")];
    for &(dir_path, files) in WORKSPACE_GROUPS {
        let dir_id = ensure_dir_chain(&mut nodes, dir_path);
        for &filename in files {
            let id = nodes.len();
            let full_path = if dir_path.is_empty() {
                SharedString::from(filename)
            } else {
                SharedString::from(format!("{dir_path}/{filename}"))
            };
            nodes.push(make_file_node(id, dir_id, filename, full_path));
            nodes[dir_id].children.push(id);
        }
    }
    nodes
}

fn ensure_dir_chain(nodes: &mut Vec<FileNode>, path: &str) -> usize {
    if path.is_empty() {
        return 0;
    }
    let (mut parent, mut accum) = (0, String::new());
    for segment in path.split('/') {
        if !accum.is_empty() {
            accum.push('/');
        }
        accum.push_str(segment);
        if let Some(&existing) = nodes[parent]
            .children
            .iter()
            .find(|&&cid| nodes[cid].name.as_ref() == segment)
        {
            parent = existing;
        } else {
            let id = nodes.len();
            nodes.push(make_dir_node(id, Some(parent), segment, &accum));
            nodes[parent].children.push(id);
            parent = id;
        }
    }
    parent
}

fn make_dir_node(id: usize, parent: Option<usize>, name: &str, full_path: &str) -> FileNode {
    FileNode {
        id,
        parent,
        name: SharedString::from(name.to_owned()),
        full_path: SharedString::from(full_path.to_owned()),
        is_dir: true,
        kind: FileKind::Folder,
        size_bytes: 0,
        size_label: SharedString::from("—"),
        modified_order: 0,
        modified_label: SharedString::from(TIMESTAMPS[15]),
        line_count: 0,
        child_count: 0,
        snippet: SharedString::from(
            "// Directory container — double-click or press Open Folder\n// to focus this subtree in the breadcrumb bar.",
        ),
        children: Vec::new(),
    }
}

fn make_file_node(
    id: usize,
    parent: usize,
    name: &'static str,
    full_path: SharedString,
) -> FileNode {
    let kind = FileKind::from_filename(name);
    let seed = name
        .bytes()
        .fold((id as u64).wrapping_mul(2_654_435_761), |a, b| {
            a.wrapping_mul(31).wrapping_add(u64::from(b))
        });
    let (base, span) = match kind {
        FileKind::Rust => (2_400, 28_000),
        FileKind::Markdown => (1_400, 14_000),
        FileKind::Toml => (680, 5_400),
        FileKind::Json => (920, 9_800),
        FileKind::Svg => (420, 2_600),
        FileKind::Shader => (1_800, 8_400),
        _ => (760, 4_200),
    };
    let size_bytes = base + (seed % span);
    let ts_ix = (seed as usize) % TIMESTAMPS.len();
    FileNode {
        id,
        parent: Some(parent),
        name: SharedString::from(name),
        full_path,
        is_dir: false,
        kind,
        size_bytes,
        size_label: format_size(size_bytes),
        modified_order: ts_ix as u32,
        modified_label: SharedString::from(TIMESTAMPS[ts_ix]),
        line_count: ((size_bytes / 38).max(12)) as u32,
        child_count: 0,
        snippet: SharedString::from(snippet_for(kind)),
        children: Vec::new(),
    }
}

pub(super) fn finalize_directory_aggregates(nodes: &mut [FileNode]) {
    for id in (0..nodes.len()).rev() {
        if !nodes[id].is_dir {
            continue;
        }
        let kids = nodes[id].children.clone();
        let (mut total_size, mut max_mod) = (0_u64, 0_u32);
        for cid in &kids {
            total_size = total_size.saturating_add(nodes[*cid].size_bytes);
            max_mod = max_mod.max(nodes[*cid].modified_order);
        }
        nodes[id].child_count = kids.len();
        nodes[id].size_bytes = total_size;
        nodes[id].size_label = format_size(total_size);
        nodes[id].modified_order = max_mod;
        nodes[id].modified_label =
            SharedString::from(TIMESTAMPS[(max_mod as usize).min(TIMESTAMPS.len() - 1)]);
    }
}

pub(super) fn format_size(bytes: u64) -> SharedString {
    if bytes < 1024 {
        SharedString::from(format!("{bytes} B"))
    } else if bytes < 1024 * 1024 {
        SharedString::from(format!("{:.1} KB", bytes as f64 / 1024.0))
    } else {
        SharedString::from(format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0)))
    }
}

const fn snippet_for(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Folder => {
            "// Workspace directory\n// Select any child file to inspect metadata and source preview."
        }
        FileKind::Rust => {
            "pub fn resolve_surface(level: SurfaceLevel, preset: &DesignPreset) -> Hsla {\n    let token = preset.style.colors.surfaces.at(level);\n    rgba_to_hsla(token)\n}\n\n#[cfg(test)]\nfn verifies_zero_alloc_lookup() {\n    assert!(preset.style.radius.card >= 0.0);\n}"
        }
        FileKind::Markdown => {
            "# Norel Architecture Contract\n\n- Structural Inset Framing keeps scroll surfaces crisp on all backends.\n- Narrow stages (< 680px) collapse auxiliary panels into Sheets or Tabs.\n- Zero hardcoded pixel widths on dynamic labels (`NorelStableSlot`)."
        }
        FileKind::Toml => {
            "[package]\nname = \"acme-workspace\"\nedition = \"2024\"\n\n[features]\ndefault = [\"telemetry\"]\ntelemetry = [\"metrics\", \"tracing\"]"
        }
        FileKind::Json => {
            "{\n  \"preset\": \"tonal\",\n  \"mode\": \"dark\",\n  \"seed\": \"indigo\",\n  \"density\": \"standard\",\n  \"narrow_breakpoint_px\": 680\n}"
        }
        FileKind::Svg => {
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\">\n  <rect x=\"3\" y=\"4\" width=\"18\" height=\"16\" rx=\"3\" fill=\"none\" stroke=\"currentColor\"/>\n  <path d=\"M3 9h18\" stroke=\"currentColor\"/>\n</svg>"
        }
        FileKind::Shader => {
            "@fragment\nfn fs_sdf_quad(in: QuadVarying) -> @location(0) vec4<f32> {\n    let dist = rounded_box_sdf(in.local_pos, in.half_size, in.radius);\n    let alpha = 1.0 - smoothstep(-0.5, 0.5, dist);\n    return vec4<f32>(in.color.rgb, in.color.a * alpha);\n}"
        }
        FileKind::Text => {
            "Acme Desktop Workspace\nModular cross-platform architecture and build notes\nLicensed under MIT OR Apache-2.0"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::file_browser_data::{
        FileBrowserModel, FileKind, FileNode, FileSortKey, SortDirection,
    };

    #[test]
    fn generates_about_200_deterministic_entries_and_supports_expand_collapse() {
        let mut model = FileBrowserModel::new();
        assert!(
            (180..=240).contains(&model.total_nodes()),
            "got {}",
            model.total_nodes()
        );
        let initial_visible = model.visible_count();
        assert!(initial_visible >= 20);
        assert!(
            model
                .selected_id()
                .is_some_and(|sel| model.visible_rows().iter().any(|r| r.node_id == sel))
        );

        let Some(src_id) = model.find_id_by_path("src") else {
            panic!("src dir missing");
        };
        model.toggle_folder(src_id);
        assert!(model.visible_count() > initial_visible);
        model.toggle_folder(src_id);
        assert_eq!(model.visible_count(), initial_visible);
    }

    #[test]
    fn breadcrumb_navigation_live_filter_and_multi_column_sorting_work() {
        let mut model = FileBrowserModel::new();
        let Some(pat_id) = model.find_id_by_path("foundation/norel-ui/src/patterns") else {
            panic!("patterns dir missing");
        };
        model.navigate_to(pat_id);
        let raw_crumbs = model.breadcrumbs();
        let crumbs: Vec<&str> = raw_crumbs.iter().map(|(_, s)| s.as_ref()).collect();
        assert_eq!(
            crumbs,
            vec!["workspace", "foundation", "norel-ui", "src", "patterns"]
        );
        assert_eq!(model.visible_count(), 12);

        model.navigate_to(0);
        model.set_filter(".wgsl");
        assert_eq!(model.visible_count(), 6);
        assert!(model.visible_rows().iter().all(|r| {
            model
                .node(r.node_id)
                .is_some_and(|n| n.kind == FileKind::Shader)
        }));

        model.toggle_sort(FileSortKey::Size);
        let asc: Vec<u64> = model
            .visible_rows()
            .iter()
            .filter_map(|r| model.node(r.node_id).map(|n| n.size_bytes))
            .collect();
        assert!(asc.windows(2).all(|w| w[0] <= w[1]));
        model.toggle_sort(FileSortKey::Size);
        let desc: Vec<u64> = model
            .visible_rows()
            .iter()
            .filter_map(|r| model.node(r.node_id).map(|n| n.size_bytes))
            .collect();
        assert!(desc.windows(2).all(|w| w[0] >= w[1]));

        model.toggle_sort(FileSortKey::Modified);
        let mods: Vec<u32> = model
            .visible_rows()
            .iter()
            .filter_map(|r| model.node(r.node_id).map(|n| n.modified_order))
            .collect();
        assert!(mods.windows(2).all(|w| w[0] <= w[1]));
        model.toggle_sort(FileSortKey::Name);
        assert_eq!(model.sort_direction(), SortDirection::Asc);
        model.toggle_sort(FileSortKey::Name);
        assert_eq!(model.sort_direction(), SortDirection::Desc);
        model.toggle_sort(FileSortKey::Kind);
        assert_eq!(
            (model.sort_key(), model.sort_direction()),
            (FileSortKey::Kind, SortDirection::Asc)
        );
    }

    #[test]
    fn from_nodes_supports_caller_supplied_trees_and_empty_inputs() {
        let custom = vec![
            FileNode::folder(0, None, "acme", "acme"),
            FileNode::folder(1, Some(0), "crates", "acme/crates"),
            FileNode::file(
                2,
                Some(1),
                "lib.rs",
                "acme/crates/lib.rs",
                2048,
                "2026-12-07 10:00",
                "pub fn version() -> &'static str { \"1.0\" }",
            ),
            FileNode::file(
                3,
                Some(0),
                "README.md",
                "acme/README.md",
                512,
                "2026-12-07 09:00",
                "# Acme",
            ),
        ];
        let mut model = FileBrowserModel::from_nodes(custom);
        assert_eq!(model.total_nodes(), 3);
        assert_eq!(model.visible_count(), 3);
        assert_eq!(model.node(1).map(|n| n.child_count), Some(1));
        assert_eq!(model.node(0).map(|n| n.size_bytes), Some(2560));

        model.set_filter("lib.rs");
        assert_eq!(model.visible_count(), 1);
        assert_eq!(
            model.selected_node().map(|n| n.name.as_ref()),
            Some("lib.rs")
        );

        let empty = FileBrowserModel::from_nodes(Vec::new());
        assert_eq!(empty.total_nodes(), 0);
        assert_eq!(empty.visible_count(), 0);
    }
}
