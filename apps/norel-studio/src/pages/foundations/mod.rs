//! Foundations tier pages (`Colors & Elevation`, `Typography & Density`, `Motion & Feedback`).

mod colors;
mod motion;
mod motion_expand;
mod motion_specs;
mod typography;

pub use colors::render_colors_and_elevation;
pub use motion::render_motion_and_feedback;
pub use typography::render_typography_and_density;
