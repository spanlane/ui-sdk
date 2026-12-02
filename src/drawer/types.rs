use alloc::{
    format,
    string::String,
    vec::Vec,
};
use core::fmt;

use crate::{
    foundation::{shared::format_compact_f64, state::DataState},
    kernel::{KeyModifiers, NavKey},
};

pub const DRAWER_PARTS: [DrawerPart; 10] = [
    DrawerPart::Root,
    DrawerPart::Trigger,
    DrawerPart::Portal,
    DrawerPart::Overlay,
    DrawerPart::Content,
    DrawerPart::Handle,
    DrawerPart::Title,
    DrawerPart::Description,
    DrawerPart::Close,
    DrawerPart::Outlet,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerPart {
    Root,
    Trigger,
    Portal,
    Overlay,
    Content,
    Handle,
    Title,
    Description,
    Close,
    Outlet,
}

impl DrawerPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Trigger => "trigger",
            Self::Portal => "portal",
            Self::Overlay => "overlay",
            Self::Content => "content",
            Self::Handle => "handle",
            Self::Title => "title",
            Self::Description => "description",
            Self::Close => "close",
            Self::Outlet => "outlet",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerDirection {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

impl DrawerDirection {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Bottom | Self::Top)
    }

    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    /// Sign along the screen axis (`+1.0` for positive X/Y, `-1.0` for negative X/Y)
    /// that moves the drawer toward dismissal back into its attached edge.
    pub const fn dismiss_sign(self) -> f64 {
        match self {
            Self::Bottom | Self::Right => 1.0,
            Self::Top | Self::Left => -1.0,
        }
    }

    /// Sign along the screen axis that expands the drawer away from its attached edge.
    pub const fn expand_sign(self) -> f64 {
        -self.dismiss_sign()
    }
}

impl fmt::Display for DrawerDirection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerMode {
    #[default]
    Modal,
    NonModal,
}

