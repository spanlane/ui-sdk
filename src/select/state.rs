use alloc::{borrow::ToOwned, string::String, vec, vec::Vec};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{
    foundation::{
        overlay::{DismissBehavior, PlacementAlign, PlacementSide, PortalHost, Presence},
        shared::{Direction, ScopeHandle},
        state::DataState,
    },
    kernel::{SelectionMode, SelectionModel},
};

use super::{
    attrs::{
        SelectContentAttributes, SelectItemAttributes, SelectPortalAttributes,
        SelectRootAttributes, SelectTriggerAttributes,
    },
    registry::{MountedOptionRegistry, SelectItemRegistration},
    relationships::SelectRelationships,
    types::{
        ItemAlignedPosition, ItemAlignedPositionInput, SELECT_PARTS, SelectItemData, SelectMode,
        SelectPart,
    },
};

/// Overlay open, portal, presence, and dismiss-policy lifecycle for a [`Select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectLifecycle {
    open: bool,
    portal_host: PortalHost,
    presence: Presence,
    escape_key_down_behavior: DismissBehavior,
    interact_outside_behavior: DismissBehavior,
}

impl Default for SelectLifecycle {
    fn default() -> Self {
        Self::new(false)
    }
}

impl SelectLifecycle {
    pub fn new(open: bool) -> Self {
        Self {
            open,
            portal_host: PortalHost::default_host(),
            presence: Presence::new(open).with_retained_mount(true),
            escape_key_down_behavior: DismissBehavior::Close,
            interact_outside_behavior: DismissBehavior::Close,
        }
    }

    pub fn with_open(mut self, open: bool) -> Self {
        self.set_open(open);
        self
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.presence.sync(open);
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn with_portal_host(mut self, portal_host: PortalHost) -> Self {
        self.portal_host = portal_host;
        self
    }

    pub fn set_portal_host(&mut self, portal_host: PortalHost) {
        self.portal_host = portal_host;
    }

    pub fn portal_host(&self) -> &PortalHost {
        &self.portal_host
    }

    pub fn portal_attributes(&self) -> SelectPortalAttributes {
        SelectPortalAttributes {
            host: self.portal_host.clone(),
        }
    }

    pub fn with_presence(mut self, presence: Presence) -> Self {
        self.presence = presence;
        self
    }

    pub fn set_presence(&mut self, presence: Presence) {
        self.presence = presence;
    }

    pub fn with_retained_mount(mut self, retain_mount: bool) -> Self {
        self.presence = self.presence.with_retained_mount(retain_mount);
        self
    }

    pub fn presence(&self) -> &Presence {
        &self.presence
    }

    pub fn presence_mut(&mut self) -> &mut Presence {
        &mut self.presence
    }

    pub const fn with_escape_key_down_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.escape_key_down_behavior = behavior;
        self
    }

    pub fn set_escape_key_down_behavior(&mut self, behavior: DismissBehavior) {
        self.escape_key_down_behavior = behavior;
    }

    pub const fn escape_key_down_behavior(&self) -> DismissBehavior {
        self.escape_key_down_behavior
    }

    pub const fn with_interact_outside_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.interact_outside_behavior = behavior;
        self
    }

    pub fn set_interact_outside_behavior(&mut self, behavior: DismissBehavior) {
        self.interact_outside_behavior = behavior;
    }

    pub const fn interact_outside_behavior(&self) -> DismissBehavior {
        self.interact_outside_behavior
    }
}

/// Pure outcome of toggling or clearing a [`Select`] option value.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SelectToggleOutcome {
    pub next_value: Option<String>,
    pub next_values: Vec<String>,
    pub changed: bool,
    pub should_close: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Select {
    scope: ScopeHandle,
    relationships: SelectRelationships,
    lifecycle: SelectLifecycle,
    mode: SelectMode,
    allow_deselect: bool,
    value: Option<String>,
    default_value: Option<String>,
    value_controlled: bool,
    values: Vec<String>,
    default_values: Vec<String>,
    values_controlled: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    highlight_item_on_hover: bool,
    name: Option<String>,
    form: Option<String>,
    autocomplete: Option<String>,
    items: Vec<SelectItemData>,
    loop_selection: bool,
}

