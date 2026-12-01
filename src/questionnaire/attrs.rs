use alloc::{format, string::String};

use crate::foundation::shared::{
    data_disabled_attr, data_invalid_attr, data_presence_attr, data_required_attr,
};

use super::types::{
    ChoiceControlType, QuestionnaireChoiceState, QuestionnaireInputState, QuestionnaireInputType,
    QuestionnaireItemState, QuestionnaireItemStatus, QuestionnaireNavigationState,
    QuestionnaireRootState, QuestionnaireShortcutMode,
};

/// Attributes for `Questionnaire.Root` (`<form>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireRootAttrs {
    pub id: String,
    pub no_validate: bool,
    pub data_shortcuts: Option<&'static str>,
    pub current: usize,
    pub total: usize,
    pub first: bool,
    pub last: bool,
}

impl QuestionnaireRootAttrs {
    pub fn new(
        id: impl Into<String>,
        state: QuestionnaireRootState,
        shortcuts: Option<QuestionnaireShortcutMode>,
        no_validate: bool,
    ) -> Self {
        Self {
            id: id.into(),
            no_validate,
            data_shortcuts: shortcuts.map(QuestionnaireShortcutMode::as_str),
            current: state.current,
            total: state.total,
            first: state.first,
            last: state.last,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn no_validate(&self) -> bool {
        self.no_validate
    }

    pub const fn data_shortcuts(&self) -> Option<&'static str> {
        self.data_shortcuts
    }

    pub const fn data_first(&self) -> Option<&'static str> {
        data_presence_attr(self.first)
    }

    pub const fn data_last(&self) -> Option<&'static str> {
        data_presence_attr(self.last)
    }
}

/// Attributes for `Questionnaire.Progress` (`<div role="progressbar">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireProgressAttrs {
    pub id: String,
    pub role: &'static str,
    pub aria_label: &'static str,
    pub aria_live: &'static str,
    pub aria_valuemin: Option<usize>,
    pub aria_valuemax: Option<usize>,
    pub aria_valuenow: Option<usize>,
    pub aria_valuetext: Option<String>,
}

impl QuestionnaireProgressAttrs {
    pub fn new(id: impl Into<String>, state: QuestionnaireRootState) -> Self {
        let label = if state.total > 0 {
            Some(format!("Question {} of {}", state.current, state.total))
        } else {
            None
        };

        Self {
            id: id.into(),
            role: "progressbar",
            aria_label: "Questionnaire progress",
            aria_live: "polite",
            aria_valuemin: (state.total > 0).then_some(1),
            aria_valuemax: (state.total > 0).then_some(state.total),
            aria_valuenow: (state.total > 0).then_some(state.current),
            aria_valuetext: label,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn aria_label(&self) -> &'static str {
        self.aria_label
    }

    pub const fn aria_live(&self) -> &'static str {
        self.aria_live
    }

    pub fn default_label(&self) -> Option<&str> {
        self.aria_valuetext.as_deref()
    }
}

/// Attributes for `Questionnaire.Item` (`<fieldset>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireItemAttrs {
    pub id: String,
    pub aria_describedby: Option<String>,
    pub aria_invalid: Option<&'static str>,
    pub aria_keyshortcuts: Option<String>,
    pub disabled: bool,
    pub hidden: bool,
    pub inert: bool,
    pub tabindex: i32,
    pub data_active: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_multiple: Option<&'static str>,
    pub data_required: Option<&'static str>,
    pub data_status: &'static str,
}

