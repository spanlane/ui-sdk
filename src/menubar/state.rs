use alloc::{borrow::ToOwned, string::String, vec::Vec};

use crate::foundation::{
    overlay::GeometryVars,
    shared::{Direction, Orientation, data_disabled_attr, data_presence_attr},
};
use crate::menu::{
    MenuKey, MenuVariant, menu_css_vars, menu_css_vars_with_prefix, menu_orientation_str,
};

use super::{
    attrs::{MenubarRootAttributes, MenubarTriggerAttributes},
    relationships::MenubarRelationships,
    types::{
        MENUBAR_DEFAULT_LOOP_FOCUS, MENUBAR_DEFAULT_MODAL, MenubarCrossMenuResult,
        MenubarMenuEntry, MenubarNavigationStep,
    },
};

/// Pure headless state machine coordinating top-level `Menubar` focus, hover swap, and cross-menu arrows.
#[derive(Clone, Debug, PartialEq)]
pub struct MenubarState {
    relationships: MenubarRelationships,
    active_value: Option<String>,
    current_tabstop_value: Option<String>,
    highlighted_value: Option<String>,
    direction: Direction,
    orientation: Orientation,
    loop_focus: bool,
    modal: bool,
    disabled: bool,
    menus: Vec<MenubarMenuEntry>,
}

impl MenubarState {
    pub fn new(relationships: MenubarRelationships) -> Self {
        Self {
            relationships,
            active_value: None,
            current_tabstop_value: None,
            highlighted_value: None,
            direction: Direction::Ltr,
            orientation: Orientation::Horizontal,
            loop_focus: MENUBAR_DEFAULT_LOOP_FOCUS,
            modal: MENUBAR_DEFAULT_MODAL,
            disabled: false,
            menus: Vec::new(),
        }
    }

    pub fn with_active_value(mut self, active_value: Option<String>) -> Self {
        self.active_value = active_value;
        self
    }

    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn with_loop_focus(mut self, loop_focus: bool) -> Self {
        self.loop_focus = loop_focus;
        self
    }

    pub fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn relationships(&self) -> &MenubarRelationships {
        &self.relationships
    }

    pub fn active_value(&self) -> Option<&str> {
        self.active_value.as_deref()
    }

    pub fn set_active_value(&mut self, value: Option<String>) {
        self.active_value = value;
    }

    pub fn current_tabstop_value(&self) -> Option<&str> {
        self.current_tabstop_value.as_deref()
    }

    pub fn set_current_tabstop_value(&mut self, value: Option<String>) {
        self.current_tabstop_value = value;
    }

    pub fn highlighted_value(&self) -> Option<&str> {
        self.highlighted_value.as_deref()
    }

    pub fn set_highlighted_value(&mut self, value: Option<String>) {
        self.highlighted_value = value;
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    pub fn loop_focus(&self) -> bool {
        self.loop_focus
    }

    pub fn is_modal(&self) -> bool {
        self.modal
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Returns `true` when any top-level menu inside this menubar is currently open.
    pub fn has_submenu_open(&self) -> bool {
        self.active_value.is_some()
    }

    /// Returns `Some("")` for `data-has-submenu-open` while any menu is open, or `None` otherwise.
    pub fn data_has_submenu_open(&self) -> Option<&'static str> {
        data_presence_attr(self.has_submenu_open())
    }

    /// Returns `Some("")` for `data-modal` when the menubar is modal, or `None` otherwise.
    pub fn data_modal(&self) -> Option<&'static str> {
        data_presence_attr(self.modal)
    }

