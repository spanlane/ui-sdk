use alloc::string::String;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use crate::foundation::{
    overlay::{DismissBehavior, PlacementAlign, PlacementSide, PortalHost, Rect2D},
    shared::Direction,
};
use crate::kernel::SelectionMode;

/// Default viewport edge margin in pixels for [`SelectPosition::ItemAligned`].
pub const SELECT_ITEM_ALIGNED_CONTENT_MARGIN: f64 = 10.0;

pub const SELECT_PARTS: [SelectPart; 16] = [
    SelectPart::Root,
    SelectPart::Trigger,
    SelectPart::Value,
    SelectPart::Icon,
    SelectPart::Portal,
    SelectPart::Content,
    SelectPart::ContentStatic,
    SelectPart::Viewport,
    SelectPart::Group,
    SelectPart::Label,
    SelectPart::Item,
    SelectPart::ItemText,
    SelectPart::ItemIndicator,
    SelectPart::Separator,
    SelectPart::Arrow,
    SelectPart::HiddenInput,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SelectPart {
    Root,
    Trigger,
    Value,
    Icon,
    Portal,
    Content,
    ContentStatic,
    Viewport,
    Group,
    Label,
    Item,
    ItemText,
    ItemIndicator,
    Separator,
    Arrow,
    HiddenInput,
}

impl SelectPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Trigger => "trigger",
            Self::Value => "value",
            Self::Icon => "icon",
            Self::Portal => "portal",
            Self::Content => "content",
            Self::ContentStatic => "content-static",
            Self::Viewport => "viewport",
            Self::Group => "group",
            Self::Label => "label",
            Self::Item => "item",
            Self::ItemText => "item-text",
            Self::ItemIndicator => "item-indicator",
            Self::Separator => "separator",
            Self::Arrow => "arrow",
            Self::HiddenInput => "hidden-input",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SelectMode {
    #[default]
    Single,
    Multiple,
}

impl SelectMode {
    pub const fn single() -> Self {
        Self::Single
    }

    pub const fn multiple() -> Self {
        Self::Multiple
    }

    pub const fn is_single(&self) -> bool {
        matches!(self, Self::Single)
    }

    pub const fn is_multiple(&self) -> bool {
        matches!(self, Self::Multiple)
    }
}

impl From<SelectMode> for SelectionMode {
    fn from(mode: SelectMode) -> Self {
        match mode {
            SelectMode::Single => Self::Single,
            SelectMode::Multiple => Self::Multiple,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SelectItemData {
    pub value: String,
    pub text: String,
    pub disabled: bool,
}

impl SelectItemData {
    pub fn new(value: impl Into<String>, text: impl Into<String>, disabled: bool) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            disabled,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PressedSelectItem {
    pub value: String,
    pub client_x: f64,
    pub client_y: f64,
}

/// Positioning mode for a select popup surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SelectPosition {
    /// Aligns the selected (or first) item over the trigger text, clamping within viewport margins.
    #[default]
    ItemAligned,
    /// Positions the popup relative to the trigger using standard floating/popper placement.
    Popper,
}

impl SelectPosition {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ItemAligned => "item-aligned",
            Self::Popper => "popper",
        }
    }

    pub const fn is_item_aligned(self) -> bool {
        matches!(self, Self::ItemAligned)
    }

    pub const fn is_popper(self) -> bool {
        matches!(self, Self::Popper)
    }
}

/// Pure geometry inputs for computing [`SelectPosition::ItemAligned`] placement.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ItemAlignedPositionInput {
    /// Trigger bounding rectangle in viewport coordinates.
    pub trigger_rect: Rect2D,
    /// Optional trigger value-text bounding rectangle in viewport coordinates.
    /// Falls back to `trigger_rect` when `None`.
    pub value_rect: Option<Rect2D>,
    /// Measured popup content bounding rectangle in viewport coordinates.
    pub content_rect: Rect2D,
    /// Measured selected (or first enabled) item bounding rectangle in viewport coordinates.
    pub selected_item_rect: Option<Rect2D>,
    /// Optional selected item text bounding rectangle in viewport coordinates.
    /// Falls back to `selected_item_rect` when `None`.
    pub selected_item_text_rect: Option<Rect2D>,
    /// Full scrollable height of the viewport items (`scrollHeight`).
    /// Falls back to `content_rect.height` when `<= 0.0`.
    pub viewport_scroll_height: f64,
    /// Offset of the selected item from the top of the scrollable viewport content (`offsetTop`).
    pub selected_item_offset_top: f64,
    /// Content top border width in pixels.
    pub content_border_top: f64,
    /// Content top padding in pixels.
    pub content_padding_top: f64,
    /// Content bottom padding in pixels.
    pub content_padding_bottom: f64,
    /// Content bottom border width in pixels.
    pub content_border_bottom: f64,
    /// Viewport width in pixels.
    pub window_width: f64,
    /// Viewport height in pixels.
    pub window_height: f64,
    /// Viewport edge margin in pixels (default [`SELECT_ITEM_ALIGNED_CONTENT_MARGIN`]).
    pub content_margin: f64,
    /// Writing direction (`Direction::Ltr` or `Direction::Rtl`).
    pub direction: Direction,
}

/// Computed fixed-viewport placement for [`SelectPosition::ItemAligned`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ItemAlignedPosition {
    /// Fixed `top` coordinate in viewport pixels.
    pub top: f64,
    /// Fixed `left` coordinate in viewport pixels.
    pub left: f64,
    /// Minimum content width in pixels so the popup covers the trigger.
    pub min_width: f64,
    /// Clamped content height in pixels.
    pub height: f64,
    /// Initial `scrollTop` to apply to the select viewport in pixels.
    pub scroll_top: f64,
    /// `true` when geometry was insufficient or degenerate and the host should fall back to popper positioning.
    pub fell_back_to_popper: bool,
}
