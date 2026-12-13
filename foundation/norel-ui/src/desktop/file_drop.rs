//! Token-driven external file drag-and-drop container ([`NorelFileDropZone`]).
//!
//! Wraps GPUI's native `ExternalPaths` drag/drop events (Windows OLE `IDropTarget`, macOS
//! `NSDraggingDestination`, Linux XDG/X11 drops) with optional case-insensitive extension
//! filtering and 8-language accent feedback without `FastRoundedClip` overhead.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, ExternalPaths, InteractiveElement as _, IntoElement, ParentElement,
    Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::theme_bridge::{active_design_preset, color_with_alpha, rgba_to_hsla};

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
/// token-driven primary accent highlight feedback while valid files hover above it.
#[derive(IntoElement)]
pub struct NorelFileDropZone {
    id: ElementId,
    extensions: Vec<SharedString>,
    disabled: bool,
    on_drop: Option<DropPathsHandler>,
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
            disabled: false,
            on_drop: None,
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
        let style = active_design_preset(cx).style;
        let accent = rgba_to_hsla(style.colors.primary);
        let tint = color_with_alpha(style.colors.primary, 0.10);
        let radius = style.radius.md;

        let exts_can = Rc::new(self.extensions);
        let exts_over = Rc::clone(&exts_can);
        let exts_drop = Rc::clone(&exts_can);
        let on_drop = self.on_drop;

        let mut root = div().id(self.id).relative();
        root.style().refine(&self.style);

        root.when(!self.disabled, |el| {
            el.can_drop(move |dragged, _window, _cx| {
                dragged
                    .downcast_ref::<ExternalPaths>()
                    .is_some_and(|paths| !filter_dropped_paths(paths.paths(), &exts_can).is_empty())
            })
            .drag_over::<ExternalPaths>(move |s, paths, _window, _cx| {
                if filter_dropped_paths(paths.paths(), &exts_over).is_empty() {
                    s
                } else {
                    s.bg(tint)
                        .border_2()
                        .border_color(accent)
                        .rounded(px(radius))
                }
            })
            .on_drop::<ExternalPaths>(move |paths, window, cx| {
                let matched = filter_dropped_paths(paths.paths(), &exts_drop);
                if !matched.is_empty()
                    && let Some(handler) = &on_drop
                {
                    handler(&matched, window, cx);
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
