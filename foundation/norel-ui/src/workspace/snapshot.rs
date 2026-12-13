//! Layout-only snapshots. Panel payloads stay with the live host entities.
use gpui_kit::px;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use super::WorkspaceError as Error;
use crate::upstream::{DockAreaState, DockPlacement, DockState, PanelInfo, PanelState};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Floating {
    pub key: String,
    pub origin: DockPlacement,
}

/// Versioned JSON for one dock, its detached tabs and their return regions.
/// Deliberately contains neither application data nor GPUI entity IDs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceSnapshot {
    pub(super) schema: u32,
    pub(super) dock: DockAreaState,
    pub(super) floating: Vec<Floating>,
}

impl WorkspaceSnapshot {
    pub(super) fn capture(mut dock: DockAreaState, floating: Vec<Floating>) -> Self {
        fn scrub(node: &mut PanelState) {
            if let PanelInfo::Panel(data) = &mut node.info {
                *data = serde_json::Value::Null;
            }
            node.children.iter_mut().for_each(scrub);
        }
        scrub(&mut dock.center);
        for side in [
            &mut dock.left_dock,
            &mut dock.right_dock,
            &mut dock.bottom_dock,
        ]
        .into_iter()
        .flatten()
        {
            let mut panel = side.panel().clone();
            scrub(&mut panel);
            *side = DockState::new(panel, side.placement(), side.size(), side.open());
        }
        Self {
            schema: 1,
            dock,
            floating,
        }
    }

    pub fn to_json(&self) -> Result<String, Error> {
        self.validate(|_| true)?;
        serde_json::to_string_pretty(self).map_err(|e| Error::Json(e.to_string()))
    }

    pub fn from_json(raw: &str) -> Result<Self, Error> {
        let value: Self = serde_json::from_str(raw).map_err(|e| Error::Json(e.to_string()))?;
        value.validate(|_| true)?;
        Ok(value)
    }

    pub(super) fn validate(&self, known: impl Fn(&str) -> bool) -> Result<(), Error> {
        if self.schema != 1 {
            return Err(Error::Incompatible);
        }
        let mut seen = HashSet::new();
        let mut check = |key: &str| {
            if key.trim().is_empty() || !known(key) {
                return Err(Error::Unknown(key.into()));
            }
            if !seen.insert(key.to_owned()) {
                return Err(Error::Duplicate(key.into()));
            }
            Ok(())
        };
        validate_node(&self.dock.center, &mut check)?;
        for (slot, expected) in [
            (&self.dock.left_dock, DockPlacement::Left),
            (&self.dock.right_dock, DockPlacement::Right),
            (&self.dock.bottom_dock, DockPlacement::Bottom),
        ] {
            if let Some(side) = slot {
                if side.placement() != expected || !valid_size(side.size()) {
                    return Err(Error::Malformed);
                }
                validate_node(side.panel(), &mut check)?;
            }
        }
        for panel in &self.floating {
            check(&panel.key)?;
        }
        Ok(())
    }

    /// Move exactly one tab to a native window. Preserve the selected sibling on index shifts.
    pub(super) fn detach(&mut self, key: &str) -> Result<(), Error> {
        if self.floating.iter().any(|p| p.key == key) {
            return Err(Error::Duplicate(key.into()));
        }
        let mut center = self.dock.center.clone();
        if remove(&mut center, key) {
            if validate_node(&center, &mut |_| Ok(())).is_err() {
                return Err(Error::LastCenter);
            }
            self.dock.center = center;
            self.floating.push(Floating {
                key: key.into(),
                origin: DockPlacement::Center,
            });
            return Ok(());
        }
        for slot in [
            &mut self.dock.left_dock,
            &mut self.dock.right_dock,
            &mut self.dock.bottom_dock,
        ] {
            let Some(side) = slot else { continue };
            let mut panel = side.panel().clone();
            if remove(&mut panel, key) {
                let origin = side.placement();
                *slot = (!panel.children.is_empty())
                    .then(|| DockState::new(panel, origin, side.size(), side.open()));
                self.floating.push(Floating {
                    key: key.into(),
                    origin,
                });
                return Ok(());
            }
        }
        Err(Error::Unknown(key.into()))
    }
}

fn valid_size(size: gpui_kit::Pixels) -> bool {
    f32::from(size).is_finite() && size >= px(0.)
}

