use super::geometry::{Hit, Port, hit};
use super::model::History;
use super::*;

fn sample() -> Result<GraphDocument, GraphError> {
    let mut graph = GraphDocument::new();
    for (id, x) in [(1, 0.), (2, 320.), (3, 640.)] {
        graph.apply(GraphEdit::Insert(
            GraphNode::new(id, format!("Node {id}"), P::new(x, 0.))
                .input("in")
                .output("out"),
        ))?;
    }
    Ok(graph)
}
fn edge(a: u64, b: u64) -> GraphLink {
    GraphLink::new(a, "out", b, "in")
}

#[test]
fn graph_guards_connections_and_supports_fanout() -> Result<(), GraphError> {
    let mut g = sample()?;
    g.apply(GraphEdit::Connect(edge(1, 2)))?;
    g.apply(GraphEdit::Connect(edge(1, 3)))?;
    let before = g.clone();
    assert_eq!(g.can_connect(&edge(1, 2)), Err(GraphError::DuplicateLink));
    assert_eq!(g.can_connect(&edge(2, 3)), Err(GraphError::InputOccupied));
    assert_eq!(
        g.can_connect(&GraphLink::new(1, "in", 2, "out")),
        Err(GraphError::InvalidPort)
    );
    assert_eq!(g.can_connect(&edge(2, 4)), Err(GraphError::MissingNode(4)));
    assert_eq!(
        g.apply(GraphEdit::Connect(edge(3, 1))),
        Err(GraphError::Cycle)
    );
    assert_eq!(
        g.apply(GraphEdit::Insert(GraphNode::new(1, "dup", P::ZERO))),
        Err(GraphError::DuplicateNode(1))
    );
    assert_eq!(
        g.apply(GraphEdit::Insert(
            GraphNode::new(9, "dup", P::ZERO).input("A").input("A")
        )),
        Err(GraphError::InvalidPort)
    );
    assert_eq!(
        g.apply(GraphEdit::Move(3, P::new(f32::NAN, 0.))),
        Err(GraphError::InvalidPosition)
    );
    assert_eq!(g, before);
    Ok(())
}

#[test]
fn load_validates_every_record_before_replacing_live_graph() -> Result<(), GraphError> {
    let mut g = sample()?;
    let before = g.clone();
    let mut other = g.clone().allowing_cycles();
    for (a, b) in [(1, 2), (2, 3), (3, 1)] {
        other.apply(GraphEdit::Connect(edge(a, b)))?;
    }
    let text = other.to_json()?;
    assert_eq!(g.load_json(&text), Err(GraphError::Cycle));
    assert_eq!(g, before);
    let mut imported = GraphDocument::new().allowing_cycles();
    imported.load_json(&text)?;
    assert_eq!(imported, other);
    let mut json: serde_json::Value = serde_json::from_str(&text)?;
    json["nodes"][1]["id"] = 1.into();
    assert_eq!(
        g.load_json(&json.to_string()),
        Err(GraphError::DuplicateNode(1))
    );
    json["version"] = 17.into();
    assert_eq!(g.load_json(&json.to_string()), Err(GraphError::Version));
    assert_eq!(g, before);
    assert_eq!(GraphDocument::from_json(&g.to_json()?)?, g);
    Ok(())
}

#[test]
fn undo_node_removal_restores_incident_links_and_redo_survives_noop() -> Result<(), GraphError> {
    let mut g = sample()?;
    g.apply(GraphEdit::Connect(edge(1, 2)))?;
    g.apply(GraphEdit::Connect(edge(2, 3)))?;
    let mut h = History::new(g.clone());
    h.edit(GraphEdit::Remove(2))?;
    assert_eq!(h.graph.links().len(), 0);
    assert!(h.undo());
    assert_eq!(h.graph, g);
    assert!(!h.edit(GraphEdit::Move(1, P::ZERO))?);
    assert!(h.redo());
    assert!(h.undo());
    h.edit(GraphEdit::Rename(1, "Renamed".into()))?;
    assert!(!h.redo());
    assert!(h.undo());
    assert_eq!(h.graph, g);
    Ok(())
}

fn board() -> Result<Board, GraphError> {
    let mut b = Board::new(sample()?);
    b.input(CanvasInput::Resize(P::new(1000., 600.)));
    Ok(b)
}
fn down(b: &mut Board, world: P) {
    b.input(CanvasInput::Down {
        at: b.view.to_screen(world),
        clicks: 1,
    });
}

