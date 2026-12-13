use alloc::{
    format,
    string::String,
    vec::Vec,
};

use crate::foundation::{
    overlay::PortalHost,
    shared::{data_disabled_attr, data_presence_attr, format_compact_f64},
    state::DataState,
};

use super::types::{DrawerStateRequest, DrawerSwipeDirection};

pub const DRAWER_CSS_VAR_NESTED_DRAWERS: &str = "--nested-drawers";
pub const DRAWER_CSS_VAR_HEIGHT: &str = "--drawer-height";
pub const DRAWER_CSS_VAR_FRONTMOST_HEIGHT: &str = "--drawer-frontmost-height";
pub const DRAWER_CSS_VAR_SWIPE_MOVEMENT_X: &str = "--drawer-swipe-movement-x";
pub const DRAWER_CSS_VAR_SWIPE_MOVEMENT_Y: &str = "--drawer-swipe-movement-y";
pub const DRAWER_CSS_VAR_SNAP_POINT_OFFSET: &str = "--drawer-snap-point-offset";
pub const DRAWER_CSS_VAR_SWIPE_PROGRESS: &str = "--drawer-swipe-progress";
pub const DRAWER_CSS_VAR_SWIPE_STRENGTH: &str = "--drawer-swipe-strength";
pub const DRAWER_CONTENT_DATA_ATTR: &str = "data-drawer-content";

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

    pub const fn data_open(&self) -> Option<&'static str> {
        data_presence_attr(matches!(self.data_state, DataState::Open))
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        data_presence_attr(matches!(self.data_state, DataState::Closed))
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

    pub const fn data_drawer_content(&self) -> &'static str {
        ""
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

#[derive(Clone, Debug, PartialEq)]
pub struct DrawerBackdropAttributes {
    pub(crate) id: String,
    pub(crate) role: &'static str,
    pub(crate) data_state: DataState,
    pub(crate) data_open: Option<&'static str>,
    pub(crate) data_closed: Option<&'static str>,
    pub(crate) data_starting_style: Option<&'static str>,
    pub(crate) data_ending_style: Option<&'static str>,
    pub(crate) data_swiping: Option<&'static str>,
    pub(crate) data_swipe_dismiss: Option<&'static str>,
    pub(crate) data_snap_points: Option<&'static str>,
    pub(crate) swipe_progress: f64,
    pub(crate) swipe_strength: Option<f64>,
    pub(crate) drawer_height: Option<f64>,
    pub(crate) pointer_events_none: bool,
}

impl DrawerBackdropAttributes {
    pub fn new(id: impl Into<String>, open: bool) -> Self {
        let data_state = if open {
            DataState::Open
        } else {
            DataState::Closed
        };
        Self {
            id: id.into(),
            role: "presentation",
            data_state,
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_starting_style: None,
            data_ending_style: None,
            data_swiping: None,
            data_swipe_dismiss: None,
            data_snap_points: None,
            swipe_progress: 0.0,
            swipe_strength: None,
            drawer_height: None,
            pointer_events_none: !open,
        }
    }

    pub const fn with_starting_style(mut self, starting: bool) -> Self {
        self.data_starting_style = data_presence_attr(starting);
        self
    }

    pub const fn with_ending_style(mut self, ending: bool) -> Self {
        self.data_ending_style = data_presence_attr(ending);
        self
    }

    pub const fn with_swiping(mut self, swiping: bool) -> Self {
        self.data_swiping = data_presence_attr(swiping);
        self
    }

    pub const fn with_swipe_dismiss(mut self, swipe_dismiss: bool) -> Self {
        self.data_swipe_dismiss = data_presence_attr(swipe_dismiss);
        self
    }

    pub const fn with_snap_points(mut self, has_snap_points: bool) -> Self {
        self.data_snap_points = data_presence_attr(has_snap_points);
        self
    }

