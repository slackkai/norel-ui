//! Native keyboard, undo history, viewport and folded search checks.
use super::*;

pub(super) const SOURCE: &str = "let 名 = 42;\nlet x = 42;";

fn key(spec: &'static str, w: &mut Window, cx: &mut App) -> Result<(), String> {
    w.dispatch_keystroke(Keystroke::parse(spec).map_err(|e| e.to_string())?, cx);
    Ok(())
}

pub(super) fn editor_step(
    step: usize,
    code: &Entity<NorelCodeEditor>,
    w: &mut Window,
    cx: &mut App,
) -> Result<(), String> {
    use gpui_kit::EntityInputHandler as _;
    use norel_ui::LineCommand;
    if step >= 24 {
        return check_folded_search(step, code, w, cx);
    }
    if step >= 18 {
        return check_editor_view(step, code, w, cx);
    }
    let state = code.read(cx).state().clone();
    let source = code.read(cx).text(cx);
    let dirty = code.read(cx).is_dirty(cx);
    match step {
        7 if source == SOURCE && !dirty => {
            code.update(cx, |editor, cx| editor.go_to(0, 4, w, cx));
            key("ctrl-/", w, cx)?;
        }
        8 if source == format!("// {SOURCE}") && dirty && code.read(cx).selection(cx) == (7..7) => {
            key("ctrl-z", w, cx)?
        }
        9 if source == SOURCE && !dirty && code.read(cx).selection(cx) == (4..4) => {
            key("ctrl-y", w, cx)?
        }
        10 if source.starts_with("// ") && dirty && code.read(cx).selection(cx) == (7..7) => {
            key("ctrl-s", w, cx)?
        }
        11 if !dirty => {
            let at = source.find("42").ok_or("missing seed")?;
            code.update(cx, |editor, cx| editor.select(at..at + 2, cx));
            key("ctrl-f", w, cx)?;
        }
        12 if code.read(cx).find_open(cx) && state.read(cx).search_session().matcher.len() == 2 => {
            key("ctrl-h", w, cx)?;
        }
        13 if code.read(cx).find_open(cx) && !dirty => {
            key("7", w, cx)?;
            key("7", w, cx)?;
            key("ctrl-enter", w, cx)?;
        }
        14 if source.matches("77").count() == 2 && dirty => key("escape", w, cx)?,
        15 if !code.read(cx).find_open(cx) && source.matches("77").count() == 2 && dirty => {
            code.update(cx, |editor, cx| {
                editor.go_to(1, 0, w, cx);
                editor.set_read_only(true, cx);
                editor.set_soft_wrap(true, w, cx);
            });
            key("ctrl-d", w, cx)?;
        }
        16 if source == format!("// {SOURCE}").replace("42", "77")
            && !state.read(cx).is_editable() =>
        {
            code.update(cx, |editor, cx| {
                editor.set_read_only(false, cx);
                editor.load("a🦀", CodeLanguage::Python, w, cx);
                editor.go_to(0, 2, w, cx);
            });
            state.update(cx, |s, cx| {
                s.replace_and_mark_text_in_range(None, "zhong", None, w, cx)
            });
            if code.update(cx, |editor, cx| {
                editor.edit_lines(LineCommand::Duplicate, w, cx)
            }) {
                return Err("unexpected command during composition".into());
            }
            state.update(cx, |s, cx| s.replace_text_in_range(None, "中", w, cx));
        }
        17 if source == "a🦀中" && dirty && !state.read(cx).is_composing() => {
            code.update(cx, |editor, cx| {
                editor.set_soft_wrap(false, w, cx);
                editor.load("let n = 42;\n".repeat(128), CodeLanguage::Rust, w, cx);
                editor.go_to(0, 0, w, cx);
            });
        }
        _ => {
            return Err(format!(
                "source={source:?} dirty={dirty} selection={:?}",
                code.read(cx).selection(cx)
            ));
        }
    }
    Ok(())
}

