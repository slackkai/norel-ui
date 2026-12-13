use super::{GraphDocument, GraphLink, GraphNode, GraphSelection};
use crate::{CanvasPoint as P, CanvasViewport};

pub(super) const WIDTH: f32 = 196.;
pub(super) const HEADER: f32 = 38.;
pub(super) const ROW: f32 = 26.;
pub(super) const PAD: f32 = 8.;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Port {
    pub id: u64,
    pub output: bool,
    pub index: usize,
}
impl Port {
    pub fn anchor(&self, position: P) -> P {
        position
            + P::new(
                if self.output { WIDTH } else { 0. },
                HEADER + PAD + ROW * (self.index as f32 + 0.5),
            )
    }
    pub fn connect(&self, other: &Self, graph: &GraphDocument) -> Option<GraphLink> {
        if self.output == other.output {
            return None;
        }
        let (a, b) = if self.output {
            (self, other)
        } else {
            (other, self)
        };
        Some(GraphLink::new(
            a.id,
            graph.node(a.id)?.outputs.get(a.index)?,
            b.id,
            graph.node(b.id)?.inputs.get(b.index)?,
        ))
    }
}
pub(super) fn extent(node: &GraphNode, body: f32) -> P {
    P::new(
        WIDTH,
        HEADER + PAD * 2. + ROW * node.inputs.len().max(node.outputs.len()) as f32 + body,
    )
}

pub(super) fn fit(graph: &GraphDocument, viewport: &mut CanvasViewport, body: f32) -> bool {
    if graph.nodes().len() == 0 {
        viewport.reset();
        return true;
    }
    let mut min = P::new(f32::INFINITY, f32::INFINITY);
    let mut max = P::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    for n in graph.nodes() {
        let end = n.position + extent(n, body);
        min.x = min.x.min(n.position.x);
        min.y = min.y.min(n.position.y);
        max.x = max.x.max(end.x);
        max.y = max.y.max(end.y);
    }
    viewport.fit(min, max - min, 36.)
}

/// Try a small neighborhood of the viewport center. Fall back to a clear column beyond
/// the rightmost node. Bound the number of scans independently of the diagram's size.
pub(super) fn free_position(
    graph: &GraphDocument,
    view: &CanvasViewport,
    node: &GraphNode,
    body: f32,
    snap: f32,
) -> P {
    let size = extent(node, body);
    let center = (view.center() - size * 0.5).snapped(snap);
    let step = |length: f32| {
        if snap > 0. {
            ((length + 32.) / snap).ceil() * snap
        } else {
            length + 32.
        }
    };
    let dx = step(size.x);
    let dy = step(size.y);
    let mut rightmost = center.x;
    let mut best = None;
    for row in [0., 1., -1., 2., -2.] {
        for col in [0., 1., -1., 2., -2.] {
            let p = center + P::new(col * dx, row * dy);
            let overlaps = graph.nodes().any(|other| {
                let pos = other.position;
                let other_size = extent(other, body);
                p.x < pos.x + other_size.x + 16.
                    && p.x + size.x + 16. > pos.x
                    && p.y < pos.y + other_size.y + 16.
                    && p.y + size.y + 16. > pos.y
            });
            if overlaps {
                continue;
            }
            let mut preview = *view;
            let moved = preview.reveal(p, size, 12.);
            let score = (preview.offset() - view.offset()).length() + (p - center).length() * 0.01;
            if !moved && p == center {
                return p;
            }
            if best.is_none_or(|(_, prev)| score < prev) {
                best = Some((p, score));
            }
        }
    }
    if let Some((p, _)) = best {
        return p;
    }
    for other in graph.nodes() {
        rightmost = rightmost.max(other.position.x + WIDTH);
    }
    P::new(rightmost + 32. + snap, center.y).snapped(snap)
}

