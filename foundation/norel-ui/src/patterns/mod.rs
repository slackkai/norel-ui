//! Production-grade application patterns built directly on `norel-ui` primitives and
//! upstream `gpui-component` widgets.

mod chat_agent;
mod chat_agent_composer;
mod chat_agent_data;
mod chat_stream;
mod file_nodes;
pub use chat_stream::{ChatStream, ChatSubmission};
#[cfg(any(feature = "demo-data", test))]
mod chat_agent_seed;
mod chat_agent_sidebar;
mod chat_agent_trace;
mod chat_agent_view;
mod file_browser;
#[cfg(any(feature = "demo-data", test))]
mod file_browser_catalog;
mod file_browser_data;
mod file_browser_preview;
mod file_browser_rows;
#[cfg(any(feature = "demo-data", test))]
mod file_browser_seed;
mod knowledge;
mod knowledge_data;
mod knowledge_panels;
#[cfg(any(feature = "demo-data", test))]
mod knowledge_seed;
mod knowledge_toc;
mod knowledge_view;
mod mini_workbench;
mod mini_workbench_data;
mod mini_workbench_inspector;
mod mini_workbench_list;
#[cfg(any(feature = "demo-data", test))]
mod mini_workbench_overlays;
mod mini_workbench_toolbar;
mod pattern_chrome;
mod settings;
mod settings_catalog;
mod settings_chrome;
mod settings_data;
mod settings_rows;

use gpui_kit::{Context, Entity, IntoElement, Styled as _, Window, canvas, px};

pub use chat_agent::ChatAgentPattern;
pub use chat_agent_data::{
    AgentMode, ChatAgentModel, ChatMessage, ChatThread, CodeSnippet, MessageRole, ToolStepStatus,
    ToolTraceStep,
};
pub use file_browser::FileBrowserPattern;
pub use file_browser_data::{FileBrowserModel, FileKind, FileNode, FileSortKey, SortDirection};
pub use knowledge::KnowledgePattern;
pub use knowledge_data::{
    CalloutTone, ChecklistItem, KnowledgeDoc, KnowledgeMode, KnowledgeModel, MarkdownBlock,
    TocHeading,
};
pub use mini_workbench::{DiagnosticLabels, MiniWorkbench};
pub use mini_workbench_data::{DiagnosticEntry, EventSeverity, FilterTab, WorkbenchChannel};
pub use pattern_chrome::{
    CONTENT_FADE_MS, CONTENT_SETTLE_PX, PatternChromeMetrics, PatternCorners, PatternEdge,
    PatternInset, PatternSurface, apply_chrome_divider, apply_corner_radii, pattern_chrome_bg,
    pattern_root_style, resolve_pattern_chrome, wrap_content_fade,
};
pub use settings::SettingsPattern;
pub use settings_data::{
    SettingDescriptor, SettingId, SettingKind, SettingValue, SettingsCategory, SettingsModel,
};

/// Available stage width below which multi-pane patterns collapse auxiliary panels into sheets or tabs.
pub const NARROW_PATTERN_BREAKPOINT_PX: f32 = 680.0;

/// Available stage width below which 3-pane patterns hide their third auxiliary column (e.g. TOC).
pub const WIDE_AUX_BREAKPOINT_PX: f32 = 960.0;

/// Returns `true` when the available pattern stage width should use the narrow single-pane layout.
#[must_use]
pub fn is_narrow_stage(available_width_px: f32) -> bool {
    available_width_px < NARROW_PATTERN_BREAKPOINT_PX
}

/// Returns `true` when the available pattern stage width can host a third auxiliary column.
#[must_use]
pub fn is_wide_aux_stage(available_width_px: f32) -> bool {
    available_width_px >= WIDE_AUX_BREAKPOINT_PX
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StageTier {
    Narrow,
    Medium,
    Wide,
}

impl StageTier {
    #[must_use]
    pub(super) fn from_width(width_px: f32) -> Self {
        if is_narrow_stage(width_px) {
            Self::Narrow
        } else if is_wide_aux_stage(width_px) {
            Self::Wide
        } else {
            Self::Medium
        }
    }
}

/// Returns the last measured stage width, or a Frame-0 viewport fallback subtracting a compact rail.
#[must_use]
pub(super) fn effective_stage_width(measured: Option<f32>, window: &Window) -> f32 {
    measured.unwrap_or_else(|| (f32::from(window.viewport_size().width) - 64.0).max(0.0))
}

/// Passive zero-height container width observer that triggers at most one deferred notify when
/// the pattern container crosses `680px` or `960px` responsive breakpoints.
pub(super) fn stage_width_probe<V: 'static>(
    entity: Entity<V>,
    current_tier: StageTier,
    on_width: fn(&mut V, f32, &mut Context<V>),
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let width = f32::from(bounds.size.width).max(0.0);
            if width <= 1.0 {
                return;
            }
            if StageTier::from_width(width) != current_tier {
                let entity = entity.clone();
                window.defer(cx, move |_, cx| {
                    entity.update(cx, |this, cx| on_width(this, width, cx));
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .right_0()
    .h(px(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responsive_stage_breakpoints_classify_narrow_medium_and_wide_accurately() {
        assert!(is_narrow_stage(640.0));
        assert!(is_narrow_stage(679.9));
        assert!(!is_narrow_stage(680.0));
        assert!(!is_wide_aux_stage(680.0));
        assert!(!is_wide_aux_stage(959.9));
        assert!(is_wide_aux_stage(960.0));

        assert_eq!(StageTier::from_width(656.0), StageTier::Narrow);
        assert_eq!(StageTier::from_width(820.0), StageTier::Medium);
        assert_eq!(StageTier::from_width(1136.0), StageTier::Wide);
    }
}
