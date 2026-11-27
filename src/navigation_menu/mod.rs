//! Pure-Rust headless state machine, hover timing, motion calculation,
//! relationships, and WAI-ARIA attribute projections for navigation menus.

pub mod attrs;
pub mod relationships;
pub mod state;
pub mod types;

#[cfg(test)]
mod tests;

pub use self::{attrs::*, relationships::*, state::*, types::*};
