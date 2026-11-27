use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{
    foundation::{overlay::DismissBehavior, shared::Orientation},
    kernel::PreventableEvent,
};

pub const NAVIGATION_MENU_DEFAULT_DELAY_MS: u64 = 200;
pub const NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS: u64 = 300;
pub const NAVIGATION_MENU_CLOSE_GRACE_MS: u64 = 150;
pub const NAVIGATION_MENU_POINTER_CLICK_GUARD_MS: u64 = 300;
pub const NAVIGATION_MENU_GEOMETRY_NAMESPACE: &str = "navigation-menu";

pub const NAVIGATION_MENU_PARTS: [NavigationMenuPart; 9] = [
    NavigationMenuPart::Root,
    NavigationMenuPart::Sub,
    NavigationMenuPart::List,
    NavigationMenuPart::Item,
    NavigationMenuPart::Trigger,
    NavigationMenuPart::Content,
    NavigationMenuPart::Link,
    NavigationMenuPart::Indicator,
    NavigationMenuPart::Viewport,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavigationMenuPart {
    Root,
    Sub,
    List,
    Item,
    Trigger,
    Content,
    Link,
    Indicator,
    Viewport,
}

impl NavigationMenuPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Sub => "sub",
            Self::List => "list",
            Self::Item => "item",
            Self::Trigger => "trigger",
            Self::Content => "content",
            Self::Link => "link",
            Self::Indicator => "indicator",
            Self::Viewport => "viewport",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavigationMenuActivationMode {
    #[default]
    Automatic,
    Manual,
}

impl NavigationMenuActivationMode {
    pub const fn is_automatic(self) -> bool {
        matches!(self, Self::Automatic)
    }

    pub const fn is_manual(self) -> bool {
        matches!(self, Self::Manual)
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Manual => "manual",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavigationMenuMotion {
    FromStart,
    FromEnd,
    ToStart,
    ToEnd,
}

impl NavigationMenuMotion {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::FromStart => "from-start",
            Self::FromEnd => "from-end",
            Self::ToStart => "to-start",
            Self::ToEnd => "to-end",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavigationMenuFocusProxySide {
    Start,
    End,
}

impl NavigationMenuFocusProxySide {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavigationMenuOutsideBehavior {
    #[default]
    Close,
    Ignore,
}

impl NavigationMenuOutsideBehavior {
    pub const fn should_close(self) -> bool {
        matches!(self, Self::Close)
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Ignore => "ignore",
        }
    }
}

impl From<NavigationMenuOutsideBehavior> for DismissBehavior {
    #[inline]
    fn from(behavior: NavigationMenuOutsideBehavior) -> Self {
        match behavior {
            NavigationMenuOutsideBehavior::Close => Self::Close,
            NavigationMenuOutsideBehavior::Ignore => Self::Ignore,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavigationMenuIndicatorState {
    Visible,
    Hidden,
}

impl NavigationMenuIndicatorState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Visible => "visible",
            Self::Hidden => "hidden",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NavigationMenuViewportSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NavigationMenuIndicatorPosition {
    pub size: f64,
    pub offset: f64,
}

pub type NavigationMenuTriggerPosition = NavigationMenuIndicatorPosition;

#[derive(Clone, Debug, PartialEq)]
pub struct NavigationMenuGeometryVars {
    pub viewport_size: Option<NavigationMenuViewportSize>,
    pub indicator_position: Option<NavigationMenuIndicatorPosition>,
    pub orientation: Orientation,
    css_prefix: Cow<'static, str>,
}

impl Default for NavigationMenuGeometryVars {
    fn default() -> Self {
        Self::new(Orientation::default())
    }
}

impl NavigationMenuGeometryVars {
    pub const DEFAULT_CSS_PREFIX: &'static str = "ui";

    pub const fn new(orientation: Orientation) -> Self {
        Self {
            viewport_size: None,
            indicator_position: None,
            orientation,
            css_prefix: Cow::Borrowed(Self::DEFAULT_CSS_PREFIX),
        }
    }

    pub fn with_css_prefix(mut self, css_prefix: impl Into<Cow<'static, str>>) -> Self {
        self.css_prefix = css_prefix.into();
        self
    }

    pub fn css_prefix(&self) -> &str {
        &self.css_prefix
    }

    pub fn with_viewport_size(mut self, size: Option<NavigationMenuViewportSize>) -> Self {
        self.viewport_size = size;
        self
    }

    pub fn with_indicator_position(
        mut self,
        position: Option<NavigationMenuIndicatorPosition>,
    ) -> Self {
        self.indicator_position = position;
        self
    }

    pub fn viewport_css_variables(&self) -> Vec<(String, String)> {
        self.viewport_css_variables_with_prefix(self.css_prefix())
    }

    pub fn viewport_css_variables_with_prefix(&self, prefix: &str) -> Vec<(String, String)> {
        let Some(size) = self.viewport_size else {
            return Vec::new();
        };
        let w = format!("{:.0}px", size.width);
        let h = format!("{:.0}px", size.height);
        vec![
            (
                format!("--{prefix}-{NAVIGATION_MENU_GEOMETRY_NAMESPACE}-viewport-width"),
                w,
            ),
            (
                format!("--{prefix}-{NAVIGATION_MENU_GEOMETRY_NAMESPACE}-viewport-height"),
                h,
            ),
        ]
    }

    pub fn indicator_css_variables(&self) -> Vec<(String, String)> {
        self.indicator_css_variables_with_prefix(self.css_prefix())
    }

    pub fn indicator_css_variables_with_prefix(&self, prefix: &str) -> Vec<(String, String)> {
        let Some(pos) = self.indicator_position else {
            return Vec::new();
        };
        let axis = match self.orientation {
            Orientation::Vertical => "y",
            Orientation::Horizontal | Orientation::Both => "x",
        };
        let offset = format!("{}px", pos.offset);
        vec![(
            format!("--{prefix}-{NAVIGATION_MENU_GEOMETRY_NAMESPACE}-indicator-translate-{axis}"),
            offset,
        )]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NavigationMenuConfig {
    pub delay_duration_ms: u64,
    pub skip_delay_duration_ms: u64,
    pub close_grace_ms: u64,
    pub orientation: Orientation,
    pub activation_mode: NavigationMenuActivationMode,
    pub aria_label: Option<String>,
}

impl Default for NavigationMenuConfig {
    fn default() -> Self {
        Self {
            delay_duration_ms: NAVIGATION_MENU_DEFAULT_DELAY_MS,
            skip_delay_duration_ms: NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS,
            close_grace_ms: NAVIGATION_MENU_CLOSE_GRACE_MS,
            orientation: Orientation::Horizontal,
            activation_mode: NavigationMenuActivationMode::Automatic,
            aria_label: Some("Main".to_string()),
        }
    }
}

/// Payload carried by [`NavigationMenuLinkSelectEvent`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NavigationMenuLinkSelectDetail {
    pub href: Option<String>,
    pub meta_key: bool,
}

impl NavigationMenuLinkSelectDetail {
    #[inline]
    pub const fn should_dismiss_root(&self, default_prevented: bool) -> bool {
        !default_prevented && !self.meta_key
    }
}

/// Cancelable selection event emitted by `NavigationMenuLink`, backed by [`PreventableEvent`].
pub type NavigationMenuLinkSelectEvent = PreventableEvent<NavigationMenuLinkSelectDetail>;
