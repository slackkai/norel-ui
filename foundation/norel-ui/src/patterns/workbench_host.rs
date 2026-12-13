//! Application-owned labels and snapshot replacement for the virtualized workbench.
use super::super::mini_workbench_data::{filter_with, matches_seq_tag};
use super::{DiagnosticEntry, MiniWorkbench, NorelRoot};
use gpui_kit::component::Placement;
use gpui_kit::{Context, ParentElement as _, SharedString, Window, div};
use std::rc::Rc;

/// Hosts can resolve these lazily from a compact entry's sequence ID.
pub struct DiagnosticLabels {
    pub module: SharedString,
    pub message: SharedString,
    pub timestamp: SharedString,
}

pub(super) type LabelProvider = Rc<dyn Fn(DiagnosticEntry) -> DiagnosticLabels>;

impl MiniWorkbench {
    /// The provider is evaluated for visible rows and during text searches.
    #[must_use]
    pub fn with_labels(
        mut self,
        labels: impl Fn(DiagnosticEntry) -> DiagnosticLabels + 'static,
    ) -> Self {
        self.labels = Some(Rc::new(labels));
        self
    }

    /// Update the dataset, retaining the search, filter and selection by stable sequence number.
    pub fn set_entries(&mut self, entries: Vec<DiagnosticEntry>, cx: &mut Context<Self>) {
        let seq = self.selected_entry().map(|e| e.seq);
        self.selected_entry_ix = seq.and_then(|id| entries.iter().position(|e| e.seq == id));
        self.entries = entries;
        self.recompute_filter();
        self.selection_gen = self.selection_gen.saturating_add(1);
        cx.notify();
    }

    pub(in crate::patterns) fn labels_for(&self, item: DiagnosticEntry) -> DiagnosticLabels {
        if let Some(provider) = &self.labels {
            return provider(item);
        }
        if self.demo {
            DiagnosticLabels {
                module: item.module().into(),
                message: item.message().into(),
                timestamp: item.timestamp_string().into(),
            }
        } else {
            DiagnosticLabels {
                module: format!("Module {}", item.module_ix).into(),
                message: format!("Event #{} ({})", item.seq, item.msg_ix).into(),
                timestamp: "".into(),
            }
        }
    }

    pub(super) fn filter_host(&self) -> Vec<u32> {
        filter_with(
            &self.entries,
            self.channel,
            self.tab,
            &self.query,
            |item, needle| {
                if needle.is_empty() {
                    return true;
                }
                if self.demo && self.labels.is_none() {
                    return item.matches_query(needle);
                }
                let labels = self.labels_for(item);
                labels.message.to_lowercase().contains(needle)
                    || labels.module.to_lowercase().contains(needle)
                    || labels.timestamp.to_lowercase().contains(needle)
                    || item.severity.tag_lower().contains(needle)
                    || matches_seq_tag(item.seq, needle)
            },
        )
    }

    pub(super) fn host_detail(&self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.selected_entry() else {
            return;
        };
        let labels = self.labels_for(item);
        NorelRoot::open_sheet(Placement::Right, w, cx, move |sheet, _, _| {
            sheet
                .title(labels.module.clone())
                .child(div().child(labels.message.clone()))
        });
    }
}
