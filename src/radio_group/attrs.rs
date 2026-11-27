use alloc::string::String;

use crate::foundation::{shared::data_invalid_attr, state::DataState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroupRootAttributes {
    pub id: String,
    pub role: &'static str,
    pub dir: &'static str,
    pub aria_orientation: Option<&'static str>,
    pub aria_required: Option<&'static str>,
    pub aria_disabled: Option<&'static str>,
    pub aria_readonly: Option<&'static str>,
    pub aria_invalid: Option<&'static str>,
    pub aria_describedby: Option<String>,
    pub data_orientation: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_required: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_radio_group_root: &'static str,
}

impl RadioGroupRootAttributes {
    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.aria_invalid = invalid.then_some("true");
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn with_aria_describedby(mut self, describedby: Option<String>) -> Self {
        self.aria_describedby = describedby.filter(|s| !s.trim().is_empty());
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn role(&self) -> &'static str {
        self.role
    }

    pub fn dir(&self) -> &'static str {
        self.dir
    }

    pub fn aria_orientation(&self) -> Option<&'static str> {
        self.aria_orientation
    }

    pub fn aria_required(&self) -> Option<&'static str> {
        self.aria_required
    }

    pub fn aria_disabled(&self) -> Option<&'static str> {
        self.aria_disabled
    }

    pub fn aria_readonly(&self) -> Option<&'static str> {
        self.aria_readonly
    }

    pub fn aria_invalid(&self) -> Option<&'static str> {
        self.aria_invalid
    }

    pub fn aria_describedby(&self) -> Option<&str> {
        self.aria_describedby.as_deref()
    }

    pub fn data_orientation(&self) -> Option<&'static str> {
        self.data_orientation
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub fn data_required(&self) -> Option<&'static str> {
        self.data_required
    }

    pub fn data_readonly(&self) -> Option<&'static str> {
        self.data_readonly
    }

    pub fn data_invalid(&self) -> Option<&'static str> {
        self.data_invalid
    }

    pub fn data_radio_group_root(&self) -> &'static str {
        self.data_radio_group_root
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroupItemAttributes {
    pub id: String,
    pub role: &'static str,
    pub aria_checked: &'static str,
    pub tabindex: i32,
    pub disabled: bool,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_orientation: Option<&'static str>,
    pub data_value: String,
    pub data_radio_group_item: &'static str,
}

impl RadioGroupItemAttributes {
    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn role(&self) -> &'static str {
        self.role
    }

    pub fn aria_checked(&self) -> &'static str {
        self.aria_checked
    }

    pub fn tabindex(&self) -> i32 {
        self.tabindex
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_state(&self) -> DataState {
        self.data_state.clone()
    }

    pub fn data_state_str(&self) -> &str {
        self.data_state.as_str()
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub fn data_readonly(&self) -> Option<&'static str> {
        self.data_readonly
    }

    pub fn data_invalid(&self) -> Option<&'static str> {
        self.data_invalid
    }

    pub fn data_orientation(&self) -> Option<&'static str> {
        self.data_orientation
    }

    pub fn data_value(&self) -> &str {
        &self.data_value
    }

    pub fn data_radio_group_item(&self) -> &'static str {
        self.data_radio_group_item
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroupIndicatorAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_orientation: Option<&'static str>,
    pub data_radio_group_indicator: &'static str,
    pub style: &'static str,
}

impl RadioGroupIndicatorAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> DataState {
        self.data_state.clone()
    }

    pub fn data_state_str(&self) -> &str {
        self.data_state.as_str()
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub fn data_readonly(&self) -> Option<&'static str> {
        self.data_readonly
    }

    pub fn data_orientation(&self) -> Option<&'static str> {
        self.data_orientation
    }

    pub fn data_radio_group_indicator(&self) -> &'static str {
        self.data_radio_group_indicator
    }

    pub fn style(&self) -> &'static str {
        self.style
    }
}
