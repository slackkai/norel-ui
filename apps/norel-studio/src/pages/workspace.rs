//! Independent, lazy sandbox for the public workspace controller.
use super::DockEntities;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::BorderStyle;
use norel_ui::upstream::{DockPlacement, DragPanel, PanelStyle};
use norel_ui::{
    NorelButton, NorelDockFrame, NorelWorkspace, WorkspaceError, WorkspaceSnapshot,
    active_design_preset, rgba_to_hsla,
};

const PREVIEW: &str = "studio-dock-preview";
pub(super) struct WorkspaceLab {
    dock: DockEntities,
    controller: Result<NorelWorkspace, WorkspaceError>,
    saved: Option<String>,
    status: SharedString,
    _observer: Subscription,
}

impl WorkspaceLab {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let dock = DockEntities::new(w, cx);
        dock.dock_handle.set_close_buttons(true, cx);
        dock.dock_handle.set_panel_style(PanelStyle::TabBar, cx);
        let controller = NorelWorkspace::attach(&dock.dock, w, cx);
        let observer = cx.observe(&dock.dock, |_, _, cx| cx.notify());
        Self {
            dock,
            controller,
            saved: None,
            status: "Drag a tab to an edge to split, or onto the new window target.".into(),
            _observer: observer,
        }
    }

    fn report(
        &mut self,
        result: Result<(), WorkspaceError>,
        success: &str,
        cx: &mut Context<Self>,
    ) {
        self.status = match result {
            Ok(()) => success.to_owned(),
            Err(e) => e.to_string(),
        }
        .into();
        cx.notify();
    }

    fn drop_target(
        &self,
        controller: NorelWorkspace,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let st = active_design_preset(cx).style;
        let primary = rgba_to_hsla(st.colors.primary);
        let bold_ink = st.border_style == BorderStyle::BoldInk;
        let border = if bold_ink {
            rgba_to_hsla(st.colors.outline)
        } else {
            primary
        };
        div()
            .id("workspace-popout")
            .px(px(10.))
            .py(px(6.))
            .rounded(px(st.radius.sm))
            .when(bold_ink, |el| el.border_2())
            .when(!bold_ink, |el| el.border_1())
            .border_color(border)
            .text_color(primary)
            .text_size(px(st.typography.caption_px))
            .drag_over::<DragPanel>(move |s, _, _, _| s.bg(primary.alpha(0.14)))
            .on_drop(cx.listener(move |this, drag: &DragPanel, w, cx| {
                cx.stop_propagation();
                this.report(
                    controller.detach_panel(drag.panel(), w, cx),
                    "Close the new window to return its tab.",
                    cx,
                );
            }))
            .child("Drop here for new window")
    }
}

impl Render for WorkspaceLab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let st = &preset.style;
        let root = v_flex()
            .size_full()
            .min_h(px(0.))
            .min_w(px(0.))
            .gap(px(st.spacing.sm))
            .p(px(st.spacing.md));
        let controller = match self.controller.clone() {
            Ok(v) => v,
            Err(e) => return root.child(e.to_string()),
        };
        let floating = controller.is_detached(PREVIEW);
        let (toggle, save, restore, reset) = (
            controller.clone(),
            controller.clone(),
            controller.clone(),
            controller.clone(),
        );
        let popout = self.drop_target(controller, cx);
        let bar = h_flex()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(px(st.spacing.sm))
            .child(
                NorelButton::new("lab-preview")
                    .small()
                    .primary()
                    .label(if floating {
                        "Return preview"
                    } else {
                        "Float preview"
                    })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        let result = if floating {
                            toggle.show(PREVIEW, DockPlacement::Center, w, cx)
                        } else {
                            toggle.detach(PREVIEW, w, cx)
                        };
                        this.report(
                            result,
                            if floating {
                                "Preview returned."
                            } else {
                                "Preview opened in a new window."
                            },
                            cx,
                        );
                    })),
            )
            .child(
                NorelButton::new("lab-save")
                    .small()
                    .label("Save layout")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let result = save
                            .snapshot(cx)
                            .to_json()
                            .map(|text| this.saved = Some(text));
                        this.report(result, "Snapshot saved for this session.", cx);
                    })),
            )
            .child(
                NorelButton::new("lab-restore")
                    .small()
                    .label("Restore")
                    .disabled(self.saved.is_none())
                    .on_click(cx.listener(move |this, _, w, cx| {
                        if let Some(text) = &this.saved {
                            let result = WorkspaceSnapshot::from_json(text)
                                .and_then(|v| restore.restore(&v, w, cx));
                            this.report(result, "Saved layout restored.", cx);
                        }
                    })),
            )
            .child(
                NorelButton::new("lab-reset")
                    .small()
                    .ghost()
                    .label("Reset")
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.report(reset.reset(w, cx), "Default panels restored.", cx);
                    })),
            )
            .child(popout);
        root.child(bar)
            .child(
                div()
                    .text_color(rgba_to_hsla(st.colors.on_surface_muted))
                    .text_size(px(st.typography.caption_px))
                    .child(self.status.clone()),
            )
            .child(
                NorelDockFrame::new(&self.dock.dock)
                    .title("Workspace Lab")
                    .fill_height(true),
            )
    }
}

#[path = "workspace_check.rs"]
mod check;
pub(crate) use check::verify_windows;
