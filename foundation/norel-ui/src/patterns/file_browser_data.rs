//! Pure-Rust workspace tree state, breadcrumb navigation, live filter, and multi-column
//! sorting for [`super::FileBrowserPattern`]. Zero per-row heap churn.

use std::cmp::Ordering;
use std::collections::HashSet;

use gpui_kit::SharedString;

#[cfg(any(feature = "demo-data", test))]
use super::file_browser_seed::{build_workspace_nodes, finalize_directory_aggregates};

/// Column sort key for [`super::FileBrowserPattern`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FileSortKey {
    #[default]
    Name,
    Kind,
    Size,
    Modified,
}

impl FileSortKey {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Kind => "Kind",
            Self::Size => "Size",
            Self::Modified => "Modified",
        }
    }
}

/// Sort direction for [`super::FileBrowserPattern`] columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

impl SortDirection {
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Asc => "↑",
            Self::Desc => "↓",
        }
    }
}

/// Semantic file classification used for badges, icons, sorting, and preview snippets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    Folder,
    Rust,
    Markdown,
    Toml,
    Json,
    Svg,
    Shader,
    Text,
}

impl FileKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Folder => "Folder",
            Self::Rust => "Rust",
            Self::Markdown => "Markdown",
            Self::Toml => "TOML",
            Self::Json => "JSON",
            Self::Svg => "SVG",
            Self::Shader => "WGSL",
            Self::Text => "Text",
        }
    }

    pub(super) fn from_filename(name: &str) -> Self {
        if name.ends_with(".rs") {
            Self::Rust
        } else if name.ends_with(".md") {
            Self::Markdown
        } else if name.ends_with(".toml") || name.ends_with(".lock") {
            Self::Toml
        } else if name.ends_with(".json") {
            Self::Json
        } else if name.ends_with(".svg") {
            Self::Svg
        } else if name.ends_with(".wgsl") {
            Self::Shader
        } else {
            Self::Text
        }
    }
}

/// Precomputed workspace tree entry with O(1) `SharedString` labels.
#[derive(Clone, Debug)]
pub struct FileNode {
    pub id: usize,
    pub parent: Option<usize>,
    pub name: SharedString,
    pub full_path: SharedString,
    pub is_dir: bool,
    pub kind: FileKind,
    pub size_bytes: u64,
    pub size_label: SharedString,
    pub modified_order: u32,
    pub modified_label: SharedString,
    pub line_count: u32,
    pub child_count: usize,
    pub snippet: SharedString,
    pub children: Vec<usize>,
}

/// Flattened visible row rendered inside `uniform_list`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleFileRow {
    pub node_id: usize,
    pub depth: usize,
    pub is_expanded: bool,
}

/// Pure-Rust workspace tree state supporting expand/collapse, breadcrumbs, filtering, and sorting.
#[derive(Clone, Debug)]
pub struct FileBrowserModel {
    nodes: Vec<FileNode>,
    current_root: usize,
    expanded: HashSet<usize>,
    filter_query: String,
    sort_key: FileSortKey,
    sort_dir: SortDirection,
    selected_id: Option<usize>,
    visible: Vec<VisibleFileRow>,
}

impl Default for FileBrowserModel {
    fn default() -> Self {
        Self::new()
    }
}

