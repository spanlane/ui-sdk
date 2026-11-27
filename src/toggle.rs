use alloc::string::String;

use crate::foundation::{
    shared::{data_disabled_attr, data_invalid_attr},
    state::DataState,
};

pub use crate::button::ButtonType;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toggle {
    id: Option<String>,
    pressed: bool,
    disabled: bool,
    invalid: bool,
    aria_describedby: Option<String>,
    button_type: ButtonType,
}

impl Default for Toggle {
    fn default() -> Self {
        Self::new()
    }
}

impl Toggle {
    pub const fn new() -> Self {
        Self {
            id: None,
            pressed: false,
            disabled: false,
            invalid: false,
            aria_describedby: None,
            button_type: ButtonType::Button,
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub const fn with_pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn with_invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn with_aria_describedby(mut self, describedby: Option<String>) -> Self {
        self.aria_describedby = describedby.filter(|s| !s.trim().is_empty());
        self
    }

    pub const fn with_button_type(mut self, button_type: ButtonType) -> Self {
        self.button_type = button_type;
        self
    }

    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    pub const fn is_pressed(&self) -> bool {
        self.pressed
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub const fn is_invalid(&self) -> bool {
        self.invalid
    }

    pub fn aria_describedby(&self) -> Option<&str> {
        self.aria_describedby.as_deref()
    }

    pub const fn button_type(&self) -> ButtonType {
        self.button_type
    }

    pub fn toggle(&mut self) {
        if !self.disabled {
            self.pressed = !self.pressed;
        }
    }

    pub fn attributes(&self) -> ToggleAttributes {
        ToggleAttributes {
            id: self.id.clone(),
            r#type: self.button_type.as_str(),
            aria_pressed: if self.pressed { "true" } else { "false" },
            aria_invalid: self.invalid.then_some("true"),
            aria_describedby: self.aria_describedby.clone(),
            data_state: if self.pressed {
                DataState::On
            } else {
                DataState::Off
            },
            data_disabled: data_disabled_attr(self.disabled),
            data_invalid: data_invalid_attr(self.invalid),
            data_toggle_root: "",
            disabled: self.disabled,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleAttributes {
    pub id: Option<String>,
    pub r#type: &'static str,
    pub aria_pressed: &'static str,
    pub aria_invalid: Option<&'static str>,
    pub aria_describedby: Option<String>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_toggle_root: &'static str,
    pub disabled: bool,
}

impl ToggleAttributes {
    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.aria_invalid = invalid.then_some("true");
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn with_aria_describedby(mut self, describedby: Option<String>) -> Self {
        self.aria_describedby = describedby.filter(|s| !s.trim().is_empty());
        self
    }

    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    pub const fn r#type(&self) -> &'static str {
        self.r#type
    }

    pub const fn aria_pressed(&self) -> &'static str {
        self.aria_pressed
    }

    pub const fn aria_invalid(&self) -> Option<&'static str> {
        self.aria_invalid
    }

    pub fn aria_describedby(&self) -> Option<&str> {
        self.aria_describedby.as_deref()
    }

    pub fn data_state(&self) -> DataState {
        self.data_state.clone()
    }

    pub fn data_state_str(&self) -> &str {
        self.data_state.as_str()
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub const fn data_invalid(&self) -> Option<&'static str> {
        self.data_invalid
    }

    pub const fn data_toggle_root(&self) -> &'static str {
        self.data_toggle_root
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use crate::foundation::compose::{Slottable, project_attrs_as_child};

    use super::*;

    #[test]
    fn default_toggle_is_unpressed_and_enabled() {
        let toggle = Toggle::new();
        assert!(!toggle.is_pressed());
        assert!(!toggle.is_disabled());
        assert!(!toggle.is_invalid());
        assert_eq!(toggle.aria_describedby(), None);
        assert_eq!(toggle.button_type(), ButtonType::Button);

        let attrs = toggle.attributes();
        assert_eq!(attrs.r#type, "button");
        assert_eq!(attrs.aria_pressed, "false");
        assert_eq!(attrs.aria_invalid, None);
        assert_eq!(attrs.aria_describedby, None);
        assert_eq!(attrs.data_state, DataState::Off);
        assert_eq!(attrs.data_disabled, None);
        assert_eq!(attrs.data_invalid, None);
        assert_eq!(attrs.data_toggle_root, "");
        assert!(!attrs.disabled);
    }

    #[test]
    fn pressed_toggle_emits_aria_and_data_attributes() {
        let toggle = Toggle::new().with_pressed(true);
        assert!(toggle.is_pressed());

        let attrs = toggle.attributes();
        assert_eq!(attrs.aria_pressed, "true");
        assert_eq!(attrs.data_state, DataState::On);
        assert_eq!(attrs.data_disabled, None);
    }

    #[test]
    fn disabled_toggle_emits_data_disabled_empty_str() {
        let toggle = Toggle::new().with_disabled(true);
        assert!(toggle.is_disabled());

        let attrs = toggle.attributes();
        assert_eq!(attrs.aria_pressed, "false");
        assert_eq!(attrs.data_state, DataState::Off);
        assert_eq!(attrs.data_disabled, Some(""));
        assert!(attrs.disabled);
    }

    #[test]
    fn invalid_and_describedby_blank_filtering() {
        let toggle = Toggle::new()
            .with_invalid(true)
            .with_aria_describedby(Some(String::from("   ")));
        assert!(toggle.is_invalid());
        assert_eq!(toggle.aria_describedby(), None);

        let attrs = toggle.attributes();
        assert_eq!(attrs.aria_invalid(), Some("true"));
        assert_eq!(attrs.data_invalid(), Some(""));
        assert_eq!(attrs.aria_describedby(), None);

        let described = attrs
            .with_invalid(false)
            .with_aria_describedby(Some(String::from("desc-1 err-1")));
        assert_eq!(described.aria_invalid(), None);
        assert_eq!(described.data_invalid(), None);
        assert_eq!(described.aria_describedby(), Some("desc-1 err-1"));
    }

    #[test]
    fn toggle_transition_flips_pressed_when_enabled() {
        let mut toggle = Toggle::new();
        toggle.toggle();
        assert!(toggle.is_pressed());
        assert_eq!(toggle.attributes().aria_pressed, "true");
        assert_eq!(toggle.attributes().data_state, DataState::On);

        toggle.toggle();
        assert!(!toggle.is_pressed());
        assert_eq!(toggle.attributes().aria_pressed, "false");
        assert_eq!(toggle.attributes().data_state, DataState::Off);
    }

    #[test]
    fn toggle_transition_is_noop_when_disabled() {
        let mut toggle = Toggle::new().with_disabled(true);
        toggle.toggle();
        assert!(!toggle.is_pressed());
        assert_eq!(toggle.attributes().aria_pressed, "false");
    }

    #[test]
    fn project_toggle_as_child_attaches_attributes() {
        let toggle = Toggle::new().with_pressed(true);
        let slottable = Slottable::new("Content text");
        let (target, attrs, content) =
            project_attrs_as_child(&toggle.attributes(), 42_u32, slottable);

        assert_eq!(target, 42);
        assert_eq!(content, "Content text");
        assert_eq!(attrs.aria_pressed, "true");
        assert_eq!(attrs.data_state, DataState::On);
    }
}