#[test]
fn repeated_drag_samples_do_not_invalidate_the_same_geometry() -> Result<(), GraphError> {
    let mut b = board()?;
    b.snap = 16.;
    let start = P::new(30., 16.);
    down(&mut b, start);
    let view = b.view;
    assert!(!b.drag(view.to_screen(start) + P::new(1., 0.)));
    assert!(b.drag(view.to_screen(start + P::new(16., 0.))));
    for x in 13..19 {
        assert!(!b.drag(view.to_screen(start + P::new(x as f32, 0.))));
    }
    assert!(b.drag(view.to_screen(start + P::new(25., 0.))));
    assert!(!b.history.can_undo());
    let end = view.to_screen(start + P::new(31., 0.));
    assert_eq!(b.input(CanvasInput::Up(end)), Some(GraphEvent::Changed));
    assert!(b.history.undo());
    assert!(!b.history.undo());
    Ok(())
}

#[test]
fn live_node_and_both_wire_ends_track_subpixel_drags() -> Result<(), GraphError> {
    let left = edge(1, 2);
    let right = edge(2, 3);
    for zoom in [0.5, 1., 2.] {
        let mut doc = sample()?;
        doc.apply(GraphEdit::Connect(left.clone()))?;
        doc.apply(GraphEdit::Connect(right.clone()))?;
        let mut b = Board::new(doc);
        b.input(CanvasInput::Resize(P::new(1200., 760.)));
        b.view.zoom_at(P::new(600., 380.), zoom / b.view.scale());
        let start = P::new(399.25, 14.75);
        down(&mut b, start);
        let base = b.view.to_screen(P::new(320., 0.));
        let grab = b.view.to_screen(start);
        let mut end = grab;
        for index in 0..3600 {
            let phase = (index as f32 / 3600.) * std::f32::consts::TAU * 3.;
            let (sin, cos) = phase.sin_cos();
            let delta = P::new(32. + 150. * sin, 86. * sin * cos * 2.);
            end = grab + delta;
            b.input(CanvasInput::Drag(end));
            let node = b.history.graph.node(2).ok_or(GraphError::MissingNode(2))?;
            let displayed = b.view.to_screen(b.position(node));
            let expected = base + delta;
            let curve = |link: &GraphLink| {
                geometry::link_curve(link, &b.history.graph, &b.view, |n| b.position(n))
                    .ok_or(GraphError::MissingLink)
            };
            let incoming = curve(&left)?.0[3];
            let outgoing = curve(&right)?.0[0];
            for error in [
                displayed - expected,
                incoming - (expected + P::new(0., 59.) * zoom),
                outgoing - (expected + P::new(196., 59.) * zoom),
            ] {
                // Even on a 2x display the geometry error must stay below one pixel.
                assert!(error.length() * 2. <= 1.);
            }
        }
        assert!(!b.history.can_undo());
        assert_eq!(b.input(CanvasInput::Up(end)), Some(GraphEvent::Changed));
        assert!(b.history.undo());
        assert!(!b.history.undo());
    }
    Ok(())
}

#[test]
fn scaled_drag_snaps_once_and_escape_preserves_document() -> Result<(), GraphError> {
    let mut b = board()?;
    b.snap = 16.;
    let original = b.history.graph.clone();
    down(&mut b, P::new(30., 16.));
    for x in 1..=30 {
        b.input(CanvasInput::Drag(
            b.view.to_screen(P::new(30. + x as f32, 32.)),
        ));
    }
    assert_eq!(b.history.graph, original);
    let at = b.view.to_screen(P::new(60., 32.));
    assert_eq!(b.input(CanvasInput::Up(at)), Some(GraphEvent::Changed));
    assert_eq!(
        b.history.graph.node(1).map(|n| n.position),
        Some(P::new(32., 16.))
    );
    assert!(b.history.undo());
    assert!(!b.history.undo());
    down(&mut b, P::new(30., 16.));
    b.input(CanvasInput::Drag(at));
    b.input(CanvasInput::Cancel);
    b.input(CanvasInput::Up(at));
    assert_eq!(b.history.graph, original);
    Ok(())
}

#[test]
fn ports_and_curves_share_geometry_at_any_zoom() -> Result<(), GraphError> {
    let mut b = board()?;
    b.view.zoom_at(P::new(150., 100.), 1.75);
    let a = Port {
        id: 1,
        output: true,
        index: 0,
    }
    .anchor(P::ZERO);
    let d = Port {
        id: 2,
        output: false,
        index: 0,
    }
    .anchor(P::new(320., 0.));
    down(&mut b, d);
    let event = b.input(CanvasInput::Up(b.view.to_screen(a)));
    assert_eq!(event, Some(GraphEvent::Changed));
    let at = b.view.to_screen((a + d) * 0.5);
    assert!(
        matches!(hit(&b.history.graph,&b.view,at,0.,&None),Hit::Select(GraphSelection::Link(e)) if e==edge(1,2))
    );
    down(&mut b, a);
    assert_eq!(
        b.input(CanvasInput::Up(b.view.to_screen(d))),
        Some(GraphEvent::Rejected(GraphError::DuplicateLink))
    );
    Ok(())
}

