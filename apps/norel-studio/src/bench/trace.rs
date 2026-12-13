//! Observe existing paints only. No timers, notifications, I/O or per-paint allocation.
use super::{
    Scenario,
    scene::{Driver, Scene},
    schedule::{Action, Step},
};
use gpui_kit::{App, Bounds, Focusable as _, Window, point, px, size};
use std::{
    io::{self, Write},
    rc::Rc,
    time::Instant,
};

pub(super) struct Trace {
    pub start: Instant,
    driver: Rc<Driver>,
    detailed: bool,
    seq: usize,
    rows: Vec<Row>,
    active: bool,
}

#[derive(Default)]
struct Row {
    us: u64,
    seq: usize,
    action: Option<Step>,
    scale: f32,
    y: Option<f64>,
    target: Option<f64>,
    top_row: Option<u32>,
    cursor: Option<usize>,
    x_px: Option<f32>,
    y_px: Option<f32>,
    accent_error_px: Option<f32>,
    node_error_px: Option<f32>,
    wire_error_px: Option<f32>,
}

impl Trace {
    pub fn new(driver: Rc<Driver>, detailed: bool) -> Self {
        let rows = Vec::with_capacity(10_000);
        Self {
            start: Instant::now(),
            driver,
            detailed,
            rows,
            seq: 0,
            active: true,
        }
    }

    pub fn input(&mut self, seq: usize, step: Step) {
        self.seq = seq;
        self.rows.push(Row {
            us: self.start.elapsed().as_micros() as u64,
            seq,
            action: Some(step),
            ..Row::default()
        });
    }

    pub fn paint(&mut self, scene: &Scene, w: &Window, cx: &App) {
        let scale = w.scale_factor();
        let mut row = Row {
            us: self.start.elapsed().as_micros() as u64,
            seq: self.seq,
            scale,
            ..Row::default()
        };
        self.active &= w.is_window_active();
        match scene {
            Scene::Editor(e, _) => {
                let e = e.read(cx);
                let s = e.state().read(cx);
                self.active &= e.focus_handle(cx).is_focused(w);
                let offset = s.scroll_y_f64();
                row.y = Some(offset);
                row.target = e.scroll_target_y();
                row.top_row = s
                    .line_height()
                    .map(|h| (-offset / f64::from(f32::from(h))) as u32);
                row.cursor = Some(s.cursor());
                if self.detailed
                    && let Some(geo) = s.prepaint_caret_geometry()
                {
                    let raw = geo.cursor_bounds();
                    let snapped = Bounds::new(
                        point((raw.origin.x * scale).round() / scale, raw.origin.y),
                        size(
                            (raw.size.width * scale).round().max(px(1.)) / scale,
                            raw.size.height,
                        ),
                    );
                    let center = snapped.center();
                    row.x_px = Some(f32::from(center.x) * scale);
                    row.y_px = Some(f32::from(center.y) * scale);
                    if let Some(accent) = e.caret_accent_center() {
                        let d = accent - center;
                        row.accent_error_px = Some(f32::from(d.x).hypot(d.y.into()) * scale);
                    }
                }
            }
            Scene::Graph(g, _, _) => {
                let g = g.read(cx);
                self.active &= g.focus_handle(cx).is_focused(w);
                if let Some(pos) = g.display_position(self.driver.center()) {
                    let p = g.viewport().to_screen(pos);
                    row.x_px = Some(p.x * scale);
                    row.y_px = Some(p.y * scale);
                }
                if self.detailed
                    && let Some((node, wire)) = self.driver.error(g)
                {
                    row.node_error_px = Some(node * scale);
                    row.wire_error_px = Some(wire * scale);
                }
            }
        }
        self.rows.push(row);
    }

    pub fn check(&self, scenario: Scenario) -> Result<(), String> {
        if !self.active {
            return Err("focus lost during measurement".into());
        }
        let mut paints = self.rows.iter().filter(|r| r.action.is_none());
        let first = paints.next().ok_or("no paints recorded")?;
        let moved = paints.any(|r| match scenario {
            Scenario::S1 | Scenario::S4 => r.y != first.y,
            Scenario::C1 => r.cursor != first.cursor && (!self.detailed || r.x_px.is_some()),
            Scenario::G1 | Scenario::G4 | Scenario::G4Fit => {
                r.x_px != first.x_px && (!self.detailed || r.wire_error_px.is_some())
            }
        });
        if !moved {
            return Err("no visible change during replay".into());
        }
        Ok(())
    }

    pub fn write(
        &self,
        scenario: Scenario,
        seconds: u64,
        valid: bool,
        mut out: impl Write,
    ) -> io::Result<()> {
        writeln!(
            out,
            "scenario,seconds,valid,detailed,kind,us,seq,due_us,action,scale,scroll_y,target_y,top_row,cursor_byte,x_px,y_px,accent_error_px,node_error_px,wire_error_px"
        )?;
        for row in &self.rows {
            let (kind, due, name) = match row.action {
                Some(step) => (
                    "input",
                    Some(step.due_us),
                    match step.action {
                        Action::Key(k) => k,
                        Action::Wheel(d) if d < 0. => "down",
                        Action::Wheel(_) => "up",
                        Action::Drag(_) => "drag",
                    },
                ),
                None => ("paint", None, ""),
            };
            writeln!(
                out,
                "{scenario:?},{seconds},{valid},{},{kind},{},{},{},{name},{},{},{},{},{},{},{},{},{},{}",
                self.detailed,
                row.us,
                row.seq,
                field(due),
                field(row.action.is_none().then_some(row.scale)),
                field(row.y),
                field(row.target),
                field(row.top_row),
                field(row.cursor),
                field(row.x_px),
                field(row.y_px),
                field(row.accent_error_px),
                field(row.node_error_px),
                field(row.wire_error_px)
            )?;
        }
        out.flush()
    }
}

fn field(v: Option<impl ToString>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}
