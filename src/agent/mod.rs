//! Pure-data, `Send + Sync` headless agent-operability protocol.
//!
//! Provides a host-neutral registry, deterministic target resolver, policy gate
//! with non-blocking approval re-verification, and post-settle batch execution
//! without holding live DOM nodes, trait objects, or interior-mutable handles.

pub mod batch;
pub mod policy;
pub mod registry;
pub mod resolver;
pub mod surface;
pub mod types;
pub mod wire;

pub use self::batch::*;
pub use self::policy::*;
pub use self::registry::*;
pub use self::resolver::*;
pub use self::surface::*;
pub use self::types::*;
pub use self::wire::*;