impl QuestionnaireItemAttrs {
    pub fn new(
        id: impl Into<String>,
        state: QuestionnaireItemState,
        aria_describedby: Option<String>,
        aria_keyshortcuts: Option<String>,
    ) -> Self {
        Self {
            id: id.into(),
            aria_describedby,
            aria_invalid: state.invalid.then_some("true"),
            aria_keyshortcuts,
            disabled: state.disabled,
            hidden: !state.active,
            inert: !state.active,
            tabindex: -1,
            data_active: data_presence_attr(state.active),
            data_disabled: data_disabled_attr(state.disabled),
            data_invalid: data_invalid_attr(state.invalid),
            data_multiple: data_presence_attr(state.multiple),
            data_required: data_required_attr(state.required),
            data_status: state.status.as_str(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn aria_describedby(&self) -> Option<&str> {
        self.aria_describedby.as_deref()
    }

    pub const fn aria_invalid(&self) -> Option<&'static str> {
        self.aria_invalid
    }

    pub fn aria_keyshortcuts(&self) -> Option<&str> {
        self.aria_keyshortcuts.as_deref()
    }
}

/// Attributes for `Questionnaire.Title` (`<legend>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireTitleAttrs {
    pub id: String,
}

impl QuestionnaireTitleAttrs {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Attributes for `Questionnaire.Description` (`<p>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireDescriptionAttrs {
    pub id: String,
}

impl QuestionnaireDescriptionAttrs {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Attributes for `Questionnaire.Choices` (`<div>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireChoicesAttrs {
    pub data_shortcuts: Option<&'static str>,
}

impl QuestionnaireChoicesAttrs {
    pub const fn new(shortcuts: Option<QuestionnaireShortcutMode>) -> Self {
        Self {
            data_shortcuts: match shortcuts {
                Some(mode) => Some(mode.as_str()),
                None => None,
            },
        }
    }

    pub const fn data_shortcuts(&self) -> Option<&'static str> {
        self.data_shortcuts
    }
}

/// Attributes for `Questionnaire.Choice` (`<label>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireChoiceAttrs {
    pub html_for: String,
    pub data_checked: Option<&'static str>,
    pub data_unchecked: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_shortcut: Option<String>,
    pub data_type: &'static str,
}

impl QuestionnaireChoiceAttrs {
    pub fn new(html_for: impl Into<String>, state: &QuestionnaireChoiceState) -> Self {
        Self {
            html_for: html_for.into(),
            data_checked: data_presence_attr(state.checked),
            data_unchecked: data_presence_attr(!state.checked),
            data_disabled: data_disabled_attr(state.disabled),
            data_invalid: data_invalid_attr(state.invalid),
            data_shortcut: state.shortcut.clone(),
            data_type: state.control_type.as_str(),
        }
    }

    pub fn html_for(&self) -> &str {
        &self.html_for
    }
}

/// Attributes for `Questionnaire.ChoiceInput` (`<input type="radio" | "checkbox">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireChoiceInputAttrs {
    pub id: String,
    pub input_type: &'static str,
    pub name: Option<String>,
    pub value: String,
    pub checked: bool,
    pub disabled: bool,
    pub required: bool,
    pub aria_invalid: Option<&'static str>,
    pub aria_keyshortcuts: Option<String>,
    pub data_checked: Option<&'static str>,
    pub data_unchecked: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
}

impl QuestionnaireChoiceInputAttrs {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        item_name: &str,
        value: impl Into<String>,
        state: &QuestionnaireChoiceState,
        item_status: QuestionnaireItemStatus,
        item_required: bool,
        item_multiple: bool,
        has_input_answer: bool,
        aria_keyshortcuts: Option<String>,
    ) -> Self {
        Self {
            id: id.into(),
            input_type: state.control_type.as_str(),
            name: (item_status != QuestionnaireItemStatus::Skipped)
                .then(|| String::from(item_name)),
            value: value.into(),
            checked: state.checked,
            disabled: state.disabled,
            required: item_required && !item_multiple && !has_input_answer,
            aria_invalid: state.invalid.then_some("true"),
            aria_keyshortcuts,
            data_checked: data_presence_attr(state.checked),
            data_unchecked: data_presence_attr(!state.checked),
            data_disabled: data_disabled_attr(state.disabled),
            data_invalid: data_invalid_attr(state.invalid),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn control_type(&self) -> ChoiceControlType {
        match self.input_type.as_bytes() {
            b"checkbox" => ChoiceControlType::Checkbox,
            _ => ChoiceControlType::Radio,
        }
    }
}

/// Attributes for `Questionnaire.ChoiceLabel` (`<span>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireChoiceLabelAttrs {
    pub data_disabled: Option<&'static str>,
}

impl QuestionnaireChoiceLabelAttrs {
    pub const fn new(disabled: bool) -> Self {
        Self {
            data_disabled: data_disabled_attr(disabled),
        }
    }
}

/// Attributes for `Questionnaire.ChoiceShortcut` (`<span aria-hidden="true">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireChoiceShortcutAttrs {
    pub aria_hidden: bool,
    pub hidden: bool,
    pub shortcut: Option<String>,
}

impl QuestionnaireChoiceShortcutAttrs {
    pub fn new(shortcut: Option<String>) -> Self {
        Self {
            aria_hidden: true,
            hidden: shortcut.is_none(),
            shortcut,
        }
    }

    pub fn shortcut(&self) -> Option<&str> {
        self.shortcut.as_deref()
    }
}

