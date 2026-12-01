use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResizableGroupAttributes {
    pub(crate) id: String,
    pub(crate) aria_orientation: &'static str,
    pub(crate) data_orientation: &'static str,
    pub(crate) data_panel_group_direction: &'static str,
    pub(crate) data_disabled: Option<&'static str>,
    pub(crate) data_dragging: Option<&'static str>,
}

impl ResizableGroupAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn aria_orientation(&self) -> &'static str {
        self.aria_orientation
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub const fn data_panel_group_direction(&self) -> &'static str {
        self.data_panel_group_direction
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub const fn data_dragging(&self) -> Option<&'static str> {
        self.data_dragging
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResizablePanelAttributes {
    pub(crate) id: String,
    pub(crate) data_orientation: &'static str,
    pub(crate) data_panel_size: f64,
    pub(crate) data_collapsed: Option<&'static str>,
    pub(crate) inert: bool,
}

impl ResizablePanelAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub const fn data_panel_size(&self) -> f64 {
        self.data_panel_size
    }

    pub const fn data_collapsed(&self) -> Option<&'static str> {
        self.data_collapsed
    }

    pub const fn inert(&self) -> bool {
        self.inert
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResizableHandleAttributes {
    pub(crate) id: String,
    pub(crate) role: &'static str,
    pub(crate) tabindex: Option<i32>,
    pub(crate) aria_orientation: &'static str,
    pub(crate) data_orientation: &'static str,
    pub(crate) aria_valuenow: i32,
    pub(crate) aria_valuemin: i32,
    pub(crate) aria_valuemax: i32,
    pub(crate) aria_controls: String,
    pub(crate) aria_disabled: Option<&'static str>,
    pub(crate) data_disabled: Option<&'static str>,
    pub(crate) data_resize_handle_state: &'static str,
    pub(crate) data_dragging: Option<&'static str>,
    pub(crate) data_hovering: Option<&'static str>,
}

impl ResizableHandleAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn tabindex(&self) -> Option<i32> {
        self.tabindex
    }

    /// Perpendicular separator orientation (`"vertical"` for a horizontal group,
    /// `"horizontal"` for a vertical group).
    pub const fn aria_orientation(&self) -> &'static str {
        self.aria_orientation
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub const fn aria_valuenow(&self) -> i32 {
        self.aria_valuenow
    }

    pub const fn aria_valuemin(&self) -> i32 {
        self.aria_valuemin
    }

    pub const fn aria_valuemax(&self) -> i32 {
        self.aria_valuemax
    }

    pub fn aria_controls(&self) -> &str {
        &self.aria_controls
    }

    pub const fn aria_disabled(&self) -> Option<&'static str> {
        self.aria_disabled
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub const fn data_resize_handle_state(&self) -> &'static str {
        self.data_resize_handle_state
    }

    pub const fn data_dragging(&self) -> Option<&'static str> {
        self.data_dragging
    }

    pub const fn data_hovering(&self) -> Option<&'static str> {
        self.data_hovering
    }
}
