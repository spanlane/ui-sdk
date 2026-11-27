use alloc::string::String;

use crate::foundation::{
    shared::{data_disabled_attr, data_invalid_attr},
    state::DataState,
};

#[inline]
pub const fn data_required_attr(required: bool) -> Option<&'static str> {
    if required {
        Some("")
    } else {
        None
    }
}

#[inline]
pub const fn aria_required_attr(required: bool) -> Option<&'static str> {
    if required {
        Some("true")
    } else {
        None
    }
}

#[inline]
pub const fn data_readonly_attr(read_only: bool, disabled: bool) -> Option<&'static str> {
    if read_only && !disabled {
        Some("")
    } else {
        None
    }
}

#[inline]
pub const fn aria_readonly_attr(read_only: bool, disabled: bool) -> Option<&'static str> {
    if read_only && !disabled {
        Some("true")
    } else {
        None
    }
}

/// Pure attribute publisher for `SwitchRoot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchRootAttributes {
    pub id: Option<String>,
    pub r#type: &'static str,
    pub role: &'static str,
    pub aria_checked: &'static str,
    pub aria_required: Option<&'static str>,
    pub aria_readonly: Option<&'static str>,
    pub aria_invalid: Option<&'static str>,
    pub aria_describedby: Option<String>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_required: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_switch_root: &'static str,
    pub disabled: bool,
}

impl SwitchRootAttributes {
    pub fn new(
        id: Option<String>,
        button_type: &'static str,
        checked: bool,
        disabled: bool,
        required: bool,
        read_only: bool,
    ) -> Self {
        Self {
            id,
            r#type: button_type,
            role: "switch",
            aria_checked: if checked { "true" } else { "false" },
            aria_required: aria_required_attr(required),
            aria_readonly: aria_readonly_attr(read_only, disabled),
            aria_invalid: None,
            aria_describedby: None,
            data_state: if checked {
                DataState::Checked
            } else {
                DataState::Unchecked
            },
            data_disabled: data_disabled_attr(disabled),
            data_required: data_required_attr(required),
            data_readonly: data_readonly_attr(read_only, disabled),
            data_invalid: None,
            data_switch_root: "",
            disabled,
        }
    }

    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.aria_invalid = invalid.then_some("true");
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn with_aria_describedby(mut self, describedby: Option<String>) -> Self {
        self.aria_describedby = describedby.filter(|s| !s.trim().is_empty());
        self
    }

    pub fn data_state_str(&self) -> &'static str {
        match self.data_state {
            DataState::Checked => "checked",
            _ => "unchecked",
        }
    }
}

/// Pure attribute publisher for `SwitchThumb`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchThumbAttributes {
    pub id: Option<String>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_required: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_switch_thumb: &'static str,
}

impl SwitchThumbAttributes {
    pub fn new(
        id: Option<String>,
        checked: bool,
        disabled: bool,
        required: bool,
        read_only: bool,
    ) -> Self {
        Self {
            id,
            data_state: if checked {
                DataState::Checked
            } else {
                DataState::Unchecked
            },
            data_disabled: data_disabled_attr(disabled),
            data_required: data_required_attr(required),
            data_readonly: data_readonly_attr(read_only, disabled),
            data_invalid: None,
            data_switch_thumb: "",
        }
    }

    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn data_state_str(&self) -> &'static str {
        match self.data_state {
            DataState::Checked => "checked",
            _ => "unchecked",
        }
    }
}
