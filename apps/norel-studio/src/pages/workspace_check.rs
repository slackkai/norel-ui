//! Native smoke test. Exercise actual GPUI entities across event-loop ticks.
use super::{PREVIEW, WorkspaceLab};
use gpui_kit::{App, AppContext as _, Entity, Window, px, size};
use norel_design::{DesignConfig, DesignPreset};
use norel_ui::upstream::DockPlacement;
use norel_ui::{
    NorelRoot, WorkspaceSnapshot, detect_host_capabilities, frameless_window_options, init_norel_ui,
};
use std::{
    cell::{Cell, OnceCell},
    process::ExitCode,
    rc::Rc,
    time::Duration,
};

pub(crate) fn verify_windows(config: DesignConfig) -> ExitCode {
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_kit::application()
        // Observe orphan cleanup on the tick after the last native window closes.
        .with_quit_mode(gpui_kit::QuitMode::Explicit)
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            let caps = detect_host_capabilities();
            let preset = DesignPreset::resolve(config.clone(), caps);
            init_norel_ui(cx, config, caps);
            let mut opts = frameless_window_options(
                "Norel workspace check",
                &preset,
                size(px(1120.), px(740.)),
                cx,
            );
            opts.focus = false;
            let lab_slot = Rc::new(OnceCell::new());
            let lab_for_open = lab_slot.clone();
            let open_task = cx.open_window(opts, move |w, cx| {
                let view = cx.new(|cx| WorkspaceLab::new(w, cx));
                let _ = lab_for_open.set(view.clone());
                NorelRoot::wrap(view, w, cx)
            });
            cx.spawn(async move |cx| {
                let (Ok(parent), Some(lab)) = (open_task.await, lab_slot.get().cloned()) else {
                    eprintln!("Could not open the workspace window");
                    cx.update(|cx| cx.quit());
                    return;
                };
                let mut saved = None;
                for step in 0..9 {
                    cx.background_executor()
                        .timer(Duration::from_millis(220))
                        .await;
                    let outcome =
                        parent.update(cx, |_, w, cx| exercise(step, &lab, &mut saved, w, cx));
                    if !matches!(outcome, Ok(Ok(()))) {
                        eprintln!("Workspace check failed at step {step}: {outcome:?}");
                        cx.update(|cx| cx.quit());
                        return;
                    }
                }
                cx.background_executor()
                    .timer(Duration::from_millis(240))
                    .await;
                let windows = cx.update(|cx| cx.windows().len());
                if windows != 0 {
                    eprintln!("Workspace check found {windows} orphan windows");
                    cx.update(|cx| cx.quit());
                    return;
                }
                result.set(true);
                println!("Workspace lifecycle PASS");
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

fn exercise(
    step: usize,
    lab: &Entity<WorkspaceLab>,
    saved: &mut Option<WorkspaceSnapshot>,
    w: &mut Window,
    cx: &mut App,
) -> Result<(), Box<dyn std::error::Error>> {
    let ctl = lab.read(cx).controller.clone()?;
    let dock = lab.read(cx).dock.dock.clone();
    let count = |cx: &App| {
        dock.read(cx)
            .layout(DockPlacement::Center)
            .map_or(0, |t| t.panels().count())
    };
    let parent_id = w.window_handle().window_id();
    match step {
        0 if count(cx) == 2 => ctl.detach(PREVIEW, w, cx)?,
        1 if count(cx) == 1 && ctl.is_detached(PREVIEW) => {
            let json = ctl.snapshot(cx).to_json()?;
            let invalid = WorkspaceSnapshot::from_json(&json.replace(PREVIEW, "unknown-panel"))?;
            if ctl.restore(&invalid, w, cx).is_ok() || ctl.snapshot(cx).to_json()? != json {
                return Err("unknown panel changed the layout".into());
            }
            *saved = Some(WorkspaceSnapshot::from_json(&json)?);
            let child = cx
                .windows()
                .into_iter()
                .find(|h| h.window_id() != parent_id)
                .ok_or("missing window")?;
            child.update(cx, |_, window, _| window.remove_window())?;
        }
        2 if count(cx) == 2 && !ctl.is_detached(PREVIEW) => {
            ctl.restore(saved.as_ref().ok_or("no snapshot")?, w, cx)?
        }
        3 if count(cx) == 1 && ctl.is_detached(PREVIEW) => {
            ctl.show(PREVIEW, DockPlacement::Center, w, cx)?
        }
        4 if count(cx) == 2 => ctl.detach("studio-dock-inspector", w, cx)?,
        5 if ctl.is_detached("studio-dock-inspector") => ctl.detach(PREVIEW, w, cx)?,
        6 if count(cx) == 1 && cx.windows().len() == 3 => ctl.reset(w, cx)?,
        7 if count(cx) == 2
            && cx.windows().len() == 1
            && dock.read(cx).has_dock(DockPlacement::Right) =>
        {
            ctl.detach(PREVIEW, w, cx)?
        }
        8 if cx.windows().len() == 2 => w.remove_window(),
        _ => {
            return Err(
                format!("{} center tabs, {} windows", count(cx), cx.windows().len()).into(),
            );
        }
    }
    Ok(())
}
