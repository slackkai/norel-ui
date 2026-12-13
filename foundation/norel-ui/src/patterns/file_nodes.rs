//! Construction and normalization for host-provided files.
use super::file_browser_data::{FileKind, FileNode};
use gpui_kit::SharedString;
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

/// Resolve host IDs before assigning compact view-local indices. Prefer explicit parent links,
/// then child lists, and put orphans at the root. Compatible with child-only trees.
pub(super) fn normalize_custom_nodes(mut nodes: Vec<FileNode>) -> Vec<FileNode> {
    let needs_root = !nodes
        .first()
        .is_some_and(|n| n.is_dir && n.parent.is_none());
    if needs_root {
        nodes.insert(0, FileNode::folder(0, None, "workspace", "workspace"));
    }
    let mut indices = std::collections::HashMap::with_capacity(nodes.len());
    for (ix, node) in nodes.iter().enumerate().skip(usize::from(needs_root)) {
        indices.entry(node.id).or_insert(ix);
    }
    let mut parents = vec![None; nodes.len()];
    for (ix, node) in nodes.iter().enumerate() {
        if !node.is_dir {
            continue;
        }
        for child in &node.children {
            if let Some(&id) = indices.get(child)
                && id != ix
                && id != 0
            {
                parents[id].get_or_insert(ix);
            }
        }
    }
    for ix in 1..nodes.len() {
        let parent = nodes[ix]
            .parent
            .and_then(|id| indices.get(&id).copied())
            .filter(|&id| id != ix && nodes[id].is_dir);
        parents[ix] = Some(parent.or(parents[ix]).unwrap_or(0));
    }
    // Each node has at most one parent. Break one edge per cycle in linear time.
    let mut done = vec![false; nodes.len()];
    done[0] = true;
    let mut path = Vec::new();
    for start in 1..nodes.len() {
        let mut cur = start;
        while !done[cur] {
            done[cur] = true;
            path.push(cur);
            cur = parents[cur].unwrap_or(0);
        }
        if path.contains(&cur) {
            parents[cur] = Some(0);
        }
        path.clear();
    }
    for (ix, node) in nodes.iter_mut().enumerate() {
        node.id = ix;
        node.parent = parents[ix];
        node.children.clear();
    }
    for (ix, parent) in parents.into_iter().enumerate() {
        if let Some(parent) = parent {
            nodes[parent].children.push(ix);
        }
    }

    // Postorder totals must not depend on the order of the caller's records.
    let mut order = vec![0];
    for pos in 0..nodes.len() {
        order.extend_from_slice(&nodes[order[pos]].children);
    }
    for id in order.into_iter().rev() {
        let node = &nodes[id];
        let count = node.children.len();
        if node.is_dir && node.size_bytes == 0 && count > 0 {
            let total = node
                .children
                .iter()
                .map(|&ix| nodes[ix].size_bytes)
                .fold(0, u64::saturating_add);
            nodes[id].size_bytes = total;
            nodes[id].size_label = format_size(total);
        }
        nodes[id].child_count = count;
    }
    nodes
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

#[cfg(test)]
mod tests {
    use super::super::FileBrowserModel;
    use super::*;

    #[test]
    fn sparse_ids_and_out_of_order_parents_are_resolved_before_aggregation() {
        let mut tree = FileBrowserModel::from_nodes(vec![
            FileNode::file(0, Some(40), "a.txt", "dir/a.txt", 42, "", ""),
            FileNode::folder(40, None, "dir", "dir"),
            FileNode::file(60, Some(999), "b", "b", 1, "", ""),
        ]);
        assert_eq!(tree.node(0).map(|n| n.size_bytes), Some(43));
        assert_eq!(tree.node(1).and_then(|n| n.parent), Some(2));
        assert_eq!(tree.node(3).and_then(|n| n.parent), Some(0));
        tree.set_filter("a.txt");
        assert_eq!(tree.visible_count(), 1);
    }

    #[test]
    fn empty_workspace_has_no_selection_and_zero_visible_rows() {
        let mut tree = FileBrowserModel::from_nodes(Vec::new());
        assert_eq!(tree.selected_id(), None);
        assert_eq!(tree.visible_count(), 0);
        tree.set_filter("anything");
        assert_eq!(tree.visible_count(), 0);
        assert_eq!(tree.selected_id(), None);
    }

    #[test]
    fn a_cycle_is_repaired_once_without_duplicate_rows_or_unbounded_breadcrumbs() {
        let mut root = FileNode::folder(0, None, "root", "/");
        root.children = vec![3, 3, 0];
        let mut tree = FileBrowserModel::from_nodes(vec![
            root,
            FileNode::folder(1, Some(2), "dir-1", "dir-1"),
            FileNode::folder(2, Some(1), "dir-2", "dir-2"),
            FileNode::folder(3, None, "dir-3", "dir-3"),
        ]);
        tree.set_filter("dir");
        assert_eq!(tree.visible_count(), 3);
        tree.navigate_to(2);
        assert_eq!(tree.breadcrumbs().len(), 3);
    }
}