impl FileBrowserModel {
    /// Builds the sample tree with demo-data enabled, or an empty workspace otherwise.
    #[must_use]
    pub fn new() -> Self {
        #[cfg(not(any(feature = "demo-data", test)))]
        {
            Self::from_nodes(Vec::new())
        }
        #[cfg(any(feature = "demo-data", test))]
        {
            Self::sample()
        }
    }
    #[cfg(any(feature = "demo-data", test))]
    fn sample() -> Self {
        let mut nodes = build_workspace_nodes();
        finalize_directory_aggregates(&mut nodes);

        let mut expanded = HashSet::new();
        for node in &nodes {
            if node.is_dir
                && matches!(
                    node.full_path.as_ref(),
                    "workspace"
                        | "foundation"
                        | "foundation/norel-ui"
                        | "foundation/norel-ui/src"
                        | "foundation/norel-ui/src/patterns"
                        | "apps"
                        | "docs"
                )
            {
                expanded.insert(node.id);
            }
        }
        let initial_sel = nodes
            .iter()
            .find(|n| n.full_path.as_ref() == "foundation/norel-ui/src/patterns/settings.rs")
            .or_else(|| nodes.iter().find(|n| !n.is_dir))
            .map(|n| n.id);

        let mut model = Self {
            nodes,
            current_root: 0,
            expanded,
            filter_query: String::new(),
            sort_key: FileSortKey::Name,
            sort_dir: SortDirection::Asc,
            selected_id: initial_sel,
            visible: Vec::new(),
        };
        model.recompute_visible();
        model
    }

    /// Creates a caller-driven [`FileBrowserModel`] from custom [`FileNode`] entries.
    ///
    /// Sparse IDs are resolved into dense indices used by selection callbacks. If `nodes`
    /// is empty or lacks a root directory at index `0`, a synthetic `"workspace"` root is prepended.
    #[must_use]
    pub fn from_nodes(nodes: Vec<FileNode>) -> Self {
        let nodes = super::file_nodes::normalize_custom_nodes(nodes);
        let mut expanded = HashSet::new();
        expanded.insert(0);
        for node in &nodes {
            if node.is_dir && node.parent == Some(0) {
                expanded.insert(node.id);
            }
        }
        let selected_id = nodes
            .iter()
            .find(|n| !n.is_dir)
            .or_else(|| nodes.iter().find(|n| n.id != 0))
            .map(|n| n.id);

        let mut model = Self {
            nodes,
            current_root: 0,
            expanded,
            filter_query: String::new(),
            sort_key: FileSortKey::Name,
            sort_dir: SortDirection::Asc,
            selected_id,
            visible: Vec::new(),
        };
        model.recompute_visible();
        model
    }

    #[must_use]
    pub fn total_nodes(&self) -> usize {
        self.nodes.len().saturating_sub(1)
    }

    #[must_use]
    pub fn visible_rows(&self) -> &[VisibleFileRow] {
        &self.visible
    }

    #[must_use]
    pub fn visible_count(&self) -> usize {
        self.visible.len()
    }

    #[must_use]
    pub fn node(&self, id: usize) -> Option<&FileNode> {
        self.nodes.get(id)
    }

    /// Resolve a stable host path after rebuilding the tree. Returns the first exact match.
    #[must_use]
    pub fn find_id_by_path(&self, path: &str) -> Option<usize> {
        self.nodes
            .iter()
            .find(|n| n.full_path.as_ref() == path)
            .map(|n| n.id)
    }

    #[must_use]
    pub const fn selected_id(&self) -> Option<usize> {
        self.selected_id
    }

    #[must_use]
    pub fn selected_node(&self) -> Option<&FileNode> {
        self.selected_id.and_then(|id| self.nodes.get(id))
    }

    #[must_use]
    pub const fn sort_key(&self) -> FileSortKey {
        self.sort_key
    }

    #[must_use]
    pub const fn sort_direction(&self) -> SortDirection {
        self.sort_dir
    }

    #[must_use]
    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    pub fn select(&mut self, id: usize) {
        if id < self.nodes.len() {
            self.selected_id = Some(id);
        }
    }

    pub fn toggle_folder(&mut self, folder_id: usize) {
        if !self.nodes.get(folder_id).is_some_and(|n| n.is_dir) {
            return;
        }
        if !self.expanded.remove(&folder_id) {
            self.expanded.insert(folder_id);
        }
        self.recompute_visible();
    }

