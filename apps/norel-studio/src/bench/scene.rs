//! Drive the same GPUI event path and focus targets as the interactive controls.
use super::{
    Scenario,
    fixtures::{CENTER, CENTER_G4, ROW, ROW_S4, graph, graph_500, source, source_100k},
    schedule::Action,
};
use gpui_kit::{
    App, AppContext as _, Entity, Focusable as _, Keystroke, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, ScrollDelta, ScrollEvent, Window,
    point, px,
};
use norel_ui::{
    CanvasPoint as P, CodeLanguage, GraphEvent, GraphLink, GraphSelection, NorelCodeEditor,
    NorelNodeEditor,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone)]
pub(super) enum Scene {
    Editor(Entity<NorelCodeEditor>, Scenario),
    Graph(Entity<NorelNodeEditor>, Rc<Cell<usize>>, Scenario),
}

#[derive(Default)]
pub(super) struct Driver {
    center: u64,
    scale: f32,
    origin: P,
    grab: P,
    pub delta: Cell<P>,
    anchors: Vec<(GraphLink, P)>,
}

impl Scene {
    pub fn new(scenario: Scenario, w: &mut Window, cx: &mut App) -> Result<Self, String> {
        if !scenario.is_graph() {
            let text = if scenario == Scenario::S4 {
                source_100k()
            } else {
                source()
            };
            return Ok(Self::Editor(
                cx.new(|cx| NorelCodeEditor::new(text, CodeLanguage::Rust, w, cx)),
                scenario,
            ));
        }
        let doc = if scenario == Scenario::G1 {
            graph()
        } else {
            graph_500()
        }
        .map_err(|e| e.to_string())?;
        let graph = cx.new(|cx| NorelNodeEditor::new(doc, cx));
        let count = Rc::new(Cell::new(0));
        let changes = count.clone();
        cx.subscribe(&graph, move |_, event, _| {
            if matches!(event, GraphEvent::Changed) {
                changes.set(changes.get() + 1);
            }
        })
        .detach();
        Ok(Self::Graph(graph, count, scenario))
    }

    pub fn prepare(&self, w: &mut Window, cx: &mut App) {
        match self {
            Self::Editor(code, scenario) => code.update(cx, |e, cx| {
                let row = if *scenario == Scenario::S4 {
                    ROW_S4
                } else {
                    ROW
                };
                e.go_to(row, 12, w, cx);
                e.state().update(cx, |s, cx| {
                    if let Some(height) = s.line_height() {
                        s.set_scroll_y_f64(-f64::from(row - 8) * f64::from(f32::from(height)), cx);
                    }
                });
            }),
            Self::Graph(graph, _, scenario) => graph.update(cx, |g, cx| {
                if g.can_undo() {
                    g.undo(cx);
                }
                if *scenario == Scenario::G4Fit {
                    g.fit(cx);
                } else {
                    g.zoom(g.viewport().scale().recip(), cx);
                }
            }),
        }
    }

