use alloc::string::String;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use crate::foundation::overlay::{DismissBehavior, PlacementAlign, PlacementSide, PortalHost};
use crate::kernel::SelectionMode;

pub const COMBOBOX_PARTS: [ComboboxPart; 15] = [
    ComboboxPart::Root,
    ComboboxPart::Input,
    ComboboxPart::Trigger,
    ComboboxPart::Content,
    ComboboxPart::ContentStatic,
    ComboboxPart::Viewport,
    ComboboxPart::Item,
    ComboboxPart::Empty,
    ComboboxPart::Group,
    ComboboxPart::GroupHeading,
    ComboboxPart::ScrollUpButton,
    ComboboxPart::ScrollDownButton,
    ComboboxPart::Arrow,
    ComboboxPart::Portal,
    ComboboxPart::HiddenInput,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ComboboxPart {
    Root,
    Input,
    Trigger,
    Content,
    ContentStatic,
    Viewport,
    Item,
    Empty,
    Group,
    GroupHeading,
    ScrollUpButton,
    ScrollDownButton,
    Arrow,
    Portal,
    HiddenInput,
    Separator,
}

impl ComboboxPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Input => "input",
            Self::Trigger => "trigger",
            Self::Content => "content",
            Self::ContentStatic => "content-static",
            Self::Viewport => "viewport",
            Self::Item => "item",
            Self::Empty => "empty",
            Self::Group => "group",
            Self::GroupHeading => "group-heading",
            Self::ScrollUpButton => "scroll-up-button",
            Self::ScrollDownButton => "scroll-down-button",
            Self::Arrow => "arrow",
            Self::Portal => "portal",
            Self::HiddenInput => "hidden-input",
            Self::Separator => "separator",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ComboboxMode {
    #[default]
    Single,
    Multiple,
}

impl ComboboxMode {
    pub const fn is_single(&self) -> bool {
        matches!(self, Self::Single)
    }

    pub const fn is_multiple(&self) -> bool {
        matches!(self, Self::Multiple)
    }
}

impl From<ComboboxMode> for SelectionMode {
    fn from(mode: ComboboxMode) -> Self {
        match mode {
            ComboboxMode::Single => Self::Single,
            ComboboxMode::Multiple => Self::Multiple,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ComboboxScrollAlignment {
    #[default]
    Nearest,
    Center,
}

impl ComboboxScrollAlignment {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Nearest => "nearest",
            Self::Center => "center",
        }
    }
}

/// Built-in case-insensitive string matching strategy for combobox filtering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ComboboxFilterMode {
    #[default]
    Contains,
    StartsWith,
    EndsWith,
    None,
}

impl ComboboxFilterMode {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::StartsWith => "starts-with",
            Self::EndsWith => "ends-with",
            Self::None => "none",
        }
    }

    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// Case-insensitively matches `candidate` against trimmed `query`.
    /// An empty/whitespace-only query or `ComboboxFilterMode::None` matches every candidate.
    pub fn matches_query(&self, candidate: &str, query: &str) -> bool {
        if matches!(self, Self::None) {
            return true;
        }
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return true;
        }
        let haystack = candidate.to_lowercase();
        match self {
            Self::Contains => haystack.contains(&needle),
            Self::StartsWith => haystack.starts_with(&needle),
            Self::EndsWith => haystack.ends_with(&needle),
            Self::None => true,
        }
    }
}

/// Case-insensitively matches `candidate` against trimmed `query` using `mode`.
pub fn matches_query(candidate: &str, query: &str, mode: ComboboxFilterMode) -> bool {
    mode.matches_query(candidate, query)
}

/// Evaluates whether an option with `(value, label)` matches `query` under `should_filter` and `mode`.
pub fn matches_item_query(
    value: &str,
    label: &str,
    query: &str,
    should_filter: bool,
    mode: ComboboxFilterMode,
) -> bool {
    if !should_filter || mode.is_none() {
        return true;
    }
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    mode.matches_query(label, trimmed) || mode.matches_query(value, trimmed)
}

/// Policy controlling automatic highlighting of the first matching enabled option.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ComboboxAutoHighlight {
    #[default]
    Off,
    InputChange,
    Always,
}

impl ComboboxAutoHighlight {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::InputChange => "input-change",
            Self::Always => "always",
        }
    }

    pub const fn is_enabled(&self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// Escape and outside-interaction dismissal policy for a combobox popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxDismissPolicy {
    escape_key_down: DismissBehavior,
    pointer_down_outside: DismissBehavior,
    focus_outside: DismissBehavior,
}

impl Default for ComboboxDismissPolicy {
    fn default() -> Self {
        Self::new()
    }
}

impl ComboboxDismissPolicy {
    pub const fn new() -> Self {
        Self {
            escape_key_down: DismissBehavior::Close,
            pointer_down_outside: DismissBehavior::Close,
            focus_outside: DismissBehavior::Close,
        }
    }

    pub const fn with_escape_key_down(mut self, behavior: DismissBehavior) -> Self {
        self.escape_key_down = behavior;
        self
    }

    pub const fn with_pointer_down_outside(mut self, behavior: DismissBehavior) -> Self {
        self.pointer_down_outside = behavior;
        self
    }

    pub const fn with_focus_outside(mut self, behavior: DismissBehavior) -> Self {
        self.focus_outside = behavior;
        self
    }

    pub const fn escape_key_down(&self) -> DismissBehavior {
        self.escape_key_down
    }

    pub const fn pointer_down_outside(&self) -> DismissBehavior {
        self.pointer_down_outside
    }

    pub const fn focus_outside(&self) -> DismissBehavior {
        self.focus_outside
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxItemData {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl ComboboxItemData {
    pub fn new(value: impl Into<String>, label: impl Into<String>, disabled: bool) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled,
        }
    }

    pub fn from_value(value: impl Into<String>) -> Self {
        let value = value.into();
        Self {
            label: value.clone(),
            value,
            disabled: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxRegisteredItem {
    pub value: String,
    pub label: String,
    pub dom_id: String,
    pub disabled: bool,
    pub order: usize,
    pub group_id: Option<String>,
}

impl ComboboxRegisteredItem {
    pub fn new(
        value: impl Into<String>,
        label: impl Into<String>,
        dom_id: impl Into<String>,
        disabled: bool,
        order: usize,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            dom_id: dom_id.into(),
            disabled,
            order,
            group_id: None,
        }
    }

    pub fn with_group_id(mut self, group_id: Option<String>) -> Self {
        self.group_id = group_id;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ComboboxNavKey {
    ArrowDown,
    ArrowUp,
    PageDown,
    PageUp,
    AltArrowUp,
    Enter,
    Tab,
    Escape,
    Home,
    End,
    Backspace,
    Printable,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PressedComboboxItem {
    pub value: String,
    pub client_x: f64,
    pub client_y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComboboxItemRenderState {
    pub selected: bool,
    pub highlighted: bool,
}
