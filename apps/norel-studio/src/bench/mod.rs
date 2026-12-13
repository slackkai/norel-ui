//! Opt-in, isolated replay window. The normal Studio shell has no sampler or timer.
mod fixtures;
mod scene;
mod schedule;
mod trace;
mod visual;
pub(crate) use visual::Visual;

use crate::cli::StudioCliArgs;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, AsyncApp, Context, Entity, IntoElement, ParentElement as _,
    Render, Styled as _, Window, canvas, div, px, size,
};
use norel_design::DesignPreset;
use norel_ui::{
    NorelRoot, apply_window_backdrop, detect_host_capabilities, frameless_window_options,
    init_norel_ui,
};
use scene::Scene;
pub(crate) use schedule::Scenario;
use std::{
    cell::{Cell, OnceCell, RefCell},
    fs::File,
    io::BufWriter,
    path::Path,
    process::ExitCode,
    rc::Rc,
    time::{Duration, Instant},
};
use trace::Trace;

type Recording = Rc<RefCell<Option<Trace>>>;

struct Probe {
    scene: Option<Scene>,
    recording: Recording,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().relative().size_full().p(px(24.));
        let Some(scene) = self.scene.clone() else {
            return root;
        };
        let recording = self.recording.clone();
        let root = match &scene {
            Scene::Editor(editor, _) => {
                // A retained parent can replay its old canvas while the editor
                // repaints independently. Track the same entity as the content.
                let _input = editor.read(cx).state().read(cx);
                root.child(editor.clone())
            }
            Scene::Graph(graph, _, _) => {
                // Keep Probe subscribed to graph repaints so gpui-fast does not
                // splice the child without re-running the sibling trace canvas.
                let _ = graph.read(cx);
                root.child(graph.clone())
            }
        };
        root.child(
            canvas(
                |_, _, _| (),
                move |_, _, w, cx| {
                    if let Some(trace) = recording.borrow_mut().as_mut() {
                        trace.paint(&scene, w, cx);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
}

struct Replay {
    scenario: Scenario,
    seconds: u64,
    detailed: bool,
    handle: AnyWindowHandle,
    probe: Entity<Probe>,
    scene: Scene,
    recording: Recording,
}

impl Replay {
    async fn play(&self, measure: bool, cx: &mut AsyncApp) -> Result<(), String> {
        let closed = |_| "window closed during replay".to_string();
        let scene = &self.scene;
        self.handle
            .update(cx, |_, w, cx| scene.prepare(w, cx))
            .map_err(closed)?;
        cx.background_executor()
            .timer(Duration::from_millis(350))
            .await;
        let driver = Rc::new(
            self.handle
                .update(cx, |_, w, cx| scene.begin(w, cx))
                .map_err(closed)??,
        );
        let (duration, schedule) = if measure {
            (
                Duration::from_secs(self.seconds),
                self.scenario.schedule(self.seconds),
            )
        } else {
            self.scenario.warmup_schedule(self.seconds)
        };
        let start = if measure {
            let trace = Trace::new(driver.clone(), self.detailed);
            let start = trace.start;
            self.recording.replace(Some(trace));
            self.handle
                .update(cx, |_, w, cx| {
                    self.probe.update(cx, |_, cx| cx.notify());
                    w.refresh();
                })
                .map_err(closed)?;
            start
        } else {
            Instant::now()
        };
        let mut next = 0;
        while let Some(step) = schedule.get(next) {
            let due = Duration::from_micros(step.due_us);
            if due >= duration {
                break;
            }
            sleep_until(start, due, cx).await;
            let i = schedule::next_due(&schedule, next, start.elapsed().as_micros() as u64);
            let step = schedule[i];
            self.handle
                .update(cx, |_, w, cx| {
                    if let Some(trace) = self.recording.borrow_mut().as_mut() {
                        trace.input(i + 1, step);
                    }
                    driver.dispatch(step.action, w, cx)
                })
                .map_err(closed)??;
            next = i + 1;
        }
        sleep_until(start, duration, cx).await;
        self.handle
            .update(cx, |_, w, cx| scene.finish(&driver, w, cx))
            .map_err(closed)?;
        // Capture final deceleration and verify the document after queued notifications.
        cx.background_executor()
            .timer(Duration::from_millis(500))
            .await;
        if measure {
            self.recording
                .borrow()
                .as_ref()
                .ok_or("missing recording")?
                .check(self.scenario)?;
            self.handle
                .update(cx, |_, w, cx| scene.verify(&driver, w, cx))
                .map_err(closed)??;
        }
        Ok(())
    }

    async fn run(&self, file: File, cx: &mut AsyncApp) -> Result<(), String> {
        cx.background_executor()
            .timer(Duration::from_millis(600))
            .await;
        self.play(false, cx).await?;
        let result = self.play(true, cx).await;
        if let Some(trace) = self.recording.take() {
            trace
                .write(
                    self.scenario,
                    self.seconds,
                    result.is_ok(),
                    BufWriter::new(file),
                )
                .map_err(|e| e.to_string())?;
        }
        result
    }
}

async fn sleep_until(start: Instant, due: Duration, cx: &mut AsyncApp) {
    // Sleep coarsely for gaps > 20 ms to stay idle, then yield on a background
    // thread for the short tail so Windows' default 15.625 ms timer tick does
    // not quantize 50 ms or 240 Hz replay deadlines down to 64 Hz.
    const TAIL: Duration = Duration::from_millis(20);
    if let Some(wait) = due.checked_sub(start.elapsed())
        && wait > TAIL
    {
        cx.background_executor().timer(wait - TAIL).await;
    }
    if start.elapsed() < due {
        cx.background_executor()
            .spawn(async move {
                while start.elapsed() < due {
                    std::thread::yield_now();
                }
            })
            .await;
    }
}

pub(super) fn run(args: &StudioCliArgs, scenario: Scenario, path: &Path) -> ExitCode {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        eprintln!("Cannot create directory {}: {e}", parent.display());
        return ExitCode::FAILURE;
    }
    let file = match File::create_new(path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Cannot create {}: {e}", path.display());
            return ExitCode::FAILURE;
        }
    };
    let config = args.config.clone();
    let dimensions = size(px(args.window_width), px(args.window_height));
    let detailed = !args.bench_lite;
    let seconds = if args.bench_quick { 3 } else { 15 };
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            let caps = detect_host_capabilities();
            let preset = DesignPreset::resolve(config.clone(), caps);
            init_norel_ui(cx, config, caps);
            let registry = crate::build_studio_command_registry();
            crate::bind_standard_norel_keys(&registry, cx);
            crate::bind_studio_slice4_keys(&registry, cx);
            let mut opts =
                frameless_window_options("Norel interaction replay", &preset, dimensions, cx);
            opts.focus = true;
            let recording = Recording::default();
            let recorder = recording.clone();
            let ready = Rc::new(OnceCell::new());
            let slot = ready.clone();
            let window_preset = preset.clone();
            let open_task = cx.open_window(opts, move |w, cx| {
                let _ = apply_window_backdrop(&window_preset, w);
                let scene = Scene::new(scenario, w, cx);
                let view = cx.new(|_| Probe {
                    scene: scene.as_ref().ok().cloned(),
                    recording: recorder,
                });
                let _ = slot.set(scene.map(|s| (s, view.clone())));
                NorelRoot::wrap(view, w, cx)
            });
            cx.spawn(async move |cx| {
                let (Ok(handle), Some(Ok((scene, probe)))) = (open_task.await, ready.get()) else {
                    eprintln!("Could not initialize {scenario:?} replay");
                    cx.update(|cx| cx.quit());
                    return;
                };
                cx.update(|cx| cx.activate(true));
                let replay = Replay {
                    scenario,
                    seconds,
                    scene: scene.clone(),
                    probe: probe.clone(),
                    detailed,
                    handle: handle.into(),
                    recording,
                };
                match replay.run(file, cx).await {
                    Ok(()) => result.set(true),
                    Err(e) => eprintln!("{scenario:?} replay failed: {e}"),
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    if passed.get() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
