use alloc::{
    format,
    string::{String, ToString},
};

use crate::foundation::{
    shared::{data_disabled_attr, data_invalid_attr},
    state::DataState,
};

use super::types::CheckedState;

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

/// Pure attribute publisher for `CheckboxRoot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckboxRootAttributes {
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
    pub data_checkbox_root: &'static str,
    pub disabled: bool,
}

impl CheckboxRootAttributes {
    pub fn new(
        id: Option<String>,
        button_type: &'static str,
        checked: CheckedState,
        disabled: bool,
        required: bool,
        read_only: bool,
    ) -> Self {
        Self {
            id,
            r#type: button_type,
            role: "checkbox",
            aria_checked: checked.aria_checked(),
            aria_required: aria_required_attr(required),
            aria_readonly: aria_readonly_attr(read_only, disabled),
            aria_invalid: None,
            aria_describedby: None,
            data_state: checked.data_state(),
            data_disabled: data_disabled_attr(disabled),
            data_required: data_required_attr(required),
            data_readonly: data_readonly_attr(read_only, disabled),
            data_invalid: None,
            data_checkbox_root: "",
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
            DataState::Unchecked => "unchecked",
            DataState::Indeterminate => "indeterminate",
            _ => "unchecked",
        }
    }
}

/// Pure attribute publisher for `CheckboxIndicator`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckboxIndicatorAttributes {
    pub id: Option<String>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_checkbox_indicator: &'static str,
    pub style: String,
}

impl CheckboxIndicatorAttributes {
    pub fn new(
        id: Option<String>,
        checked: CheckedState,
        disabled: bool,
        read_only: bool,
        consumer_style: Option<&str>,
    ) -> Self {
        let style = match consumer_style {
            Some(s) if !s.trim().is_empty() => {
                let trimmed = s.trim();
                if trimmed.ends_with(';') {
                    format!("pointer-events: none; {}", trimmed)
                } else {
                    format!("pointer-events: none; {};", trimmed)
                }
            }
            _ => "pointer-events: none;".to_string(),
        };

        Self {
            id,
            data_state: checked.data_state(),
            data_disabled: data_disabled_attr(disabled),
            data_readonly: data_readonly_attr(read_only, disabled),
            data_invalid: None,
            data_checkbox_indicator: "",
            style,
        }
    }

    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn data_state_str(&self) -> &'static str {
        match self.data_state {
            DataState::Checked => "checked",
            DataState::Unchecked => "unchecked",
            DataState::Indeterminate => "indeterminate",
            _ => "unchecked",
        }
    }
}

/// Pure attribute publisher for `CheckboxGroup`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckboxGroupAttributes {
    pub id: Option<String>,
    pub role: &'static str,
    pub aria_labelledby: Option<String>,
    pub aria_readonly: Option<&'static str>,
    pub aria_invalid: Option<&'static str>,
    pub aria_describedby: Option<String>,
    pub data_disabled: Option<&'static str>,
    pub data_required: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_checkbox_group: &'static str,
}

impl CheckboxGroupAttributes {
    pub fn new(
        id: Option<String>,
        label_id: Option<String>,
        disabled: bool,
        required: bool,
        read_only: bool,
    ) -> Self {
        Self {
            id,
            role: "group",
            aria_labelledby: label_id,
            aria_readonly: aria_readonly_attr(read_only, disabled),
            aria_invalid: None,
            aria_describedby: None,
            data_disabled: data_disabled_attr(disabled),
            data_required: data_required_attr(required),
            data_readonly: data_readonly_attr(read_only, disabled),
            data_invalid: None,
            data_checkbox_group: "",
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
}

/// Pure attribute publisher for `CheckboxGroupLabel`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckboxGroupLabelAttributes {
    pub id: Option<String>,
    pub data_disabled: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_checkbox_group_label: &'static str,
}

impl CheckboxGroupLabelAttributes {
    pub fn new(id: Option<String>, group_disabled: bool, group_read_only: bool) -> Self {
        Self {
            id,
            data_disabled: data_disabled_attr(group_disabled),
            data_readonly: data_readonly_attr(group_read_only, group_disabled),
            data_checkbox_group_label: "",
        }
    }
}
