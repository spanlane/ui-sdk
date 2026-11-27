//! Host-neutral headless UI foundation utilities and interaction primitives.

pub mod compose;
#[cfg(feature = "foundation-date-time")]
pub mod date_time;
pub mod form;
pub mod keyboard;
#[cfg(feature = "foundation-overlay")]
pub mod overlay;
pub mod roving_focus;
pub mod shared;
pub mod state;
pub mod typeahead;