impl DrawerMode {
    pub const fn is_modal(self) -> bool {
        matches!(self, Self::Modal)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerStateRequest {
    Open,
    Close,
}

impl DrawerStateRequest {
    pub const fn next_open(self) -> bool {
        matches!(self, Self::Open)
    }

    pub const fn data_state(self) -> DataState {
        if self.next_open() {
            DataState::Open
        } else {
            DataState::Closed
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerSnapPoint {
    Fraction(f64),
    Pixels(f64),
    Percent(f64),
    Rem(f64),
    Content,
}

impl DrawerSnapPoint {
    pub fn id(&self) -> String {
        match *self {
            Self::Fraction(value) => format_compact_f64(value),
            Self::Pixels(value) => format!("{}px", format_compact_f64(value)),
            Self::Percent(value) => format!("{}%", format_compact_f64(value)),
            Self::Rem(value) => format!("{}rem", format_compact_f64(value)),
            Self::Content => String::from("content"),
        }
    }

    /// Parses a string representation such as `"content"`, `"0.5"`, `"240px"`, `"50%"`, or `"16rem"`.
    /// Plain numbers `<= 1.0` are interpreted as fractions of the container; numbers `> 1.0` as pixels.
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        if trimmed == "content" {
            return Some(Self::Content);
        }
        if let Some(prefix) = trimmed.strip_suffix("rem") {
            let value = prefix.trim().parse::<f64>().ok()?;
            return value.is_finite().then_some(Self::Rem(value));
        }
        if let Some(prefix) = trimmed.strip_suffix("px") {
            let value = prefix.trim().parse::<f64>().ok()?;
            return value.is_finite().then_some(Self::Pixels(value));
        }
        if let Some(prefix) = trimmed.strip_suffix('%') {
            let value = prefix.trim().parse::<f64>().ok()?;
            return value.is_finite().then_some(Self::Percent(value));
        }
        let value = trimmed.parse::<f64>().ok()?;
        if !value.is_finite() {
            return None;
        }
        if value <= 1.0 {
            Some(Self::Fraction(value))
        } else {
            Some(Self::Pixels(value))
        }
    }

    /// Resolves this snap point to an uncapped extent in pixels along the drawer axis.
    pub fn resolve_extent(&self, ctx: DrawerSnapContext) -> Option<f64> {
        let extent = match *self {
            Self::Fraction(value) => value * ctx.container,
            Self::Pixels(value) => value,
            Self::Percent(value) => (value / 100.0) * ctx.container,
            Self::Rem(value) => value * ctx.root_font_size,
            Self::Content => ctx.content,
        };
        if extent.is_finite() && extent > 0.0 {
            Some(extent)
        } else {
            None
        }
    }

    pub fn same_value(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}

impl fmt::Display for DrawerSnapPoint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.id())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawerSnapContext {
    pub container: f64,
    pub content: f64,
    pub root_font_size: f64,
}

impl DrawerSnapContext {
    pub const fn new(container: f64, content: f64) -> Self {
        Self {
            container,
            content,
            root_font_size: 16.0,
        }
    }

    pub const fn with_root_font_size(mut self, root_font_size: f64) -> Self {
        self.root_font_size = root_font_size;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ResolvedSnapPoint {
    pub id: String,
    pub value: DrawerSnapPoint,
    pub extent: f64,
    pub ids: Vec<String>,
}

impl ResolvedSnapPoint {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn value(&self) -> DrawerSnapPoint {
        self.value
    }

    pub const fn extent(&self) -> f64 {
        self.extent
    }

    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    pub fn matches(&self, point: &DrawerSnapPoint) -> bool {
        let target = point.id();
        self.ids.iter().any(|candidate| candidate == &target)
    }

    pub fn matches_id(&self, id: &str) -> bool {
        self.ids.iter().any(|candidate| candidate == id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerHandleAction {
    Cycle,
    Expand,
    Collapse,
    First,
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerHandleKeyIntent {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
}

impl DrawerHandleKeyIntent {
    /// Maps a host-neutral [`NavKey`] with [`KeyModifiers`] to a drawer handle
    /// key intent, rejecting `Alt`, `Ctrl`, and `Meta` modifier combinations.
    pub const fn from_nav_key(key: NavKey, modifiers: KeyModifiers) -> Option<Self> {
        if modifiers.has_non_shift() {
            return None;
        }
        match key {
            NavKey::ArrowUp => Some(Self::ArrowUp),
            NavKey::ArrowDown => Some(Self::ArrowDown),
            NavKey::ArrowLeft => Some(Self::ArrowLeft),
            NavKey::ArrowRight => Some(Self::ArrowRight),
            NavKey::Home => Some(Self::Home),
            NavKey::End => Some(Self::End),
            _ => None,
        }
    }

    /// Parses a W3C `KeyboardEvent.key` string via [`NavKey::from_key_str`] and
    /// maps it to a drawer handle key intent, rejecting `Alt`, `Ctrl`, and `Meta`.
    pub fn from_key_str(key: &str, modifiers: KeyModifiers) -> Option<Self> {
        let nav_key = NavKey::from_key_str(key)?;
        Self::from_nav_key(nav_key, modifiers)
    }

    pub const fn to_action(self, direction: DrawerDirection) -> Option<DrawerHandleAction> {
        match self {
            Self::Home => Some(DrawerHandleAction::First),
            Self::End => Some(DrawerHandleAction::Last),
            Self::ArrowUp => match direction {
                DrawerDirection::Bottom => Some(DrawerHandleAction::Expand),
                DrawerDirection::Top => Some(DrawerHandleAction::Collapse),
                DrawerDirection::Left | DrawerDirection::Right => None,
            },
            Self::ArrowDown => match direction {
                DrawerDirection::Bottom => Some(DrawerHandleAction::Collapse),
                DrawerDirection::Top => Some(DrawerHandleAction::Expand),
                DrawerDirection::Left | DrawerDirection::Right => None,
            },
            Self::ArrowRight => match direction {
                DrawerDirection::Left => Some(DrawerHandleAction::Expand),
                DrawerDirection::Right => Some(DrawerHandleAction::Collapse),
                DrawerDirection::Bottom | DrawerDirection::Top => None,
            },
            Self::ArrowLeft => match direction {
                DrawerDirection::Left => Some(DrawerHandleAction::Collapse),
                DrawerDirection::Right => Some(DrawerHandleAction::Expand),
                DrawerDirection::Bottom | DrawerDirection::Top => None,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawerDragPhysics {
    /// Fraction of the active extent that must be dragged toward dismissal to close
    /// a single-snap drawer without fling momentum.
    pub close_threshold: f64,
    /// Minimum fling velocity in px/ms to trigger a directional snap or dismiss.
    pub velocity_threshold: f64,
    /// Per-millisecond deceleration factor used to project fling distance.
    pub projection_rate: f64,
    /// Whether a fast fling can skip intermediate snap points.
    pub skip_snap_points: bool,
    /// Rubber-band resistance coefficient past bounds or refused dismissal.
    pub rubber_band: f64,
    /// Asymptotic rubber-band stretch limit in pixels.
    pub rubber_band_dimension: f64,
}

impl DrawerDragPhysics {
    pub const fn ios_default() -> Self {
        Self {
            close_threshold: 0.25,
            velocity_threshold: 0.5,
            projection_rate: 0.99,
            skip_snap_points: true,
            rubber_band: 1.9,
            rubber_band_dimension: 24.0,
        }
    }
}

impl Default for DrawerDragPhysics {
    fn default() -> Self {
        Self::ios_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerReleaseDecision {
    Dismiss,
    AttemptDismiss,
    SnapTo {
        index: usize,
        point: DrawerSnapPoint,
    },
    SpringBack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerOpenChangeReason {
    Trigger,
    CloseButton,
    EscapeKey,
    OutsidePress,
    Swipe,
    Imperative,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrawerSnapPointChangeReason {
    Swipe,
    HandlePress,
    HandleKey,
    ContentResize,
    Back,
    Imperative,
}
