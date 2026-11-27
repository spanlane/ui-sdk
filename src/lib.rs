//! Pure-Rust, host-neutral, `#![no_std]` + `alloc` headless UI kernel,
//! composable interaction behaviors, WAI-ARIA attribute models, and
//! agent-operability protocol.
//!
//! `ui-sdk` is an independent pure-Rust project and is not affiliated with,
//! endorsed by, or derived from Vercel or Vercel Labs' `@ui-sdk/*` packages.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "agent")]
pub mod agent;
#[cfg(any(
    feature = "foundation",
    feature = "foundation-overlay",
    feature = "foundation-date-time"
))]
pub mod foundation;
pub mod kernel;
pub mod math;
