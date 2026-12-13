//! Desktop-only smoke test. Deliver native GPUI input to the actual hitboxes and inspect results.
#[path = "render_editor_check.rs"]
mod editor_checks;
use editor_checks::{SOURCE, editor_step};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, Keystroke, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, PlatformInput, Point, Render,
    ScrollDelta, ScrollEvent, Styled as _, Window, div, point, px, size,
};
use norel_design::{DesignConfig, DesignPreset};
use norel_ui::{
    CanvasPoint as P, CodeEditorEvent, CodeLanguage, GraphDocument, GraphEdit, GraphError,
    GraphNode, MarkdownState, NorelCodeEditor, NorelMarkdown, NorelNodeEditor, NorelRoot,
    detect_host_capabilities, frameless_window_options, init_norel_ui,
};
use std::{cell::Cell, process::ExitCode, rc::Rc, time::Duration};

struct Probe {
    editor: Entity<NorelNodeEditor>,
    text: Entity<MarkdownState>,
    code: Option<Entity<NorelCodeEditor>>,
}
impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if let Some(editor) = &self.code {
            return div().size_full().p(px(24.)).child(editor.clone());
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(32.))
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .h(px(400.))
                    .child(self.editor.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .child(NorelMarkdown::from_state(&self.text).scrollable(true)),
            )
    }
}

fn graph() -> Result<GraphDocument, GraphError> {
    let mut doc = GraphDocument::new();
    doc.apply(GraphEdit::Insert(
        GraphNode::new(1, "Sender", P::ZERO).output("out"),
    ))?;
    doc.apply(GraphEdit::Insert(
        GraphNode::new(2, "Receiver", P::new(320., 0.)).input("in"),
    ))?;
    Ok(doc)
}

pub(crate) fn check(config: DesignConfig) -> ExitCode {
    let Ok(doc) = graph() else {
        return ExitCode::FAILURE;
    };
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            let caps = detect_host_capabilities();
            let preset = DesignPreset::resolve(config.clone(), caps);
            init_norel_ui(cx, config, caps);
            let mut opts = frameless_window_options(
                "Norel renderer checks",
                &preset,
                size(px(864.), px(680.)),
                cx,
            );
            opts.focus = true;
            let registry = crate::build_studio_command_registry();
            crate::bind_standard_norel_keys(&registry, cx);
            crate::bind_studio_slice4_keys(&registry, cx);
            let probe = cx.new(|cx| Probe {
                code: None,
                editor: cx.new(|cx| NorelNodeEditor::new(doc, cx)),
                text: cx.new(|cx| MarkdownState::markdown("## Streaming\n\n**First", cx)),
            });
            let view = probe.clone();
            let open_task = cx.open_window(opts, move |w, cx| NorelRoot::wrap(view, w, cx));
            cx.spawn(async move |cx| {
                let Ok(handle) = open_task.await else {
                    eprintln!("Could not open renderer test window");
                    cx.update(|cx| cx.quit());
                    return;
                };
                // Dispatching input can update the root. Borrow only the window here.
                let handle: gpui_kit::AnyWindowHandle = handle.into();
                for step in 0..30 {
                    cx.background_executor()
                        .timer(Duration::from_millis(240))
                        .await;
                    let ok = handle.update(cx, |_, w, cx| run_step(step, &probe, w, cx));
                    if !matches!(ok, Ok(Ok(()))) {
                        eprintln!("Renderer check failed at step {step}: {ok:?}");
                        cx.update(|cx| cx.quit());
                        return;
                    }
                }
                println!("Native Markdown, canvas and code editor interactions PASS");
                result.set(true);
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

fn drag(start: Point<Pixels>, end: Point<Pixels>, w: &mut Window, cx: &mut App) {
    let button = MouseButton::Left;
    for event in [
        PlatformInput::MouseMove(MouseMoveEvent {
            position: start,
            ..Default::default()
        }),
        PlatformInput::MouseDown(MouseDownEvent {
            position: start,
            button,
            click_count: 1,
            ..Default::default()
        }),
        PlatformInput::MouseMove(MouseMoveEvent {
            position: end,
            pressed_button: Some(button),
            ..Default::default()
        }),
        PlatformInput::MouseUp(MouseUpEvent {
            position: end,
            button,
            click_count: 1,
            ..Default::default()
        }),
    ] {
        w.dispatch_event(event, cx);
    }
}

fn run_step(
    step: usize,
    probe: &Entity<Probe>,
    w: &mut Window,
    cx: &mut App,
) -> Result<(), String> {
    if let Some(code) = probe.read(cx).code.clone() {
        return editor_step(step, &code, w, cx);
    }
    let editor = probe.read(cx).editor.clone();
    let text = probe.read(cx).text.clone();
    let view = editor.read(cx).viewport();
    let pos = |x, y| {
        let p = view.to_screen(P::new(x, y));
        point(px(p.x + 33.), px(p.y + 33.))
    };
    let graph = editor.read(cx).document();
    let p = graph.node(1).ok_or("missing node")?.position;
    let links = graph.links().len();
    match step {
        0 if view.size().x > 0. => {
            text.update(cx, |t, cx| {
                t.push_str(" line**\n\n- [ ] 任务\n\n```rust\nlet n = 1;\n```", cx)
            });
            w.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: pos(250., 40.),
                    delta: ScrollDelta::Lines(point(0., 1.)),
                    ..Default::default()
                }),
                cx,
            );
        }
        1 if view.scale() > (view.size().x - 72.) / 516. => {
            // Match the public editor's card width, header, inset and half-row height.
            drag(pos(196., 59.), pos(320., 59.), w, cx);
        }
        // Release over the Markdown sibling, beyond the 400px graph viewport.
        2 if links == 1 => drag(pos(50., 15.), point(pos(66., 15.).x, px(456.)), w, cx),
        3 if (p.x - 16.).abs() < 0.1 && p.y > 50. => {
            let undo = Keystroke::parse("ctrl-z").map_err(|e| e.to_string())?;
            w.dispatch_keystroke(undo, cx);
        }
        4 if p == P::ZERO && links == 1 => {
            let undo = Keystroke::parse("ctrl-z").map_err(|e| e.to_string())?;
            w.dispatch_keystroke(undo, cx);
        }
        5 if links == 0 => {
            let rendered = text.read(cx).rendered_text();
            if !rendered.as_str().contains("First line")
                || !rendered.as_str().contains("任务")
                || rendered.as_str().contains("**")
            {
                return Err(format!("Unexpected Markdown {rendered:?}"));
            }
            text.update(cx, |t, cx| t.set_text("## Updated", cx));
        }
        6 if text.read(cx).rendered_text().as_str().trim() == "Updated" => {
            probe.update(cx, |this, cx| {
                let code = cx.new(|cx| NorelCodeEditor::new(SOURCE, CodeLanguage::Rust, w, cx));
                cx.subscribe(&code, |_, editor, event, cx| {
                    if let CodeEditorEvent::SaveRequested(value) = event {
                        editor.update(cx, |e, cx| e.mark_saved(value.clone(), cx));
                    }
                })
                .detach();
                this.code = Some(code);
                cx.notify();
            });
        }
        _ => {
            return Err(format!(
                "view={view:?}, links={links}, position={p:?}, selection={:?}",
                editor.read(cx).selection()
            ));
        }
    }
    Ok(())
}
