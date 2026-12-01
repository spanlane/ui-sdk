use alloc::{string::String, vec::Vec};

pub const QUESTIONNAIRE_PARTS: [QuestionnairePart; 16] = [
    QuestionnairePart::Root,
    QuestionnairePart::Progress,
    QuestionnairePart::Item,
    QuestionnairePart::Title,
    QuestionnairePart::Description,
    QuestionnairePart::Choices,
    QuestionnairePart::Choice,
    QuestionnairePart::ChoiceInput,
    QuestionnairePart::ChoiceLabel,
    QuestionnairePart::ChoiceShortcut,
    QuestionnairePart::Input,
    QuestionnairePart::Error,
    QuestionnairePart::Previous,
    QuestionnairePart::Skip,
    QuestionnairePart::Next,
    QuestionnairePart::Submit,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnairePart {
    Root,
    Progress,
    Item,
    Title,
    Description,
    Choices,
    Choice,
    ChoiceInput,
    ChoiceLabel,
    ChoiceShortcut,
    Input,
    Error,
    Previous,
    Skip,
    Next,
    Submit,
}

impl QuestionnairePart {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Progress => "progress",
            Self::Item => "item",
            Self::Title => "title",
            Self::Description => "description",
            Self::Choices => "choices",
            Self::Choice => "choice",
            Self::ChoiceInput => "choice-input",
            Self::ChoiceLabel => "choice-label",
            Self::ChoiceShortcut => "choice-shortcut",
            Self::Input => "input",
            Self::Error => "error",
            Self::Previous => "previous",
            Self::Skip => "skip",
            Self::Next => "next",
            Self::Submit => "submit",
        }
    }
}

/// Completion status of a single questionnaire item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireItemStatus {
    #[default]
    Unanswered,
    Answered,
    Skipped,
}

impl QuestionnaireItemStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unanswered => "unanswered",
            Self::Answered => "answered",
            Self::Skipped => "skipped",
        }
    }
}

/// Keyboard shortcut assignment mode for enabled choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireShortcutMode {
    Letters,
    Numbers,
}

impl QuestionnaireShortcutMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Letters => "letters",
            Self::Numbers => "numbers",
        }
    }
}

/// Choice option definition inside a questionnaire item.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuestionnaireChoiceDefinition {
    pub value: String,
    pub disabled: bool,
}

impl QuestionnaireChoiceDefinition {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            disabled: false,
        }
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Declarative definition of a questionnaire step/item.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuestionnaireItemDefinition {
    pub name: String,
    pub choices: Vec<QuestionnaireChoiceDefinition>,
    pub disabled: bool,
    pub required: bool,
    pub multiple: bool,
    pub has_input: bool,
}

impl QuestionnaireItemDefinition {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            choices: Vec::new(),
            disabled: false,
            required: false,
            multiple: false,
            has_input: false,
        }
    }

    pub fn with_choices(mut self, choices: Vec<QuestionnaireChoiceDefinition>) -> Self {
        self.choices = choices;
        self
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub const fn with_multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub const fn with_has_input(mut self, has_input: bool) -> Self {
        self.has_input = has_input;
        self
    }
}

/// Supported HTML `<input>` types for free-text questionnaire answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireInputType {
    Date,
    DatetimeLocal,
    Email,
    Month,
    Number,
    Password,
    Search,
    Tel,
    #[default]
    Text,
    Time,
    Url,
    Week,
}

impl QuestionnaireInputType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::DatetimeLocal => "datetime-local",
            Self::Email => "email",
            Self::Month => "month",
            Self::Number => "number",
            Self::Password => "password",
            Self::Search => "search",
            Self::Tel => "tel",
            Self::Text => "text",
            Self::Time => "time",
            Self::Url => "url",
            Self::Week => "week",
        }
    }

    /// Returns `true` for text-like input types that allow ArrowUp/ArrowDown
    /// answer navigation when empty.
    pub const fn is_empty_navigable(&self) -> bool {
        matches!(
            self,
            Self::Email | Self::Password | Self::Search | Self::Tel | Self::Text | Self::Url
        )
    }
}

/// Native input control type for a choice option.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ChoiceControlType {
    #[default]
    Radio,
    Checkbox,
}

impl ChoiceControlType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Radio => "radio",
            Self::Checkbox => "checkbox",
        }
    }
}

/// Root progress state shared by the form root and progress indicator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuestionnaireRootState {
    /// 1-based index of the active enabled item, or `0` when no item is active.
    pub current: usize,
    pub first: bool,
    pub last: bool,
    pub total: usize,
}

/// Resolved state of a single questionnaire item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuestionnaireItemState {
    pub active: bool,
    pub disabled: bool,
    pub invalid: bool,
    pub multiple: bool,
    pub required: bool,
    pub status: QuestionnaireItemStatus,
}

/// Resolved state of a single choice inside an item.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuestionnaireChoiceState {
    pub checked: bool,
    pub disabled: bool,
    pub invalid: bool,
    pub shortcut: Option<String>,
    pub control_type: ChoiceControlType,
}

/// Resolved state of a free-text input inside an item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuestionnaireInputState {
    pub disabled: bool,
    pub filled: bool,
    pub invalid: bool,
}

/// Resolved state of a navigation button (`Previous`, `Skip`, `Next`, `Submit`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuestionnaireNavigationState {
    pub disabled: bool,
    pub shortcut: Option<&'static str>,
    pub status: Option<QuestionnaireItemStatus>,
    pub visible: bool,
}

/// Host-neutral keyboard intents handled by `QuestionnaireState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireKeyIntent {
    Shortcut(char),
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Enter,
    /// `Meta+Enter` or `Control+Enter` confirmation shortcut.
    ConfirmShortcut,
}

/// Identifies an interactive answer control inside an item.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireAnswerTarget {
    Choice(String),
    Input,
}

/// Focus target requested after navigation, validation, or shortcut activation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireFocusTarget {
    Item(String),
    Invalid(String),
    Choice {
        item_name: String,
        choice_value: String,
    },
    Input {
        item_name: String,
    },
}

/// Outcome of resolving a navigation action or keyboard intent.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireKeyOutcome {
    Ignored,
    Consumed,
    ActivatedChoice {
        item_name: String,
        choice_value: String,
    },
    MoveAnswerFocus {
        item_name: String,
        target: QuestionnaireAnswerTarget,
        select_radio: bool,
    },
    Navigated {
        item_name: String,
    },
    SubmitRequested,
    FocusInvalid {
        item_name: String,
    },
}

/// Outcome of validating all enabled items prior to form submission.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuestionnaireSubmitOutcome {
    Valid,
    Invalid { first_invalid_item: String },
}
