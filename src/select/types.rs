use alloc::string::String;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use crate::foundation::overlay::{DismissBehavior, PlacementAlign, PlacementSide, PortalHost};
use crate::kernel::SelectionMode;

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
