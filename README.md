# ui-sdk

**Pure-Rust, host-neutral, `#![no_std]` + `alloc` headless UI kernel, composable interaction behaviors, WAI-ARIA attribute models, and agent-operability protocol.**

[![Crates.io](https://img.shields.io/crates/v/ui-sdk.svg)](https://crates.io/crates/ui-sdk)
[![docs.rs](https://docs.rs/ui-sdk/badge.svg)](https://docs.rs/ui-sdk)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/spanlane/ui-sdk/blob/main/LICENSE-MIT)

> **Disclaimer**: `ui-sdk` is an independent pure-Rust open-source project by `spanlane`. It is **not** affiliated with, endorsed by, sponsored by, or derived from Vercel or Vercel Labs' TypeScript `@ui-sdk/*` packages.

## Overview

- **Zero framework or DOM coupling**: Zero dependencies on Dioxus, Leptos, Yew, GPUI, `web-sys`, or browser globals (optional `serde` only). Works identically across Web (WASM), native desktop/mobile renderers, TUI, and headless Rust tests.
- **`#![no_std]` + `alloc` ready**: Compiles without `std` using IEEE-754-safe pure-Rust math helpers when `default-features = false`, with `std` enabled by default.
- **Borrow-safe 3-phase kernel (`kernel`)**: Separates `Propose -> Veto -> Commit` transitions (`TransitionGate<T>`, `ChangeContext`, `ChangeReason`, `ChangeSource`) so reactive UI frameworks (`Signal` / `RefCell`) never panic on re-entrant `on_change` callbacks or uncontrolled cancellation.
- **Shared foundation (`foundation`)**: Deterministic ARIA relationships, roving focus (1D and 2D RTL grids), typeahead, overlay coordination, presence transitions, focus scoping, and date/time engines.
- **49 headless primitives**: Typed state machines, relationship maps, and WAI-ARIA attribute builders behind granular kebab-case Cargo feature flags and 7 category bundles.
- **Host-neutral agent protocol (`agent`)**: Pure-data `Send + Sync` `AgentRegistry`, `TargetResolver`, `PolicyGate`, non-blocking approval state machine (`TurnState::AwaitingApproval`), and `BatchPlan` supporting WebMCP and native IPC bridges without trait-object borrow hazards.

## Quick Start

```toml
[dependencies]
ui-sdk = { version = "0.2", features = ["dialog"] }
```

```rust
use ui_sdk::dialog::{DialogLifecycle, DialogRelationships};
use ui_sdk::foundation::shared::ScopeHandle;
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource, TransitionGate};

// Borrow-safe 3-phase transition gate (Propose -> Veto -> Commit)
let mut gate = TransitionGate::new_uncontrolled(false);
let ctx = ChangeContext::new(ChangeReason::Open, ChangeSource::Keyboard);
if let Some(token) = gate.begin_ask(true, &ctx) {
    let _decision = gate.finish_ask(token, true, &ctx);
}

// Headless primitive relationships & lifecycle state
let relationships = DialogRelationships::new(ScopeHandle::root("settings-dialog"));
let lifecycle = DialogLifecycle::new(&relationships, *gate.value());
assert_eq!(relationships.content_id(), "15:settings-dialog|7:content");
assert!(lifecycle.presence().is_mounted());
```

## Feature Flags

- `default = ["std", "foundation", "serde"]`
- `std`: Delegates floating-point operations to Rust `std`.
- `serde`: Enables `serde::Serialize` / `serde::Deserialize` derives across public state and protocol types.
- `foundation`: Core shared behaviors (`foundation-overlay`, `foundation-date-time`, roving focus, typeahead, keyboard, compose, form, state, shared utilities).
- `agent`: Host-neutral `AgentRegistry`, target resolution, policy gating, and batch execution protocol.
- **7 category bundles**:
  - `disclosure`: `accordion`, `collapsible`
  - `inputs`: `button`, `checkbox`, `combobox`, `command`, `field`, `pin-input`, `radio-group`, `rating-group`, `select`, `slider`, `switch`, `toggle`, `toggle-group`
  - `display`: `accessible-icon`, `aspect-ratio`, `avatar`, `carousel`, `label`, `meter`, `pagination`, `progress`, `resizable`, `scroll-area`, `separator`, `visually-hidden`
  - `navigation`: `navigation-menu`, `tabs`, `toolbar`
  - `overlays`: `alert-dialog`, `dialog`, `drawer`, `hover-card`, `popover`, `toast`, `tooltip`
  - `menus`: `context-menu`, `dropdown-menu`, `menu`, `menubar`
  - `date-time`: `calendar`, `date-field`, `date-picker`, `date-range-field`, `date-range-picker`, `range-calendar`, `time-field`, `time-range-field`
- `full`: Enables `foundation`, `agent`, and all 7 primitive category bundles.

```toml
# Individual primitives
ui-sdk = { version = "0.2", features = ["dialog", "popover"] }

# Category bundles
ui-sdk = { version = "0.2", features = ["overlays", "menus"] }

# All subsystems and primitives (with default `std` + `serde`)
ui-sdk = { version = "0.2", features = ["full"] }

# `#![no_std]` + `alloc` without `serde`
ui-sdk = { version = "0.2", default-features = false, features = ["overlays"] }
```

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/spanlane/ui-sdk/blob/main/LICENSE-APACHE))
- MIT license ([LICENSE-MIT](https://github.com/spanlane/ui-sdk/blob/main/LICENSE-MIT))

at your option.
