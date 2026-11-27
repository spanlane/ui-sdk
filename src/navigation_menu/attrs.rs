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
    pub data_disabled: Option<&'static str>,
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

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub fn data_value(&self) -> &str {
        &self.data_value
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
    pub data_orientation: &'static str,
    pub data_motion: Option<&'static str>,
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

    pub const fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub const fn data_motion(&self) -> Option<&'static str> {
        self.data_motion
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
