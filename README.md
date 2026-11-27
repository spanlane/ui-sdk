# `ui-sdk`

Pure-Rust, host-neutral, `#![no_std]` + `alloc` headless UI kernel, composable interaction behaviors, WAI-ARIA attribute models, and agent-operability protocol.

> **Disclaimer**: `ui-sdk` is an independent pure-Rust open-source project by `techton7`. It is **not** affiliated with, endorsed by, sponsored by, or derived from Vercel or Vercel Labs' TypeScript `@ui-sdk/*` packages.

## Design Goals

- **Zero framework or DOM coupling**: Zero dependencies on Dioxus, Leptos, Yew, GPUI, `web-sys`, or browser globals (optional `serde` only). Works identically across Web (WASM), native desktop/mobile renderers (e.g., Blitz), TUI, and headless Rust tests.
- **`#![no_std]` + `alloc` ready**: Compiles without `std` using IEEE-754-safe pure-Rust math helpers when `default-features = false`, with `std` enabled by default.
- **Borrow-safe 3-phase kernel**: Separates `Propose -> Veto -> Commit` transitions (`TransitionGate<T>`, `ChangeContext`, `ChangeReason`, `ChangeSource`) so reactive UI frameworks (`Signal` / `RefCell`) never panic on re-entrant `on_change` callbacks or uncontrolled cancellation.
- **Composable behaviors & primitives**: Deterministic ARIA relationships, roving focus (1D and 2D RTL grids), typeahead, overlay coordination, presence transitions, focus scoping, date/time engines, and typed primitive state machines behind granular Cargo feature flags.
- **Host-neutral agent protocol (`agent` feature)**: Pure-data `Send + Sync` `AgentRegistry`, `TargetResolver`, `PolicyGate`, non-blocking approval state machine (`TurnState::AwaitingApproval`), and `BatchPlan` supporting WebMCP and native IPC bridges without trait-object borrow hazards.

## Feature Flags

- `default = ["std", "foundation", "serde"]`
- `std`: Delegates floating-point operations to Rust `std`.
- `serde`: Enables `serde::Serialize` / `serde::Deserialize` derives across public state and protocol types.
- `foundation`: Core shared behaviors (`foundation-overlay`, `foundation-date-time`, `roving_focus`, `typeahead`, `keyboard`, `compose`, `form`, `state`, `shared`).
- `agent`: Host-neutral `AgentRegistry`, target resolution, policy gating, and batch execution protocol.
- Granular kebab-case primitive features across 46 headless primitives (e.g., `accordion`, `alert-dialog`, `button`, `calendar`, `checkbox`, `collapsible`, `combobox`, `command`, `context-menu`, `date-field`, `date-picker`, `dialog`, `dropdown-menu`, `field`, `hover-card`, `menu`, `menubar`, `navigation-menu`, `pagination`, `pin-input`, `popover`, `progress`, `radio-group`, `rating-group`, `scroll-area`, `select`, `slider`, `switch`, `tabs`, `toast`, `toggle`, `toolbar`, `tooltip`) and 7 disjoint category bundles (`disclosure`, `inputs`, `display`, `navigation`, `overlays`, `menus`, `date-time`, plus `full`).

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