    pub fn navigate_to(&mut self, folder_id: usize) {
        if !self.nodes.get(folder_id).is_some_and(|n| n.is_dir) {
            return;
        }
        self.current_root = folder_id;
        self.expanded.insert(folder_id);
        self.recompute_visible();
        if self
            .selected_id
            .is_none_or(|sel| !self.visible.iter().any(|r| r.node_id == sel))
        {
            self.selected_id = self.visible.first().map(|r| r.node_id).or(Some(folder_id));
        }
    }

    #[must_use]
    pub fn breadcrumbs(&self) -> Vec<(usize, SharedString)> {
        let mut trail = Vec::new();
        let mut cursor = Some(self.current_root);
        while let Some(id) = cursor {
            if let Some(node) = self.nodes.get(id) {
                trail.push((node.id, node.name.clone()));
                cursor = node.parent;
            } else {
                break;
            }
        }
        trail.reverse();
        trail
    }

    pub fn set_filter(&mut self, query: impl Into<String>) {
        self.filter_query = query.into();
        self.recompute_visible();
        if self
            .selected_id
            .is_none_or(|sel| !self.visible.iter().any(|r| r.node_id == sel))
        {
            self.selected_id = self.visible.first().map(|r| r.node_id);
        }
    }

    pub fn toggle_sort(&mut self, key: FileSortKey) {
        if self.sort_key == key {
            self.sort_dir = self.sort_dir.toggle();
        } else {
            self.sort_key = key;
            self.sort_dir = SortDirection::Asc;
        }
        self.recompute_visible();
    }

    fn recompute_visible(&mut self) {
        self.visible.clear();
        let trimmed = self.filter_query.trim();
        if trimmed.is_empty() {
            self.collect_tree_rows(self.current_root);
            return;
        }
        let needle = trimmed.to_lowercase();
        let mut matched = Vec::new();
        self.collect_filtered_ids(self.current_root, &needle, &mut matched);
        matched.sort_by(|&a, &b| self.compare_nodes(a, b));
        self.visible
            .extend(matched.into_iter().map(|node_id| VisibleFileRow {
                node_id,
                depth: 0,
                is_expanded: false,
            }));
    }

    fn collect_tree_rows(&mut self, root: usize) {
        let mut stack = vec![(root, 0)];
        while let Some((id, depth)) = stack.pop() {
            let is_expanded = id == root || self.expanded.contains(&id);
            if id != root {
                self.visible.push(VisibleFileRow {
                    node_id: id,
                    depth: depth - 1,
                    is_expanded,
                });
            }
            if is_expanded {
                let mut kids = self.nodes[id].children.clone();
                kids.sort_by(|&a, &b| self.compare_nodes(a, b));
                stack.extend(kids.into_iter().rev().map(|id| (id, depth + 1)));
            }
        }
    }

    fn collect_filtered_ids(&self, dir_id: usize, needle: &str, out: &mut Vec<usize>) {
        let mut stack = self.nodes[dir_id].children.clone();
        while let Some(child_id) = stack.pop() {
            let node = &self.nodes[child_id];
            if node.name.to_lowercase().contains(needle)
                || node.full_path.to_lowercase().contains(needle)
                || node.kind.label().to_lowercase().contains(needle)
            {
                out.push(child_id);
            }
            stack.extend_from_slice(&node.children);
        }
    }

    fn compare_nodes(&self, a_id: usize, b_id: usize) -> Ordering {
        let (a, b) = (&self.nodes[a_id], &self.nodes[b_id]);
        let dir_ord = b.is_dir.cmp(&a.is_dir);
        if dir_ord != Ordering::Equal {
            return dir_ord;
        }
        let primary = match self.sort_key {
            FileSortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            FileSortKey::Kind => a.kind.label().cmp(b.kind.label()),
            FileSortKey::Size => a.size_bytes.cmp(&b.size_bytes),
            FileSortKey::Modified => a.modified_order.cmp(&b.modified_order),
        };
        let ordered = match self.sort_dir {
            SortDirection::Asc => primary,
            SortDirection::Desc => primary.reverse(),
        };
        ordered.then_with(|| a.name.as_ref().cmp(b.name.as_ref()))
    }
}
