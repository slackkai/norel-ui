//! Zero-UI pane identity, metadata, and cross-module [`WorkspaceIntent`] contracts.

use std::collections::VecDeque;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

/// Strongly typed unique identifier for a workspace pane or tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PaneId(u64);

impl PaneId {
    /// Wraps a raw numeric pane identifier.
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Returns the underlying numeric identifier.
    #[must_use]
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl fmt::Display for PaneId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pane-{}", self.0)
    }
}

/// Thread-safe monotonic generator for [`PaneId`] values starting at `1`.
#[derive(Debug)]
pub struct PaneIdGenerator {
    next: AtomicU64,
}

impl PaneIdGenerator {
    /// Creates a new generator whose first allocated ID is `PaneId(1)`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            next: AtomicU64::new(1),
        }
    }

    /// Allocates the next unique [`PaneId`].
    #[must_use]
    pub fn next_id(&self) -> PaneId {
        PaneId(self.next.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for PaneIdGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// UI-agnostic display metadata for a pane or tab header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaneMeta {
    /// Display title shown in tab bars and pane headers.
    pub title: String,
    /// Optional logical icon name or glyph identifier (resolved by the UI layer).
    pub icon: Option<String>,
    /// Whether the pane currently holds unsaved modifications.
    pub dirty: bool,
}

impl PaneMeta {
    /// Creates clean [`PaneMeta`] with the given title and no icon.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            dirty: false,
        }
    }

    /// Attaches a logical icon identifier.
    #[must_use]
    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets the initial dirty flag.
    #[must_use]
    pub const fn with_dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }

    /// Updates the pane title in place.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Marks the pane dirty or clean.
    pub const fn set_dirty(&mut self, dirty: bool) {
        self.dirty = dirty;
    }
}

/// Combines a [`PaneId`] with its [`PaneMeta`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaneDescriptor {
    /// Unique identifier of this pane.
    pub id: PaneId,
    /// Current display metadata of this pane.
    pub meta: PaneMeta,
}

impl PaneDescriptor {
    /// Creates a [`PaneDescriptor`] from an ID and metadata.
    #[must_use]
    pub const fn new(id: PaneId, meta: PaneMeta) -> Self {
        Self { id, meta }
    }
}

/// Visual severity for transient toast notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToastLevel {
    /// Neutral informational message.
    Info,
    /// Positive completion confirmation.
    Success,
    /// Recoverable warning or attention notice.
    Warning,
    /// Operation failure or error notice.
    Error,
}

impl ToastLevel {
    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Error => "Error",
        }
    }
}

/// Loosely coupled cross-module intent contract routed by the workspace shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceIntent {
    /// Open a file in the preferred viewer/editor, optionally jumping to 1-based line/column.
    OpenFile {
        /// File path to open.
        path: PathBuf,
        /// Optional 1-based target line number.
        line: Option<u32>,
        /// Optional 1-based target column number.
        col: Option<u32>,
    },
    /// Reveal a file or directory inside the Git review module.
    RevealInGit {
        /// Target file or directory path.
        path: PathBuf,
    },
    /// Execute a command in the terminal module with a specified working directory.
    RunCommand {
        /// Working directory for execution.
        cwd: PathBuf,
        /// Command string to execute.
        cmd: String,
    },
    /// Broadcast that a file on disk has changed so subscribed panes can reload.
    NotifyFileChanged {
        /// Path of the modified file.
        path: PathBuf,
    },
    /// Present a non-blocking toast notification in the host shell.
    ShowToast {
        /// Toast severity level.
        level: ToastLevel,
        /// Human-readable message text.
        message: String,
    },
}

impl WorkspaceIntent {
    /// Convenience constructor for [`WorkspaceIntent::OpenFile`].
    #[must_use]
    pub fn open_file(path: impl Into<PathBuf>, line: Option<u32>, col: Option<u32>) -> Self {
        Self::OpenFile {
            path: path.into(),
            line,
            col,
        }
    }

