use alloc::string::String;

use crate::foundation::{
    overlay::PortalHost,
    shared::data_disabled_attr,
    state::DataState,
};

use super::types::DrawerStateRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerRootAttributes {
    pub(crate) id: String,
    pub(crate) data_state: DataState,
    pub(crate) data_drawer_direction: &'static str,
}

impl DrawerRootAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_drawer_direction(&self) -> &'static str {
        self.data_drawer_direction
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerTriggerAttributes {
    pub(crate) id: String,
    pub(crate) target_content_id: String,
    pub(crate) aria_controls: Option<String>,
    pub(crate) aria_expanded: bool,
    pub(crate) disabled: bool,
    pub(crate) data_state: DataState,
    pub(crate) open_request: DrawerStateRequest,
}

impl DrawerTriggerAttributes {
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn target_content_id(&self) -> &str {
        &self.target_content_id
    }

    pub fn aria_controls(&self) -> Option<&str> {
        self.aria_controls.as_deref()
    }

    pub const fn aria_expanded(&self) -> bool {
        self.aria_expanded
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn open_request(&self) -> DrawerStateRequest {
        self.open_request
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerPortalAttributes {
    pub(crate) host: PortalHost,
}

impl DrawerPortalAttributes {
    pub fn host(&self) -> &PortalHost {
        &self.host
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerOverlayAttributes {
    pub(crate) id: String,
    pub(crate) role: &'static str,
    pub(crate) data_state: DataState,
    pub(crate) data_drawer_direction: &'static str,
    pub(crate) data_side: &'static str,
    pub(crate) data_dragging: Option<&'static str>,
    pub(crate) data_nested: Option<&'static str>,
    pub(crate) data_nested_open: Option<&'static str>,
    pub(crate) data_interactive: Option<&'static str>,
}

impl DrawerOverlayAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_drawer_direction(&self) -> &'static str {
        self.data_drawer_direction
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_dragging(&self) -> Option<&'static str> {
        self.data_dragging
    }

    pub const fn data_nested(&self) -> Option<&'static str> {
        self.data_nested
    }

    pub const fn data_nested_open(&self) -> Option<&'static str> {
        self.data_nested_open
    }

    pub const fn data_interactive(&self) -> Option<&'static str> {
        self.data_interactive
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerContentAttributes {
    pub(crate) id: String,
    pub(crate) role: &'static str,
    pub(crate) aria_modal: bool,
    pub(crate) aria_labelledby: String,
    pub(crate) aria_describedby: String,
    pub(crate) data_state: DataState,
    pub(crate) data_drawer_direction: &'static str,
    pub(crate) data_side: &'static str,
    pub(crate) data_dragging: Option<&'static str>,
    pub(crate) data_snap_point: Option<String>,
    pub(crate) data_expanded: Option<&'static str>,
    pub(crate) data_interactive: Option<&'static str>,
    pub(crate) data_nested: Option<&'static str>,
    pub(crate) data_nested_open: Option<&'static str>,
}

impl DrawerContentAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn aria_modal(&self) -> bool {
        self.aria_modal
    }

    pub fn aria_labelledby(&self) -> &str {
        &self.aria_labelledby
    }

    pub fn aria_describedby(&self) -> &str {
        &self.aria_describedby
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_drawer_direction(&self) -> &'static str {
        self.data_drawer_direction
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_dragging(&self) -> Option<&'static str> {
        self.data_dragging
    }

    pub fn data_snap_point(&self) -> Option<&str> {
        self.data_snap_point.as_deref()
    }

    pub const fn data_expanded(&self) -> Option<&'static str> {
        self.data_expanded
    }

    pub const fn data_interactive(&self) -> Option<&'static str> {
        self.data_interactive
    }

    pub const fn data_nested(&self) -> Option<&'static str> {
        self.data_nested
    }

    pub const fn data_nested_open(&self) -> Option<&'static str> {
        self.data_nested_open
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerHandleAttributes {
    pub(crate) id: String,
    pub(crate) button_type: &'static str,
    pub(crate) aria_controls: Option<String>,
    pub(crate) data_snap_point: Option<String>,
    pub(crate) data_expanded: Option<&'static str>,
    pub(crate) data_dragging: Option<&'static str>,
    pub(crate) can_expand: bool,
    pub(crate) can_collapse: bool,
}

impl DrawerHandleAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn button_type(&self) -> &'static str {
        self.button_type
    }

    pub fn aria_controls(&self) -> Option<&str> {
        self.aria_controls.as_deref()
    }

    pub fn data_snap_point(&self) -> Option<&str> {
        self.data_snap_point.as_deref()
    }

    pub const fn data_expanded(&self) -> Option<&'static str> {
        self.data_expanded
    }

    pub const fn data_dragging(&self) -> Option<&'static str> {
        self.data_dragging
    }

    pub const fn can_expand(&self) -> bool {
        self.can_expand
    }

    pub const fn can_collapse(&self) -> bool {
        self.can_collapse
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerTitleAttributes {
    pub(crate) id: String,
}

impl DrawerTitleAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerDescriptionAttributes {
    pub(crate) id: String,
}

impl DrawerDescriptionAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerCloseAttributes {
    pub(crate) id: String,
    pub(crate) disabled: bool,
    pub(crate) data_state: DataState,
    pub(crate) close_request: DrawerStateRequest,
}

impl DrawerCloseAttributes {
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn close_request(&self) -> DrawerStateRequest {
        self.close_request
    }
}