    pub fn with_swipe_progress(mut self, progress: f64) -> Self {
        self.swipe_progress = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    pub fn with_swipe_strength(mut self, strength: Option<f64>) -> Self {
        self.swipe_strength =
            strength.and_then(|value| value.is_finite().then_some(value.clamp(0.1, 1.0)));
        self
    }

    pub fn with_drawer_height(mut self, height: Option<f64>) -> Self {
        self.drawer_height =
            height.and_then(|value| (value.is_finite() && value > 0.0).then_some(value));
        self
    }

    pub const fn with_pointer_events_none(mut self, pointer_events_none: bool) -> Self {
        self.pointer_events_none = pointer_events_none;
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

    pub const fn data_open(&self) -> Option<&'static str> {
        self.data_open
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        self.data_closed
    }

    pub const fn data_starting_style(&self) -> Option<&'static str> {
        self.data_starting_style
    }

    pub const fn data_ending_style(&self) -> Option<&'static str> {
        self.data_ending_style
    }

    pub const fn data_swiping(&self) -> Option<&'static str> {
        self.data_swiping
    }

    pub const fn data_swipe_dismiss(&self) -> Option<&'static str> {
        self.data_swipe_dismiss
    }

    pub const fn data_snap_points(&self) -> Option<&'static str> {
        self.data_snap_points
    }

    pub const fn swipe_progress(&self) -> f64 {
        self.swipe_progress
    }

    pub const fn swipe_strength(&self) -> Option<f64> {
        self.swipe_strength
    }

    pub const fn drawer_height(&self) -> Option<f64> {
        self.drawer_height
    }

    pub const fn pointer_events_none(&self) -> bool {
        self.pointer_events_none
    }

    pub fn inline_style_vars(&self) -> Vec<(&'static str, String)> {
        let mut vars = Vec::with_capacity(3);
        vars.push((
            DRAWER_CSS_VAR_SWIPE_PROGRESS,
            format_compact_f64(self.swipe_progress),
        ));
        if let Some(strength) = self.swipe_strength {
            vars.push((DRAWER_CSS_VAR_SWIPE_STRENGTH, format_compact_f64(strength)));
        }
        if let Some(height) = self.drawer_height {
            vars.push((
                DRAWER_CSS_VAR_HEIGHT,
                format!("{}px", format_compact_f64(height)),
            ));
        }
        vars
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerViewportAttributes {
    pub(crate) id: String,
    pub(crate) data_state: DataState,
    pub(crate) data_open: Option<&'static str>,
    pub(crate) data_closed: Option<&'static str>,
    pub(crate) data_starting_style: Option<&'static str>,
    pub(crate) data_ending_style: Option<&'static str>,
    pub(crate) data_nested: Option<&'static str>,
    pub(crate) data_modal: Option<&'static str>,
}

impl DrawerViewportAttributes {
    pub fn new(id: impl Into<String>, open: bool) -> Self {
        let data_state = if open {
            DataState::Open
        } else {
            DataState::Closed
        };
        Self {
            id: id.into(),
            data_state,
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_starting_style: None,
            data_ending_style: None,
            data_nested: None,
            data_modal: None,
        }
    }

    pub const fn with_starting_style(mut self, starting: bool) -> Self {
        self.data_starting_style = data_presence_attr(starting);
        self
    }

    pub const fn with_ending_style(mut self, ending: bool) -> Self {
        self.data_ending_style = data_presence_attr(ending);
        self
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.data_nested = data_presence_attr(nested);
        self
    }

    pub const fn with_modal(mut self, modal: bool) -> Self {
        self.data_modal = data_presence_attr(modal);
        self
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

    pub const fn data_closed(&self) -> Option<&'static str> {
        self.data_closed
    }

    pub const fn data_starting_style(&self) -> Option<&'static str> {
        self.data_starting_style
    }

    pub const fn data_ending_style(&self) -> Option<&'static str> {
        self.data_ending_style
    }

    pub const fn data_nested(&self) -> Option<&'static str> {
        self.data_nested
    }

    pub const fn data_modal(&self) -> Option<&'static str> {
        self.data_modal
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawerPopupAttributes {
    pub(crate) id: String,
    pub(crate) role: &'static str,
    pub(crate) tabindex: i32,
    pub(crate) aria_modal: bool,
    pub(crate) aria_labelledby: String,
    pub(crate) aria_describedby: String,
    pub(crate) data_state: DataState,
    pub(crate) data_open: Option<&'static str>,
    pub(crate) data_closed: Option<&'static str>,
    pub(crate) data_starting_style: Option<&'static str>,
    pub(crate) data_ending_style: Option<&'static str>,
    pub(crate) data_swipe_direction: &'static str,
    pub(crate) data_swipe_axis: &'static str,
    pub(crate) data_swiping: Option<&'static str>,
    pub(crate) data_swipe_dismiss: Option<&'static str>,
    pub(crate) data_expanded: Option<&'static str>,
    pub(crate) data_nested: Option<&'static str>,
    pub(crate) data_nested_drawer_open: Option<&'static str>,
    pub(crate) data_nested_drawer_swiping: Option<&'static str>,
    pub(crate) data_snap_points: Option<&'static str>,
    pub(crate) data_snap_point: Option<String>,
    pub(crate) swipe_movement_x: f64,
    pub(crate) swipe_movement_y: f64,
    pub(crate) snap_point_offset: Option<f64>,
    pub(crate) swipe_progress: f64,
    pub(crate) swipe_strength: Option<f64>,
    pub(crate) drawer_height: Option<f64>,
    pub(crate) frontmost_height: Option<f64>,
    pub(crate) nested_drawers: usize,
}

