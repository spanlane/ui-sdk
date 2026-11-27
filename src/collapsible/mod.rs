//! Pure-Rust headless state machine, relationships, and WAI-ARIA attribute
//! projections for disclosure / collapsible widgets.
//!
//! # Examples
//!
//! ```
//! use ui_sdk::collapsible::{Collapsible, CollapsibleStateRequest};
//! use ui_sdk::foundation::shared::ScopeHandle;
//!
//! let scope = ScopeHandle::root("faq").child("item-1");
//! let mut collapsible = Collapsible::new(scope, false);
//! assert_eq!(collapsible.trigger().aria_expanded(), "false");
//! assert!(collapsible.content().is_hidden());
//!
//! assert!(collapsible.request_state(CollapsibleStateRequest::Toggle));
//! assert_eq!(collapsible.trigger().aria_expanded(), "true");
//! assert!(!collapsible.content().is_hidden());
//! ```

pub mod attrs;
pub mod relationships;
pub mod state;
pub mod types;

pub use self::{attrs::*, relationships::*, state::*, types::*};