pub(super) enum Hit {
    Port(Port),
    Select(GraphSelection),
    Empty,
}
pub(super) fn hit(
    graph: &GraphDocument,
    view: &CanvasViewport,
    at: P,
    body: f32,
    selected: &Option<GraphSelection>,
) -> Hit {
    let world = view.to_world(at);
    let selected = if let Some(GraphSelection::Node(id)) = selected {
        graph.node(*id)
    } else {
        None
    };
    for n in selected.into_iter().chain(graph.nodes().rev()) {
        let size = extent(n, body);
        let p = world - n.position;
        let r = (9. / view.scale()).clamp(7., 12.);
        if p.x < -r || p.x > size.x + r || p.y < 0. || p.y > size.y {
            continue;
        }
        for output in [false, true] {
            let ports = if output { &n.outputs } else { &n.inputs };
            for index in 0..ports.len() {
                let port = Port {
                    id: n.id,
                    output,
                    index,
                };
                if (port.anchor(n.position) - world).length() <= r {
                    return Hit::Port(port);
                }
            }
        }
        if (0. ..=size.x).contains(&p.x) {
            return Hit::Select(GraphSelection::Node(n.id));
        }
    }
    for edge in graph.links().rev() {
        if let Some(curve) = link_curve(edge, graph, view, |n| n.position)
            && curve.near(at)
        {
            return Hit::Select(GraphSelection::Link(edge.clone()));
        }
    }
    Hit::Empty
}

pub(super) fn link_curve(
    e: &GraphLink,
    graph: &GraphDocument,
    view: &CanvasViewport,
    position: impl Fn(&GraphNode) -> P,
) -> Option<Curve> {
    let source = graph.node(e.from)?;
    let target = graph.node(e.to)?;
    let a = Port {
        id: e.from,
        output: true,
        index: source.outputs.iter().position(|s| s == &e.output)?,
    };
    let b = Port {
        id: e.to,
        output: false,
        index: target.inputs.iter().position(|s| s == &e.input)?,
    };
    Some(Curve::new(
        view.to_screen(a.anchor(position(source))),
        view.to_screen(b.anchor(position(target))),
        view.scale(),
    ))
}

#[derive(Clone, Copy)]
pub(super) struct Curve(pub [P; 4]);
impl Curve {
    pub fn new(a: P, b: P, scale: f32) -> Self {
        let s = scale.max(0.05);
        let bend = P::new(((a.x - b.x).abs() * 0.48).clamp(36. * s, 240. * s), 0.);
        Self([a, a + bend, b - bend, b])
    }
    fn bounds(&self) -> (P, P) {
        let [a, b, c, d] = self.0;
        (
            P::new(a.x.min(c.x), a.y.min(d.y)),
            P::new(b.x.max(d.x), a.y.max(d.y)),
        )
    }
    pub fn visible(&self, size: P) -> bool {
        let (min, max) = self.bounds();
        min.x <= size.x && min.y <= size.y && max.x >= 0. && max.y >= 0.
    }
    // Share the flattened cubic between painting and pointer hit testing. Straight links
    // take one segment. Bound subdivision to 32 even for distant offscreen anchors.
    pub fn segments(&self, mut visit: impl FnMut(P, P) -> bool) -> bool {
        self.subdivide(5, &mut visit)
    }
    pub fn segments_lod(&self, max_depth: u8, mut visit: impl FnMut(P, P) -> bool) -> bool {
        self.subdivide(max_depth.min(5), &mut visit)
    }
    fn subdivide(&self, depth: u8, visit: &mut impl FnMut(P, P) -> bool) -> bool {
        let [a, b, c, d] = self.0;
        let chord = d - a;
        let flat = |point: P| {
            let q = point - a;
            let h = ((q.x * chord.x + q.y * chord.y)
                / (chord.x * chord.x + chord.y * chord.y).max(0.001))
            .clamp(0., 1.);
            let err = q - chord * h;
            err.x * err.x + err.y * err.y <= 0.35 * 0.35
        };
        if depth == 0 || (flat(b) && flat(c)) {
            return visit(a, d);
        }
        let ab = (a + b) * 0.5;
        let bc = (b + c) * 0.5;
        let cd = (c + d) * 0.5;
        let left = (ab + bc) * 0.5;
        let right = (bc + cd) * 0.5;
        let mid = (left + right) * 0.5;
        Self([a, ab, left, mid]).subdivide(depth - 1, visit)
            || Self([mid, right, cd, d]).subdivide(depth - 1, visit)
    }

    fn near(&self, at: P) -> bool {
        let (min, max) = self.bounds();
        if at.x < min.x - 6. || at.x > max.x + 6. || at.y < min.y - 6. || at.y > max.y + 6. {
            return false;
        }
        self.segments(|prev, next| {
            let v = next - prev;
            let q = at - prev;
            let h = ((v.x * q.x + v.y * q.y) / (v.x * v.x + v.y * v.y).max(0.001)).clamp(0., 1.);
            (q - v * h).length() <= 6.
        })
    }
}
