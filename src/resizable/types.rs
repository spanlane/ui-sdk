use alloc::{format, string::String};
use core::fmt;

use crate::{
    foundation::shared::{Direction, Orientation, format_compact_f64},
    kernel::{KeyModifiers, NavKey},
};

pub const RESIZABLE_PARTS: [ResizablePart; 3] = [
    ResizablePart::Group,
    ResizablePart::Panel,
    ResizablePart::Handle,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ResizablePart {
    Group,
    Panel,
    Handle,
}

impl ResizablePart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::Panel => "panel",
            Self::Handle => "handle",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ResizableOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ResizableOrientation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Horizontal)
    }

    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Vertical)
    }

    /// A separator runs perpendicular to the panel group layout axis.
    pub const fn separator_orientation(self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        }
    }

    pub const fn separator_aria_orientation(self) -> &'static str {
        self.separator_orientation().as_str()
    }
}

impl fmt::Display for ResizableOrientation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl From<ResizableOrientation> for Orientation {
    fn from(orientation: ResizableOrientation) -> Self {
        match orientation {
            ResizableOrientation::Horizontal => Self::Horizontal,
            ResizableOrientation::Vertical => Self::Vertical,
        }
    }
}

impl TryFrom<Orientation> for ResizableOrientation {
    type Error = ();

    fn try_from(orientation: Orientation) -> Result<Self, Self::Error> {
        match orientation {
            Orientation::Horizontal => Ok(Self::Horizontal),
            Orientation::Vertical => Ok(Self::Vertical),
            Orientation::Both => Err(()),
        }
    }
}

pub type ResizableDirection = Direction;

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ResizableSize {
    Percent(f64),
    Pixels(f64),
    Rem(f64),
}

impl From<f64> for ResizableSize {
    fn from(value: f64) -> Self {
        Self::Percent(value)
    }
}

impl ResizableSize {
    pub const fn is_absolute(self) -> bool {
        matches!(self, Self::Pixels(_) | Self::Rem(_))
    }

    /// Converts this size into a percentage of `space` (px).
    /// Absolute sizes (`Pixels`/`Rem`) require `space > 0.0`.
    pub fn to_percent(self, space: f64, rem_size: f64) -> Option<f64> {
        match self {
            Self::Percent(value) => value.is_finite().then_some(value),
            Self::Pixels(value) => {
                if !value.is_finite() || !space.is_finite() || space <= 0.0 {
                    None
                } else {
                    Some((value / space) * 100.0)
                }
            }
            Self::Rem(value) => {
                if !value.is_finite()
                    || !space.is_finite()
                    || !rem_size.is_finite()
                    || space <= 0.0
                    || rem_size <= 0.0
                {
                    None
                } else {
                    Some(((value * rem_size) / space) * 100.0)
                }
            }
        }
    }

