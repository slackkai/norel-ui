//! Foundations tier pages (`Colors & Elevation`, `Styles & Materials`, `Typography & Density`, `Motion & Feedback`).

mod colors;
mod materials;
mod materials_alpha;
mod materials_matrix;
mod materials_mixer;
mod materials_preview;
mod motion;
mod motion_expand;
mod motion_specs;
mod motion_switch_lab;
mod typography;

pub use colors::render_colors_and_elevation;
pub use materials::render_styles_and_materials;
pub use motion::render_motion_and_feedback;
pub use typography::render_typography_and_density;
