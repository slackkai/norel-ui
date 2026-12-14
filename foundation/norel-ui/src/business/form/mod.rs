//! Composable, type-safe form binding layer built directly on [`super::DraftController`],
//! [`super::FieldErrors`], and [`super::FormValidate`].
//!
//! Eliminates repetitive `InputState` setup, manual `Vec<Subscription>` bookkeeping, `syncing`
//! flags, and `sync_inputs` loops while preserving cursor position, selection range, active IME
//! composition, and full escape hatches to raw GPUI/upstream controls.

mod bind_pickers;
mod bind_text;
mod bindings;
mod model;
mod model_ops;
mod render;
mod state;
mod state_ops;

pub use bindings::{FormSelectOption, NumberFieldOpts, TextFieldOpts};
pub use model::{AsyncValidateOutcome, AsyncValidateTicket, FieldMeta, FormCore, ValidationMode};
pub use render::FormControl;
pub use state::{FormEvent, FormState};

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
