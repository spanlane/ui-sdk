use alloc::string::String;

use crate::foundation::state::DataState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuRootAttributes {
    pub id: String,
    pub aria_label: Option<String>,
    pub dir: &'static str,
    pub data_orientation: &'static str,
}

impl NavigationMenuRootAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn aria_label(&self) -> Option<&str> {
        self.aria_label.as_deref()
    }

    pub const fn dir(&self) -> &'static str {
        self.dir
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuSubAttributes {
    pub id: String,
    pub data_orientation: &'static str,
}

impl NavigationMenuSubAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuListTrackAttributes {
    pub id: String,
    pub style: String,
}

impl NavigationMenuListTrackAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuListAttributes {
    pub id: String,
    pub data_orientation: &'static str,
}

impl NavigationMenuListAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuItemAttributes {
    pub id: String,
}

impl NavigationMenuItemAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuTriggerAttributes {
    pub id: String,
    pub r#type: &'static str,
    pub disabled: bool,
    pub aria_expanded: &'static str,
    pub aria_controls: Option<String>,
    pub data_state: DataState,
    pub data_popup_open: Option<&'static str>,
    pub data_pressed: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_navigation_menu_trigger: &'static str,
    pub data_value: String,
}

impl NavigationMenuTriggerAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn button_type(&self) -> &'static str {
        self.r#type
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub const fn aria_expanded(&self) -> &'static str {
        self.aria_expanded
    }

    pub fn aria_controls(&self) -> Option<&str> {
        self.aria_controls.as_deref()
    }

    pub const fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_popup_open(&self) -> Option<&'static str> {
        self.data_popup_open
    }

    pub const fn data_pressed(&self) -> Option<&'static str> {
        self.data_pressed
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub const fn data_navigation_menu_trigger(&self) -> &'static str {
        self.data_navigation_menu_trigger
    }

    pub fn data_value(&self) -> &str {
        &self.data_value
    }

    pub const fn with_pressed(mut self, pressed: bool) -> Self {
        self.data_pressed = if pressed { Some("") } else { None };
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuFocusProxyAttributes {
    pub id: String,
    pub aria_hidden: &'static str,
    pub tabindex: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuAriaOwnsAttributes {
    pub id: String,
    pub aria_owns: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuContentAttributes {
    pub id: String,
    pub aria_labelledby: String,
    pub data_state: DataState,
    pub data_open: Option<&'static str>,
    pub data_closed: Option<&'static str>,
    pub data_starting_style: Option<&'static str>,
    pub data_ending_style: Option<&'static str>,
    pub data_activation_direction: Option<&'static str>,
    pub data_orientation: &'static str,
    pub data_motion: Option<&'static str>,
    pub inert: bool,
    pub style: String,
}

impl NavigationMenuContentAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn aria_labelledby(&self) -> &str {
        &self.aria_labelledby
    }

    pub const fn data_state(&self) -> &DataState {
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

    pub const fn data_activation_direction(&self) -> Option<&'static str> {
        self.data_activation_direction
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub const fn data_motion(&self) -> Option<&'static str> {
        self.data_motion
    }

    pub const fn is_inert(&self) -> bool {
        self.inert
    }

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuLinkAttributes {
    pub id: String,
    pub href: Option<String>,
    pub target: Option<String>,
    pub rel: Option<String>,
    pub tabindex: i32,
    pub aria_current: Option<&'static str>,
    pub data_active: Option<&'static str>,
    pub data_focused: Option<&'static str>,
}

impl NavigationMenuLinkAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn href(&self) -> Option<&str> {
        self.href.as_deref()
    }

    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }

    pub fn rel(&self) -> Option<&str> {
        self.rel.as_deref()
    }

    pub const fn tabindex(&self) -> i32 {
        self.tabindex
    }

    pub const fn aria_current(&self) -> Option<&'static str> {
        self.aria_current
    }

    pub const fn data_active(&self) -> Option<&'static str> {
        self.data_active
    }

    pub const fn data_focused(&self) -> Option<&'static str> {
        self.data_focused
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuIndicatorAttributes {
    pub id: String,
    pub aria_hidden: &'static str,
    pub data_state: &'static str,
    pub data_orientation: &'static str,
    pub style: String,
}

impl NavigationMenuIndicatorAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn aria_hidden(&self) -> &'static str {
        self.aria_hidden
    }

    pub const fn data_state(&self) -> &'static str {
        self.data_state
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuViewportAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_orientation: &'static str,
    pub style: String,
}

impl NavigationMenuViewportAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuPositionerAttributes {
    pub id: String,
    pub data_open: Option<&'static str>,
    pub data_closed: Option<&'static str>,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub data_anchor_hidden: Option<&'static str>,
    pub data_instant: Option<&'static str>,
    pub hidden: bool,
    pub inert: bool,
    pub style: String,
}

impl NavigationMenuPositionerAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        self.data_open
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        self.data_closed
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn data_anchor_hidden(&self) -> Option<&'static str> {
        self.data_anchor_hidden
    }

    pub const fn data_instant(&self) -> Option<&'static str> {
        self.data_instant
    }

    pub const fn is_hidden(&self) -> bool {
        self.hidden
    }

    pub const fn is_inert(&self) -> bool {
        self.inert
    }

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuPopupAttributes {
    pub id: String,
    pub tabindex: i32,
    pub data_open: Option<&'static str>,
    pub data_closed: Option<&'static str>,
    pub data_starting_style: Option<&'static str>,
    pub data_ending_style: Option<&'static str>,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub data_anchor_hidden: Option<&'static str>,
    pub style: String,
}

impl NavigationMenuPopupAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn tabindex(&self) -> i32 {
        self.tabindex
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

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn data_anchor_hidden(&self) -> Option<&'static str> {
        self.data_anchor_hidden
    }

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuArrowAttributes {
    pub id: String,
    pub aria_hidden: &'static str,
    pub data_open: Option<&'static str>,
    pub data_closed: Option<&'static str>,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub data_uncentered: Option<&'static str>,
    pub style: String,
}

impl NavigationMenuArrowAttributes {
    pub fn id(&self) -> &str {
        &self.id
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

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn data_uncentered(&self) -> Option<&'static str> {
        self.data_uncentered
    }

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuBackdropAttributes {
    pub id: String,
    pub role: &'static str,
    pub hidden: bool,
    pub data_open: Option<&'static str>,
    pub data_closed: Option<&'static str>,
    pub data_starting_style: Option<&'static str>,
    pub data_ending_style: Option<&'static str>,
    pub style: String,
}

impl NavigationMenuBackdropAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn is_hidden(&self) -> bool {
        self.hidden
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

    pub fn style(&self) -> &str {
        &self.style
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuIconAttributes {
    pub id: String,
    pub aria_hidden: &'static str,
    pub data_popup_open: Option<&'static str>,
}

impl NavigationMenuIconAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn aria_hidden(&self) -> &'static str {
        self.aria_hidden
    }

    pub const fn data_popup_open(&self) -> Option<&'static str> {
        self.data_popup_open
    }
}
