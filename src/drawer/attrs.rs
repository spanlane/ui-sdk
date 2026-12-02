use alloc::string::String;

use crate::foundation::{
    overlay::PortalHost,
    shared::{data_disabled_attr, data_presence_attr},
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
    pub fn new(
        id: impl Into<String>,
        data_state: DataState,
        data_drawer_direction: &'static str,
    ) -> Self {
        Self {
            id: id.into(),
            data_state,
            data_drawer_direction,
        }
    }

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
    pub fn new(
        id: impl Into<String>,
        target_content_id: impl Into<String>,
        aria_controls: Option<String>,
        aria_expanded: bool,
        disabled: bool,
        data_state: DataState,
        open_request: DrawerStateRequest,
    ) -> Self {
        Self {
            id: id.into(),
            target_content_id: target_content_id.into(),
            aria_controls,
            aria_expanded,
            disabled,
            data_state,
            open_request,
        }
    }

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
    pub fn new(host: PortalHost) -> Self {
        Self { host }
    }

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
    pub fn new(
        id: impl Into<String>,
        role: &'static str,
        data_state: DataState,
        data_drawer_direction: &'static str,
        data_side: &'static str,
    ) -> Self {
        Self {
            id: id.into(),
            role,
            data_state,
            data_drawer_direction,
            data_side,
            data_dragging: None,
            data_nested: None,
            data_nested_open: None,
            data_interactive: None,
        }
    }

    pub const fn with_dragging(mut self, dragging: bool) -> Self {
        self.data_dragging = data_presence_attr(dragging);
        self
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.data_nested = data_presence_attr(nested);
        self
    }

    pub const fn with_nested_open(mut self, nested_open: bool) -> Self {
        self.data_nested_open = data_presence_attr(nested_open);
        self
    }

    pub const fn with_interactive(mut self, interactive: bool) -> Self {
        self.data_interactive = data_presence_attr(interactive);
        self
    }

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
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        role: &'static str,
        aria_modal: bool,
        aria_labelledby: impl Into<String>,
        aria_describedby: impl Into<String>,
        data_state: DataState,
        data_drawer_direction: &'static str,
        data_side: &'static str,
    ) -> Self {
        Self {
            id: id.into(),
            role,
            aria_modal,
            aria_labelledby: aria_labelledby.into(),
            aria_describedby: aria_describedby.into(),
            data_state,
            data_drawer_direction,
            data_side,
            data_dragging: None,
            data_snap_point: None,
            data_expanded: None,
            data_interactive: None,
            data_nested: None,
            data_nested_open: None,
        }
    }

    pub const fn with_dragging(mut self, dragging: bool) -> Self {
        self.data_dragging = data_presence_attr(dragging);
        self
    }

    pub fn with_snap_point(mut self, snap_point: Option<String>) -> Self {
        self.data_snap_point = snap_point;
        self
    }

    pub const fn with_expanded(mut self, expanded: bool) -> Self {
        self.data_expanded = data_presence_attr(expanded);
        self
    }

    pub const fn with_interactive(mut self, interactive: bool) -> Self {
        self.data_interactive = data_presence_attr(interactive);
        self
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.data_nested = data_presence_attr(nested);
        self
    }

    pub const fn with_nested_open(mut self, nested_open: bool) -> Self {
        self.data_nested_open = data_presence_attr(nested_open);
        self
    }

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
    pub fn new(
        id: impl Into<String>,
        button_type: &'static str,
        aria_controls: Option<String>,
        can_expand: bool,
        can_collapse: bool,
    ) -> Self {
        Self {
            id: id.into(),
            button_type,
            aria_controls,
            data_snap_point: None,
            data_expanded: None,
            data_dragging: None,
            can_expand,
            can_collapse,
        }
    }

    pub fn with_snap_point(mut self, snap_point: Option<String>) -> Self {
        self.data_snap_point = snap_point;
        self
    }

    pub const fn with_expanded(mut self, expanded: bool) -> Self {
        self.data_expanded = data_presence_attr(expanded);
        self
    }

    pub const fn with_dragging(mut self, dragging: bool) -> Self {
        self.data_dragging = data_presence_attr(dragging);
        self
    }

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
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerDescriptionAttributes {
    pub(crate) id: String,
}

impl DrawerDescriptionAttributes {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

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
    pub fn new(
        id: impl Into<String>,
        disabled: bool,
        data_state: DataState,
        close_request: DrawerStateRequest,
    ) -> Self {
        Self {
            id: id.into(),
            disabled,
            data_state,
            close_request,
        }
    }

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

#[derive(Clone, Debug, PartialEq)]
pub struct DrawerOutletAttributes {
    pub(crate) id: String,
    pub(crate) data_state: DataState,
    pub(crate) data_open: Option<&'static str>,
    pub(crate) data_nested_open: Option<&'static str>,
    pub(crate) should_scale_background: bool,
    pub(crate) progress: f64,
    pub(crate) expand: f64,
}

impl DrawerOutletAttributes {
    pub fn new(
        id: impl Into<String>,
        data_state: DataState,
        data_open: Option<&'static str>,
        data_nested_open: Option<&'static str>,
        should_scale_background: bool,
        progress: f64,
        expand: f64,
    ) -> Self {
        Self {
            id: id.into(),
            data_state,
            data_open,
            data_nested_open,
            should_scale_background,
            progress: if progress.is_finite() {
                progress.clamp(0.0, 1.0)
            } else {
                0.0
            },
            expand: if expand.is_finite() {
                expand.clamp(0.0, 1.0)
            } else {
                0.0
            },
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        self.data_open
    }

    pub const fn data_nested_open(&self) -> Option<&'static str> {
        self.data_nested_open
    }

    pub const fn should_scale_background(&self) -> bool {
        self.should_scale_background
    }

    pub const fn progress(&self) -> f64 {
        self.progress
    }

    pub const fn expand(&self) -> f64 {
        self.expand
    }
}