impl DrawerPopupAttributes {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        role: &'static str,
        aria_modal: bool,
        aria_labelledby: impl Into<String>,
        aria_describedby: impl Into<String>,
        open: bool,
        data_swipe_direction: &'static str,
        data_swipe_axis: &'static str,
    ) -> Self {
        let data_state = if open {
            DataState::Open
        } else {
            DataState::Closed
        };
        Self {
            id: id.into(),
            role,
            tabindex: -1,
            aria_modal,
            aria_labelledby: aria_labelledby.into(),
            aria_describedby: aria_describedby.into(),
            data_state,
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_starting_style: None,
            data_ending_style: None,
            data_swipe_direction,
            data_swipe_axis,
            data_swiping: None,
            data_swipe_dismiss: None,
            data_expanded: None,
            data_nested: None,
            data_nested_drawer_open: None,
            data_nested_drawer_swiping: None,
            data_snap_points: None,
            data_snap_point: None,
            swipe_movement_x: 0.0,
            swipe_movement_y: 0.0,
            snap_point_offset: None,
            swipe_progress: 0.0,
            swipe_strength: None,
            drawer_height: None,
            frontmost_height: None,
            nested_drawers: 0,
        }
    }

    pub const fn with_starting_style(mut self, starting: bool) -> Self {
        self.data_starting_style = data_presence_attr(starting);
        self
    }

    pub const fn with_ending_style(mut self, ending: bool) -> Self {
        self.data_ending_style = data_presence_attr(ending);
        self
    }

    pub const fn with_swiping(mut self, swiping: bool) -> Self {
        self.data_swiping = data_presence_attr(swiping);
        self
    }

    pub const fn with_swipe_dismiss(mut self, swipe_dismiss: bool) -> Self {
        self.data_swipe_dismiss = data_presence_attr(swipe_dismiss);
        self
    }

    pub const fn with_expanded(mut self, expanded: bool) -> Self {
        self.data_expanded = data_presence_attr(expanded);
        self
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.data_nested = data_presence_attr(nested);
        self
    }

    pub const fn with_nested_drawer_open(mut self, nested_drawer_open: bool) -> Self {
        self.data_nested_drawer_open = data_presence_attr(nested_drawer_open);
        self
    }

    pub const fn with_nested_drawer_swiping(mut self, nested_drawer_swiping: bool) -> Self {
        self.data_nested_drawer_swiping = data_presence_attr(nested_drawer_swiping);
        self
    }

    pub const fn with_snap_points(mut self, has_snap_points: bool) -> Self {
        self.data_snap_points = data_presence_attr(has_snap_points);
        self
    }

    pub fn with_snap_point(mut self, snap_point: Option<String>) -> Self {
        self.data_snap_point = snap_point;
        self
    }

    pub fn with_swipe_movement(mut self, x: f64, y: f64) -> Self {
        self.swipe_movement_x = if x.is_finite() { x } else { 0.0 };
        self.swipe_movement_y = if y.is_finite() { y } else { 0.0 };
        self
    }

    pub fn with_snap_point_offset(mut self, offset: Option<f64>) -> Self {
        self.snap_point_offset = offset.filter(|value| value.is_finite());
        self
    }

    pub fn with_swipe_progress(mut self, progress: f64) -> Self {
        self.swipe_progress = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    pub fn with_swipe_strength(mut self, strength: Option<f64>) -> Self {
        self.swipe_strength =
            strength.and_then(|value| value.is_finite().then_some(value.clamp(0.1, 1.0)));
        self
    }

    pub fn with_drawer_height(mut self, height: Option<f64>) -> Self {
        self.drawer_height =
            height.and_then(|value| (value.is_finite() && value > 0.0).then_some(value));
        self
    }

    pub fn with_frontmost_height(mut self, height: Option<f64>) -> Self {
        self.frontmost_height =
            height.and_then(|value| (value.is_finite() && value > 0.0).then_some(value));
        self
    }

    pub const fn with_nested_drawers(mut self, count: usize) -> Self {
        self.nested_drawers = count;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn tabindex(&self) -> i32 {
        self.tabindex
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

    pub const fn data_open(&self) -> Option<&'static str> {
        self.data_open
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        self.data_closed
    }

    pub const fn data_starting_style(&self) -> Option<&'static str> {
        self.data_starting_style
    }

    pub const fn data_ending_style(&self) -> Option<&'static str> {
        self.data_ending_style
    }

    pub const fn data_swipe_direction(&self) -> &'static str {
        self.data_swipe_direction
    }

    pub const fn data_swipe_axis(&self) -> &'static str {
        self.data_swipe_axis
    }

    pub const fn data_swiping(&self) -> Option<&'static str> {
        self.data_swiping
    }

    pub const fn data_swipe_dismiss(&self) -> Option<&'static str> {
        self.data_swipe_dismiss
    }

    pub const fn data_expanded(&self) -> Option<&'static str> {
        self.data_expanded
    }

    pub const fn data_nested(&self) -> Option<&'static str> {
        self.data_nested
    }

    pub const fn data_nested_drawer_open(&self) -> Option<&'static str> {
        self.data_nested_drawer_open
    }

    pub const fn data_nested_drawer_swiping(&self) -> Option<&'static str> {
        self.data_nested_drawer_swiping
    }

    pub const fn data_snap_points(&self) -> Option<&'static str> {
        self.data_snap_points
    }

    pub fn data_snap_point(&self) -> Option<&str> {
        self.data_snap_point.as_deref()
    }

    pub const fn swipe_movement_x(&self) -> f64 {
        self.swipe_movement_x
    }

    pub const fn swipe_movement_y(&self) -> f64 {
        self.swipe_movement_y
    }

    pub const fn snap_point_offset(&self) -> Option<f64> {
        self.snap_point_offset
    }

    pub const fn swipe_progress(&self) -> f64 {
        self.swipe_progress
    }

    pub const fn swipe_strength(&self) -> Option<f64> {
        self.swipe_strength
    }

    pub const fn drawer_height(&self) -> Option<f64> {
        self.drawer_height
    }

    pub const fn frontmost_height(&self) -> Option<f64> {
        self.frontmost_height
    }

    pub const fn nested_drawers(&self) -> usize {
        self.nested_drawers
    }

    pub fn inline_style_vars(&self) -> Vec<(&'static str, String)> {
        let mut vars = Vec::with_capacity(8);
        vars.push((
            DRAWER_CSS_VAR_SWIPE_MOVEMENT_X,
            format!("{}px", format_compact_f64(self.swipe_movement_x)),
        ));
        vars.push((
            DRAWER_CSS_VAR_SWIPE_MOVEMENT_Y,
            format!("{}px", format_compact_f64(self.swipe_movement_y)),
        ));
        if let Some(offset) = self.snap_point_offset {
            vars.push((
                DRAWER_CSS_VAR_SNAP_POINT_OFFSET,
                format!("{}px", format_compact_f64(offset)),
            ));
        }
        vars.push((
            DRAWER_CSS_VAR_SWIPE_PROGRESS,
            format_compact_f64(self.swipe_progress),
        ));
        if let Some(strength) = self.swipe_strength {
            vars.push((DRAWER_CSS_VAR_SWIPE_STRENGTH, format_compact_f64(strength)));
        }
        if let Some(height) = self.drawer_height {
            vars.push((
                DRAWER_CSS_VAR_HEIGHT,
                format!("{}px", format_compact_f64(height)),
            ));
        }
        if let Some(frontmost) = self.frontmost_height {
            vars.push((
                DRAWER_CSS_VAR_FRONTMOST_HEIGHT,
                format!("{}px", format_compact_f64(frontmost)),
            ));
        }
        vars.push((
            DRAWER_CSS_VAR_NESTED_DRAWERS,
            format!("{}", self.nested_drawers),
        ));
        vars
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerSwipeHandleAttributes {
    pub(crate) id: String,
    pub(crate) interactive: bool,
    pub(crate) aria_hidden: Option<&'static str>,
    pub(crate) button_type: Option<&'static str>,
    pub(crate) aria_controls: Option<String>,
    pub(crate) data_snap_point: Option<String>,
    pub(crate) data_expanded: Option<&'static str>,
    pub(crate) data_swiping: Option<&'static str>,
    pub(crate) can_expand: bool,
    pub(crate) can_collapse: bool,
}

impl DrawerSwipeHandleAttributes {
    pub fn new(
        id: impl Into<String>,
        interactive: bool,
        aria_controls: Option<String>,
        can_expand: bool,
        can_collapse: bool,
    ) -> Self {
        Self {
            id: id.into(),
            interactive,
            aria_hidden: if interactive { None } else { Some("true") },
            button_type: if interactive { Some("button") } else { None },
            aria_controls: if interactive { aria_controls } else { None },
            data_snap_point: None,
            data_expanded: None,
            data_swiping: None,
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

    pub const fn with_swiping(mut self, swiping: bool) -> Self {
        self.data_swiping = data_presence_attr(swiping);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn is_interactive(&self) -> bool {
        self.interactive
    }

    pub const fn aria_hidden(&self) -> Option<&'static str> {
        self.aria_hidden
    }

    pub const fn button_type(&self) -> Option<&'static str> {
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

    pub const fn data_swiping(&self) -> Option<&'static str> {
        self.data_swiping
    }

    pub const fn can_expand(&self) -> bool {
        self.can_expand
    }

    pub const fn can_collapse(&self) -> bool {
        self.can_collapse
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawerIndentAttributes {
    pub(crate) id: String,
    pub(crate) data_active: Option<&'static str>,
    pub(crate) data_inactive: Option<&'static str>,
    pub(crate) swipe_progress: f64,
    pub(crate) drawer_height: Option<f64>,
}

impl DrawerIndentAttributes {
    pub fn new(id: impl Into<String>, active: bool) -> Self {
        Self {
            id: id.into(),
            data_active: data_presence_attr(active),
            data_inactive: data_presence_attr(!active),
            swipe_progress: 0.0,
            drawer_height: None,
        }
    }

    pub fn with_swipe_progress(mut self, progress: f64) -> Self {
        self.swipe_progress = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    pub fn with_drawer_height(mut self, height: Option<f64>) -> Self {
        self.drawer_height =
            height.and_then(|value| (value.is_finite() && value > 0.0).then_some(value));
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn data_active(&self) -> Option<&'static str> {
        self.data_active
    }

    pub const fn data_inactive(&self) -> Option<&'static str> {
        self.data_inactive
    }

    pub const fn swipe_progress(&self) -> f64 {
        self.swipe_progress
    }

    pub const fn drawer_height(&self) -> Option<f64> {
        self.drawer_height
    }

    pub fn inline_style_vars(&self) -> Vec<(&'static str, String)> {
        let mut vars = Vec::with_capacity(2);
        vars.push((
            DRAWER_CSS_VAR_SWIPE_PROGRESS,
            format_compact_f64(self.swipe_progress),
        ));
        if let Some(height) = self.drawer_height {
            vars.push((
                DRAWER_CSS_VAR_HEIGHT,
                format!("{}px", format_compact_f64(height)),
            ));
        }
        vars
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerIndentBackgroundAttributes {
    pub(crate) id: String,
    pub(crate) data_active: Option<&'static str>,
    pub(crate) data_inactive: Option<&'static str>,
}

impl DrawerIndentBackgroundAttributes {
    pub fn new(id: impl Into<String>, active: bool) -> Self {
        Self {
            id: id.into(),
            data_active: data_presence_attr(active),
            data_inactive: data_presence_attr(!active),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn data_active(&self) -> Option<&'static str> {
        self.data_active
    }

    pub const fn data_inactive(&self) -> Option<&'static str> {
        self.data_inactive
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerSwipeAreaAttributes {
    pub(crate) id: String,
    pub(crate) role: &'static str,
    pub(crate) aria_hidden: &'static str,
    pub(crate) data_open: Option<&'static str>,
    pub(crate) data_closed: Option<&'static str>,
    pub(crate) data_swiping: Option<&'static str>,
    pub(crate) data_swipe_direction: &'static str,
    pub(crate) data_disabled: Option<&'static str>,
    pub(crate) touch_action: &'static str,
    pub(crate) pointer_events_none: bool,
}

impl DrawerSwipeAreaAttributes {
    pub fn new(
        id: impl Into<String>,
        open: bool,
        swipe_direction: DrawerSwipeDirection,
    ) -> Self {
        Self {
            id: id.into(),
            role: "presentation",
            aria_hidden: "true",
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_swiping: None,
            data_swipe_direction: swipe_direction.swipe_direction_str(),
            data_disabled: None,
            touch_action: swipe_direction.touch_action_str(),
            pointer_events_none: open,
        }
    }

    const fn sync_pointer_events(&mut self) {
        let open = self.data_open.is_some();
        let swiping = self.data_swiping.is_some();
        let disabled = self.data_disabled.is_some();
        let enabled = !disabled && (!open || swiping);
        self.pointer_events_none = !enabled;
    }

    pub const fn with_swiping(mut self, swiping: bool) -> Self {
        self.data_swiping = data_presence_attr(swiping);
        self.sync_pointer_events();
        self
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.data_disabled = data_disabled_attr(disabled);
        self.sync_pointer_events();
        self
    }

    pub const fn with_pointer_events_none(mut self, pointer_events_none: bool) -> Self {
        self.pointer_events_none = pointer_events_none;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn aria_hidden(&self) -> &'static str {
        self.aria_hidden
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        self.data_open
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        self.data_closed
    }

    pub const fn data_swiping(&self) -> Option<&'static str> {
        self.data_swiping
    }

    pub const fn data_swipe_direction(&self) -> &'static str {
        self.data_swipe_direction
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub const fn touch_action(&self) -> &'static str {
        self.touch_action
    }

    pub const fn pointer_events_none(&self) -> bool {
        self.pointer_events_none
    }

    pub const fn is_disabled(&self) -> bool {
        self.data_disabled.is_some()
    }

    pub const fn is_enabled(&self) -> bool {
        !self.pointer_events_none
    }
}
