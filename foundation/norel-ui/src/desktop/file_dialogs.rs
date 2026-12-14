//! Native OS file/folder open & save dialogs and file-manager reveal helpers.
//!
//! Delegates directly to GPUI's native platform prompts (`IFileOpenDialog` / `IFileSaveDialog`
//! and `explorer.exe /select` on Windows; AppKit panels on macOS; XDG portals on Linux).

use std::fmt;
use std::path::{Path, PathBuf};

use gpui_kit::{App, PathPromptOptions, SharedString, Task};

/// Errors returned by [`NorelFileDialog`] operations.
///
/// User cancellation is **not** an error: single-item prompts resolve to `Ok(None)` and
/// multi-item prompts resolve to `Ok(Vec::new())`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileDialogError {
    /// The platform dialog channel closed before returning a result.
    ChannelClosed,
    /// The underlying OS file dialog returned an error.
    Platform(String),
}

impl fmt::Display for FileDialogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChannelClosed => write!(f, "native file dialog closed unexpectedly"),
            Self::Platform(msg) => write!(f, "native file dialog error: {msg}"),
        }
    }
}

impl std::error::Error for FileDialogError {}

/// Facade for native OS open/save file dialogs and Explorer/Finder reveal actions.
pub struct NorelFileDialog;

impl NorelFileDialog {
    /// Opens a native single-file picker. Returns `Ok(None)` if the user cancels.
    pub fn open_file(
        prompt: Option<impl Into<SharedString>>,
        cx: &mut App,
    ) -> Task<Result<Option<PathBuf>, FileDialogError>> {
        let task = Self::open_paths(
            PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: prompt.map(Into::into),
            },
            cx,
        );
        cx.spawn(async move |_cx| Ok(task.await?.into_iter().next()))
    }

    /// Opens a native multi-file picker. Returns an empty `Vec` if the user cancels.
    pub fn open_files(
        prompt: Option<impl Into<SharedString>>,
        cx: &mut App,
    ) -> Task<Result<Vec<PathBuf>, FileDialogError>> {
        Self::open_paths(
            PathPromptOptions {
                files: true,
                directories: false,
                multiple: true,
                prompt: prompt.map(Into::into),
            },
            cx,
        )
    }

    /// Opens a native folder picker. Returns `Ok(None)` if the user cancels.
    pub fn open_folder(
        prompt: Option<impl Into<SharedString>>,
        cx: &mut App,
    ) -> Task<Result<Option<PathBuf>, FileDialogError>> {
        let task = Self::open_paths(
            PathPromptOptions {
                files: false,
                directories: true,
                multiple: false,
                prompt: prompt.map(Into::into),
            },
            cx,
        );
        cx.spawn(async move |_cx| Ok(task.await?.into_iter().next()))
    }

    /// Opens a native path picker with full [`PathPromptOptions`] control.
    pub fn open_paths(
        options: PathPromptOptions,
        cx: &mut App,
    ) -> Task<Result<Vec<PathBuf>, FileDialogError>> {
        let receiver = cx.prompt_for_paths(options);
        cx.spawn(async move |_cx| match receiver.await {
            Ok(Ok(Some(paths))) => Ok(paths),
            Ok(Ok(None)) => Ok(Vec::new()),
            Ok(Err(err)) => Err(FileDialogError::Platform(err.to_string())),
            Err(_) => Err(FileDialogError::ChannelClosed),
        })
    }

    /// Opens a native Save As dialog starting in `directory` with an optional `suggested_name`.
    /// Returns `Ok(None)` if the user cancels.
    pub fn save_file(
        directory: &Path,
        suggested_name: Option<&str>,
        cx: &mut App,
    ) -> Task<Result<Option<PathBuf>, FileDialogError>> {
        let receiver = cx.prompt_for_new_path(directory, suggested_name);
        cx.spawn(async move |_cx| match receiver.await {
            Ok(Ok(path)) => Ok(path),
            Ok(Err(err)) => Err(FileDialogError::Platform(err.to_string())),
            Err(_) => Err(FileDialogError::ChannelClosed),
        })
    }

    /// Opens a native single-file picker and validates the selected path against `extensions`
    /// (case-insensitive, leading `.` optional). Returns `Ok(None)` on cancel or non-matching file.
    pub fn open_file_filtered(
        prompt: Option<impl Into<SharedString>>,
        extensions: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut App,
    ) -> Task<Result<Option<PathBuf>, FileDialogError>> {
        let allowed: Vec<SharedString> = extensions.into_iter().map(Into::into).collect();
        let task = Self::open_file(prompt, cx);
        cx.spawn(async move |_cx| {
            let picked = task.await?;
            Ok(picked.and_then(|path| {
                super::file_drop::filter_dropped_paths(&[path], &allowed)
                    .into_iter()
                    .next()
            }))
        })
    }

    /// Opens a native multi-file picker and keeps only paths matching `extensions`.
    pub fn open_files_filtered(
        prompt: Option<impl Into<SharedString>>,
        extensions: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut App,
    ) -> Task<Result<Vec<PathBuf>, FileDialogError>> {
        let allowed: Vec<SharedString> = extensions.into_iter().map(Into::into).collect();
        let task = Self::open_files(prompt, cx);
        cx.spawn(async move |_cx| {
            let picked = task.await?;
            Ok(super::file_drop::filter_dropped_paths(&picked, &allowed))
        })
    }

    /// Reveals `path` in the OS file manager (Windows Explorer / macOS Finder / Linux file manager).
    pub fn reveal_in_explorer(path: &Path, cx: &App) {
        cx.reveal_path(path);
    }

    /// Opens `path` with the OS default associated application.
    pub fn open_with_system(path: &Path, cx: &App) {
        cx.open_with_system(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_dialog_error_formats_human_readable_messages() {
        assert_eq!(
            FileDialogError::ChannelClosed.to_string(),
            "native file dialog closed unexpectedly"
        );
        assert_eq!(
            FileDialogError::Platform("access denied".into()).to_string(),
            "native file dialog error: access denied"
        );
    }
}