impl Select {
    pub fn parts() -> &'static [SelectPart] {
        &SELECT_PARTS
    }

    pub fn new(scope: ScopeHandle) -> Self {
        Self {
            relationships: SelectRelationships::new(scope.clone()),
            scope,
            lifecycle: SelectLifecycle::new(false),
            mode: SelectMode::default(),
            allow_deselect: false,
            value: None,
            default_value: None,
            value_controlled: false,
            values: Vec::new(),
            default_values: Vec::new(),
            values_controlled: false,
            disabled: false,
            read_only: false,
            required: false,
            highlight_item_on_hover: true,
            name: None,
            form: None,
            autocomplete: None,
            items: Vec::new(),
            loop_selection: false,
        }
    }

    pub fn scope(&self) -> &ScopeHandle {
        &self.scope
    }

    pub fn lifecycle(&self) -> &SelectLifecycle {
        &self.lifecycle
    }

    pub fn lifecycle_mut(&mut self) -> &mut SelectLifecycle {
        &mut self.lifecycle
    }

    pub fn with_lifecycle(mut self, lifecycle: SelectLifecycle) -> Self {
        self.lifecycle = lifecycle;
        self
    }

    pub fn with_trigger_id(mut self, trigger_id: impl Into<String>) -> Self {
        self.relationships = self.relationships.with_trigger_id(trigger_id);
        self
    }

    pub fn with_content_id(mut self, content_id: impl Into<String>) -> Self {
        self.relationships = self.relationships.with_content_id(content_id);
        self
    }

    pub fn with_mode(mut self, mode: SelectMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_multiple(mut self, multiple: bool) -> Self {
        self.mode = if multiple {
            SelectMode::Multiple
        } else {
            SelectMode::Single
        };
        self
    }

    pub fn with_allow_deselect(mut self, allow: bool) -> Self {
        self.allow_deselect = allow;
        self
    }

    pub fn with_value_controlled(mut self, controlled: bool) -> Self {
        self.value_controlled = controlled;
        self
    }

    pub fn with_values_controlled(mut self, controlled: bool) -> Self {
        self.values_controlled = controlled;
        self
    }

    pub fn with_value(mut self, val: Option<String>) -> Self {
        self.value = val.clone();
        if self.default_value.is_none() {
            self.default_value = val.clone();
            self.default_values = val.as_ref().map(|v| vec![v.clone()]).unwrap_or_default();
        }
        self.values = val.map(|v| vec![v]).unwrap_or_default();
        self
    }

    pub fn with_default_value(mut self, val: Option<String>) -> Self {
        self.default_value = val.clone();
        if self.value.is_none() && !self.value_controlled {
            self.value = val.clone();
            self.values = val.map(|v| vec![v]).unwrap_or_default();
            self.default_values = self.values.clone();
        }
        self
    }

    pub fn with_values(mut self, vals: Vec<String>) -> Self {
        self.value = vals.first().cloned();
        if self.default_values.is_empty() {
            self.default_value = self.value.clone();
            self.default_values = vals.clone();
        }
        self.values = vals;
        self
    }

    pub fn with_default_values(mut self, vals: Vec<String>) -> Self {
        self.default_values = vals.clone();
        if self.values.is_empty() && !self.values_controlled {
            self.value = vals.first().cloned();
            self.default_value = self.value.clone();
            self.values = vals;
        }
        self
    }

    pub fn with_open(mut self, open: bool) -> Self {
        self.lifecycle.set_open(open);
        self
    }

    pub fn with_retained_mount(mut self, retain_mount: bool) -> Self {
        self.lifecycle = self.lifecycle.with_retained_mount(retain_mount);
        self
    }

    pub fn with_presence(mut self, presence: Presence) -> Self {
        self.lifecycle.set_presence(presence);
        self
    }

    pub fn with_escape_key_down_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.lifecycle.set_escape_key_down_behavior(behavior);
        self
    }

    pub fn with_interact_outside_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.lifecycle.set_interact_outside_behavior(behavior);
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

    pub fn with_highlight_item_on_hover(mut self, highlight: bool) -> Self {
        self.highlight_item_on_hover = highlight;
        self
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn with_form(mut self, form: impl Into<String>) -> Self {
        self.form = Some(form.into());
        self
    }

    pub fn with_autocomplete(mut self, autocomplete: impl Into<String>) -> Self {
        self.autocomplete = Some(autocomplete.into());
        self
    }

    pub fn with_items(mut self, items: Vec<SelectItemData>) -> Self {
        self.items = items;
        self
    }

    pub fn with_loop(mut self, loop_selection: bool) -> Self {
        self.loop_selection = loop_selection;
        self
    }

    pub fn with_portal_host(mut self, portal_host: PortalHost) -> Self {
        self.lifecycle.set_portal_host(portal_host);
        self
    }

    pub const fn mode(&self) -> SelectMode {
        self.mode
    }

    pub const fn is_multiple(&self) -> bool {
        self.mode.is_multiple()
    }

    pub fn portal_host(&self) -> &PortalHost {
        self.lifecycle.portal_host()
    }

    pub fn presence(&self) -> &Presence {
        self.lifecycle.presence()
    }

    pub const fn escape_key_down_behavior(&self) -> DismissBehavior {
        self.lifecycle.escape_key_down_behavior()
    }

    pub const fn interact_outside_behavior(&self) -> DismissBehavior {
        self.lifecycle.interact_outside_behavior()
    }

    pub fn portal_attributes(&self) -> SelectPortalAttributes {
        self.lifecycle.portal_attributes()
    }

    pub fn relationships(&self) -> &SelectRelationships {
        &self.relationships
    }

    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    pub fn default_value(&self) -> Option<&str> {
        self.default_value.as_deref()
    }

    pub fn values(&self) -> &[String] {
        &self.values
    }

    pub fn default_values(&self) -> &[String] {
        &self.default_values
    }

    pub const fn is_value_controlled(&self) -> bool {
        self.value_controlled
    }

    pub const fn is_values_controlled(&self) -> bool {
        self.values_controlled
    }

    pub fn items(&self) -> &[SelectItemData] {
        &self.items
    }

    pub fn registry(&self) -> MountedOptionRegistry {
        let mut reg = MountedOptionRegistry::new();
        for item in &self.items {
            reg.register(SelectItemRegistration::new(
                self.relationships.item_id(&item.value),
                item.value.clone(),
                item.text.clone(),
                item.disabled,
            ));
        }
        reg
    }

    pub const fn loop_selection(&self) -> bool {
        self.loop_selection
    }

    pub const fn is_open(&self) -> bool {
        self.lifecycle.is_open()
    }

    pub const fn allows_deselect(&self) -> bool {
        self.allow_deselect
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

    pub const fn highlight_item_on_hover(&self) -> bool {
        self.highlight_item_on_hover
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn form(&self) -> Option<&str> {
        self.form.as_deref()
    }

    pub fn autocomplete(&self) -> Option<&str> {
        self.autocomplete.as_deref()
    }

    /// Returns `true` when `val` is non-empty and currently selected under [`Self::mode`].
    pub fn is_value_selected(&self, val: &str) -> bool {
        if val.is_empty() {
            return false;
        }
        match self.mode {
            SelectMode::Single => self.value.as_deref() == Some(val),
            SelectMode::Multiple => self.values.iter().any(|v| v == val),
        }
    }

    /// Returns `true` when at least one non-empty option value is currently selected.
    pub fn has_selected_value(&self) -> bool {
        match self.mode {
            SelectMode::Single => self.value.as_deref().is_some_and(|v| !v.is_empty()),
            SelectMode::Multiple => self.values.iter().any(|v| !v.is_empty()),
        }
    }

    /// Computes the next selection outcome when activating `val`, backed by
    /// [`SelectionModel`].
    ///
    /// - Disabled or read-only selects refuse value changes (`changed = false`, `should_close = false`).
    /// - An empty `val` (`""`) acts as a clear-item placeholder reset and closes the popup.
    /// - Single mode honors `allow_deselect` and closes after activation.
    /// - Multiple mode toggles membership freely and keeps the popup open.
    pub fn apply_toggle(&self, val: &str) -> SelectToggleOutcome {
        if self.disabled || self.read_only {
            return SelectToggleOutcome {
                next_value: self.value.clone(),
                next_values: self.values.clone(),
                changed: false,
                should_close: false,
            };
        }

        if val.is_empty() {
            let changed = self.has_selected_value();
            return SelectToggleOutcome {
                next_value: None,
                next_values: Vec::new(),
                changed,
                should_close: true,
            };
        }

        let effective_allow_deselect = self.mode.is_multiple() || self.allow_deselect;
        let mut model =
            SelectionModel::new(SelectionMode::from(self.mode), effective_allow_deselect);

        match self.mode {
            SelectMode::Single => {
                if let Some(current) = self.value.as_deref().filter(|v| !v.is_empty()) {
                    model.select(current.to_owned());
                }
            }
            SelectMode::Multiple => {
                for current in &self.values {
                    if !current.is_empty() {
                        model.select(current.clone());
                    }
                }
            }
        }

        let changed = model.toggle(val.to_owned());
        let next_values = model.selected().to_vec();
        let next_value = next_values.first().cloned();

        SelectToggleOutcome {
            next_value,
            next_values,
            changed,
            should_close: self.mode.is_single(),
        }
    }

    pub fn root_attributes(&self) -> SelectRootAttributes {
        SelectRootAttributes {
            id: self.relationships.root_id().to_owned(),
            data_state: if self.is_open() {
                DataState::Open
            } else {
                DataState::Closed
            },
            disabled: self.disabled,
            invalid: false,
        }
    }

    pub fn trigger_attributes(&self) -> SelectTriggerAttributes {
        let is_placeholder = !self.has_selected_value();

        SelectTriggerAttributes {
            id: self.relationships.trigger_id().to_owned(),
            role: "combobox",
            aria_haspopup: "listbox",
            aria_expanded: if self.is_open() { "true" } else { "false" },
            aria_controls: if self.is_open() {
                Some(self.relationships.content_id().to_owned())
            } else {
                None
            },
            content_id: self.relationships.content_id().to_owned(),
            aria_disabled: if self.disabled { Some("true") } else { None },
            aria_required: if self.required { Some("true") } else { None },
            aria_invalid: None,
            aria_describedby: None,
            aria_labelledby: None,
            data_state: if self.is_open() {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_placeholder: is_placeholder,
            disabled: self.disabled,
            invalid: false,
            data_invalid: None,
            tabindex: if self.disabled { -1 } else { 0 },
        }
    }

    pub fn content_attributes(&self, activedescendant: Option<String>) -> SelectContentAttributes {
        self.content_attributes_with_side_and_align(
            activedescendant,
            PlacementSide::Bottom,
            PlacementAlign::Start,
        )
    }

    pub fn content_attributes_with_side(
        &self,
        activedescendant: Option<String>,
        side: PlacementSide,
    ) -> SelectContentAttributes {
        self.content_attributes_with_side_and_align(activedescendant, side, PlacementAlign::Start)
    }

    pub fn content_attributes_with_side_and_align(
        &self,
        activedescendant: Option<String>,
        side: PlacementSide,
        align: PlacementAlign,
    ) -> SelectContentAttributes {
        SelectContentAttributes {
            id: self.relationships.content_id().to_owned(),
            role: "listbox",
            tabindex: -1,
            aria_activedescendant: activedescendant,
            data_state: if self.is_open() {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_side: side,
            data_align: align,
            reference_hidden: false,
        }
    }

    pub fn item_attributes(
        &self,
        item_val: &str,
        is_highlighted: bool,
        disabled: bool,
    ) -> SelectItemAttributes {
        let is_selected = self.is_value_selected(item_val);
        let eff_disabled = self.disabled || disabled;

        SelectItemAttributes {
            id: self.relationships.item_id(item_val),
            role: "option",
            aria_selected: if is_selected { "true" } else { "false" },
            aria_disabled: if eff_disabled { Some("true") } else { None },
            data_state: if is_selected { "checked" } else { "unchecked" },
            is_highlighted,
            disabled: eff_disabled,
            value: item_val.to_owned(),
            label: item_val.to_owned(),
        }
    }
}

/// Computes fixed-viewport item-aligned geometry that overlays the selected (or first) option
/// directly over the trigger text, clamped within viewport margins.
///
/// Returns `fell_back_to_popper: true` when required geometry is missing, non-finite,
/// degenerate, or the trigger lies outside the viewport.
pub fn compute_item_aligned_position(input: &ItemAlignedPositionInput) -> ItemAlignedPosition {
    let fallback = ItemAlignedPosition {
        top: 0.0,
        left: 0.0,
        min_width: 0.0,
        height: 0.0,
        scroll_top: 0.0,
        fell_back_to_popper: true,
    };

    let Some(selected_item_rect) = input.selected_item_rect else {
        return fallback;
    };

    if !input.window_width.is_finite()
        || !input.window_height.is_finite()
        || !input.trigger_rect.x.is_finite()
        || !input.trigger_rect.y.is_finite()
        || !input.trigger_rect.width.is_finite()
        || !input.trigger_rect.height.is_finite()
        || !input.content_rect.width.is_finite()
        || !input.content_rect.height.is_finite()
        || !selected_item_rect.height.is_finite()
    {
        return fallback;
    }

    if input.window_width <= 0.0
        || input.window_height <= 0.0
        || input.trigger_rect.width <= 0.0
        || input.trigger_rect.height <= 0.0
        || input.content_rect.width <= 0.0
        || input.content_rect.height <= 0.0
        || selected_item_rect.height <= 0.0
    {
        return fallback;
    }

    // Trigger completely outside viewport cannot host an item-aligned overlay over itself.
    if input.trigger_rect.bottom() < 0.0 || input.trigger_rect.top() > input.window_height {
        return fallback;
    }

    let margin = if input.content_margin.is_finite() {
        input.content_margin.max(0.0)
    } else {
        0.0
    };
    let available_width = input.window_width - margin * 2.0;
    let available_height = input.window_height - margin * 2.0;
    if available_width <= 0.0 || available_height <= 0.0 {
        return fallback;
    }

    // Horizontal positioning: align item text edge with trigger value text edge.
    let value_rect = input.value_rect.unwrap_or(input.trigger_rect);
    let item_text_rect = input.selected_item_text_rect.unwrap_or(selected_item_rect);

    let (min_width, left) = match input.direction {
        Direction::Ltr => {
            let item_text_offset = item_text_rect.left() - input.content_rect.left();
            let raw_left = value_rect.left() - item_text_offset;
            let left_delta = input.trigger_rect.left() - raw_left;
            let min_width = (input.trigger_rect.width + left_delta).max(input.trigger_rect.width);
            let content_width = min_width.max(input.content_rect.width);
            let right_edge = input.window_width - margin;
            let max_left = (right_edge - content_width).max(margin);
            (min_width, raw_left.clamp(margin, max_left))
        }
        Direction::Rtl => {
            let item_text_offset = input.content_rect.right() - item_text_rect.right();
            let raw_right_edge = value_rect.right() + item_text_offset;
            let right_delta = raw_right_edge - input.trigger_rect.right();
            let min_width = (input.trigger_rect.width + right_delta).max(input.trigger_rect.width);
            let content_width = min_width.max(input.content_rect.width);
            let raw_left = raw_right_edge - content_width;
            let right_edge = input.window_width - margin;
            let max_left = (right_edge - content_width).max(margin);
            (min_width, raw_left.clamp(margin, max_left))
        }
    };

    // Vertical positioning: align selected item midpoint with trigger midpoint.
    let items_height = if input.viewport_scroll_height.is_finite() && input.viewport_scroll_height > 0.0
    {
        input.viewport_scroll_height
    } else {
        input.content_rect.height
    };
    let chrome_top = input.content_border_top.max(0.0) + input.content_padding_top.max(0.0);
    let chrome_bottom = input.content_padding_bottom.max(0.0) + input.content_border_bottom.max(0.0);
    let full_content_height = chrome_top + items_height + chrome_bottom;

    let selected_item_half_height = selected_item_rect.height * 0.5;
    let min_content_height = (selected_item_rect.height * 5.0)
        .min(full_content_height)
        .min(available_height);

    let trigger_middle_y = input.trigger_rect.top() + input.trigger_rect.height * 0.5;
    let item_offset_top = if input.selected_item_offset_top.is_finite() {
        input.selected_item_offset_top.max(0.0)
    } else {
        0.0
    };
    let content_top_to_item_middle = chrome_top + item_offset_top + selected_item_half_height;
    let ideal_top = trigger_middle_y - content_top_to_item_middle;

    let (top, height, scroll_top) = if full_content_height <= available_height {
        let height = full_content_height;
        let max_top = (input.window_height - margin - height).max(margin);
        let top = ideal_top.clamp(margin, max_top);
        (top, height, 0.0)
    } else {
        let top_candidate = ideal_top.max(margin);
        let available_below = (input.window_height - margin - top_candidate).max(0.0);
        let (top, height) = if available_below >= min_content_height {
            (
                top_candidate,
                full_content_height.min(available_below).min(available_height),
            )
        } else {
            let height = min_content_height.min(available_height);
            let top = (input.window_height - margin - height).max(margin);
            (top, height)
        };
        let max_scroll = (full_content_height - height).max(0.0);
        let scroll_top = (top + content_top_to_item_middle - trigger_middle_y).clamp(0.0, max_scroll);
        (top, height, scroll_top)
    };

    ItemAlignedPosition {
        top,
        left,
        min_width,
        height,
        scroll_top,
        fell_back_to_popper: false,
    }
}
