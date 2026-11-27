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

#[cfg(feature = "accessible-icon")]
pub mod accessible_icon;
#[cfg(feature = "agent")]
pub mod agent;
#[cfg(feature = "aspect-ratio")]
pub mod aspect_ratio;
#[cfg(feature = "avatar")]
pub mod avatar;
#[cfg(feature = "button")]
pub mod button;
#[cfg(feature = "collapsible")]
pub mod collapsible;
#[cfg(any(
    feature = "foundation",
    feature = "foundation-overlay",
    feature = "foundation-date-time"
))]
pub mod foundation;
pub mod kernel;
#[cfg(feature = "label")]
pub mod label;
pub mod math;
#[cfg(feature = "meter")]
pub mod meter;
#[cfg(feature = "progress")]
pub mod progress;
#[cfg(feature = "scroll-area")]
pub mod scroll_area;
#[cfg(feature = "separator")]
pub mod separator;
#[cfg(feature = "visually-hidden")]
pub mod visually_hidden;
