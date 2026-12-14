use norel_ui::gpui_kit::{Context, Entity, Window, px};
use norel_ui::upstream::{DockArea, DockLayout, DockPlacement};
use norel_ui::{NorelDockHandle, NorelDockSkin, NorelPanel, NorelWorkspace};

use super::panels::{render_explorer_panel, render_inspector_panel, render_output_panel};
use super::{OpenDocument, ProWorkbenchApp};

pub(super) fn setup_workbench_dock(
    docs: &[OpenDocument],
    w: &mut Window,
    cx: &mut Context<ProWorkbenchApp>,
) -> (Entity<DockArea>, NorelDockHandle, Option<NorelWorkspace>) {
    let (dock_area, dock_handle) =
        NorelDockSkin::dock_area("pro-workbench-dock", Some(1), None, w, cx);
    let app_handle = cx.entity();
    let mut center = DockLayout::tabs();
    for doc in docs {
        let ed = doc.editor.clone();
        let p = NorelPanel::new(
            doc.meta.key.clone(),
            doc.meta.title.clone(),
            cx,
            move |_, _| ed.clone(),
        )
        .padded(false)
        .closable(false)
        .mount(cx);
        center = center.panel_view(p, cx);
    }
    let left_p = {
        let h = app_handle.clone();
        NorelPanel::new("panel-explorer", "Explorer", cx, move |_, cx| {
            render_explorer_panel(&h, cx)
        })
        .mount(cx)
    };
    let right_p = {
        let h = app_handle.clone();
        NorelPanel::new("panel-inspector", "Inspector", cx, move |_, cx| {
            render_inspector_panel(&h, cx)
        })
        .mount(cx)
    };
    let bottom_p = {
        let h = app_handle.clone();
        NorelPanel::new("panel-output", "Output", cx, move |_, cx| {
            render_output_panel(&h, cx)
        })
        .mount(cx)
    };
    dock_area.update(cx, |area, cx| {
        area.set_center(center.active_index(0), w, cx);
        area.set_dock(
            DockPlacement::Left,
            DockLayout::tabs().panel_view(left_p, cx),
            w,
            cx,
        );
        area.set_dock_size(DockPlacement::Left, px(220.0), w, cx);
        area.set_dock(
            DockPlacement::Right,
            DockLayout::tabs().panel_view(right_p, cx),
            w,
            cx,
        );
        area.set_dock_size(DockPlacement::Right, px(280.0), w, cx);
        area.set_dock(
            DockPlacement::Bottom,
            DockLayout::tabs().panel_view(bottom_p, cx),
            w,
            cx,
        );
        area.set_dock_size(DockPlacement::Bottom, px(120.0), w, cx);
    });
    let workspace = NorelWorkspace::attach(&dock_area, w, cx).ok();
    (dock_area, dock_handle, workspace)
}