fn check_editor_view(
    step: usize,
    code: &Entity<NorelCodeEditor>,
    w: &mut Window,
    cx: &mut App,
) -> Result<(), String> {
    let editor = code.read(cx);
    if editor.is_dirty(cx) {
        return Err("View settings modified the document".into());
    }
    let state = editor.state().clone();
    let input = state.read(cx);
    let line = f64::from(f32::from(input.line_height().ok_or("Missing layout")?));
    let first_row = -input.scroll_y_f64() / line;
    // Exercise non-integral offsets well away from the first and last rows.
    const ANCHOR: f64 = 42.5;
    let anchored = (first_row - ANCHOR).abs() < 0.05;
    match step {
        18 => {
            if !w.is_window_active() {
                return Err("Renderer probe must be active for wheel input".into());
            }
            let position = input.input_bounds().center();
            w.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    ..Default::default()
                }),
                cx,
            );
            w.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position,
                    delta: ScrollDelta::Lines(point(0., -3.)),
                    ..Default::default()
                }),
                cx,
            );
        }
        19 if first_row > 0. => state.update(cx, |s, cx| s.set_scroll_y_f64(-ANCHOR * line, cx)),
        20 if anchored => {
            let position = input.input_bounds().center();
            w.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(0.), px(-48.))),
                    modifiers: gpui_kit::Modifiers {
                        control: true,
                        ..Default::default()
                    },
                    ..Default::default()
                }),
                cx,
            );
        }
        21 if anchored && editor.zoom_percent() == 90 => {
            let position = input.input_bounds().center();
            w.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    ..Default::default()
                }),
                cx,
            );
            w.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position,
                    delta: ScrollDelta::Lines(point(0., 1.)),
                    modifiers: gpui_kit::Modifiers {
                        control: true,
                        ..Default::default()
                    },
                    ..Default::default()
                }),
                cx,
            );
        }
        22 if anchored && editor.zoom_percent() == 100 => key("ctrl-=", w, cx)?,
        23 if anchored && editor.zoom_percent() == 110 => {
            key("ctrl-0", w, cx)?;
            key("alt-z", w, cx)?;
        }

        _ => {
            return Err(format!(
                "Unexpected view: row={first_row}, zoom={}, wrap={}",
                editor.zoom_percent(),
                editor.soft_wrap()
            ));
        }
    }
    Ok(())
}

fn check_folded_search(
    step: usize,
    code: &Entity<NorelCodeEditor>,
    w: &mut Window,
    cx: &mut App,
) -> Result<(), String> {
    const DOCUMENT: &str = "// needle\nfn outer() {\n    if ready {\n        needle();\n    }\n}\nfn other() {\n    skip();\n}";
    let editor = code.read(cx);
    let state = editor.state().read(cx);
    let folded = state.display_map().folded_ranges().len();
    let matches = &state.search_session().matcher;
    if editor.is_dirty(cx) || (step > 24 && editor.text(cx) != DOCUMENT) {
        return Err("Navigation modified the buffer".into());
    }
    match step {
        24 if editor.soft_wrap() && editor.zoom_percent() == 100 => code.update(cx, |e, cx| {
            e.load(DOCUMENT, CodeLanguage::Rust, w, cx);
            e.go_to(0, 0, w, cx);
            e.set_read_only(true, cx);
        }),
        25 if state.fold_candidates().len() == 3 => {
            code.update(cx, |e, cx| {
                e.fold_all(cx);
                e.select(3..9, cx);
            });
            key("ctrl-h", w, cx)?;
        }
        26 if folded == 3 && matches.len() == 2 && !state.is_replaceable() => {
            key("enter", w, cx)?;
        }
        27 if folded == 1 && matches.current() == Some(1) && state.cursor_position().line == 3 => {
            key("shift-enter", w, cx)?;
            key("escape", w, cx)?;
        }
        28 if !editor.find_open(cx) && state.cursor_position().line == 0 => {
            code.update(cx, |e, cx| {
                e.go_to(7, 0, w, cx);
            });
            key("ctrl-shift-[", w, cx)?;
        }
        29 if folded == 1 && state.cursor_position().line == 6 => {
            key("ctrl-shift-]", w, cx)?;
            if !code
                .read(cx)
                .state()
                .read(cx)
                .display_map()
                .folded_ranges()
                .is_empty()
            {
                return Err("Block did not reopen".into());
            }
        }
        _ => {
            return Err(format!(
                "Unexpected fold count {folded} or search index {:?}",
                matches.current()
            ));
        }
    }
    Ok(())
}
