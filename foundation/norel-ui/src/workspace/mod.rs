//! Manage a real Norel dock without registering app panels in a process-wide registry.
//! Attach after seeding the dock. Each panel's persisted name must be unique and stable.
mod panel;
pub use panel::NorelPanel;
mod snapshot;
mod window;

use crate::upstream::{
    BasePanelView, DockArea, DockLayout, DockPlacement, PanelId, PanelInfo, PanelState,
};
use gpui_kit::{AnyWindowHandle, App, Entity, Subscription, Window, px};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fmt,
    rc::{Rc, Weak},
    sync::Arc,
};

use snapshot::Floating;
pub use snapshot::WorkspaceSnapshot;
use window::FloatingWindow;

type Panel = Arc<dyn BasePanelView>;
type Windows = BTreeMap<String, (FloatingWindow, DockPlacement)>;
const SIDES: [DockPlacement; 3] = [
    DockPlacement::Left,
    DockPlacement::Right,
    DockPlacement::Bottom,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceError {
    Incompatible,
    Malformed,
    Duplicate(String),
    Unknown(String),
    LastCenter,
    WrongWindow,
    Json(String),
    Open(String),
}
impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incompatible => f.write_str("Layout schema or panel version mismatch"),
            Self::Malformed => f.write_str("Invalid split, tab selection or dock placement"),
            Self::Duplicate(k) => write!(f, "Panel already present: {k}"),
            Self::Unknown(k) => write!(f, "Unregistered panel: {k}"),
            Self::LastCenter => f.write_str("Keep at least one tab in the center"),
            Self::WrongWindow => f.write_str("Run this command in the workspace's primary window"),
            Self::Json(s) | Self::Open(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for WorkspaceError {}
type Result<T> = std::result::Result<T, WorkspaceError>;

struct Inner {
    primary: AnyWindowHandle,
    area: Entity<DockArea>,
    panels: BTreeMap<String, Panel>,
    initial: WorkspaceSnapshot,
    windows: RefCell<Windows>,
    layout_revision: Cell<u64>,
    next_open_token: Cell<u64>,
    _closed: Subscription,
}

/// A per-dock controller. Clones refer to the same live panels and native child windows.
/// The host owns persistence. Use snapshot().to_json() when saving user preferences.
#[derive(Clone)]
pub struct NorelWorkspace(Rc<Inner>);

impl NorelWorkspace {
    /// Bind the panels currently in a dock. Closed tabs stay available for reset/restore.
    pub fn attach(area: &Entity<DockArea>, window: &Window, cx: &mut App) -> Result<Self> {
        let dock = area.read(cx);
        let mut panels = BTreeMap::new();
        for placement in [
            DockPlacement::Center,
            DockPlacement::Left,
            DockPlacement::Right,
            DockPlacement::Bottom,
        ] {
            if let Some(layout) = dock.layout(placement) {
                for id in layout.panels() {
                    let panel = dock.panel(id).ok_or(WorkspaceError::Malformed)?;
                    let key = panel.dump(cx).panel_name;
                    if panels.insert(key.clone(), panel.clone()).is_some() {
                        return Err(WorkspaceError::Duplicate(key));
                    }
                }
            }
        }
        let initial = WorkspaceSnapshot::capture(dock.dump(cx), vec![]);
        initial.validate(|k| panels.contains_key(k))?;
        let primary = window.window_handle();
        let inner = Rc::new_cyclic(|weak: &Weak<Inner>| {
            let weak = weak.clone();
            let closed = cx.on_window_closed(move |cx, id| {
                let Some(inner) = weak.upgrade() else { return };
                if id == primary.window_id() {
                    let windows = inner.windows.take();
                    cx.defer(move |cx| window::close(windows, cx));
                    return;
                }
                let closed = inner
                    .windows
                    .borrow()
                    .iter()
                    .find(|(_, (win, _))| win.matches_window(id))
                    .map(|(k, _)| k.clone());
                let Some(key) = closed else { return };
                // A restore can run before the owner window becomes available again.
                // Retire the handle now and let an explicit layout change win.
                let Some((_, origin)) = inner.windows.borrow_mut().remove(&key) else {
                    return;
                };
                let revision = inner.layout_revision.get();
                cx.defer(move |cx| {
                    let _ = primary.update(cx, |_, w, cx| {
                        if inner.layout_revision.get() == revision
                            && !inner.windows.borrow().contains_key(&key)
                            && inner
                                .area
                                .read(cx)
                                .panel(inner.panels[&key].panel_id(cx))
                                .is_none()
                        {
                            inner.insert(&key, origin, w, cx);
                        }
                    });
                });
            });
            Inner {
                primary,
                area: area.clone(),
                panels,
                initial,
                windows: RefCell::default(),
                layout_revision: Cell::new(0),
                next_open_token: Cell::new(0),
                _closed: closed,
            }
        });
        Ok(Self(inner))
    }

    pub fn snapshot(&self, cx: &App) -> WorkspaceSnapshot {
        let floating = self
            .0
            .windows
            .borrow()
            .iter()
            .map(|(key, (_, origin))| Floating {
                key: key.clone(),
                origin: *origin,
            })
            .collect();
        WorkspaceSnapshot::capture(self.0.area.read(cx).dump(cx), floating)
    }

    /// Restore the startup layout and any panels the user closed.
    pub fn reset(&self, w: &mut Window, cx: &mut App) -> Result<()> {
        self.restore(&self.0.initial, w, cx)
    }

    pub fn is_detached(&self, key: &str) -> bool {
        self.0.windows.borrow().contains_key(key)
    }

    /// Resolve a GPUI drag ID without persisting the ephemeral entity ID.
    pub fn detach_panel(&self, id: PanelId, w: &mut Window, cx: &mut App) -> Result<()> {
        let panel = self
            .0
            .area
            .read(cx)
            .panel(id)
            .ok_or(WorkspaceError::Malformed)?;
        self.detach(&panel.dump(cx).panel_name, w, cx)
    }

    pub fn detach(&self, key: &str, w: &mut Window, cx: &mut App) -> Result<()> {
        let mut next = self.snapshot(cx);
        next.validate(|k| self.0.panels.contains_key(k))?;
        next.detach(key)?;
        self.install(&next, w, cx)
    }

    /// Reattach a floating tab, or reopen a closed one, in the requested region.
    pub fn show(
        &self,
        key: &str,
        region: DockPlacement,
        w: &mut Window,
        cx: &mut App,
    ) -> Result<()> {
        self.check_owner(w)?;
        let panel = self
            .0
            .panels
            .get(key)
            .ok_or_else(|| WorkspaceError::Unknown(key.into()))?;
        let removed = self.0.windows.borrow_mut().remove(key);
        if let Some((win, _)) = removed {
            win.close(cx);
        }
        let id = panel.panel_id(cx);
        if self.0.area.read(cx).panel(id).is_none() {
            self.0.insert(key, region, w, cx);
        } else {
            self.0.area.update(cx, |dock, cx| {
                dock.set_zoomed_out(w, cx);
                for side in SIDES {
                    if !dock.is_dock_open(side)
                        && dock
                            .layout(side)
                            .is_some_and(|tree| tree.panels().any(|p| p == id))
                    {
                        dock.toggle_dock(side, w, cx);
                    }
                }
                dock.select_panel(id, w, cx);
            });
        }
        Ok(())
    }

    fn check_owner(&self, w: &Window) -> Result<()> {
        if self.0.primary.window_id() != w.window_handle().window_id() {
            return Err(WorkspaceError::WrongWindow);
        }
        Ok(())
    }

    /// Validate and prepare the full tree before changing the live dock. Reuse the existing
    /// panel entities so restoring the layout cannot replace unsaved host state.
    pub fn restore(&self, next: &WorkspaceSnapshot, w: &mut Window, cx: &mut App) -> Result<()> {
        self.install(next, w, cx)?;
        self.0
            .layout_revision
            .set(self.0.layout_revision.get().wrapping_add(1));
        Ok(())
    }

    fn install(&self, next: &WorkspaceSnapshot, w: &mut Window, cx: &mut App) -> Result<()> {
        self.check_owner(w)?;
        if next.dock.version != self.0.initial.dock.version {
            return Err(WorkspaceError::Incompatible);
        }
        next.validate(|k| self.0.panels.contains_key(k))?;
        let center = self.0.layout(&next.dock.center, cx)?;
        let mut sides = vec![];
        for side in [
            &next.dock.left_dock,
            &next.dock.right_dock,
            &next.dock.bottom_dock,
        ]
        .into_iter()
        .flatten()
        {
            sides.push((side, self.0.layout(side.panel(), cx)?));
        }
        let mut obsolete = self.0.windows.take();
        let mut opened = Windows::new();
        let mut newly_opened = std::collections::HashSet::new();
        for entry in &next.floating {
            if let Some((win, _)) = obsolete.remove(&entry.key) {
                opened.insert(entry.key.clone(), (win, entry.origin));
                continue;
            }
            match self.spawn_open(&entry.key, cx) {
                Ok(win) => {
                    newly_opened.insert(entry.key.clone());
                    opened.insert(entry.key.clone(), (win, entry.origin));
                }
                Err(err) => {
                    for (k, v) in opened {
                        if newly_opened.contains(&k) {
                            v.0.close(cx);
                        } else {
                            obsolete.insert(k, v);
                        }
                    }
                    self.0.windows.replace(obsolete);
                    return Err(err);
                }
            }
        }
        self.0.windows.replace(opened);
        window::close(obsolete, cx);
        self.0.area.update(cx, |dock, cx| {
            dock.set_zoomed_out(w, cx);
            for side in SIDES {
                dock.remove_dock(side, w, cx);
            }
            dock.set_center(center, w, cx);
            for (state, tree) in sides {
                let side = state.placement();
                dock.set_dock(side, tree, w, cx);
                dock.set_dock_size(side, state.size(), w, cx);
                if dock.is_dock_open(side) != state.open() {
                    dock.toggle_dock(side, w, cx);
                }
            }
            cx.notify();
        });
        Ok(())
    }
}

impl Inner {
    fn insert(&self, key: &str, region: DockPlacement, w: &mut Window, cx: &mut App) {
        let Some(panel) = self.panels.get(key) else {
            return;
        };
        self.area.update(cx, |dock, cx| {
            dock.set_zoomed_out(w, cx);
            dock.add_panel_view(panel.clone(), region, None, w, cx);
            if region != DockPlacement::Center && !dock.is_dock_open(region) {
                dock.toggle_dock(region, w, cx);
            }
            dock.select_panel(panel.panel_id(cx), w, cx);
            cx.notify();
        });
    }

    fn layout(&self, node: &PanelState, cx: &App) -> Result<DockLayout> {
        match &node.info {
            PanelInfo::Tabs { active_index } => {
                let mut layout = DockLayout::tabs();
                for child in &node.children {
                    let panel = self
                        .panels
                        .get(&child.panel_name)
                        .ok_or_else(|| WorkspaceError::Unknown(child.panel_name.clone()))?;
                    layout = layout.panel_view(panel.clone(), cx);
                }
                Ok(layout.active_index(*active_index))
            }
            PanelInfo::Stack { axis, sizes } => {
                let mut layout = if *axis == 0 {
                    DockLayout::h_split()
                } else {
                    DockLayout::v_split()
                };
                for (child, size) in node.children.iter().zip(sizes) {
                    layout =
                        layout.child(self.layout(child, cx)?, (*size > px(0.)).then_some(*size));
                }
                Ok(layout)
            }
            PanelInfo::Panel(_) => Err(WorkspaceError::Malformed),
        }
    }
}