    /// Returns `Some("")` for `data-disabled` when the menubar is disabled, or `None` otherwise.
    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }

    /// Returns the WAI-ARIA / `data-orientation` token for the current orientation.
    pub fn data_orientation(&self) -> &'static str {
        menu_orientation_str(self.orientation)
    }

    pub fn menus(&self) -> &[MenubarMenuEntry] {
        &self.menus
    }

    pub fn register_menu(&mut self, entry: MenubarMenuEntry) {
        if let Some(existing) = self.menus.iter_mut().find(|m| m.value == entry.value) {
            *existing = entry;
        } else {
            self.menus.push(entry);
        }
        self.menus.sort_by_key(|m| m.dom_order);
        self.ensure_valid_tabstop();
    }

    pub fn unregister_menu(&mut self, value: &str) {
        self.menus.retain(|m| m.value != value);
        if self.active_value.as_deref() == Some(value) {
            self.active_value = None;
        }
        if self.current_tabstop_value.as_deref() == Some(value) {
            self.current_tabstop_value = None;
        }
        if self.highlighted_value.as_deref() == Some(value) {
            self.highlighted_value = None;
        }
        self.ensure_valid_tabstop();
    }

    pub fn sync_dom_order(&mut self, ordered_trigger_ids: &[String]) {
        for entry in &mut self.menus {
            if let Some(pos) = ordered_trigger_ids
                .iter()
                .position(|id| id == &entry.trigger_id)
            {
                entry.dom_order = pos;
            }
        }
        self.menus.sort_by_key(|m| m.dom_order);
        self.ensure_valid_tabstop();
    }

    fn ensure_valid_tabstop(&mut self) {
        let valid = self
            .current_tabstop_value
            .as_deref()
            .is_some_and(|val| self.menus.iter().any(|m| m.value == val && !m.disabled));
        if !valid {
            self.current_tabstop_value = self
                .menus
                .iter()
                .find(|m| !m.disabled)
                .map(|m| m.value.clone());
        }
    }

    pub fn is_tabstop(&self, value: &str) -> bool {
        if let Some(ref current) = self.current_tabstop_value {
            current == value
        } else {
            self.menus
                .iter()
                .find(|m| !m.disabled)
                .is_some_and(|first| first.value == value)
        }
    }

    /// Open `value`, returning `(previous_active_value, skip_exit_animation)`.
    pub fn open_menu(&mut self, value: &str) -> (Option<String>, bool) {
        let previous = self.active_value.take();
        let skip_exit_animation = previous.as_deref().is_some_and(|prev| prev != value);
        self.active_value = Some(value.to_owned());
        self.current_tabstop_value = Some(value.to_owned());
        (previous, skip_exit_animation)
    }

    pub fn close_menu(&mut self, value: &str) -> bool {
        if self.active_value.as_deref() == Some(value) {
            self.active_value = None;
            true
        } else {
            false
        }
    }

    pub fn close_all(&mut self) {
        self.active_value = None;
    }

    pub fn is_trigger_element_id(&self, id: &str) -> bool {
        self.menus.iter().any(|m| m.trigger_id == id)
    }

    pub fn first_enabled_menu(&self) -> Option<&MenubarMenuEntry> {
        self.menus.iter().find(|m| !m.disabled)
    }

    pub fn last_enabled_menu(&self) -> Option<&MenubarMenuEntry> {
        self.menus.iter().rev().find(|m| !m.disabled)
    }

    pub fn adjacent_enabled_menu(
        &self,
        current_value: &str,
        forward: bool,
    ) -> Option<&MenubarMenuEntry> {
        let enabled: Vec<&MenubarMenuEntry> = self.menus.iter().filter(|m| !m.disabled).collect();
        if enabled.is_empty() {
            return None;
        }
        let pos = enabled.iter().position(|m| m.value == current_value)?;
        if forward {
            if pos + 1 < enabled.len() {
                Some(enabled[pos + 1])
            } else if self.loop_focus {
                Some(enabled[0])
            } else {
                None
            }
        } else if pos > 0 {
            Some(enabled[pos - 1])
        } else if self.loop_focus {
            Some(enabled[enabled.len() - 1])
        } else {
            None
        }
    }

    /// Hover-switch rule: hovering a sibling trigger swaps active menu ONLY when one is already open.
    pub fn on_trigger_pointer_enter(&self, value: &str) -> Option<&MenubarMenuEntry> {
        if self.disabled
            || self.active_value.is_none()
            || self.active_value.as_deref() == Some(value)
        {
            return None;
        }
        self.menus.iter().find(|m| m.value == value && !m.disabled)
    }

    /// Resolve keyboard navigation when focus is on a `Menubar.Trigger`.
    pub fn on_trigger_key(&self, current_value: &str, key: MenuKey) -> MenubarNavigationStep {
        if self.disabled {
            return MenubarNavigationStep::None;
        }

        let is_open = self.active_value.is_some();

        if key == MenuKey::Escape {
            return MenubarNavigationStep::CloseAll;
        }

        let is_vertical = matches!(self.orientation, Orientation::Vertical);
        let inline_forward = match self.direction {
            Direction::Ltr => MenuKey::ArrowRight,
            Direction::Rtl => MenuKey::ArrowLeft,
        };
        let inline_backward = match self.direction {
            Direction::Ltr => MenuKey::ArrowLeft,
            Direction::Rtl => MenuKey::ArrowRight,
        };

        let (next_key, prev_key, open_first, open_last) = if is_vertical {
            (
                MenuKey::ArrowDown,
                MenuKey::ArrowUp,
                matches!(key, MenuKey::Enter | MenuKey::Space) || key == inline_forward,
                key == inline_backward,
            )
        } else {
            (
                inline_forward,
                inline_backward,
                matches!(key, MenuKey::Enter | MenuKey::Space | MenuKey::ArrowDown),
                matches!(key, MenuKey::ArrowUp),
            )
        };

        if open_first {
            return MenubarNavigationStep::OpenCurrentAndFocusFirst {
                value: current_value.to_owned(),
            };
        }

        if open_last {
            return MenubarNavigationStep::OpenCurrentAndFocusLast {
                value: current_value.to_owned(),
            };
        }

        let target = if key == next_key {
            self.adjacent_enabled_menu(current_value, true)
        } else if key == prev_key {
            self.adjacent_enabled_menu(current_value, false)
        } else if key == MenuKey::Home {
            self.first_enabled_menu()
        } else if key == MenuKey::End {
            self.last_enabled_menu()
        } else {
            None
        };

        let Some(entry) = target else {
            return MenubarNavigationStep::None;
        };

        if is_open {
            MenubarNavigationStep::FocusAndOpenMenu {
                value: entry.value.clone(),
                trigger_id: entry.trigger_id.clone(),
            }
        } else {
            MenubarNavigationStep::FocusTrigger {
                value: entry.value.clone(),
                trigger_id: entry.trigger_id.clone(),
            }
        }
    }

    /// Resolve cross-menu horizontal arrow navigation from inside an open `Menubar.Content` or `SubContent`.
    pub fn resolve_cross_menu_arrow(
        &self,
        current_value: &str,
        key: MenuKey,
        on_sub_trigger: bool,
        in_submenu: bool,
    ) -> MenubarCrossMenuResult {
        if self.disabled || matches!(self.orientation, Orientation::Vertical) {
            return MenubarCrossMenuResult::None;
        }

        let forward_key = match self.direction {
            Direction::Ltr => MenuKey::ArrowRight,
            Direction::Rtl => MenuKey::ArrowLeft,
        };
        let backward_key = match self.direction {
            Direction::Ltr => MenuKey::ArrowLeft,
            Direction::Rtl => MenuKey::ArrowRight,
        };

        let next_entry = if key == forward_key && !on_sub_trigger {
            self.adjacent_enabled_menu(current_value, true)
        } else if key == backward_key && !in_submenu {
            self.adjacent_enabled_menu(current_value, false)
        } else {
            None
        };

        match next_entry {
            Some(entry) if entry.value != current_value => MenubarCrossMenuResult::SwitchToMenu {
                value: entry.value.clone(),
                trigger_id: entry.trigger_id.clone(),
            },
            _ => MenubarCrossMenuResult::None,
        }
    }

    pub fn css_vars(geometry: &GeometryVars) -> Vec<(String, String)> {
        menu_css_vars(geometry, MenuVariant::Menubar)
    }

    pub fn css_vars_with_prefix(geometry: &GeometryVars, prefix: &str) -> Vec<(String, String)> {
        menu_css_vars_with_prefix(geometry, MenuVariant::Menubar, prefix)
    }

    pub fn root_attrs(&self) -> MenubarRootAttributes {
        MenubarRootAttributes::new(self.relationships.root_id().to_owned(), self.direction)
            .with_orientation(self.orientation)
            .with_modal(self.modal)
            .with_has_submenu_open(self.has_submenu_open())
            .with_disabled(self.disabled)
    }

    pub fn trigger_attrs(
        &self,
        value: &str,
        trigger_id: String,
        content_id: &str,
        disabled: bool,
    ) -> MenubarTriggerAttributes {
        let effective_disabled = self.disabled || disabled;
        let open = !effective_disabled && self.active_value.as_deref() == Some(value);
        let highlighted =
            !effective_disabled && (open || self.highlighted_value.as_deref() == Some(value));
        let tabstop = !effective_disabled && self.is_tabstop(value);
        MenubarTriggerAttributes::from_parts(
            trigger_id,
            content_id,
            open,
            effective_disabled,
            highlighted,
            tabstop,
        )
    }
}
