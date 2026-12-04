#![deny(missing_docs)]

//! Radix UI-style headless state primitives: open-state holders, roving
//! tab indexes, tri-state checkboxes and select navigation.

/// Open-state holders and trigger attributes.
pub mod open_state;
/// Roving tab index management.
pub mod roving;
/// Select navigation state.
pub mod select;

pub use open_state::{OpenState, OpenStateHolder, trigger_attributes};
pub use roving::{CheckState, RovingIndex};
pub use select::Select;
