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
#[cfg(feature = "accordion")]
pub mod accordion;
#[cfg(feature = "agent")]
pub mod agent;
#[cfg(feature = "alert-dialog")]
pub mod alert_dialog;
#[cfg(feature = "aspect-ratio")]
pub mod aspect_ratio;
#[cfg(feature = "avatar")]
pub mod avatar;
#[cfg(feature = "button")]
pub mod button;
#[cfg(feature = "calendar")]
pub mod calendar;
#[cfg(feature = "carousel")]
pub mod carousel;
#[cfg(feature = "checkbox")]
pub mod checkbox;
#[cfg(feature = "collapsible")]
pub mod collapsible;
#[cfg(feature = "combobox")]
pub mod combobox;
#[cfg(feature = "command")]
pub mod command;
#[cfg(feature = "context-menu")]
pub mod context_menu;
#[cfg(feature = "date-field")]
pub mod date_field;
#[cfg(feature = "date-picker")]
pub mod date_picker;
#[cfg(feature = "date-range-field")]
pub mod date_range_field;
#[cfg(feature = "date-range-picker")]
pub mod date_range_picker;
#[cfg(feature = "dialog")]
pub mod dialog;
#[cfg(feature = "drawer")]
pub mod drawer;
#[cfg(feature = "dropdown-menu")]
pub mod dropdown_menu;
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
#[cfg(feature = "menu")]
pub mod menu;
#[cfg(feature = "menubar")]
pub mod menubar;
#[cfg(feature = "message-scroller")]
pub mod message_scroller;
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
#[cfg(feature = "questionnaire")]
pub mod questionnaire;
#[cfg(feature = "radio-group")]
pub mod radio_group;
#[cfg(feature = "range-calendar")]
pub mod range_calendar;
#[cfg(feature = "rating-group")]
pub mod rating_group;
#[cfg(feature = "resizable")]
pub mod resizable;
#[cfg(feature = "scroll-area")]
pub mod scroll_area;
#[cfg(feature = "select")]
pub mod select;
#[cfg(feature = "separator")]
pub mod separator;
#[cfg(feature = "slider")]
pub mod slider;
#[cfg(feature = "switch")]
pub mod switch;
#[cfg(feature = "tabs")]
pub mod tabs;
#[cfg(feature = "time-field")]
pub mod time_field;
#[cfg(feature = "time-range-field")]
pub mod time_range_field;
#[cfg(feature = "toast")]
pub mod toast;
#[cfg(feature = "toggle")]
pub mod toggle;
#[cfg(feature = "toggle-group")]
pub mod toggle_group;
#[cfg(feature = "toolbar")]
pub mod toolbar;
#[cfg(feature = "tooltip")]
pub mod tooltip;
#[cfg(feature = "visually-hidden")]
pub mod visually_hidden;
