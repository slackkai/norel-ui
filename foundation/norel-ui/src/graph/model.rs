//! Graph data and edits. All coordinates use world units. No GPUI state is persisted.
use crate::CanvasPoint;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

/// Port names are stable within one direction on a node. Output ports can fan out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: u64,
    pub title: String,
    pub position: CanvasPoint,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}
impl GraphNode {
    pub fn new(id: u64, title: impl Into<String>, position: CanvasPoint) -> Self {
        Self {
            id,
            title: title.into(),
            position,
            inputs: vec![],
            outputs: vec![],
        }
    }
    #[must_use]
    pub fn input(mut self, name: impl Into<String>) -> Self {
        self.inputs.push(name.into());
        self
    }
    #[must_use]
    pub fn output(mut self, name: impl Into<String>) -> Self {
        self.outputs.push(name.into());
        self
    }

    fn validate(&self) -> Result<(), GraphError> {
        validate_position(self.position)?;
        for names in [&self.inputs, &self.outputs] {
            let mut seen = BTreeSet::new();
            for name in names {
                if name.trim().is_empty() || !seen.insert(name) {
                    return Err(GraphError::InvalidPort);
                }
            }
        }
        Ok(())
    }
}

fn validate_position(p: CanvasPoint) -> Result<(), GraphError> {
    if !p.is_finite() {
        return Err(GraphError::InvalidPosition);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GraphLink {
    pub from: u64,
    pub output: String,
    pub to: u64,
    pub input: String,
}
impl GraphLink {
    pub fn new(from: u64, output: impl Into<String>, to: u64, input: impl Into<String>) -> Self {
        Self {
            from,
            output: output.into(),
            to,
            input: input.into(),
        }
    }
    pub(super) fn touches(&self, id: u64) -> bool {
        self.from == id || self.to == id
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphError {
    DuplicateNode(u64),
    MissingNode(u64),
    InvalidPosition,
    InvalidPort,
    DuplicateLink,
    MissingLink,
    InputOccupied,
    Cycle,
    ReadOnly,
    Version,
    Json(String),
}
impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateNode(id) => write!(f, "Node {id} already exists"),
            Self::MissingNode(id) => write!(f, "Missing node {id}"),
            Self::InvalidPosition => f.write_str("Invalid world coordinates"),
            Self::InvalidPort => f.write_str("Use a named output and a named input"),
            Self::DuplicateLink => f.write_str("Already connected"),
            Self::MissingLink => f.write_str("Connection not found"),
            Self::InputOccupied => f.write_str("Input is already connected"),
            Self::Cycle => f.write_str("This connection would create a cycle"),
            Self::ReadOnly => f.write_str("Editing is disabled"),
            Self::Version => f.write_str("Unsupported graph version"),
            Self::Json(e) => f.write_str(e),
        }
    }
}
impl std::error::Error for GraphError {}
impl From<serde_json::Error> for GraphError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e.to_string())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GraphEdit {
    Insert(GraphNode),
    Remove(u64),
    Move(u64, CanvasPoint),
    Rename(u64, String),
    Connect(GraphLink),
    Disconnect(GraphLink),
}

/// The caller can enable feedback when constructing a graph. Imported documents always
/// use the caller's cycle policy. A document cannot elevate its own permissions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphDocument {
    nodes: BTreeMap<u64, GraphNode>,
    links: BTreeSet<GraphLink>,
    allow_cycles: bool,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    version: u32,
    nodes: Vec<GraphNode>,
    links: Vec<GraphLink>,
}

impl GraphDocument {
    pub fn new() -> Self {
        Self::default()
    }
    #[must_use]
    pub fn allowing_cycles(mut self) -> Self {
        self.allow_cycles = true;
        self
    }
    pub fn nodes(&self) -> impl DoubleEndedIterator<Item = &GraphNode> + ExactSizeIterator {
        self.nodes.values()
    }
    pub fn links(&self) -> impl DoubleEndedIterator<Item = &GraphLink> + ExactSizeIterator {
        self.links.iter()
    }
    pub fn node(&self, id: u64) -> Option<&GraphNode> {
        self.nodes.get(&id)
    }

    pub fn to_json(&self) -> Result<String, GraphError> {
        Ok(serde_json::to_string_pretty(&Snapshot {
            version: 1,
            nodes: self.nodes().cloned().collect(),
            links: self.links().cloned().collect(),
        })?)
    }
    pub fn from_json(text: &str) -> Result<Self, GraphError> {
        let mut graph = Self::new();
        graph.load_json(text)?;
        Ok(graph)
    }

    /// Validate the whole candidate before swapping. Keep the current graph on any error.
    pub fn load_json(&mut self, text: &str) -> Result<(), GraphError> {
        let data: Snapshot = serde_json::from_str(text)?;
        if data.version != 1 {
            return Err(GraphError::Version);
        }
        let mut next = Self {
            allow_cycles: self.allow_cycles,
            ..Self::default()
        };
        for node in data.nodes {
            next.apply(GraphEdit::Insert(node))?;
        }
        let mut occupied = BTreeSet::new();
        for edge in data.links {
            next.check_ports(&edge)?;
            if !occupied.insert((edge.to, edge.input.clone())) {
                return Err(GraphError::InputOccupied);
            }
            next.links.insert(edge);
        }
        if !next.allow_cycles && next.has_cycle(None) {
            return Err(GraphError::Cycle);
        }
        *self = next;
        Ok(())
    }