/// Attributes for `Questionnaire.Input` (`<input>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireInputAttrs {
    pub id: String,
    pub input_type: &'static str,
    pub name: Option<String>,
    pub form: Option<&'static str>,
    pub disabled: bool,
    pub aria_invalid: Option<&'static str>,
    pub aria_keyshortcuts: Option<String>,
    pub data_filled: Option<&'static str>,
    pub data_empty: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
}

impl QuestionnaireInputAttrs {
    pub fn new(
        id: impl Into<String>,
        item_name: &str,
        input_type: QuestionnaireInputType,
        state: QuestionnaireInputState,
        selected: bool,
        aria_keyshortcuts: Option<String>,
    ) -> Self {
        Self {
            id: id.into(),
            input_type: input_type.as_str(),
            name: selected.then(|| String::from(item_name)),
            form: if selected { None } else { Some("") },
            disabled: state.disabled,
            aria_invalid: state.invalid.then_some("true"),
            aria_keyshortcuts,
            data_filled: data_presence_attr(state.filled),
            data_empty: data_presence_attr(!state.filled),
            data_disabled: data_disabled_attr(state.disabled),
            data_invalid: data_invalid_attr(state.invalid),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Attributes for `Questionnaire.Error` (`<p>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireErrorAttrs {
    pub id: String,
    pub role: Option<&'static str>,
    pub hidden: bool,
    pub data_invalid: Option<&'static str>,
    pub default_message: &'static str,
}

impl QuestionnaireErrorAttrs {
    pub fn new(id: impl Into<String>, invalid: bool, required: bool) -> Self {
        Self {
            id: id.into(),
            role: invalid.then_some("alert"),
            hidden: !invalid,
            data_invalid: data_invalid_attr(invalid),
            default_message: if required {
                "Choose an answer to continue."
            } else {
                "Choose an answer or skip this question."
            },
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Shared attribute builder for navigation buttons (`Previous`, `Skip`, `Next`, `Submit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireNavButtonAttrs {
    pub button_type: &'static str,
    pub disabled: bool,
    pub hidden: bool,
    pub inert: bool,
    pub aria_hidden: Option<&'static str>,
    pub aria_keyshortcuts: Option<&'static str>,
    pub tabindex: Option<i32>,
    pub data_visible: Option<&'static str>,
    pub data_hidden: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_status: Option<&'static str>,
    pub data_shortcut: Option<&'static str>,
}

impl QuestionnaireNavButtonAttrs {
    pub const fn new(button_type: &'static str, state: QuestionnaireNavigationState) -> Self {
        Self {
            button_type,
            disabled: state.disabled,
            hidden: !state.visible,
            inert: !state.visible,
            aria_hidden: if state.visible { None } else { Some("true") },
            aria_keyshortcuts: state.shortcut,
            tabindex: if state.visible { None } else { Some(-1) },
            data_visible: data_presence_attr(state.visible),
            data_hidden: data_presence_attr(!state.visible),
            data_disabled: data_disabled_attr(state.disabled),
            data_status: match state.status {
                Some(s) => Some(s.as_str()),
                None => None,
            },
            data_shortcut: state.shortcut,
        }
    }
}

/// Attributes for `Questionnaire.Previous` (`<button type="button">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnairePreviousAttrs(pub QuestionnaireNavButtonAttrs);

impl QuestionnairePreviousAttrs {
    pub const fn new(state: QuestionnaireNavigationState) -> Self {
        Self(QuestionnaireNavButtonAttrs::new("button", state))
    }
}

/// Attributes for `Questionnaire.Skip` (`<button type="button">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireSkipAttrs(pub QuestionnaireNavButtonAttrs);

impl QuestionnaireSkipAttrs {
    pub const fn new(state: QuestionnaireNavigationState) -> Self {
        Self(QuestionnaireNavButtonAttrs::new("button", state))
    }
}

/// Attributes for `Questionnaire.Next` (`<button type="button">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireNextAttrs(pub QuestionnaireNavButtonAttrs);

impl QuestionnaireNextAttrs {
    pub const fn new(state: QuestionnaireNavigationState) -> Self {
        Self(QuestionnaireNavButtonAttrs::new("button", state))
    }
}

/// Attributes for `Questionnaire.Submit` (`<button type="submit">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireSubmitAttrs(pub QuestionnaireNavButtonAttrs);

impl QuestionnaireSubmitAttrs {
    pub const fn new(state: QuestionnaireNavigationState) -> Self {
        Self(QuestionnaireNavButtonAttrs::new("submit", state))
    }
}
