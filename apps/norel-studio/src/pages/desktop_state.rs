//! Lazily initialized Slice 4B heavy-desktop GPUI entities (`NorelDockSkin`, `NorelDiffFrame`,
//! `NorelCalendarFrame`, `NorelDatePicker`, `NorelTimeField`, `NorelColorPicker`).

use gpui_kit::{App, AppContext as _, Entity, Window};
use norel_design::RgbaColor;
use norel_ui::upstream::{
    CalendarState, ColorPickerState, DatePickerState, DiffFile, DiffMode, DiffState, DockArea,
    HourCycle, TimeFieldState, TimePrecision,
};
use norel_ui::{NorelDockHandle, NorelDockSkin, rgba_to_hsla};

use super::components::desktop_dock_panels::seed_studio_dock;

/// Frozen two-file unified diff backing the Studio diff viewer and dock editor panel.
pub(crate) const STUDIO_DIFF_PATCH: &str = "\
diff --git a/src/theme/tokens.rs b/src/theme/tokens.rs
--- a/src/theme/tokens.rs
+++ b/src/theme/tokens.rs
@@ -12,7 +12,8 @@ pub struct FocusRingSpec {
 pub fn resolve_perimeter_ring(primary: RgbaColor, surface: RgbaColor) -> FocusRingSpec {
     FocusRingSpec {
         color: primary,
-        offset_px: 0.0,
-        gap_color: None,
+        offset_px: 1.0,
+        gap_color: Some(surface),
+        width_px: 2.0,
     }
 }
diff --git a/src/workspace/layout.rs b/src/workspace/layout.rs
--- a/src/workspace/layout.rs
+++ b/src/workspace/layout.rs
@@ -22,3 +22,4 @@ pub const DEFAULT_INSET_PX: f32 = 4.0;
 pub fn concentric_inset_px(radius_px: f32, border_px: f32) -> f32 {
-    border_px
+    let corner_clearance = (radius_px * 0.3).ceil();
+    corner_clearance + border_px
 }
";

/// Creates a frozen two-file [`DiffState`] in `mode`: full-width `Split` on `Lists & Data Views`,
/// narrow-pane `Unified` inside the `Layout Primitives` workspace dock editor.
pub(super) fn create_studio_diff(mode: DiffMode, cx: &mut App) -> Entity<DiffState> {
    let files = DiffFile::parse(STUDIO_DIFF_PATCH).unwrap_or_default();
    cx.new(|cx| DiffState::new(files, cx).with_mode(mode))
}

/// Lazily initialized date, time, and color picker entities for `Controls & Inputs`.
#[derive(Clone)]
pub struct DateTimeColorEntities {
    pub calendar: Entity<CalendarState>,
    pub date: Entity<DatePickerState>,
    pub time: Entity<TimeFieldState>,
    pub color: Entity<ColorPickerState>,
}

impl DateTimeColorEntities {
    /// Creates date, time, and color picker entities on first visit to `Controls & Inputs`.
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let calendar = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            let today = state.today();
            state.set_date(today, window, cx);
            state
        });
        let today = calendar.read(cx).today();
        let date = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx).date_format("%Y-%m-%d");
            state.set_date(today, window, cx);
            state
        });
        let time = cx.new(|cx| {
            TimeFieldState::new(window, cx)
                .precision(TimePrecision::Minute)
                .hour_cycle(HourCycle::H23)
        });
        let default_color = rgba_to_hsla(RgbaColor::rgb(0x33, 0x66, 0xCC));
        let color = cx.new(|cx| ColorPickerState::new(window, cx).default_value(default_color));

        Self {
            calendar,
            date,
            time,
            color,
        }
    }
}

/// Lazily initialized `NorelDockSkin` workspace entities for `Layout Primitives`.
#[derive(Clone)]
pub struct DockEntities {
    pub dock: Entity<DockArea>,
    pub dock_handle: NorelDockHandle,
}

impl DockEntities {
    /// Creates and seeds the Studio dock workspace on first visit to `Layout Primitives`.
    ///
    /// The center `Editor` owns a dedicated `Unified` [`DiffState`] (allocated only here) so code
    /// reads at full line length inside the narrow center pane, while `Lists & Data Views` keeps
    /// its full-width `Split` state.
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let (dock, dock_handle) =
            NorelDockSkin::dock_area("studio-desktop-dock", Some(1), None, window, cx);
        let diff = create_studio_diff(DiffMode::Unified, cx);
        seed_studio_dock(&dock, &diff, window, cx);
        Self { dock, dock_handle }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_diff_patch_parses_two_files_with_changes() {
        let parsed = DiffFile::parse(STUDIO_DIFF_PATCH);
        assert!(
            parsed.is_ok(),
            "frozen studio diff must parse: {:?}",
            parsed.as_ref().err()
        );
        let files = parsed.unwrap_or_default();
        assert_eq!(files.len(), 2);
        let added: usize = files.iter().map(DiffFile::additions).sum();
        let removed: usize = files.iter().map(DiffFile::deletions).sum();
        assert!(added >= 4, "expected additions >= 4, got {added}");
        assert!(removed >= 3, "expected deletions >= 3, got {removed}");
    }
}