#[test]
fn read_only_allows_selection_and_pan_but_no_edits() -> Result<(), GraphError> {
    let mut b = board()?;
    b.read_only = true;
    let before = b.history.graph.clone();
    down(&mut b, P::new(42., 15.));
    assert_eq!(b.selected, Some(GraphSelection::Node(1)));
    b.input(CanvasInput::Up(P::ZERO));
    assert_eq!(b.edit(GraphEdit::Remove(1)), Err(GraphError::ReadOnly));
    let prev = b.view.offset();
    down(&mut b, P::new(0., -50.));
    b.input(CanvasInput::Up(P::ZERO));
    assert_ne!(prev, b.view.offset());
    assert_eq!(b.history.graph, before);
    Ok(())
}

#[test]
fn placement_and_reveal_keep_new_nodes_visible_without_overlaps() -> Result<(), GraphError> {
    let mut graph = GraphDocument::new();
    let mut view = CanvasViewport::default();
    view.handle(CanvasInput::Resize(P::new(640., 340.)));
    view.zoom_at(P::new(120., 90.), 1.4);
    for id in 0..40 {
        let mut node = GraphNode::new(id, "Step", P::ZERO).input("x").output("y");
        let size = geometry::extent(&node, 28.);
        node.position = geometry::free_position(&graph, &view, &node, 28., 16.);
        let p = node.position;
        assert_eq!(p, p.snapped(16.));
        assert!(
            graph
                .nodes()
                .all(|other| (p.x - other.position.x).abs() >= size.x + 16.
                    || (p.y - other.position.y).abs() >= size.y + 16.)
        );
        view.reveal(p, size, 12.);
        let start = view.to_screen(p);
        let end = view.to_screen(p + size);
        assert!(start.x > 11.9 && start.y > 11.9 && end.x < 628.1 && end.y < 328.1);
        assert_eq!(view.scale(), 1.4);
        graph.apply(GraphEdit::Insert(node))?;
    }
    Ok(())
}
#[test]
fn reveal_handles_small_or_unmeasured_windows_and_preserves_zoom() {
    let mut view = CanvasViewport::default();
    let size = P::new(180., 120.);
    assert!(!view.reveal(P::ZERO, size, 12.));
    view.handle(CanvasInput::Resize(P::new(80., 100.)));
    assert!(view.reveal(P::ZERO, size, 12.));
    assert_eq!(view.center(), size * 0.5);
    assert!(!view.reveal(P::ZERO, size, 12.));
}

#[test]
fn drag_can_finish_outside_and_pointer_loss_cancels_pan() -> Result<(), GraphError> {
    let mut b = board()?;
    let start = P::new(30., 16.);
    down(&mut b, start);
    let end = P::new(1032., 614.);
    let target = b.view.to_world(end) - start;
    assert_eq!(b.input(CanvasInput::Up(end)), Some(GraphEvent::Changed));
    let pos = b
        .history
        .graph
        .node(1)
        .ok_or(GraphError::MissingNode(1))?
        .position;
    assert!((pos - target).length() < 0.01);
    assert!(b.history.undo());
    let corner = P::new(1., 1.);
    b.input(CanvasInput::Down {
        at: corner,
        clicks: 1,
    });
    assert!(b.view.dragging());
    b.input(CanvasInput::Cancel);
    let zoom = b.view.scale();
    b.input(CanvasInput::Zoom {
        at: corner,
        factor: 0.8,
    });
    assert!(!b.view.dragging() && b.view.scale() < zoom);
    Ok(())
}

#[test]
fn wire_segments_are_continuous_and_bounded() {
    use super::geometry::Curve;
    for end in [
        P::new(600., 0.),
        P::new(-450., 700.),
        P::new(10_000., -10_000.),
    ] {
        let mut prev = P::ZERO;
        let mut count = 0;
        Curve::new(P::ZERO, end, 1.).segments(|a, b| {
            assert_eq!(prev, a);
            prev = b;
            count += 1;
            false
        });
        assert_eq!(prev, end);
        assert!((1..=32).contains(&count));
        if end.y == 0. {
            assert_eq!(count, 1);
        }
    }
    // Curve bend scales linearly with viewport zoom so zooming out never balloons wires.
    let c1 = Curve::new(P::ZERO, P::new(40., 80.), 1.);
    let c_half = Curve::new(P::ZERO, P::new(20., 40.), 0.5);
    assert!((c1.0[1].x * 0.5 - c_half.0[1].x).abs() < 0.001);
}
