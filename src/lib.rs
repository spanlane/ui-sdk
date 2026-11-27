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
#[cfg(feature = "checkbox")]
pub mod checkbox;
#[cfg(feature = "collapsible")]
pub mod collapsible;
#[cfg(feature = "dialog")]
pub mod dialog;
#[cfg(feature = "field")]
pub mod field;
#[cfg(any(
    feature = "foundation",
    feature = "foundation-overlay",
    feature = "foundation-date-time"
))]
pub mod foundation;
#[cfg(feature = "hover-card")]
pub mod hover_card;
pub mod kernel;
#[cfg(feature = "label")]
pub mod label;
pub mod math;
#[cfg(feature = "meter")]
pub mod meter;
#[cfg(feature = "navigation-menu")]
pub mod navigation_menu;
#[cfg(feature = "pagination")]
pub mod pagination;
#[cfg(feature = "pin-input")]
pub mod pin_input;
#[cfg(feature = "popover")]
pub mod popover;
#[cfg(feature = "progress")]
pub mod progress;
#[cfg(feature = "radio-group")]
pub mod radio_group;
#[cfg(feature = "rating-group")]
pub mod rating_group;
#[cfg(feature = "scroll-area")]
pub mod scroll_area;
#[cfg(feature = "separator")]
pub mod separator;
#[cfg(feature = "slider")]
pub mod slider;
#[cfg(feature = "switch")]
pub mod switch;
#[cfg(feature = "tabs")]
pub mod tabs;
#[cfg(feature = "toast")]
pub mod toast;
#[cfg(feature = "toggle")]
pub mod toggle;
#[cfg(feature = "toggle-group")]
pub mod toggle_group;
#[cfg(feature = "tooltip")]
pub mod tooltip;
#[cfg(feature = "visually-hidden")]
pub mod visually_hidden;
