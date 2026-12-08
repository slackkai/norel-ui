#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
//! Norel Studio — three-pane native desktop Design System Studio.

#[cfg(all(feature = "backend-gpui-fast", feature = "backend-gpui-pre"))]
compile_error!(
    "Features `backend-gpui-fast` and `backend-gpui-pre` are mutually exclusive; enable only one."
);

#[cfg(not(any(feature = "backend-gpui-fast", feature = "backend-gpui-pre")))]
compile_error!("Enable either `backend-gpui-fast` or `backend-gpui-pre`.");

mod cli;
mod commands;
mod inspector;
mod overlays;
mod pages;
mod studio_shell;
mod theme_ext;

use std::process::ExitCode;
use std::time::Duration;

use gpui_kit::{AppContext as _, px, size};
use norel_design::DesignPreset;
use norel_ui::{
    NorelRoot, bind_standard_norel_keys, detect_host_capabilities, frameless_window_options,
    init_norel_ui,
};

use crate::cli::{StudioCliArgs, run_headless_exports};
use crate::commands::build_studio_command_registry;
use crate::studio_shell::{StudioShell, bind_studio_slice4_keys};

fn main() -> ExitCode {
    let args = match StudioCliArgs::parse_env() {
        Ok(args) => args,
        Err(err) => {
            eprintln!("norel-studio: {err}");
            return ExitCode::from(2);
        }
    };

    if args.show_help {
        println!("{}", StudioCliArgs::help_text());
        return ExitCode::SUCCESS;
    }

    if let Some(code) = run_headless_exports(&args) {
        return code;
    }

    let caps = detect_host_capabilities();
    let initial_preset = DesignPreset::resolve(args.config.clone(), caps);
    let window_size = size(px(args.window_width), px(args.window_height));
    let open_dialog = args.open_dialog;
    let open_sheet = args.open_sheet;
    let open_palette = args.open_palette;
    let auto_exit_ms = args.auto_exit_ms;
    let initial_config = args.config.clone();

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            init_norel_ui(cx, initial_config, caps);
            let registry = build_studio_command_registry();
            bind_standard_norel_keys(&registry, cx);
            bind_studio_slice4_keys(&registry, cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let options =
                frameless_window_options("Norel Studio", &initial_preset, window_size, cx);
            let mut shell_handle = None;
            let open_res = cx.open_window(options, |window, cx| {
                let shell = cx.new(|cx| StudioShell::new(args, caps, window, cx));
                shell_handle = Some(shell.clone());
                NorelRoot::wrap(shell, window, cx)
            });

            match open_res {
                Ok(window_handle) => {
                    if let Some(shell) = shell_handle {
                        let _ = window_handle.update(cx, |_root, window, cx| {
                            // Defer past the active `WindowHandle<Root>::update` borrow so
                            // live backdrop polarity reconciliation and startup overlays can
                            // safely read `window.appearance()` and mutate `Root`.
                            window.defer(cx, move |window, cx| {
                                shell.update(cx, |view, cx| {
                                    view.on_window_opened(
                                        open_dialog,
                                        open_sheet,
                                        open_palette,
                                        window,
                                        cx,
                                    );
                                });
                            });
                        });
                    }
                    cx.activate(true);
                }
                Err(err) => {
                    eprintln!("norel-studio: failed to open window: {err}");
                    cx.quit();
                    return;
                }
            }

            if let Some(delay_ms) = auto_exit_ms {
                cx.spawn(async move |cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(delay_ms))
                        .await;
                    cx.update(|cx| cx.quit());
                })
                .detach();
            }
        });

    ExitCode::SUCCESS
}