    pub fn begin(&self, w: &mut Window, cx: &mut App) -> Result<Driver, String> {
        let mut driver = Driver::default();
        match self {
            Self::Editor(code, scenario) => {
                let target_row = if *scenario == Scenario::S4 {
                    ROW_S4
                } else {
                    ROW
                };
                let code = code.read(cx);
                let state = code.state().read(cx);
                let line = f32::from(state.line_height().ok_or("editor has no layout")?);
                let row = (-state.scroll_y_f64() / f64::from(line)) as u32;
                if code.soft_wrap()
                    || code.zoom_percent() != 100
                    || !code.focus_handle(cx).is_focused(w)
                    || state.cursor_position().line != target_row
                    || !state.selected_range().is_empty()
                    || row.abs_diff(target_row) > 100
                {
                    return Err(format!("editor not ready, first row {row}"));
                }
                let p = state.input_bounds().center();
                driver.grab = P::new(p.x.into(), p.y.into());
            }
            Self::Graph(graph, count, scenario) => {
                let center = if *scenario == Scenario::G1 {
                    CENTER
                } else {
                    CENTER_G4
                };
                let g = graph.read(cx);
                let view = g.viewport();
                let scale_ok = if *scenario == Scenario::G4Fit {
                    view.scale() > 0.05 && view.scale() <= 1.0
                } else {
                    (view.scale() - 1.).abs() <= 0.001
                };
                if !scale_ok || g.can_undo() || view.size().x <= 0. {
                    return Err("graph viewport or history not reset".into());
                }
                count.set(0);
                driver.center = center;
                driver.scale = view.scale();
                driver.origin = g.display_position(center).ok_or("missing drag node")?;
                let p = view.to_screen(driver.origin + P::new(98., 18.));
                // The root and the graph have symmetric insets, including fractional DPI.
                let size = w.viewport_size();
                let inset = (P::new(size.width.into(), size.height.into()) - view.size()) * 0.5;
                driver.grab = p + inset;
                for edge in g
                    .document()
                    .links()
                    .filter(|e| e.from == center || e.to == center)
                {
                    driver.anchors.push((
                        edge.clone(),
                        endpoint(g, edge, center).ok_or("missing port")?,
                    ));
                }
                if driver.anchors.len() != 4 {
                    return Err("invalid center degree".into());
                }
            }
        }
        let position = screen(driver.grab);
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                ..Default::default()
            }),
            cx,
        );
        if let Self::Graph(graph, _, _) = self {
            w.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    position,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            if graph.read(cx).selection() != Some(&GraphSelection::Node(driver.center)) {
                return Err("drag missed the node header".into());
            }
        }
        Ok(driver)
    }

    pub fn finish(&self, driver: &Driver, w: &mut Window, cx: &mut App) {
        if matches!(self, Self::Graph(..)) {
            w.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    position: screen(driver.grab + driver.delta.get()),
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
        }
    }

    pub fn verify(&self, driver: &Driver, w: &mut Window, cx: &mut App) -> Result<(), String> {
        match self {
            Self::Editor(e, scenario) => {
                let e = e.read(cx);
                let text_ok = if *scenario == Scenario::S4 {
                    !e.is_dirty(cx)
                } else {
                    e.text(cx) == source()
                };
                if !e.focus_handle(cx).is_focused(w) || !text_ok {
                    return Err("focus lost or unbalanced edits".into());
                }
            }
            Self::Graph(graph, count, _) => {
                let g = graph.read(cx);
                if count.get() != 1
                    || !g.can_undo()
                    || driver
                        .error(g)
                        .is_none_or(|(n, l)| n.max(l) * w.scale_factor() > 1.)
                {
                    return Err("drag did not commit exactly once at the final pointer".into());
                }
                graph.update(cx, |g, cx| g.undo(cx));
                let g = graph.read(cx);
                if g.can_undo() || g.display_position(driver.center) != Some(driver.origin) {
                    return Err("one undo did not restore the initial graph".into());
                }
            }
        }
        Ok(())
    }
}

fn endpoint(g: &NorelNodeEditor, edge: &GraphLink, center: u64) -> Option<P> {
    let (a, b) = g.link_endpoints(edge)?;
    Some(if edge.from == center { a } else { b })
}

fn screen(p: P) -> Point<Pixels> {
    point(px(p.x), px(p.y))
}

impl Driver {
    pub fn dispatch(&self, action: Action, w: &mut Window, cx: &mut App) -> Result<(), String> {
        if !w.is_window_active() {
            return Err("inactive window".into());
        }
        match action {
            Action::Wheel(lines) => {
                w.dispatch_event(
                    PlatformInput::Scroll(ScrollEvent {
                        position: screen(self.grab),
                        delta: ScrollDelta::Lines(point(0., lines)),
                        ..Default::default()
                    }),
                    cx,
                );
            }
            Action::Key(key) => {
                if !w.dispatch_keystroke(Keystroke::parse(key).map_err(|e| e.to_string())?, cx) {
                    return Err(format!("unhandled keystroke {key}"));
                }
            }
            Action::Drag(t) => {
                // Start just past the 2px click-vs-drag threshold so the 15s ramp never
                // creates an artificial ~58ms idle gap before the first drag paint, then
                // enter the 3-loop orbit and release 32px from origin so commit+undo is non-noop.
                let phase = t * 3. * std::f32::consts::TAU;
                let ramp = (0.08 + t * 12.).min(1.);
                self.delta.set(P::new(
                    (32. + 150. * phase.sin()) * ramp,
                    86. * (phase * 2.).sin() * ramp,
                ));
                w.dispatch_event(
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position: screen(self.grab + self.delta.get()),
                        pressed_button: Some(MouseButton::Left),
                        ..Default::default()
                    }),
                    cx,
                );
            }
        }
        Ok(())
    }

    pub fn center(&self) -> u64 {
        self.center
    }

    pub fn error(&self, g: &NorelNodeEditor) -> Option<(f32, f32)> {
        // The library treats displacements below two logical pixels as a click.
        let delta = if self.delta.get().length() < 2. {
            P::ZERO
        } else {
            self.delta.get()
        };
        let scale = self.scale.max(0.05);
        let world_delta = delta * scale.recip();
        let node = (g.display_position(self.center)? - self.origin - world_delta).length() * scale;
        let mut wire = 0_f32;
        for (edge, start) in &self.anchors {
            // link_endpoints already returns logical screen coordinates.
            wire = wire.max((endpoint(g, edge, self.center)? - *start - delta).length());
        }
        Some((node, wire))
    }
}
