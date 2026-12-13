//! The sample graph and toolbar live entirely in Studio.
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, px,
};
use norel_ui::{
    CanvasPoint as P, GraphDocument, GraphEdit, GraphError, GraphEvent, GraphLink, GraphNode,
    GraphSelection, NorelButton, NorelNodeEditor, active_design_preset, rgba_to_hsla,
};

fn sample() -> Result<GraphDocument, GraphError> {
    let mut graph = GraphDocument::new();
    for node in [
        GraphNode::new(1, "Source", P::new(0., 0.)).output("Text"),
        GraphNode::new(2, "Options", P::new(0., 192.)).output("Style"),
        GraphNode::new(3, "Compose", P::new(296., 80.))
            .input("Text")
            .input("Style")
            .output("View"),
        GraphNode::new(4, "Preview", P::new(592., 80.)).input("View"),
    ] {
        graph.apply(GraphEdit::Insert(node))?;
    }
    for edge in [
        GraphLink::new(1, "Text", 3, "Text"),
        GraphLink::new(2, "Style", 3, "Style"),
        GraphLink::new(3, "View", 4, "View"),
    ] {
        graph.apply(GraphEdit::Connect(edge))?;
    }
    Ok(graph)
}

pub(super) struct GraphLab {
    pub(super) editor: Entity<NorelNodeEditor>,
    message: SharedString,
    next: u64,
    _events: Subscription,
}
const HELP: &str = "Drag the grid to pan, scroll to zoom, drag between ports to connect.";
impl GraphLab {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let (graph, message) = match sample() {
            Ok(g) => (g, HELP.into()),
            Err(e) => (GraphDocument::new(), SharedString::from(e.to_string())),
        };
        let editor = cx.new(|cx| {
            NorelNodeEditor::new(graph, cx)
                .snap_to_grid(16.)
                .node_body(28., |node, zoom, _, cx| {
                    let st = active_design_preset(cx).style;
                    let label = match node.id {
                        1 => "Document",
                        2 => "Theme",
                        3 => "Transform",
                        4 => "Output",
                        _ => "Custom",
                    };
                    div()
                        .w_full()
                        .px(px(13. * zoom))
                        .text_size(px(st.typography.caption_px * zoom))
                        .text_color(rgba_to_hsla(st.colors.on_surface_muted))
                        .child(label)
                })
        });
        let events = cx.subscribe(&editor, |this, _, event: &GraphEvent, cx| {
            match event {
                GraphEvent::Rejected(e) => this.message = e.to_string().into(),
                GraphEvent::Activate(id) => {
                    this.message = format!("Node #{id} activated. The host received its ID.").into()
                }
                GraphEvent::Selected(Some(GraphSelection::Node(id))) => {
                    this.message =
                        format!("Node #{id} selected. Arrow keys move it. Delete removes it.")
                            .into()
                }
                GraphEvent::Selected(Some(GraphSelection::Link(e))) => {
                    this.message =
                        format!("{} to {} selected. Delete disconnects.", e.output, e.input).into()
                }
                GraphEvent::Selected(None) => this.message = HELP.into(),
                GraphEvent::Changed => {
                    this.message = "Edited. Ctrl+Z to undo, Ctrl+Shift+Z to redo.".into()
                }
                GraphEvent::ViewportChanged(_) => {}
            }
            cx.notify();
        });
        Self {
            editor,
            message,
            next: 5,
            _events: events,
        }
    }
    fn add(&mut self, cx: &mut Context<Self>) {
        let id = self.next;
        let n = GraphNode::new(id, format!("Node {id}"), P::ZERO)
            .input("In")
            .output("Out");
        match self
            .editor
            .update(cx, |editor, cx| editor.insert_near_center(n, cx))
        {
            Ok(_) => self.next += 1,
            Err(e) => {
                self.message = e.to_string().into();
                cx.notify();
            }
        }
    }
    fn button(
        &self,
        id: &'static str,
        title: &'static str,
        action: fn(&mut NorelNodeEditor, &mut Context<NorelNodeEditor>),
    ) -> NorelButton {
        let editor = self.editor.clone();
        NorelButton::new(id)
            .label(title)
            .small()
            .on_click(move |_, _, cx: &mut App| editor.update(cx, action))
    }
}

impl Render for GraphLab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let editor = self.editor.read(cx);
        let stats = format!(
            "{} nodes    {} links    {:.0}%",
            editor.document().nodes().len(),
            editor.document().links().len(),
            editor.viewport().scale() * 100.
        );
        let undo = !editor.can_undo();
        let redo = !editor.can_redo();
        let no_selection = editor.selection().is_none();
        v_flex()
            .size_full()
            .p(px(st.spacing.md))
            .gap(px(st.spacing.sm))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(px(st.spacing.xs))
                    .w_full()
                    .child(
                        NorelButton::new("add")
                            .label("Add node")
                            .small()
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| this.add(cx))),
                    )
                    .child(
                        self.button("remove", "Delete", |e, cx| {
                            let _ = e.delete_selection(cx);
                        })
                        .disabled(no_selection),
                    )
                    .child(
                        self.button("undo", "Undo", NorelNodeEditor::undo)
                            .disabled(undo),
                    )
                    .child(
                        self.button("redo", "Redo", NorelNodeEditor::redo)
                            .disabled(redo),
                    )
                    .child(self.button("fit", "Fit", NorelNodeEditor::fit))
                    .child(
                        self.button("zoom-out", "−", |e, cx| e.zoom(1. / 1.2, cx))
                            .aria_label("Zoom out"),
                    )
                    .child(
                        self.button("zoom-in", "+", |e, cx| e.zoom(1.2, cx))
                            .aria_label("Zoom in"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .child(self.editor.clone()),
            )
            .child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .justify_between()
                    .gap(px(st.spacing.xs))
                    .text_color(rgba_to_hsla(st.colors.on_surface_muted))
                    .text_size(px(st.typography.caption_px))
                    .child(self.message.clone())
                    .child(stats),
            )
    }
}