    /// Convenience constructor for [`WorkspaceIntent::RevealInGit`].
    #[must_use]
    pub fn reveal_in_git(path: impl Into<PathBuf>) -> Self {
        Self::RevealInGit { path: path.into() }
    }

    /// Convenience constructor for [`WorkspaceIntent::RunCommand`].
    #[must_use]
    pub fn run_command(cwd: impl Into<PathBuf>, cmd: impl Into<String>) -> Self {
        Self::RunCommand {
            cwd: cwd.into(),
            cmd: cmd.into(),
        }
    }

    /// Convenience constructor for [`WorkspaceIntent::NotifyFileChanged`].
    #[must_use]
    pub fn notify_file_changed(path: impl Into<PathBuf>) -> Self {
        Self::NotifyFileChanged { path: path.into() }
    }

    /// Convenience constructor for [`WorkspaceIntent::ShowToast`].
    #[must_use]
    pub fn show_toast(level: ToastLevel, message: impl Into<String>) -> Self {
        Self::ShowToast {
            level,
            message: message.into(),
        }
    }
}

/// Simple FIFO queue for buffering [`WorkspaceIntent`] items between emitters and the shell router.
#[derive(Debug, Default, Clone)]
pub struct IntentQueue {
    items: VecDeque<WorkspaceIntent>,
}

impl IntentQueue {
    /// Creates an empty [`IntentQueue`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }

    /// Enqueues a [`WorkspaceIntent`].
    pub fn push(&mut self, intent: WorkspaceIntent) {
        self.items.push_back(intent);
    }

    /// Pops the oldest pending [`WorkspaceIntent`].
    #[must_use]
    pub fn pop(&mut self) -> Option<WorkspaceIntent> {
        self.items.pop_front()
    }

    /// Drains all queued intents in FIFO order.
    pub fn drain_all(&mut self) -> Vec<WorkspaceIntent> {
        self.items.drain(..).collect()
    }

    /// Returns the number of buffered intents.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` when no intents are queued.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pane_id_generator_produces_monotonic_unique_ids() {
        let generator = PaneIdGenerator::new();
        let a = generator.next_id();
        let b = generator.next_id();
        let c = generator.next_id();

        assert_eq!(a, PaneId::new(1));
        assert_eq!(b, PaneId::new(2));
        assert_eq!(c, PaneId::new(3));
        assert!(a < b && b < c);
        assert_eq!(a.to_string(), "pane-1");
        assert_eq!(c.as_u64(), 3);
    }

    #[test]
    fn pane_meta_and_intents_round_trip_in_fifo_order() {
        let mut meta = PaneMeta::new("README.md")
            .with_icon("file-text")
            .with_dirty(true);
        meta.set_title("SUITE_BLUEPRINT.md");
        meta.set_dirty(false);
        let desc = PaneDescriptor::new(PaneId::new(7), meta.clone());
        assert_eq!(desc.meta, meta);

        let mut queue = IntentQueue::new();
        queue.push(WorkspaceIntent::open_file(
            PathBuf::from("docs").join("SUITE_BLUEPRINT.md"),
            Some(42),
            Some(8),
        ));
        queue.push(WorkspaceIntent::reveal_in_git(PathBuf::from("Cargo.toml")));
        queue.push(WorkspaceIntent::run_command(
            PathBuf::from("."),
            "cargo test --workspace",
        ));
        queue.push(WorkspaceIntent::notify_file_changed(PathBuf::from(
            "foundation/norel-design/src/pane.rs",
        )));
        queue.push(WorkspaceIntent::show_toast(
            ToastLevel::Success,
            "Build verified",
        ));

        assert_eq!(queue.len(), 5);
        assert_eq!(
            queue.pop(),
            Some(WorkspaceIntent::OpenFile {
                path: PathBuf::from("docs").join("SUITE_BLUEPRINT.md"),
                line: Some(42),
                col: Some(8),
            })
        );
        let rest = queue.drain_all();
        assert_eq!(rest.len(), 4);
        assert!(queue.is_empty());
        assert_eq!(ToastLevel::Warning.label(), "Warning");
    }
}
