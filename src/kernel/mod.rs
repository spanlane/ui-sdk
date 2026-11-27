//! Clean-room, borrow-safe pure-Rust headless UI kernel.
//!
//! Provides the 3-phase `Propose -> Veto -> Commit` transition protocol
//! (`TransitionGate`, `TransitionPlan`, `ChangeContext`), cancelable events
//! (`PreventableEvent`), unified keyboard intents (`NavKey`, `KeyModifiers`,
//! `NavIntent`), shared selection state (`SelectionModel`), and deterministic
//! scoped ID generation (`ScopeIds`).

pub mod change;
pub mod nav;
pub mod scope;
pub mod selection;

pub use self::change::*;
pub use self::nav::*;
pub use self::scope::*;
pub use self::selection::*;
