//! Components tier pages (`Controls & Inputs`, `Navigation & Tabs`, `Overlays & Feedback`).

mod controls;
mod controls_primitives;
mod navigation;
mod overlays;

pub use controls::render_controls_and_inputs;
pub use navigation::render_navigation_and_tabs;
pub use overlays::render_overlays_and_feedback;