fn validate_node(
    node: &PanelState,
    check: &mut impl FnMut(&str) -> Result<(), Error>,
) -> Result<(), Error> {
    match &node.info {
        PanelInfo::Stack { sizes, axis }
            if !node.children.is_empty()
                && *axis < 2
                && sizes.len() == node.children.len()
                && sizes.iter().copied().all(valid_size) =>
        {
            for child in &node.children {
                validate_node(child, check)?;
            }
        }
        PanelInfo::Tabs { active_index } if *active_index < node.children.len() => {
            for leaf in &node.children {
                if !matches!(leaf.info, PanelInfo::Panel(_)) || !leaf.children.is_empty() {
                    return Err(Error::Malformed);
                }
                check(&leaf.panel_name)?;
            }
        }
        _ => return Err(Error::Malformed),
    }
    Ok(())
}

fn remove(node: &mut PanelState, key: &str) -> bool {
    match &mut node.info {
        PanelInfo::Tabs { active_index } => {
            let Some(ix) = node.children.iter().position(|p| p.panel_name == key) else {
                return false;
            };
            node.children.remove(ix);
            if ix < *active_index || *active_index >= node.children.len() {
                *active_index = active_index.saturating_sub(1);
            }
            true
        }
        PanelInfo::Stack { sizes, .. } => {
            let Some(ix) = node
                .children
                .iter_mut()
                .position(|child| remove(child, key))
            else {
                return false;
            };
            if node.children[ix].children.is_empty() {
                node.children.remove(ix);
                sizes.remove(ix);
            }
            true
        }
        PanelInfo::Panel(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> WorkspaceSnapshot {
        let mut a = PanelState::new("a");
        a.info = PanelInfo::Panel(serde_json::json!({"text":"private"}));
        let tabs = PanelState {
            panel_name: "TabPanel".into(),
            info: PanelInfo::tabs(1),
            children: vec![a, PanelState::new("b")],
        };
        let side = PanelState {
            panel_name: "TabPanel".into(),
            info: PanelInfo::tabs(0),
            children: vec![PanelState::new("c")],
        };
        let center = PanelState {
            panel_name: "StackPanel".into(),
            info: PanelInfo::Stack {
                axis: 1,
                sizes: vec![px(100.)],
            },
            children: vec![tabs],
        };
        WorkspaceSnapshot::capture(
            DockAreaState {
                version: Some(1),
                center,
                right_dock: Some(DockState::new(side, DockPlacement::Right, px(240.), false)),
                ..Default::default()
            },
            vec![],
        )
    }
    #[test]
    fn layout_serialization_excludes_payload_and_survives_detach() -> Result<(), Error> {
        let mut state = sample();
        assert!(!state.to_json()?.contains("private"));
        state.detach("a")?;
        assert_eq!(state.dock.center.children[0].info.active_index(), Some(0));
        state.detach("c")?;
        assert!(state.dock.right_dock.is_none());
        assert_eq!(WorkspaceSnapshot::from_json(&state.to_json()?)?, state);
        let old = state.clone();
        assert_eq!(state.detach("b"), Err(Error::LastCenter));
        assert_eq!(state, old);
        Ok(())
    }
    #[test]
    fn reject_empty_layout_branches() -> Result<(), Error> {
        let mut state = sample();
        let mut empty = state.dock.center.children[0].clone();
        empty.children.clear();
        empty.info = PanelInfo::tabs(0);
        state.dock.center.children.push(empty);
        state.dock.center.info = PanelInfo::Stack {
            axis: 0,
            sizes: vec![px(1.); 2],
        };
        let raw = serde_json::to_string(&state).map_err(|e| Error::Json(e.to_string()))?;
        assert_eq!(WorkspaceSnapshot::from_json(&raw), Err(Error::Malformed));
        state.dock.center.children.clear();
        state.dock.center.info = PanelInfo::Stack {
            axis: 0,
            sizes: vec![],
        };
        assert_eq!(state.validate(|_| true), Err(Error::Malformed));
        Ok(())
    }

    #[test]
    fn reject_incompatible_or_ambiguous_layouts() {
        let mut state = sample();
        assert!(state.validate(|key| key != "c").is_err());
        state.schema = 2;
        assert_eq!(state.validate(|_| true), Err(Error::Incompatible));
        state.schema = 1;
        state.dock.center.children[0].children[0].panel_name = "c".into();
        assert_eq!(state.validate(|_| true), Err(Error::Duplicate("c".into())));
        state.dock.center.children[0].info = PanelInfo::tabs(3);
        assert_eq!(state.validate(|_| true), Err(Error::Malformed));
        assert!(WorkspaceSnapshot::from_json("{").is_err());
    }
}
