//! Pointer gestures are transient until mouse-up. One completed drag is one undo step.
use super::geometry::{self, Hit, Port};
use super::{
    GraphDocument, GraphEdit, GraphError, GraphEvent, GraphNode, GraphSelection as Selection,
    model::History,
};
use crate::{CanvasInput, CanvasPoint as P, CanvasViewport};

#[derive(Debug, Clone)]
pub(super) enum Gesture {
    Move {
        id: u64,
        grab: P,
        origin: P,
        position: P,
        start: P,
    },
    Wire {
        port: Port,
        at: P,
    },
}

pub(super) struct Board {
    pub history: History,
    pub view: CanvasViewport,
    pub selected: Option<Selection>,
    pub gesture: Option<Gesture>,
    pub read_only: bool,
    pub snap: f32,
    pub body: f32,
    pub auto_fit: bool,
}
impl Board {
    pub fn new(graph: GraphDocument) -> Self {
        Self {
            history: History::new(graph),
            view: CanvasViewport::default(),
            selected: None,
            gesture: None,
            read_only: false,
            snap: 0.,
            body: 0.,
            auto_fit: true,
        }
    }
    pub fn position(&self, n: &GraphNode) -> P {
        if let Some(Gesture::Move { id, position, .. }) = &self.gesture
            && n.id == *id
        {
            *position
        } else {
            n.position
        }
    }
    pub fn cancel(&mut self) {
        self.view.handle(CanvasInput::Cancel);
        self.gesture = None;
    }
    pub fn fit(&mut self) {
        self.cancel();
        self.auto_fit = !geometry::fit(&self.history.graph, &mut self.view, self.body);
    }
    pub fn edit(&mut self, edit: GraphEdit) -> Result<bool, GraphError> {
        if self.read_only {
            return Err(GraphError::ReadOnly);
        }
        self.cancel();
        let changed = self.history.edit(edit)?;
        if changed {
            self.reconcile();
        }
        Ok(changed)
    }
    pub fn reconcile(&mut self) {
        self.cancel();
        let graph = &self.history.graph;
        if self.selected.as_ref().is_some_and(|s| match s {
            Selection::Node(id) => graph.node(*id).is_none(),
            Selection::Link(link) => !graph.links().any(|e| e == link),
        }) {
            self.selected = None;
        }
    }
    fn hit(&self, at: P) -> Hit {
        geometry::hit(
            &self.history.graph,
            &self.view,
            at,
            self.body,
            &self.selected,
        )
    }
    fn down(&mut self, at: P, clicks: usize) -> Option<GraphEvent> {
        self.cancel();
        match self.hit(at) {
            Hit::Port(port) if !self.read_only => {
                self.selected = Some(Selection::Node(port.id));
                self.gesture = Some(Gesture::Wire { port, at });
            }
            Hit::Select(Selection::Node(id)) => {
                self.selected = Some(Selection::Node(id));
                if clicks >= 2 {
                    return Some(GraphEvent::Activate(id));
                }
                if !self.read_only
                    && let Some(n) = self.history.graph.node(id)
                {
                    self.gesture = Some(Gesture::Move {
                        id,
                        grab: self.view.to_world(at) - n.position,
                        origin: n.position,
                        position: n.position,
                        start: at,
                    });
                }
            }
            Hit::Select(item) => self.selected = Some(item),
            Hit::Port(port) => self.selected = Some(Selection::Node(port.id)),
            Hit::Empty => {
                self.selected = None;
                self.view.handle(CanvasInput::Down { at, clicks });
            }
        }
        None
    }
    /// True only when the displayed geometry moved. High-rate pointer events
    /// often land in the same snap cell or inside the click dead zone.
    pub(super) fn drag(&mut self, at: P) -> bool {
        if !at.is_finite() {
            return false;
        }
        match &mut self.gesture {
            Some(Gesture::Wire { at: pos, .. }) => std::mem::replace(pos, at) != at,
            Some(Gesture::Move {
                position,
                grab,
                origin,
                start,
                ..
            }) => {
                let next = if (at - *start).length() >= 2. {
                    (self.view.to_world(at) - *grab).snapped(self.snap)
                } else {
                    *origin
                };
                std::mem::replace(position, next) != next
            }
            None => self.view.handle(CanvasInput::Drag(at)),
        }
    }
    fn up(&mut self, at: P) -> Option<GraphEvent> {
        self.drag(at);
        let edit = match self.gesture.take() {
            Some(Gesture::Move {
                id,
                position,
                start,
                ..
            }) if (at - start).length() >= 2. => GraphEdit::Move(id, position),
            Some(Gesture::Wire { port, .. }) => {
                let Hit::Port(other) = self.hit(at) else {
                    return None;
                };
                if other == port {
                    return None;
                }
                let Some(edge) = port.connect(&other, &self.history.graph) else {
                    return Some(GraphEvent::Rejected(GraphError::InvalidPort));
                };
                GraphEdit::Connect(edge)
            }
            _ => {
                self.view.handle(CanvasInput::Up(at));
                return None;
            }
        };
        match self.edit(edit) {
            Ok(true) => Some(GraphEvent::Changed),
            Err(e) => Some(GraphEvent::Rejected(e)),
            _ => None,
        }
    }
    pub fn input(&mut self, event: CanvasInput) -> Option<GraphEvent> {
        match event {
            CanvasInput::Resize(size) => {
                self.view.handle(CanvasInput::Resize(size));
                if self.auto_fit && size.x > 0. && size.y > 0. {
                    self.fit();
                }
            }
            CanvasInput::Down { at, clicks } => return self.down(at, clicks),
            CanvasInput::Drag(at) => {
                self.drag(at);
            }
            CanvasInput::Up(at) => return self.up(at),
            CanvasInput::Cancel => self.cancel(),
            CanvasInput::Zoom { .. } if self.gesture.is_none() && !self.view.dragging() => {
                self.view.handle(event);
            }
            _ => {}
        }
        None
    }
}
