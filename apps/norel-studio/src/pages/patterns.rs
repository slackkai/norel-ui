//! Patterns tier hosting all 5 reusable production patterns from `foundation/norel-ui`.

use gpui_kit::{
    App, AppContext as _, Div, Entity, ParentElement as _, Render, Styled as _, Window, div, px,
};
use norel_ui::{
    ChatAgentPattern, FileBrowserPattern, KnowledgePattern, MiniWorkbench, SettingsPattern,
};

use crate::cli::PatternsPage;

/// Strictly lazy storage for all 5 production Patterns so unvisited pages pay zero startup RAM/CPU.
#[derive(Default)]
pub struct LazyPatterns {
    workbench: Option<Entity<MiniWorkbench>>,
    settings: Option<Entity<SettingsPattern>>,
    files: Option<Entity<FileBrowserPattern>>,
    chat: Option<Entity<ChatAgentPattern>>,
    knowledge: Option<Entity<KnowledgePattern>>,
}

impl LazyPatterns {
    /// Lazily creates or returns the cached [`MiniWorkbench`] entity.
    pub fn ensure_workbench(&mut self, window: &mut Window, cx: &mut App) -> Entity<MiniWorkbench> {
        if let Some(existing) = &self.workbench {
            return existing.clone();
        }
        let created = cx.new(|cx| MiniWorkbench::new(window, cx));
        self.workbench = Some(created.clone());
        created
    }

    fn ensure_settings(&mut self, window: &mut Window, cx: &mut App) -> Entity<SettingsPattern> {
        if let Some(existing) = &self.settings {
            return existing.clone();
        }
        let created = cx.new(|cx| SettingsPattern::new(window, cx));
        self.settings = Some(created.clone());
        created
    }

    fn ensure_files(&mut self, window: &mut Window, cx: &mut App) -> Entity<FileBrowserPattern> {
        if let Some(existing) = &self.files {
            return existing.clone();
        }
        let created = cx.new(|cx| FileBrowserPattern::new(window, cx));
        self.files = Some(created.clone());
        created
    }

    fn ensure_chat(&mut self, window: &mut Window, cx: &mut App) -> Entity<ChatAgentPattern> {
        if let Some(existing) = &self.chat {
            return existing.clone();
        }
        let created = cx.new(|cx| ChatAgentPattern::new(window, cx));
        self.chat = Some(created.clone());
        created
    }

    fn ensure_knowledge(&mut self, window: &mut Window, cx: &mut App) -> Entity<KnowledgePattern> {
        if let Some(existing) = &self.knowledge {
            return existing.clone();
        }
        let created = cx.new(|cx| KnowledgePattern::new(window, cx));
        self.knowledge = Some(created.clone());
        created
    }

    /// Renders the requested production Pattern full-bleed inside the Studio stage.
    pub fn render_page(&mut self, page: PatternsPage, window: &mut Window, cx: &mut App) -> Div {
        match page {
            PatternsPage::MiniWorkbench => {
                let view = self.ensure_workbench(window, cx);
                render_pattern_stage(&view)
            }
            PatternsPage::Settings => {
                let view = self.ensure_settings(window, cx);
                render_pattern_stage(&view)
            }
            PatternsPage::Files => {
                let view = self.ensure_files(window, cx);
                render_pattern_stage(&view)
            }
            PatternsPage::Chat => {
                let view = self.ensure_chat(window, cx);
                render_pattern_stage(&view)
            }
            PatternsPage::Knowledge => {
                let view = self.ensure_knowledge(window, cx);
                render_pattern_stage(&view)
            }
        }
    }
}

fn render_pattern_stage<V: Render>(view: &Entity<V>) -> Div {
    div()
        .size_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .overflow_hidden()
        .child(view.clone())
}
