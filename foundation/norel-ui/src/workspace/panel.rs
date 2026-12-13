//! A small adapter for callers that only need a title and a render slot.
use crate::upstream::{BasePanel, BasePanelView, Panel, PanelEvent, PanelState, panel_handle};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, EventEmitter, FocusHandle, Focusable, IntoElement,
    Render, SharedString, Window,
};
use std::sync::Arc;

type Content = Box<dyn Fn(&mut Window, &mut Context<NorelPanel>) -> AnyElement>;

/// A keyed content slot for DockLayout::panel_view. Keys must be unique within the workspace.
/// The render callback can return an entity clone, so the host keeps its view and subscriptions.
pub struct NorelPanel {
    key: String,
    title: SharedString,
    focus: FocusHandle,
    content: Content,
    padded: bool,
    closable: bool,
}

impl NorelPanel {
    pub fn new<E: IntoElement + 'static>(
        key: impl Into<String>,
        title: impl Into<SharedString>,
        cx: &mut App,
        render: impl Fn(&mut Window, &mut Context<Self>) -> E + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            focus: cx.focus_handle(),
            content: Box::new(move |w, cx| render(w, cx).into_any_element()),
            padded: true,
            closable: true,
        }
    }
    #[must_use]
    pub fn padded(mut self, enabled: bool) -> Self {
        self.padded = enabled;
        self
    }
    #[must_use]
    pub fn closable(mut self, enabled: bool) -> Self {
        self.closable = enabled;
        self
    }
    #[must_use]
    pub fn focus(mut self, focus: FocusHandle) -> Self {
        self.focus = focus;
        self
    }
    pub fn mount(self, cx: &mut App) -> Arc<dyn BasePanelView> {
        panel_handle(cx.new(|_| self))
    }
}

impl EventEmitter<PanelEvent> for NorelPanel {}
impl Focusable for NorelPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl BasePanel for NorelPanel {
    fn panel_name(&self) -> &'static str {
        "NorelPanel"
    }
    fn dump(&self, _: &App) -> PanelState {
        PanelState::new(self.key.clone())
    }
    fn closable(&self, _: &App) -> bool {
        self.closable
    }
}
impl Panel for NorelPanel {
    fn tab_name(&self, _: &App) -> Option<SharedString> {
        Some(self.title.clone())
    }
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.title.clone()
    }
    fn inner_padding(&self, _: &App) -> bool {
        self.padded
    }
}
impl Render for NorelPanel {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.content)(w, cx)
    }
}
