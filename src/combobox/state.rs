use alloc::{
    borrow::ToOwned,
    string::{String, ToString},
    vec::Vec,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::foundation::overlay::PortalHost;

use super::{
    registry::ComboboxOptionRegistry,
    types::{
        ComboboxAutoHighlight, ComboboxDismissPolicy, ComboboxFilterMode, ComboboxMode,
        ComboboxNavKey, ComboboxRegisteredItem, ComboboxScrollAlignment,
    },
};

pub const COMBOBOX_PAGE_STEP: isize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxState {
    mode: ComboboxMode,
    disabled: bool,
    read_only: bool,
    required: bool,
    loop_focus: bool,
    scroll_alignment: ComboboxScrollAlignment,
    allow_deselect: bool,
    clear_on_deselect: bool,
    auto_highlight: ComboboxAutoHighlight,
    should_filter: bool,
    filter_mode: ComboboxFilterMode,
    highlight_item_on_hover: bool,
    open_on_input_click: bool,
    dismiss_policy: ComboboxDismissPolicy,
    name: Option<String>,
    form: Option<String>,
    portal_host: PortalHost,
}

impl Default for ComboboxState {
    fn default() -> Self {
        Self::new()
    }
}

impl ComboboxState {
    pub fn new() -> Self {
        Self {
            mode: ComboboxMode::Single,
            disabled: false,
            read_only: false,
            required: false,
            loop_focus: false,
            scroll_alignment: ComboboxScrollAlignment::Nearest,
            allow_deselect: true,
            clear_on_deselect: false,
            auto_highlight: ComboboxAutoHighlight::Off,
            should_filter: true,
            filter_mode: ComboboxFilterMode::Contains,
            highlight_item_on_hover: true,
            open_on_input_click: true,
            dismiss_policy: ComboboxDismissPolicy::new(),
            name: None,
            form: None,
            portal_host: PortalHost::default(),
        }
    }

    pub fn with_mode(mut self, mode: ComboboxMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn with_loop_focus(mut self, loop_focus: bool) -> Self {
        self.loop_focus = loop_focus;
        self
    }

    pub fn with_scroll_alignment(mut self, scroll_alignment: ComboboxScrollAlignment) -> Self {
        self.scroll_alignment = scroll_alignment;
        self
    }

    pub fn with_allow_deselect(mut self, allow_deselect: bool) -> Self {
        self.allow_deselect = allow_deselect;
        self
    }

    pub fn with_clear_on_deselect(mut self, clear_on_deselect: bool) -> Self {
        self.clear_on_deselect = clear_on_deselect;
        self
    }

    pub fn with_auto_highlight(mut self, auto_highlight: ComboboxAutoHighlight) -> Self {
        self.auto_highlight = auto_highlight;
        self
    }

    pub fn with_should_filter(mut self, should_filter: bool) -> Self {
        self.should_filter = should_filter;
        self
    }

    pub fn with_filter_mode(mut self, filter_mode: ComboboxFilterMode) -> Self {
        self.filter_mode = filter_mode;
        self
    }

    pub fn with_highlight_item_on_hover(mut self, highlight: bool) -> Self {
        self.highlight_item_on_hover = highlight;
        self
    }

    pub fn with_open_on_input_click(mut self, open_on_input_click: bool) -> Self {
        self.open_on_input_click = open_on_input_click;
        self
    }

    pub fn with_dismiss_policy(mut self, dismiss_policy: ComboboxDismissPolicy) -> Self {
        self.dismiss_policy = dismiss_policy;
        self
    }

    pub fn with_name(mut self, name: Option<String>) -> Self {
        self.name = name;
        self
    }

    pub fn with_form(mut self, form: Option<String>) -> Self {
        self.form = form;
        self
    }

    pub fn with_portal_host(mut self, portal_host: PortalHost) -> Self {
        self.portal_host = portal_host;
        self
    }

    pub const fn mode(&self) -> ComboboxMode {
        self.mode
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub const fn is_read_only(&self) -> bool {
        self.read_only
    }

    pub const fn is_required(&self) -> bool {
        self.required
    }

    pub const fn loop_focus(&self) -> bool {
        self.loop_focus
    }

    pub const fn scroll_alignment(&self) -> ComboboxScrollAlignment {
        self.scroll_alignment
    }

    pub const fn allow_deselect(&self) -> bool {
        self.allow_deselect
    }

    pub const fn clear_on_deselect(&self) -> bool {
        self.clear_on_deselect
    }

    pub const fn auto_highlight(&self) -> ComboboxAutoHighlight {
        self.auto_highlight
    }

    pub const fn should_filter(&self) -> bool {
        self.should_filter
    }

    pub const fn filter_mode(&self) -> ComboboxFilterMode {
        self.filter_mode
    }

    pub const fn highlight_item_on_hover(&self) -> bool {
        self.highlight_item_on_hover
    }

    pub const fn open_on_input_click(&self) -> bool {
        self.open_on_input_click
    }

    pub const fn dismiss_policy(&self) -> ComboboxDismissPolicy {
        self.dismiss_policy
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn form(&self) -> Option<&str> {
        self.form.as_deref()
    }

    pub fn portal_host(&self) -> &PortalHost {
        &self.portal_host
    }
}

/// Returns `true` when single-selection filtering should be bypassed so all items remain
/// visible on open while the input still matches the currently selected item's label.
pub fn should_bypass_filtering(
    mode: ComboboxMode,
    query_changed_after_open: bool,
    query: &str,
    selected_label: Option<&str>,
) -> bool {
    if !mode.is_single() || query_changed_after_open {
        return false;
    }
    let trimmed_query = query.trim();
    if trimmed_query.is_empty() {
        return false;
    }
    let Some(selected_label) = selected_label.map(str::trim) else {
        return false;
    };
    !selected_label.is_empty() && selected_label.to_lowercase() == trimmed_query.to_lowercase()
}

/// Resolves the highlighted option value after filtering or opening under `policy`.
///
/// Only enabled options present in `filtered_items` are eligible for highlight.
pub fn resolve_filter_highlight(
    filtered_items: &[&ComboboxRegisteredItem],
    current_highlighted: Option<&str>,
    query: &str,
    from_input_change: bool,
    policy: ComboboxAutoHighlight,
) -> Option<String> {
    let first_enabled = filtered_items
        .iter()
        .find(|item| !item.disabled)
        .map(|item| item.value.clone());

    let current_still_valid = current_highlighted
        .filter(|val| {
            filtered_items
                .iter()
                .any(|item| !item.disabled && item.value == *val)
        })
        .map(str::to_owned);

    match policy {
        ComboboxAutoHighlight::Off => current_still_valid,
        ComboboxAutoHighlight::InputChange => {
            if from_input_change && !query.trim().is_empty() {
                first_enabled
            } else {
                current_still_valid
            }
        }
        ComboboxAutoHighlight::Always => {
            if from_input_change {
                first_enabled
            } else {
                current_still_valid.or(first_enabled)
            }
        }
    }
}

/// Freezes the active filter query across popup close transitions so exiting lists
/// do not flash back to unfiltered items before unmount.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxQueryFreeze {
    frozen_query: Option<String>,
    query_changed_after_open: bool,
}

impl ComboboxQueryFreeze {
    pub const fn new() -> Self {
        Self {
            frozen_query: None,
            query_changed_after_open: false,
        }
    }

    pub fn frozen_query(&self) -> Option<&str> {
        self.frozen_query.as_deref()
    }

    pub const fn is_frozen(&self) -> bool {
        self.frozen_query.is_some()
    }

    pub const fn query_changed_after_open(&self) -> bool {
        self.query_changed_after_open
    }

    /// Records a live input edit while open, clearing any stale close-transition snapshot.
    pub fn record_input_change(&mut self) {
        self.frozen_query = None;
        self.query_changed_after_open = true;
    }

    /// Snapshots `current_query` when closing after an active edit so exit animations
    /// retain the filtered result set until unmount.
    pub fn freeze_on_close(&mut self, current_query: &str) {
        let trimmed = current_query.trim();
        if self.query_changed_after_open && !trimmed.is_empty() {
            self.frozen_query = Some(trimmed.to_owned());
        } else {
            self.frozen_query = None;
            self.query_changed_after_open = false;
        }
    }

    /// Releases the frozen snapshot when reopening or after exit unmount completes.
    pub fn release(&mut self) {
        self.frozen_query = None;
        self.query_changed_after_open = false;
    }

    /// Returns the effective trimmed query: the frozen snapshot while closed and frozen,
    /// otherwise the live trimmed `input_value`.
    pub fn effective_query<'a>(&'a self, is_open: bool, input_value: &'a str) -> &'a str {
        if !is_open {
            if let Some(frozen) = self.frozen_query.as_deref() {
                return frozen;
            }
        }
        input_value.trim()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxSingleToggleOutcome {
    pub next_value: Option<String>,
    pub next_input_value: Option<String>,
    pub should_close: bool,
    pub changed: bool,
}

pub fn apply_single_toggle(
    current: Option<&str>,
    target_value: &str,
    target_label: &str,
    allow_deselect: bool,
    clear_on_deselect: bool,
) -> ComboboxSingleToggleOutcome {
    if current == Some(target_value) {
        if allow_deselect {
            // Single-mode deselect keeps the menu open so users can pick a replacement.
            ComboboxSingleToggleOutcome {
                next_value: None,
                next_input_value: clear_on_deselect.then(String::new),
                should_close: false,
                changed: true,
            }
        } else {
            ComboboxSingleToggleOutcome {
                next_value: Some(target_value.to_string()),
                next_input_value: Some(target_label.to_string()),
                should_close: true,
                changed: false,
            }
        }
    } else {
        ComboboxSingleToggleOutcome {
            next_value: Some(target_value.to_string()),
            next_input_value: Some(target_label.to_string()),
            should_close: true,
            changed: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxMultipleToggleOutcome {
    pub next_values: Vec<String>,
    pub next_input_value: Option<String>,
    pub changed: bool,
}

pub fn apply_multiple_toggle(
    current: &[String],
    target_value: &str,
    target_label: &str,
    clear_on_deselect: bool,
) -> ComboboxMultipleToggleOutcome {
    let mut next_values = current.to_vec();
    if let Some(pos) = next_values.iter().position(|val| val == target_value) {
        next_values.remove(pos);
        let next_input_value = if next_values.is_empty() && clear_on_deselect {
            Some(String::new())
        } else {
            None
        };
        ComboboxMultipleToggleOutcome {
            next_values,
            next_input_value,
            changed: true,
        }
    } else {
        next_values.push(target_value.to_string());
        ComboboxMultipleToggleOutcome {
            next_values,
            next_input_value: Some(target_label.to_string()),
            changed: true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxKeyOutcome {
    pub prevent_default: bool,
    pub next_open: Option<bool>,
    pub next_highlighted: Option<Option<String>>,
    pub trigger_select: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn resolve_input_keydown(
    registry: &ComboboxOptionRegistry,
    is_open: bool,
    highlighted: Option<&str>,
    selected_value: Option<&str>,
    key: ComboboxNavKey,
    is_composing: bool,
    loop_focus: bool,
    disabled: bool,
    input_non_empty: bool,
) -> ComboboxKeyOutcome {
    let items: Vec<&ComboboxRegisteredItem> = registry.items().iter().collect();
    resolve_input_keydown_in_items(
        &items,
        is_open,
        highlighted,
        selected_value,
        key,
        is_composing,
        loop_focus,
        disabled,
        input_non_empty,
    )
}

/// Resolves keyboard navigation strictly over `visible_items` so filtered-out hidden items
/// can never be highlighted or selected via `ArrowDown`/`ArrowUp`/`PageDown`/`PageUp`/`Enter`.
#[allow(clippy::too_many_arguments)]
pub fn resolve_input_keydown_in_items(
    visible_items: &[&ComboboxRegisteredItem],
    is_open: bool,
    highlighted: Option<&str>,
    selected_value: Option<&str>,
    key: ComboboxNavKey,
    is_composing: bool,
    loop_focus: bool,
    disabled: bool,
    input_non_empty: bool,
) -> ComboboxKeyOutcome {
    if disabled {
        return ComboboxKeyOutcome::default();
    }

    let enabled: Vec<&ComboboxRegisteredItem> = visible_items
        .iter()
        .copied()
        .filter(|item| !item.disabled)
        .collect();
    let contains_enabled = |val: &str| enabled.iter().any(|item| item.value == val);
    let first_enabled = || enabled.first().copied();
    let last_enabled = || enabled.last().copied();
    let next_enabled = |current: Option<&str>| -> Option<&ComboboxRegisteredItem> {
        if enabled.is_empty() {
            return None;
        }
        let curr_idx = current.and_then(|val| enabled.iter().position(|item| item.value == val));
        let next_idx = match curr_idx {
            Some(idx) if idx + 1 < enabled.len() => idx + 1,
            Some(_) if loop_focus => 0,
            Some(idx) => idx,
            None => 0,
        };
        enabled.get(next_idx).copied()
    };
    let prev_enabled = |current: Option<&str>| -> Option<&ComboboxRegisteredItem> {
        if enabled.is_empty() {
            return None;
        }
        let curr_idx = current.and_then(|val| enabled.iter().position(|item| item.value == val));
        let prev_idx = match curr_idx {
            Some(0) if loop_focus => enabled.len() - 1,
            Some(0) => 0,
            Some(idx) => idx - 1,
            None => enabled.len() - 1,
        };
        enabled.get(prev_idx).copied()
    };
    let step_enabled = |current: Option<&str>, delta: isize| -> Option<&ComboboxRegisteredItem> {
        if enabled.is_empty() {
            return None;
        }
        let last_idx = enabled.len() - 1;
        let curr_idx = current.and_then(|val| enabled.iter().position(|item| item.value == val));
        let next_idx = match curr_idx {
            Some(idx) => {
                if loop_focus && delta > 0 && idx == last_idx {
                    0
                } else if loop_focus && delta < 0 && idx == 0 {
                    last_idx
                } else {
                    let target = idx as isize + delta;
                    if target <= 0 {
                        0
                    } else if target as usize >= last_idx {
                        last_idx
                    } else {
                        target as usize
                    }
                }
            }
            None => {
                if delta >= 0 {
                    0
                } else {
                    last_idx
                }
            }
        };
        enabled.get(next_idx).copied()
    };

    match key {
        // Home and End pass through to the native `<input>` caret.
        ComboboxNavKey::Home | ComboboxNavKey::End => ComboboxKeyOutcome::default(),

        ComboboxNavKey::ArrowDown => {
            if !is_open {
                let candidate = selected_value
                    .filter(|val| contains_enabled(val))
                    .map(str::to_owned)
                    .or_else(|| first_enabled().map(|item| item.value.clone()));
                ComboboxKeyOutcome {
                    prevent_default: true,
                    next_open: Some(true),
                    next_highlighted: Some(candidate),
                    trigger_select: false,
                }
            } else {
                let next = next_enabled(highlighted).map(|item| item.value.clone());
                ComboboxKeyOutcome {
                    prevent_default: true,
                    next_open: None,
                    next_highlighted: Some(next),
                    trigger_select: false,
                }
            }
        }

        ComboboxNavKey::ArrowUp => {
            if !is_open {
                let candidate = selected_value
                    .filter(|val| contains_enabled(val))
                    .map(str::to_owned)
                    .or_else(|| last_enabled().map(|item| item.value.clone()));
                ComboboxKeyOutcome {
                    prevent_default: true,
                    next_open: Some(true),
                    next_highlighted: Some(candidate),
                    trigger_select: false,
                }
            } else {
                let prev = prev_enabled(highlighted).map(|item| item.value.clone());
                ComboboxKeyOutcome {
                    prevent_default: true,
                    next_open: None,
                    next_highlighted: Some(prev),
                    trigger_select: false,
                }
            }
        }

        ComboboxNavKey::PageDown => {
            if !is_open {
                return ComboboxKeyOutcome::default();
            }
            let next = step_enabled(highlighted, COMBOBOX_PAGE_STEP).map(|item| item.value.clone());
            ComboboxKeyOutcome {
                prevent_default: true,
                next_open: None,
                next_highlighted: Some(next),
                trigger_select: false,
            }
        }

        ComboboxNavKey::PageUp => {
            if !is_open {
                return ComboboxKeyOutcome::default();
            }
            let prev =
                step_enabled(highlighted, -COMBOBOX_PAGE_STEP).map(|item| item.value.clone());
            ComboboxKeyOutcome {
                prevent_default: true,
                next_open: None,
                next_highlighted: Some(prev),
                trigger_select: false,
            }
        }

        ComboboxNavKey::AltArrowUp => {
            if !is_open {
                return ComboboxKeyOutcome::default();
            }
            ComboboxKeyOutcome {
                prevent_default: true,
                next_open: Some(false),
                next_highlighted: None,
                trigger_select: false,
            }
        }

        ComboboxNavKey::Tab => {
            if !is_open {
                return ComboboxKeyOutcome::default();
            }
            // Do NOT prevent default so Tab advances focus naturally.
            ComboboxKeyOutcome {
                prevent_default: false,
                next_open: Some(false),
                next_highlighted: None,
                trigger_select: false,
            }
        }

        ComboboxNavKey::Escape => {
            if !is_open {
                return ComboboxKeyOutcome::default();
            }
            // Prevent default so native host inputs do not clear focus on Escape.
            ComboboxKeyOutcome {
                prevent_default: true,
                next_open: Some(false),
                next_highlighted: None,
                trigger_select: false,
            }
        }

        ComboboxNavKey::Enter => {
            if is_composing || !is_open {
                return ComboboxKeyOutcome::default();
            }
            let can_select = highlighted.is_some_and(contains_enabled);
            ComboboxKeyOutcome {
                prevent_default: true,
                next_open: None,
                next_highlighted: None,
                trigger_select: can_select,
            }
        }

        ComboboxNavKey::Backspace => {
            if !is_open && input_non_empty {
                ComboboxKeyOutcome {
                    prevent_default: false,
                    next_open: Some(true),
                    next_highlighted: None,
                    trigger_select: false,
                }
            } else {
                ComboboxKeyOutcome::default()
            }
        }

        ComboboxNavKey::Printable => {
            if !is_open {
                ComboboxKeyOutcome {
                    prevent_default: false,
                    next_open: Some(true),
                    next_highlighted: None,
                    trigger_select: false,
                }
            } else if highlighted.is_none() {
                let first = first_enabled().map(|item| item.value.clone());
                ComboboxKeyOutcome {
                    prevent_default: false,
                    next_open: None,
                    next_highlighted: first.map(Some),
                    trigger_select: false,
                }
            } else {
                ComboboxKeyOutcome::default()
            }
        }
    }
}

/// Computes the target `scrollTop` for aligning an option item inside a scrollable viewport.
/// Returns `None` when the item is already aligned or dimensions are non-positive.
#[allow(clippy::too_many_arguments)]
pub fn compute_viewport_scroll_target(
    container_top: f64,
    container_bottom: f64,
    container_height: f64,
    current_scroll_top: f64,
    item_top: f64,
    item_bottom: f64,
    item_height: f64,
    alignment: ComboboxScrollAlignment,
) -> Option<f64> {
    if container_height <= 0.0 || item_height <= 0.0 {
        return None;
    }

    match alignment {
        ComboboxScrollAlignment::Nearest => {
            const EDGE_INSET: f64 = 1.0;
            let visible_bottom = container_bottom - EDGE_INSET;
            if item_top < container_top {
                Some((current_scroll_top + (item_top - container_top)).max(0.0))
            } else if item_bottom > visible_bottom {
                Some((current_scroll_top + (item_bottom - visible_bottom)).max(0.0))
            } else {
                None
            }
        }
        ComboboxScrollAlignment::Center => {
            let item_center = item_top + (item_height / 2.0);
            let container_center = container_top + (container_height / 2.0);
            let delta = item_center - container_center;
            let abs_delta = if delta < 0.0 { -delta } else { delta };
            if abs_delta < 0.5 {
                None
            } else {
                Some((current_scroll_top + delta).max(0.0))
            }
        }
    }
}