    pub fn to_css(&self) -> String {
        match *self {
            Self::Percent(value) => format!("{}%", format_compact_f64(value)),
            Self::Pixels(value) => format!("{}px", format_compact_f64(value)),
            Self::Rem(value) => format!("{}rem", format_compact_f64(value)),
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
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
        value.is_finite().then_some(Self::Percent(value))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PanelSizes {
    pub default_size: Option<ResizableSize>,
    pub min_size: Option<ResizableSize>,
    pub max_size: Option<ResizableSize>,
    pub collapsible: bool,
    pub collapsed_size: Option<ResizableSize>,
}

impl PanelSizes {
    pub const fn new() -> Self {
        Self {
            default_size: None,
            min_size: None,
            max_size: None,
            collapsible: false,
            collapsed_size: None,
        }
    }

    pub const fn with_default_size(mut self, size: ResizableSize) -> Self {
        self.default_size = Some(size);
        self
    }

    pub const fn with_min_size(mut self, size: ResizableSize) -> Self {
        self.min_size = Some(size);
        self
    }

    pub const fn with_max_size(mut self, size: ResizableSize) -> Self {
        self.max_size = Some(size);
        self
    }

    pub const fn with_collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub const fn with_collapsed_size(mut self, size: ResizableSize) -> Self {
        self.collapsed_size = Some(size);
        self
    }

    pub const fn has_absolute_constraints(&self) -> bool {
        matches!(self.min_size, Some(size) if size.is_absolute())
            || matches!(self.max_size, Some(size) if size.is_absolute())
            || matches!(self.collapsed_size, Some(size) if size.is_absolute())
    }

    pub fn from_constraints(constraints: &PanelConstraints) -> Self {
        Self {
            default_size: constraints.initial.map(ResizableSize::Percent),
            min_size: Some(ResizableSize::Percent(constraints.min)),
            max_size: Some(ResizableSize::Percent(constraints.max)),
            collapsible: constraints.collapsible,
            collapsed_size: Some(ResizableSize::Percent(constraints.collapsed)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PanelConstraints {
    pub min: f64,
    pub max: f64,
    pub collapsible: bool,
    pub collapsed: f64,
    pub initial: Option<f64>,
}

impl Default for PanelConstraints {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            collapsible: false,
            collapsed: 0.0,
            initial: None,
        }
    }
}

impl PanelConstraints {
    pub const fn new() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            collapsible: false,
            collapsed: 0.0,
            initial: None,
        }
    }

    pub fn from_sizes(sizes: &PanelSizes, space: f64, rem_size: f64) -> Self {
        let min = sizes
            .min_size
            .and_then(|s| s.to_percent(space, rem_size))
            .unwrap_or(0.0)
            .clamp(0.0, 100.0);
        let max = sizes
            .max_size
            .and_then(|s| s.to_percent(space, rem_size))
            .unwrap_or(100.0)
            .clamp(min, 100.0);
        let collapsed = sizes
            .collapsed_size
            .and_then(|s| s.to_percent(space, rem_size))
            .unwrap_or(0.0)
            .clamp(0.0, min);
        let initial = sizes
            .default_size
            .and_then(|s| s.to_percent(space, rem_size))
            .map(|value| value.clamp(0.0, 100.0));
        Self {
            min,
            max,
            collapsible: sizes.collapsible,
            collapsed,
            initial,
        }
    }

    pub fn with_min(mut self, min: f64) -> Self {
        if !min.is_finite() {
            return self;
        }
        self.min = min.clamp(0.0, 100.0);
        if self.max < self.min {
            self.max = self.min;
        }
        if self.collapsed > self.min {
            self.collapsed = self.min;
        }
        self
    }

    pub fn with_max(mut self, max: f64) -> Self {
        if !max.is_finite() {
            return self;
        }
        self.max = max.clamp(self.min, 100.0);
        self
    }

    pub const fn with_collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn with_collapsed(mut self, collapsed: f64) -> Self {
        if !collapsed.is_finite() {
            return self;
        }
        self.collapsed = collapsed.clamp(0.0, self.min);
        self
    }

    pub fn with_initial(mut self, initial: f64) -> Self {
        if !initial.is_finite() {
            return self;
        }
        self.initial = Some(initial.clamp(0.0, 100.0));
        self
    }

    pub const fn lowest(&self) -> f64 {
        if self.collapsible {
            self.collapsed
        } else {
            self.min
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HandleBounds {
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ResizableLayoutChangeReason {
    Drag,
    StepKey,
    Collapse,
    Resize,
    Imperative,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ResizableHandleInteractionState {
    #[default]
    Inactive,
    Hover,
    Drag,
}

impl ResizableHandleInteractionState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Inactive => "inactive",
            Self::Hover => "hover",
            Self::Drag => "drag",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ResizableKeyIntent {
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    Enter,
    Escape,
}

impl ResizableKeyIntent {
    /// Resolves a [`NavKey`] with [`KeyModifiers`] into a [`ResizableKeyIntent`].
    ///
    /// Rejects `Alt`, `Ctrl`, and `Meta` combinations so browser/system shortcuts
    /// (such as `Alt+ArrowLeft`) are never intercepted. Only `Shift` is allowed.
    pub const fn from_nav_key(key: NavKey, modifiers: KeyModifiers) -> Option<Self> {
        if modifiers.has_non_shift() {
            return None;
        }
        match key {
            NavKey::ArrowLeft => Some(Self::ArrowLeft),
            NavKey::ArrowRight => Some(Self::ArrowRight),
            NavKey::ArrowUp => Some(Self::ArrowUp),
            NavKey::ArrowDown => Some(Self::ArrowDown),
            NavKey::Home => Some(Self::Home),
            NavKey::End => Some(Self::End),
            NavKey::Enter => Some(Self::Enter),
            NavKey::Escape => Some(Self::Escape),
            _ => None,
        }
    }

    /// Parses a W3C `KeyboardEvent.key` string with [`KeyModifiers`] by delegating
    /// to [`NavKey::from_key_str`].
    pub fn from_key_str(key: &str, modifiers: KeyModifiers) -> Option<Self> {
        let nav_key = NavKey::from_key_str(key)?;
        Self::from_nav_key(nav_key, modifiers)
    }
}
