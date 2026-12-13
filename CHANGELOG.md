# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0](https://github.com/spanlane/ui-sdk/compare/v0.3.0...v0.4.0) - 2026-12-13

### Added

- *(ui-sdk)* add Base UI Wave 2 DrawerSwipeArea, ToastPositioner/Arrow, and arrow uncentered core (v0.4.0)

## [0.2.5](https://github.com/spanlane/ui-sdk/compare/v0.2.4...v0.2.5) - 2026-12-11

### Added

- *(select,combobox)* add ItemAligned geometry and restore label on non-deselecting combobox re-select
- *(scroll_area,pin_input)* add orientation-aware RTL scroll helpers and raise pin input z-index
- *(ui-sdk)* add Radix arrow wrapper helper and Combobox open_on_input_click default
- *(ui-sdk)* support deferred ending presence phase and auto disclosure size formatting
- *(calendar,pin_input)* expose snapshot locale and drop inline pin_input cursor
- *(toast)* add Portal part, toaster_id, filtered visibility, and update_with outcome
- *(combobox)* add Empty attrs, FilterMode::None, group tracking, and filtered keydown nav
- *(collapsible)* add force_mount hidden helper and ordinal trigger IDs
- *(overlay,command)* align floating available-size math and optimize command filtering

### Other

- migrate metadata and workflows from techton to spanlane
