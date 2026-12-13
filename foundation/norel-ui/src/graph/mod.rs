//! Reusable node editing. The host owns execution, storage, and any domain data behind each ID.
mod geometry;
mod interaction;
mod model;
mod render;
mod stroke;
#[cfg(test)]
mod tests;

use crate::{CanvasInput, CanvasPoint as P, CanvasViewport};
use gpui_kit::{
    AnyElement, App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent,
    Window,
};
use interaction::Board;
pub use model::{GraphDocument, GraphEdit, GraphError, GraphLink, GraphNode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphSelection {
    Node(u64),
    Link(GraphLink),
}

#[derive(Clone, Debug, PartialEq)]
pub enum GraphEvent {
    /// A committed edit or undo/redo. Read document() for the resulting snapshot.
    Changed,
    Selected(Option<GraphSelection>),
    Activate(u64),
    Rejected(GraphError),
    ViewportChanged(CanvasViewport),
}

type Body = Box<dyn Fn(&GraphNode, f32, &mut Window, &mut App) -> AnyElement>;

pub struct NorelNodeEditor {
    board: Board,
    focus: FocusHandle,
    body: Option<Body>,
}
impl EventEmitter<GraphEvent> for NorelNodeEditor {}
impl Focusable for NorelNodeEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl NorelNodeEditor {
    pub fn new(document: GraphDocument, cx: &mut Context<Self>) -> Self {
        Self {
            board: Board::new(document),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            body: None,
        }
    }
    /// Optional custom slot below a node's ports. Height is in world units.
    #[must_use]
    pub fn node_body<E: IntoElement + 'static>(
        mut self,
        height: f32,
        render: impl Fn(&GraphNode, f32, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.board.body = if height.is_finite() {
            height.max(0.)
        } else {
            0.
        };
        self.body = Some(Box::new(move |n, z, w, cx| {
            render(n, z, w, cx).into_any_element()
        }));
        self
    }
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.board.read_only = read_only;
        self
    }
    #[must_use]
    pub fn snap_to_grid(mut self, spacing: f32) -> Self {
        self.board.snap = if spacing.is_finite() && spacing > 0. {
            spacing.clamp(4., 512.)
        } else {
            0.
        };
        self
    }
    pub fn document(&self) -> &GraphDocument {
        &self.board.history.graph
    }
    /// Live world position, including an uncommitted drag. Useful for overlays
    /// that need to stay attached without adding edits to the undo history.
    pub fn display_position(&self, id: u64) -> Option<P> {
        Some(self.board.position(self.document().node(id)?))
    }

    /// Live wire endpoints in canvas-local logical pixels, with the same port
    /// mapping and transient node positions used by the renderer.
    pub fn link_endpoints(&self, link: &GraphLink) -> Option<(P, P)> {
        let curve = geometry::link_curve(link, self.document(), &self.viewport(), |n| {
            self.board.position(n)
        })?;
        Some((curve.0[0], curve.0[3]))
    }

    pub fn viewport(&self) -> CanvasViewport {
        self.board.view
    }
    pub fn selection(&self) -> Option<&GraphSelection> {
        self.board.selected.as_ref()
    }
    pub fn can_undo(&self) -> bool {
        !self.board.read_only && self.board.history.can_undo()
    }
    pub fn can_redo(&self) -> bool {
        !self.board.read_only && self.board.history.can_redo()
    }

    /// Replace externally loaded data. Clears transient state and history without echoing Changed.
    pub fn set_document(&mut self, graph: GraphDocument, cx: &mut Context<Self>) {
        self.board.history = model::History::new(graph);
        if self.board.selected.take().is_some() {
            cx.emit(GraphEvent::Selected(None));
        }
        self.fit(cx);
    }
    pub fn fit(&mut self, cx: &mut Context<Self>) {
        self.board.fit();
        cx.emit(GraphEvent::ViewportChanged(self.board.view));
        cx.notify();
    }
    pub fn zoom(&mut self, factor: f32, cx: &mut Context<Self>) {
        if self.board.gesture.is_some() || self.board.view.dragging() {
            return;
        }
        let before = self.board.view;
        let at = self.board.view.size() * 0.5;
        self.board.view.zoom_at(at, factor);
        if before != self.board.view {
            cx.emit(GraphEvent::ViewportChanged(self.board.view));
            cx.notify();
        }
    }
    /// Choose a non-overlapping position, select the inserted node and reveal it.
    /// Use edit(GraphEdit::Insert(...)) instead when the host supplies the position.
    pub fn insert_near_center(
        &mut self,
        mut node: GraphNode,
        cx: &mut Context<Self>,
    ) -> Result<(), GraphError> {
        let id = node.id;
        node.position = geometry::free_position(
            self.document(),
            &self.board.view,
            &node,
            self.board.body,
            self.board.snap,
        );
        self.edit(GraphEdit::Insert(node), cx)?;
        self.select_and_reveal(GraphSelection::Node(id), cx);
        Ok(())
    }
    fn select_and_reveal(&mut self, selection: GraphSelection, cx: &mut Context<Self>) {
        self.board.cancel();
        let bounds = match &selection {
            GraphSelection::Node(id) => self
                .document()
                .node(*id)
                .map(|node| (node.position, geometry::extent(node, self.board.body))),
            GraphSelection::Link(link) => {
                geometry::link_curve(link, self.document(), &self.board.view, |n| n.position).map(
                    |line| {
                        (
                            self.board.view.to_world((line.0[0] + line.0[3]) * 0.5),
                            P::ZERO,
                        )
                    },
                )
            }
        };
        if let Some((origin, size)) = bounds
            && self.board.view.reveal(origin, size, 12.)
        {
            cx.emit(GraphEvent::ViewportChanged(self.board.view));
        }
        self.board.selected = Some(selection);
        cx.emit(GraphEvent::Selected(self.board.selected.clone()));
        cx.notify();
    }
    pub fn edit(&mut self, edit: GraphEdit, cx: &mut Context<Self>) -> Result<bool, GraphError> {
        let old = self.board.selected.clone();
        let changed = self.board.edit(edit)?;
        if changed {
            self.committed(old, cx);
        }
        Ok(changed)
    }
    pub fn delete_selection(&mut self, cx: &mut Context<Self>) -> Result<bool, GraphError> {
        let edit = match self.selection() {
            Some(GraphSelection::Node(id)) => GraphEdit::Remove(*id),
            Some(GraphSelection::Link(e)) => GraphEdit::Disconnect(e.clone()),
            None => return Ok(false),
        };
        self.edit(edit, cx)
    }
    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if self.can_undo() && self.board.history.undo() {
            self.committed(self.board.selected.clone(), cx);
        }
    }
    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if self.can_redo() && self.board.history.redo() {
            self.committed(self.board.selected.clone(), cx);
        }
    }
    fn committed(&mut self, old: Option<GraphSelection>, cx: &mut Context<Self>) {
        self.board.reconcile();
        if old != self.board.selected {
            cx.emit(GraphEvent::Selected(self.board.selected.clone()));
        }
        cx.emit(GraphEvent::Changed);
        cx.notify();
    }

    /// Shared path for native pointer input and programmatically supplied local gestures.
    pub fn handle_input(&mut self, event: CanvasInput, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(event, CanvasInput::Down { .. }) {
            self.focus.focus(w, cx);
        }
        if matches!(
            event,
            CanvasInput::Drag(_) | CanvasInput::Up(_) | CanvasInput::Cancel
        ) && self.board.gesture.is_none()
            && !self.board.view.dragging()
        {
            return;
        }
        if let CanvasInput::Drag(at) = event {
            let before = self.board.view;
            if self.board.drag(at) {
                if before != self.board.view {
                    cx.emit(GraphEvent::ViewportChanged(self.board.view));
                }
                cx.notify();
            }
            return;
        }
        let old = self.board.selected.clone();
        let before = self.board.view;
        if let Some(event) = self.board.input(event) {
            cx.emit(event);
        }
        if before != self.board.view {
            cx.emit(GraphEvent::ViewportChanged(self.board.view));
        }
        if old != self.board.selected {
            cx.emit(GraphEvent::Selected(self.board.selected.clone()));
        }
        cx.notify();
    }

    fn key_down(&mut self, ev: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if !self.focus.is_focused(w) {
            return;
        }
        let key = ev.keystroke.key.as_str();
        let m = ev.keystroke.modifiers;
        if m.alt {
            return;
        }
        if m.control || m.platform {
            match key {
                "z" if !m.shift => self.undo(cx),
                "z" | "y" => self.redo(cx),
                _ => return,
            }
        } else {
            match key {
                "escape" => {
                    if self.board.gesture.is_some() || self.board.view.dragging() {
                        self.board.cancel();
                    } else if self.board.selected.take().is_some() {
                        cx.emit(GraphEvent::Selected(None));
                    } else {
                        return;
                    }
                    cx.notify();
                }
                "backspace" | "delete" => {
                    if let Err(e) = self.delete_selection(cx) {
                        cx.emit(GraphEvent::Rejected(e));
                    }
                }
                "0" | "f" => self.fit(cx),
                "+" | "=" => self.zoom(1.2, cx),
                "-" => self.zoom(1. / 1.2, cx),
                "enter" => {
                    let Some(GraphSelection::Node(id)) = self.selection() else {
                        return;
                    };
                    cx.emit(GraphEvent::Activate(*id));
                }
                "[" | "]" | "home" | "end" => self.cycle(key, cx),
                "left" | "right" | "up" | "down" => self.nudge(key, m.shift, cx),
                _ => return,
            }
        }
        cx.stop_propagation();
    }
    fn cycle(&mut self, key: &str, cx: &mut Context<Self>) {
        let items: Vec<_> = self
            .document()
            .nodes()
            .map(|n| GraphSelection::Node(n.id))
            .chain(self.document().links().cloned().map(GraphSelection::Link))
            .collect();
        if items.is_empty() {
            return;
        }
        let at = items.iter().position(|s| Some(s) == self.selection());
        let last = items.len() - 1;
        let ix = match key {
            "[" => at.and_then(|i| i.checked_sub(1)).unwrap_or(last),
            "]" => at.map_or(0, |i| (i + 1) % items.len()),
            "end" => last,
            _ => 0,
        };
        self.select_and_reveal(items[ix].clone(), cx);
    }
    fn nudge(&mut self, key: &str, coarse: bool, cx: &mut Context<Self>) {
        let dir = match key {
            "left" => P::new(-1., 0.),
            "right" => P::new(1., 0.),
            "up" => P::new(0., -1.),
            _ => P::new(0., 1.),
        };
        if !self.board.read_only
            && let Some(GraphSelection::Node(id)) = self.selection()
            && let Some(n) = self.document().node(*id)
        {
            let step = self.board.snap.max(1.) * if coarse { 10. } else { 1. };
            if let Err(e) = self.edit(GraphEdit::Move(*id, n.position + dir * step), cx) {
                cx.emit(GraphEvent::Rejected(e));
            }
        } else {
            self.board.view.pan_by(dir * (-32.));
            cx.emit(GraphEvent::ViewportChanged(self.board.view));
            cx.notify();
        }
    }
}
