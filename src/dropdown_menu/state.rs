use alloc::{borrow::ToOwned, string::String, vec::Vec};

use crate::foundation::{
    overlay::{FloatingLayer, GeometryVars, PortalHost},
    shared::Direction,
    state::DataState,
};
use crate::menu::{
    MenuContentState, MenuKey, MenuOpenFocusTarget, MenuPart, MenuVariant, menu_css_vars,
    menu_css_vars_with_prefix,
};

use super::{
    attrs::{
        DropdownMenuContentAttributes, DropdownMenuRootAttributes, DropdownMenuTriggerAttributes,
    },
    relationships::DropdownMenuRelationships,
    types::{
        DROPDOWN_MENU_DEFAULT_HOVER_CLOSE_DELAY_MS, DROPDOWN_MENU_DEFAULT_HOVER_OPEN_DELAY_MS,
        DROPDOWN_MENU_DEFAULT_OPEN_ON_HOVER, DropdownMenuTriggerAction,
    },
};

/// Pure headless state container for a `DropdownMenu` root + trigger + content pair.
#[derive(Clone, Debug, PartialEq)]
pub struct DropdownMenuState {
    relationships: DropdownMenuRelationships,
    content: MenuContentState,
    disabled: bool,
    open_focus_target: MenuOpenFocusTarget,
    open_on_hover: bool,
    hover_open_delay_ms: u64,
    hover_close_delay_ms: u64,
}

impl DropdownMenuState {
    pub fn new(relationships: DropdownMenuRelationships, open: bool) -> Self {
        let content_id = relationships.content_id().to_owned();
        Self {
            relationships,
            content: MenuContentState::new(MenuVariant::DropdownMenu, content_id, open),
            disabled: false,
            open_focus_target: MenuOpenFocusTarget::ContentContainer,
            open_on_hover: DROPDOWN_MENU_DEFAULT_OPEN_ON_HOVER,
            hover_open_delay_ms: DROPDOWN_MENU_DEFAULT_HOVER_OPEN_DELAY_MS,
            hover_close_delay_ms: DROPDOWN_MENU_DEFAULT_HOVER_CLOSE_DELAY_MS,
        }
    }

    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.content = self.content.with_direction(direction);
        self
    }

    pub fn with_modal(mut self, modal: bool) -> Self {
        self.content = self.content.with_modal(modal);
        self
    }

    pub fn with_loop_focus(mut self, loop_focus: bool) -> Self {
        self.content = self.content.with_loop_focus(loop_focus);
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_portal_host(mut self, portal_host: PortalHost) -> Self {
        self.content = self.content.with_portal_host(portal_host);
        self
    }

    pub fn with_floating(mut self, floating: FloatingLayer) -> Self {
        self.content = self.content.with_floating(floating);
        self
    }

    pub fn with_open_on_hover(mut self, open_on_hover: bool) -> Self {
        self.open_on_hover = open_on_hover;
        self
    }

    pub fn with_hover_open_delay_ms(mut self, delay_ms: u64) -> Self {
        self.hover_open_delay_ms = delay_ms;
        self
    }

    pub fn with_hover_close_delay_ms(mut self, delay_ms: u64) -> Self {
        self.hover_close_delay_ms = delay_ms;
        self
    }

    pub fn relationships(&self) -> &DropdownMenuRelationships {
        &self.relationships
    }

    pub fn content(&self) -> &MenuContentState {
        &self.content
    }

    pub fn content_mut(&mut self) -> &mut MenuContentState {
        &mut self.content
    }

    pub fn is_open(&self) -> bool {
        self.content.is_open()
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn is_modal(&self) -> bool {
        self.content.is_modal()
    }

    pub fn open_on_hover(&self) -> bool {
        self.open_on_hover
    }

    pub fn hover_open_delay_ms(&self) -> u64 {
        self.hover_open_delay_ms
    }

    pub fn hover_close_delay_ms(&self) -> u64 {
        self.hover_close_delay_ms
    }

    pub fn data_state(&self) -> DataState {
        self.content.data_state()
    }

    pub fn open_focus_target(&self) -> MenuOpenFocusTarget {
        self.open_focus_target
    }

    pub fn set_open_focus_target(&mut self, target: MenuOpenFocusTarget) {
        self.open_focus_target = target;
    }

    pub fn resolve_trigger_pointer_down(&self, trigger_disabled: bool) -> DropdownMenuTriggerAction {
        if self.disabled || trigger_disabled {
            DropdownMenuTriggerAction::Ignore
        } else {
            DropdownMenuTriggerAction::ToggleOpen
        }
    }

    pub fn resolve_trigger_key(
        &self,
        key: MenuKey,
        trigger_disabled: bool,
    ) -> DropdownMenuTriggerAction {
        if self.disabled || trigger_disabled {
            return DropdownMenuTriggerAction::Ignore;
        }
        match key {
            MenuKey::Enter | MenuKey::Space | MenuKey::ArrowDown => {
                DropdownMenuTriggerAction::OpenAndFocusFirst
            }
            _ => DropdownMenuTriggerAction::Ignore,
        }
    }

    pub fn css_vars(&self, geometry: &GeometryVars) -> Vec<(String, String)> {
        menu_css_vars(geometry, MenuVariant::DropdownMenu)
    }

    pub fn css_vars_with_prefix(
        &self,
        geometry: &GeometryVars,
        prefix: &str,
    ) -> Vec<(String, String)> {
        menu_css_vars_with_prefix(geometry, MenuVariant::DropdownMenu, prefix)
    }

    pub fn root_attrs(&self) -> DropdownMenuRootAttributes {
        DropdownMenuRootAttributes::new(
            self.relationships.root_id().to_owned(),
            self.is_open(),
            MenuVariant::DropdownMenu,
        )
    }

    pub fn trigger_attrs(&self, trigger_disabled: bool) -> DropdownMenuTriggerAttributes {
        DropdownMenuTriggerAttributes::from_parts(
            self.relationships.trigger_id().to_owned(),
            self.relationships.content_id(),
            self.is_open(),
            self.disabled || trigger_disabled,
            MenuVariant::DropdownMenu,
        )
    }

    pub fn content_attrs(&self) -> DropdownMenuContentAttributes {
        DropdownMenuContentAttributes::new(
            self.relationships.content_id().to_owned(),
            self.relationships.wrapper_id().to_owned(),
            Some(self.relationships.trigger_id().to_owned()),
            self.content.direction(),
            self.is_open(),
            self.content.floating().data_side(),
            self.content.floating().data_align(),
            MenuVariant::DropdownMenu,
            MenuPart::Content,
        )
    }
}
