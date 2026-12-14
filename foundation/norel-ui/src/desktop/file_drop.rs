//! Token-driven external file drag-and-drop container ([`NorelFileDropZone`]).
//!
//! Wraps GPUI's native `ExternalPaths` drag/drop events (Windows OLE `IDropTarget`, macOS
//! `NSDraggingDestination`, Linux XDG/X11 drops) with optional case-insensitive extension
//! filtering and 8-language accent feedback without `FastRoundedClip` overhead.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, BoxShadow, ElementId, ExternalPaths, InteractiveElement as _, IntoElement,
    ParentElement, Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    point, prelude::FluentBuilder as _, px,
};

use crate::theme_bridge::{color_with_alpha, rgba_to_hsla, with_active_design_state};

type DropPathsHandler = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;

/// Filters `paths` against `allowed_extensions` (case-insensitive, leading `.` optional).
///
/// When `allowed_extensions` is empty, all `paths` are accepted.
#[must_use]
pub fn filter_dropped_paths(
    paths: &[PathBuf],
    allowed_extensions: &[SharedString],
) -> Vec<PathBuf> {
    if allowed_extensions.is_empty() {
        return paths.to_vec();
    }
    paths
        .iter()
        .filter(|path| matches_allowed_extension(path, allowed_extensions))
        .cloned()
        .collect()
}

fn matches_allowed_extension(path: &Path, allowed_extensions: &[SharedString]) -> bool {
    let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    allowed_extensions.iter().any(|allowed| {
        let normalized = allowed.trim().trim_start_matches('.');
        !normalized.is_empty() && ext.eq_ignore_ascii_case(normalized)
    })
}

/// Container that accepts external files dragged from the OS file manager and renders
/// token-driven primary accent highlight feedback while valid files hover above it (zero layout shift).
#[derive(IntoElement)]
pub struct NorelFileDropZone {
    id: ElementId,
    extensions: Vec<SharedString>,
    allow_directories: bool,
    disabled: bool,
    on_drop: Option<DropPathsHandler>,
    on_reject: Option<DropPathsHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NorelFileDropZone {
    /// Creates a new external file drop zone identified by `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            extensions: Vec::new(),
            allow_directories: false,
            disabled: false,
            on_drop: None,
            on_reject: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Restricts accepted drops to files matching one of `extensions` (e.g. `["rs", "toml"]`,
    /// case-insensitive, leading `.` optional). An empty list accepts all paths.
    #[must_use]
    pub fn extensions(
        mut self,
        extensions: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.extensions = extensions.into_iter().map(Into::into).collect();
        self
    }

    /// Allows dropped directories to pass through even when [`Self::extensions`] is non-empty.
    #[must_use]
    pub const fn allow_directories(mut self, allow: bool) -> Self {
        self.allow_directories = allow;
        self
    }

    /// Disables drag-over highlighting and drop acceptance when `disabled` is `true`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers the callback invoked with the accepted file paths on drop.
    #[must_use]
    pub fn on_drop_paths(
        mut self,
        handler: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_drop = Some(Rc::new(handler));
        self
    }

    /// Registers an optional callback invoked with paths rejected by extension filtering.
    #[must_use]
    pub fn on_reject_paths(
        mut self,
        handler: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reject = Some(Rc::new(handler));
        self
    }
}

fn partition_dropped_paths(
    paths: &[PathBuf],
    allowed_extensions: &[SharedString],
    allow_directories: bool,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    if allowed_extensions.is_empty() {
        return (paths.to_vec(), Vec::new());
    }
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    for path in paths {
        if (allow_directories && path.is_dir())
            || matches_allowed_extension(path, allowed_extensions)
        {
            accepted.push(path.clone());
        } else {
            rejected.push(path.clone());
        }
    }
    (accepted, rejected)
}

impl ParentElement for NorelFileDropZone {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelFileDropZone {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelFileDropZone {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (accent, tint, radius) = with_active_design_state(cx, |preset, _| {
            let style = &preset.style;
            (
                rgba_to_hsla(style.colors.primary),
                color_with_alpha(style.colors.primary, 0.10),
                style.radius.md,
            )
        });
        let allow_dirs = self.allow_directories;
        let has_reject = self.on_reject.is_some();
        let exts_can = Rc::new(self.extensions);
        let exts_over = Rc::clone(&exts_can);
        let exts_drop = Rc::clone(&exts_can);
        let on_drop = self.on_drop;
        let on_reject = self.on_reject;
        let drag_ring = BoxShadow {
            color: accent,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(2.0),
            inset: true,
        };

        let mut root = div().id(self.id).relative();
        root.style().refine(&self.style);

        root.when(!self.disabled, |el| {
            el.can_drop(move |dragged, _window, _cx| {
                dragged
                    .downcast_ref::<ExternalPaths>()
                    .is_some_and(|paths| {
                        has_reject
                            || !partition_dropped_paths(paths.paths(), &exts_can, allow_dirs)
                                .0
                                .is_empty()
                    })
            })
            .drag_over::<ExternalPaths>(move |s, paths, _window, _cx| {
                let (accepted, _) = partition_dropped_paths(paths.paths(), &exts_over, allow_dirs);
                if accepted.is_empty() {
                    s
                } else {
                    s.bg(tint)
                        .shadow(vec![drag_ring.clone()])
                        .rounded(px(radius))
                }
            })
            .on_drop::<ExternalPaths>(move |paths, window, cx| {
                let (accepted, rejected) =
                    partition_dropped_paths(paths.paths(), &exts_drop, allow_dirs);
                if !accepted.is_empty()
                    && let Some(handler) = &on_drop
                {
                    handler(&accepted, window, cx);
                }
                if !rejected.is_empty()
                    && let Some(handler) = &on_reject
                {
                    handler(&rejected, window, cx);
                }
            })
        })
        .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_dropped_paths_supports_empty_and_case_insensitive_extensions() {
        let paths = vec![
            PathBuf::from("src/main.rs"),
            PathBuf::from("NOTES.MD"),
            PathBuf::from("archive.zip"),
            PathBuf::from("README"),
        ];

        assert_eq!(filter_dropped_paths(&paths, &[]), paths);

        let exts = vec![SharedString::from(".rs"), SharedString::from("md")];
        assert_eq!(
            filter_dropped_paths(&paths, &exts),
            vec![PathBuf::from("src/main.rs"), PathBuf::from("NOTES.MD")]
        );

        let only_toml = vec![SharedString::from("toml")];
        assert!(filter_dropped_paths(&paths, &only_toml).is_empty());
    }
}