    fn check_ports(&self, link: &GraphLink) -> Result<(), GraphError> {
        let source = self
            .node(link.from)
            .ok_or(GraphError::MissingNode(link.from))?;
        let target = self.node(link.to).ok_or(GraphError::MissingNode(link.to))?;
        if !source.outputs.contains(&link.output) || !target.inputs.contains(&link.input) {
            return Err(GraphError::InvalidPort);
        }
        Ok(())
    }

    fn has_cycle(&self, extra: Option<&GraphLink>) -> bool {
        let mut counts: BTreeMap<u64, usize> = self.nodes.keys().map(|id| (*id, 0)).collect();
        let mut targets: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for e in self.links.iter().chain(extra) {
            *counts.entry(e.to).or_default() += 1;
            targets.entry(e.from).or_default().push(e.to);
        }
        let mut queue: Vec<_> = counts
            .iter()
            .filter_map(|(&id, &n)| (n == 0).then_some(id))
            .collect();
        let mut visited = 0;
        while let Some(id) = queue.pop() {
            visited += 1;
            for &to in targets.get(&id).into_iter().flatten() {
                if let Some(count) = counts.get_mut(&to) {
                    *count -= 1;
                    if *count == 0 {
                        queue.push(to);
                    }
                }
            }
        }
        visited != counts.len()
    }

    pub fn can_connect(&self, link: &GraphLink) -> Result<(), GraphError> {
        self.check_ports(link)?;
        if self.links.contains(link) {
            return Err(GraphError::DuplicateLink);
        }
        if self
            .links
            .iter()
            .any(|e| e.to == link.to && e.input == link.input)
        {
            return Err(GraphError::InputOccupied);
        }
        if !self.allow_cycles && self.has_cycle(Some(link)) {
            return Err(GraphError::Cycle);
        }
        Ok(())
    }

    /// Returns whether the edit changed the document. Invalid edits are atomic.
    pub fn apply(&mut self, edit: GraphEdit) -> Result<bool, GraphError> {
        self.execute(edit).map(|inverse| inverse.is_some())
    }

    fn execute(&mut self, edit: GraphEdit) -> Result<Option<Undo>, GraphError> {
        use GraphEdit::*;
        let inverse = match edit {
            Insert(node) => {
                node.validate()?;
                let id = node.id;
                if self.nodes.contains_key(&id) {
                    return Err(GraphError::DuplicateNode(id));
                }
                self.nodes.insert(id, node);
                Remove(id)
            }
            Remove(id) => {
                let node = self.nodes.remove(&id).ok_or(GraphError::MissingNode(id))?;
                let mut edges = Vec::new();
                self.links.retain(|e| {
                    if e.touches(id) {
                        edges.push(e.clone());
                        false
                    } else {
                        true
                    }
                });
                return Ok(Some(Undo::Restore(node, edges)));
            }
            Move(id, p) => {
                validate_position(p)?;
                let node = self.nodes.get_mut(&id).ok_or(GraphError::MissingNode(id))?;
                if node.position == p {
                    return Ok(None);
                }
                Move(id, std::mem::replace(&mut node.position, p))
            }
            Rename(id, title) => {
                let node = self.nodes.get_mut(&id).ok_or(GraphError::MissingNode(id))?;
                if node.title == title {
                    return Ok(None);
                }
                Rename(id, std::mem::replace(&mut node.title, title))
            }
            Connect(link) => {
                self.can_connect(&link)?;
                self.links.insert(link.clone());
                Disconnect(link)
            }
            Disconnect(link) => {
                if !self.links.remove(&link) {
                    return Err(GraphError::MissingLink);
                }
                Connect(link)
            }
        };
        Ok(Some(Undo::Edit(inverse)))
    }
}

// Only the history can restore a previously validated subtree. Keep a delta per action,
// including all incident edges for a deletion. Pointer motion never creates history entries.
enum Undo {
    Edit(GraphEdit),
    Restore(GraphNode, Vec<GraphLink>),
}
impl Undo {
    fn perform(self, graph: &mut GraphDocument) -> Option<Self> {
        match self {
            Self::Edit(edit) => graph.execute(edit).ok().flatten(),
            Self::Restore(node, edges) => {
                let id = node.id;
                graph.nodes.insert(id, node);
                graph.links.extend(edges);
                Some(Self::Edit(GraphEdit::Remove(id)))
            }
        }
    }
}

pub(super) struct History {
    pub(super) graph: GraphDocument,
    past: std::collections::VecDeque<Undo>,
    future: Vec<Undo>,
}
impl History {
    pub(super) fn new(graph: GraphDocument) -> Self {
        Self {
            graph,
            past: Default::default(),
            future: vec![],
        }
    }
    pub(super) fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub(super) fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub(super) fn edit(&mut self, edit: GraphEdit) -> Result<bool, GraphError> {
        let Some(undo) = self.graph.execute(edit)? else {
            return Ok(false);
        };
        if self.past.len() == 128 {
            self.past.pop_front();
        }
        self.past.push_back(undo);
        self.future.clear();
        Ok(true)
    }
    pub(super) fn undo(&mut self) -> bool {
        let Some(redo) = self
            .past
            .pop_back()
            .and_then(|e| e.perform(&mut self.graph))
        else {
            return false;
        };
        self.future.push(redo);
        true
    }
    pub(super) fn redo(&mut self) -> bool {
        let Some(undo) = self.future.pop().and_then(|e| e.perform(&mut self.graph)) else {
            return false;
        };
        self.past.push_back(undo);
        true
    }
}
