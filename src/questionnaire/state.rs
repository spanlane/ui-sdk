use alloc::{
    collections::BTreeMap,
    string::String,
    vec::Vec,
};

use super::{
    attrs::{
        QuestionnaireChoiceAttrs, QuestionnaireChoiceInputAttrs, QuestionnaireChoiceLabelAttrs,
        QuestionnaireChoiceShortcutAttrs, QuestionnaireChoicesAttrs, QuestionnaireDescriptionAttrs,
        QuestionnaireErrorAttrs, QuestionnaireInputAttrs, QuestionnaireItemAttrs,
        QuestionnaireNextAttrs, QuestionnairePreviousAttrs, QuestionnaireProgressAttrs,
        QuestionnaireRootAttrs, QuestionnaireSkipAttrs, QuestionnaireSubmitAttrs,
        QuestionnaireTitleAttrs,
    },
    collection::{
        QuestionnaireCollection, answer_key_shortcuts, initial_item_name, shortcut_by_choice_value,
        shortcut_from_char,
    },
    relationships::QuestionnaireRelationships,
    types::{
        ChoiceControlType, QuestionnaireAnswerTarget, QuestionnaireChoiceState,
        QuestionnaireFocusTarget, QuestionnaireInputState, QuestionnaireInputType,
        QuestionnaireItemDefinition, QuestionnaireItemState, QuestionnaireItemStatus,
        QuestionnaireKeyIntent, QuestionnaireKeyOutcome, QuestionnaireNavigationState,
        QuestionnaireRootState, QuestionnaireShortcutMode, QuestionnaireSubmitOutcome,
    },
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ItemRuntimeState {
    selected_choices: Vec<String>,
    default_choices: Vec<String>,
    input_value: String,
    default_input_value: String,
    input_selected: bool,
    skipped: bool,
    validation_attempted: bool,
    externally_invalid: bool,
    has_description: bool,
    has_error: bool,
}

impl ItemRuntimeState {
    fn input_filled(&self) -> bool {
        !self.input_value.trim().is_empty()
    }

    fn is_answered(&self, def: &QuestionnaireItemDefinition) -> bool {
        let has_enabled_choice = self.selected_choices.iter().any(|selected| {
            def.choices
                .iter()
                .any(|c| !c.disabled && c.value == *selected)
        });
        let has_filled_input = def.has_input && self.input_selected && self.input_filled();
        has_enabled_choice || has_filled_input
    }

    fn status(&self, def: &QuestionnaireItemDefinition) -> QuestionnaireItemStatus {
        if self.skipped {
            QuestionnaireItemStatus::Skipped
        } else if self.is_answered(def) {
            QuestionnaireItemStatus::Answered
        } else {
            QuestionnaireItemStatus::Unanswered
        }
    }

    fn is_valid(&self, def: &QuestionnaireItemDefinition) -> bool {
        let status = self.status(def);
        let intentionally_skipped = status == QuestionnaireItemStatus::Skipped && !def.required;
        def.disabled
            || intentionally_skipped
            || (!self.externally_invalid && status == QuestionnaireItemStatus::Answered)
    }

    fn is_invalid(&self, def: &QuestionnaireItemDefinition) -> bool {
        let status = self.status(def);
        let intentionally_skipped = status == QuestionnaireItemStatus::Skipped && !def.required;
        !def.disabled
            && !intentionally_skipped
            && (self.externally_invalid || (self.validation_attempted && !self.is_valid(def)))
    }
}

/// Pure headless state machine for a multi-step questionnaire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireState {
    collection: QuestionnaireCollection,
    shortcuts: Option<QuestionnaireShortcutMode>,
    default_item: Option<String>,
    controlled_item: Option<String>,
    uncontrolled_item: Option<String>,
    no_validate: bool,
    item_states: BTreeMap<String, ItemRuntimeState>,
    pending_focus: Option<QuestionnaireFocusTarget>,
}

impl QuestionnaireState {
    pub fn new(items: Vec<QuestionnaireItemDefinition>) -> Self {
        let collection = QuestionnaireCollection::new(items);
        let initial = initial_item_name(&collection, None);
        let mut item_states = BTreeMap::new();
        for item in collection.items() {
            item_states.insert(item.name.clone(), ItemRuntimeState::default());
        }

        Self {
            collection,
            shortcuts: None,
            default_item: None,
            controlled_item: None,
            uncontrolled_item: initial,
            no_validate: true,
            item_states,
            pending_focus: None,
        }
    }

    pub const fn with_shortcuts(mut self, shortcuts: Option<QuestionnaireShortcutMode>) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    pub fn with_default_item(mut self, default_item: Option<String>) -> Self {
        self.uncontrolled_item = initial_item_name(&self.collection, default_item.as_deref());
        self.default_item = default_item;
        self
    }

    pub fn with_controlled_item(mut self, controlled_item: Option<String>) -> Self {
        self.controlled_item = controlled_item;
        self
    }

    pub const fn with_no_validate(mut self, no_validate: bool) -> Self {
        self.no_validate = no_validate;
        self
    }

    pub fn collection(&self) -> &QuestionnaireCollection {
        &self.collection
    }

    pub const fn shortcuts(&self) -> Option<QuestionnaireShortcutMode> {
        self.shortcuts
    }

    pub const fn no_validate(&self) -> bool {
        self.no_validate
    }

    pub fn pending_focus(&self) -> Option<&QuestionnaireFocusTarget> {
        self.pending_focus.as_ref()
    }

    pub fn take_pending_focus(&mut self) -> Option<QuestionnaireFocusTarget> {
        self.pending_focus.take()
    }

    pub fn active_item_name(&self) -> Option<&str> {
        self.controlled_item
            .as_deref()
            .or(self.uncontrolled_item.as_deref())
    }

    pub fn set_controlled_item(&mut self, item: Option<String>) {
        self.controlled_item = item;
    }

    pub fn root_state(&self) -> QuestionnaireRootState {
        let total = self.collection.enabled_len();
        let current_index = self
            .active_item_name()
            .and_then(|name| self.collection.enabled_index_of(name));

        let current = current_index.map_or(0, |idx| idx + 1);
        let first = total > 0 && current_index == Some(0);
        let last = total > 0 && current_index == Some(total - 1);

        QuestionnaireRootState {
            current,
            first,
            last,
            total,
        }
    }

    pub fn item_state(&self, item_name: &str) -> Option<QuestionnaireItemState> {
        let def = self.collection.item_by_name(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        let active = !def.disabled && self.active_item_name() == Some(item_name);

        Some(QuestionnaireItemState {
            active,
            disabled: def.disabled,
            invalid: runtime.is_invalid(def),
            multiple: def.multiple,
            required: def.required,
            status: runtime.status(def),
        })
    }

    pub fn choice_state(
        &self,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceState> {
        let def = self.collection.item_by_name(item_name)?;
        let choice = def.choices.iter().find(|c| c.value == choice_value)?;
        let runtime = self.item_states.get(item_name)?;
        let status = runtime.status(def);
        let shortcuts = shortcut_by_choice_value(def, self.shortcuts);
        let checked = status != QuestionnaireItemStatus::Skipped
            && runtime
                .selected_choices
                .iter()
                .any(|v| v == choice_value);

        Some(QuestionnaireChoiceState {
            checked,
            disabled: def.disabled || choice.disabled,
            invalid: runtime.is_invalid(def),
            shortcut: shortcuts.get(choice_value).cloned(),
            control_type: if def.multiple {
                ChoiceControlType::Checkbox
            } else {
                ChoiceControlType::Radio
            },
        })
    }

    pub fn input_state(&self, item_name: &str) -> Option<QuestionnaireInputState> {
        let def = self.collection.item_by_name(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        Some(QuestionnaireInputState {
            disabled: def.disabled,
            filled: runtime.input_filled(),
            invalid: runtime.is_invalid(def),
        })
    }

    pub fn input_value(&self, item_name: &str) -> Option<&str> {
        self.item_states
            .get(item_name)
            .map(|r| r.input_value.as_str())
    }

    pub fn selected_choices(&self, item_name: &str) -> Option<&[String]> {
        self.item_states
            .get(item_name)
            .map(|r| r.selected_choices.as_slice())
    }

    /// Configures default selected choices and default free-text input for an
    /// item and applies them as the initial selection.
    pub fn set_item_defaults(
        &mut self,
        item_name: &str,
        default_choices: Vec<String>,
        default_input: impl Into<String>,
    ) {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return;
        };
        let multiple = def.multiple;
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            let default_input = default_input.into();
            let input_filled = !default_input.trim().is_empty();
            runtime.default_choices = if multiple {
                default_choices.clone()
            } else {
                default_choices.into_iter().take(1).collect()
            };
            runtime.default_input_value = default_input.clone();
            runtime.selected_choices = runtime.default_choices.clone();
            runtime.input_value = default_input;
            runtime.input_selected =
                input_filled && (multiple || runtime.selected_choices.is_empty());
        }
    }

    pub fn set_item_externally_invalid(&mut self, item_name: &str, invalid: bool) {
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            runtime.externally_invalid = invalid;
        }
    }

    pub fn set_item_has_description(&mut self, item_name: &str, has_description: bool) {
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            runtime.has_description = has_description;
        }
    }

    pub fn set_item_has_error(&mut self, item_name: &str, has_error: bool) {
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            runtime.has_error = has_error;
        }
    }

    /// Selects or deselects a choice on `item_name`. Returns `true` if accepted.
    pub fn select_choice(&mut self, item_name: &str, choice_value: &str, checked: bool) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        if def.disabled {
            return false;
        }
        let Some(choice) = def.choices.iter().find(|c| c.value == choice_value) else {
            return false;
        };
        if choice.disabled {
            return false;
        }
        let multiple = def.multiple;
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return false;
        };

        runtime.skipped = false;
        if !checked {
            runtime.selected_choices.retain(|v| v != choice_value);
        } else if multiple {
            if !runtime.selected_choices.iter().any(|v| v == choice_value) {
                runtime.selected_choices.push(String::from(choice_value));
            }
        } else {
            runtime.selected_choices.clear();
            runtime.selected_choices.push(String::from(choice_value));
            runtime.input_selected = false;
        }
        true
    }

    /// Toggles a choice (for checkbox items) or selects it (for radio items).
    pub fn toggle_choice(&mut self, item_name: &str, choice_value: &str) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        let multiple = def.multiple;
        let currently_checked = self
            .choice_state(item_name, choice_value)
            .is_some_and(|s| s.checked);
        let next_checked = if multiple { !currently_checked } else { true };
        self.select_choice(item_name, choice_value, next_checked)
    }

    /// Sets the free-text input value for `item_name`.
    pub fn set_input_value(&mut self, item_name: &str, value: impl Into<String>) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        if def.disabled || !def.has_input {
            return false;
        }
        let multiple = def.multiple;
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return false;
        };

        let next_value = value.into();
        let filled = !next_value.trim().is_empty();
        runtime.skipped = false;
        runtime.input_value = next_value;
        runtime.input_selected = filled;
        if filled && !multiple {
            runtime.selected_choices.clear();
        }
        true
    }

    /// Validates a single item, marking `validation_attempted = true`.
    pub fn validate_item(&mut self, item_name: &str) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return false;
        };
        runtime.validation_attempted = true;
        runtime.is_valid(def)
    }

    /// Moves to the previous enabled item if not on the first item.
    pub fn go_previous(&mut self) -> Option<String> {
        let active = self.active_item_name()?;
        let current_idx = self.collection.enabled_index_of(active)?;
        if current_idx == 0 {
            return None;
        }
        let prev_name = self.collection.enabled_item_at(current_idx - 1)?.name.clone();
        self.set_item_internal(&prev_name, QuestionnaireFocusTarget::Item(prev_name.clone()));
        Some(prev_name)
    }

    /// Validates the active item and advances to the next enabled item.
    pub fn go_next(&mut self) -> QuestionnaireKeyOutcome {
        let Some(active) = self.active_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        let Some(current_idx) = self.collection.enabled_index_of(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        if current_idx + 1 >= self.collection.enabled_len() {
            return QuestionnaireKeyOutcome::Ignored;
        }

        if !self.validate_item(&active) {
            self.pending_focus = Some(QuestionnaireFocusTarget::Invalid(active.clone()));
            return QuestionnaireKeyOutcome::FocusInvalid { item_name: active };
        }

        let Some(next_name) = self
            .collection
            .enabled_item_at(current_idx + 1)
            .map(|item| item.name.clone())
        else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        self.set_item_internal(&next_name, QuestionnaireFocusTarget::Item(next_name.clone()));
        QuestionnaireKeyOutcome::Navigated {
            item_name: next_name,
        }
    }

    /// Validates the active item and either advances to the next step or
    /// requests form submission on the last step.
    pub fn confirm_current(&mut self) -> QuestionnaireKeyOutcome {
        let Some(active) = self.active_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        let Some(current_idx) = self.collection.enabled_index_of(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        if !self.validate_item(&active) {
            self.pending_focus = Some(QuestionnaireFocusTarget::Invalid(active.clone()));
            return QuestionnaireKeyOutcome::FocusInvalid { item_name: active };
        }

        if current_idx + 1 >= self.collection.enabled_len() {
            return QuestionnaireKeyOutcome::SubmitRequested;
        }

        let Some(next_name) = self
            .collection
            .enabled_item_at(current_idx + 1)
            .map(|item| item.name.clone())
        else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        self.set_item_internal(&next_name, QuestionnaireFocusTarget::Item(next_name.clone()));
        QuestionnaireKeyOutcome::Navigated {
            item_name: next_name,
        }
    }

    /// Skips the active item if it is optional, clearing its answers and
    /// advancing to the next item (or requesting submission on the last item).
    pub fn skip_current(&mut self) -> QuestionnaireKeyOutcome {
        let Some(active) = self.active_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        let Some(def) = self.collection.item_by_name(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        if def.required || def.disabled {
            return QuestionnaireKeyOutcome::Ignored;
        }
        let Some(current_idx) = self.collection.enabled_index_of(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        if let Some(runtime) = self.item_states.get_mut(&active) {
            runtime.selected_choices.clear();
            runtime.input_selected = false;
            runtime.skipped = true;
        }

        if current_idx + 1 >= self.collection.enabled_len() {
            return QuestionnaireKeyOutcome::SubmitRequested;
        }

        let Some(next_name) = self
            .collection
            .enabled_item_at(current_idx + 1)
            .map(|item| item.name.clone())
        else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        self.set_item_internal(&next_name, QuestionnaireFocusTarget::Item(next_name.clone()));
        QuestionnaireKeyOutcome::Navigated {
            item_name: next_name,
        }
    }

    /// Validates all enabled items in collection order. If any enabled item is
    /// invalid, jumps the active item to the first invalid one and returns
    /// `QuestionnaireSubmitOutcome::Invalid`.
    pub fn validate_all_and_submit(&mut self) -> QuestionnaireSubmitOutcome {
        let enabled_names: Vec<String> = self
            .collection
            .enabled_item_names()
            .into_iter()
            .map(String::from)
            .collect();

        let mut first_invalid: Option<String> = None;

        for name in &enabled_names {
            if !self.validate_item(name) && first_invalid.is_none() {
                first_invalid = Some(name.clone());
            }
        }

        if let Some(invalid_name) = first_invalid {
            self.set_item_internal(
                &invalid_name,
                QuestionnaireFocusTarget::Invalid(invalid_name.clone()),
            );
            QuestionnaireSubmitOutcome::Invalid {
                first_invalid_item: invalid_name,
            }
        } else {
            QuestionnaireSubmitOutcome::Valid
        }
    }

    /// Resets every item's selections, skip flag, and validation state to its
    /// defaults, and returns the active item to `initial_item_name`.
    pub fn reset(&mut self) {
        for def in self.collection.items() {
            if let Some(runtime) = self.item_states.get_mut(&def.name) {
                runtime.validation_attempted = false;
                runtime.skipped = false;
                runtime.selected_choices = if def.multiple {
                    runtime.default_choices.clone()
                } else {
                    runtime.default_choices.iter().take(1).cloned().collect()
                };
                runtime.input_value = runtime.default_input_value.clone();
                let filled = runtime.input_filled();
                runtime.input_selected =
                    filled && (def.multiple || runtime.selected_choices.is_empty());
            }
        }

        if let Some(reset_item) =
            initial_item_name(&self.collection, self.default_item.as_deref())
        {
            self.set_item_internal(
                &reset_item,
                QuestionnaireFocusTarget::Item(reset_item.clone()),
            );
        }
    }

    /// Resolves a host-neutral keyboard intent against the currently active item.
    pub fn resolve_key_intent(
        &mut self,
        intent: QuestionnaireKeyIntent,
        focused_target: Option<&QuestionnaireAnswerTarget>,
        is_text_entry: bool,
        is_radio: bool,
        input_type: Option<QuestionnaireInputType>,
    ) -> QuestionnaireKeyOutcome {
        let Some(active_name) = self.active_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        match intent {
            QuestionnaireKeyIntent::ConfirmShortcut => self.confirm_current(),
            QuestionnaireKeyIntent::ArrowUp | QuestionnaireKeyIntent::ArrowDown => {
                let direction_next = matches!(intent, QuestionnaireKeyIntent::ArrowDown);
                self.move_answer_focus(
                    &active_name,
                    focused_target,
                    direction_next,
                    is_text_entry,
                    is_radio,
                    input_type,
                )
            }
            QuestionnaireKeyIntent::ArrowLeft => {
                if is_text_entry || is_radio {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                match self.go_previous() {
                    Some(item_name) => QuestionnaireKeyOutcome::Navigated { item_name },
                    None => QuestionnaireKeyOutcome::Consumed,
                }
            }
            QuestionnaireKeyIntent::ArrowRight => {
                if is_text_entry || is_radio {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                let status = self.item_state(&active_name).map(|s| s.status);
                if status == Some(QuestionnaireItemStatus::Unanswered) {
                    QuestionnaireKeyOutcome::Consumed
                } else {
                    self.go_next()
                }
            }
            QuestionnaireKeyIntent::Enter => {
                let Some(target) = focused_target else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let is_filled = match target {
                    QuestionnaireAnswerTarget::Choice(value) => self
                        .choice_state(&active_name, value)
                        .is_some_and(|s| s.checked),
                    QuestionnaireAnswerTarget::Input => self
                        .item_states
                        .get(&active_name)
                        .is_some_and(|r| r.input_selected && r.input_filled()),
                };
                if is_filled {
                    self.confirm_current()
                } else {
                    QuestionnaireKeyOutcome::Consumed
                }
            }
            QuestionnaireKeyIntent::Shortcut(ch) => {
                if is_text_entry {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                let Some(mode) = self.shortcuts else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let Some(key) = shortcut_from_char(ch, mode) else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let Some(def) = self.collection.item_by_name(&active_name) else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let shortcuts = shortcut_by_choice_value(def, Some(mode));
                let Some((choice_value, _)) = shortcuts
                    .iter()
                    .find(|(_, assigned)| *assigned == &key)
                else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let choice_value = choice_value.clone();
                if self.toggle_choice(&active_name, &choice_value) {
                    self.pending_focus = Some(QuestionnaireFocusTarget::Choice {
                        item_name: active_name.clone(),
                        choice_value: choice_value.clone(),
                    });
                    QuestionnaireKeyOutcome::ActivatedChoice {
                        item_name: active_name,
                        choice_value,
                    }
                } else {
                    QuestionnaireKeyOutcome::Ignored
                }
            }
        }
    }

    pub fn previous_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let root = self.root_state();
        let visible = root.total > 1 && !root.first;
        QuestionnaireNavigationState {
            disabled,
            shortcut: None,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn skip_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let active_required = self
            .active_item_name()
            .and_then(|name| self.collection.item_by_name(name))
            .map(|def| def.required);
        let visible = active_required == Some(false);
        QuestionnaireNavigationState {
            disabled,
            shortcut: None,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn next_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let root = self.root_state();
        let visible = root.total > 1 && !root.last;
        let shortcut = (visible && !disabled).then_some("Enter");
        QuestionnaireNavigationState {
            disabled,
            shortcut,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn submit_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let root = self.root_state();
        let visible = root.total > 0 && root.last;
        let shortcut = (visible && !disabled).then_some("Enter");
        QuestionnaireNavigationState {
            disabled,
            shortcut,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn root_attrs(&self, rels: &QuestionnaireRelationships) -> QuestionnaireRootAttrs {
        QuestionnaireRootAttrs::new(
            rels.root_id(),
            self.root_state(),
            self.shortcuts,
            self.no_validate,
        )
    }

    pub fn progress_attrs(&self, rels: &QuestionnaireRelationships) -> QuestionnaireProgressAttrs {
        QuestionnaireProgressAttrs::new(rels.progress_id(), self.root_state())
    }

    pub fn item_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> Option<QuestionnaireItemAttrs> {
        let state = self.item_state(item_name)?;
        let def = self.collection.item_by_name(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        let root = self.root_state();

        let mut described_by = Vec::new();
        if runtime.has_description {
            described_by.push(rels.description_id(item_name));
        }
        if state.invalid && runtime.has_error {
            described_by.push(rels.error_id(item_name));
        }
        let aria_describedby = if described_by.is_empty() {
            None
        } else {
            Some(described_by.join(" "))
        };

        let has_answers = def.choices.iter().any(|c| !c.disabled) || def.has_input;
        let mut key_shortcuts = Vec::new();
        if state.active {
            key_shortcuts.push("Meta+Enter Control+Enter");
            if has_answers {
                key_shortcuts.push("ArrowUp ArrowDown");
            }
            if !root.first {
                key_shortcuts.push("ArrowLeft");
            }
            if !root.last && state.status != QuestionnaireItemStatus::Unanswered {
                key_shortcuts.push("ArrowRight");
            }
        }
        let aria_keyshortcuts = if key_shortcuts.is_empty() {
            None
        } else {
            Some(key_shortcuts.join(" "))
        };

        Some(QuestionnaireItemAttrs::new(
            rels.item_id(item_name),
            state,
            aria_describedby,
            aria_keyshortcuts,
        ))
    }

    pub fn title_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> QuestionnaireTitleAttrs {
        QuestionnaireTitleAttrs::new(rels.title_id(item_name))
    }

    pub fn description_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> QuestionnaireDescriptionAttrs {
        QuestionnaireDescriptionAttrs::new(rels.description_id(item_name))
    }

    pub fn choices_attrs(&self) -> QuestionnaireChoicesAttrs {
        QuestionnaireChoicesAttrs::new(self.shortcuts)
    }

    pub fn choice_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceAttrs> {
        let state = self.choice_state(item_name, choice_value)?;
        Some(QuestionnaireChoiceAttrs::new(
            rels.choice_input_id(item_name, choice_value),
            &state,
        ))
    }

    pub fn choice_input_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceInputAttrs> {
        let def = self.collection.item_by_name(item_name)?;
        let item_state = self.item_state(item_name)?;
        let choice_state = self.choice_state(item_name, choice_value)?;
        let key_shortcuts = answer_key_shortcuts(
            choice_state.shortcut.as_deref(),
            !choice_state.disabled && choice_state.checked,
        );

        Some(QuestionnaireChoiceInputAttrs::new(
            rels.choice_input_id(item_name, choice_value),
            item_name,
            choice_value,
            &choice_state,
            item_state.status,
            def.required,
            def.multiple,
            def.has_input,
            key_shortcuts,
        ))
    }

    pub fn choice_label_attrs(
        &self,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceLabelAttrs> {
        let state = self.choice_state(item_name, choice_value)?;
        Some(QuestionnaireChoiceLabelAttrs::new(state.disabled))
    }

    pub fn choice_shortcut_attrs(
        &self,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceShortcutAttrs> {
        let state = self.choice_state(item_name, choice_value)?;
        Some(QuestionnaireChoiceShortcutAttrs::new(state.shortcut))
    }

    pub fn input_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
        input_type: QuestionnaireInputType,
    ) -> Option<QuestionnaireInputAttrs> {
        let state = self.input_state(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        let selected = runtime.input_selected;
        let key_shortcuts =
            answer_key_shortcuts(None, !state.disabled && state.filled && selected);

        Some(QuestionnaireInputAttrs::new(
            rels.text_input_id(item_name),
            item_name,
            input_type,
            state,
            selected,
            key_shortcuts,
        ))
    }

    pub fn error_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> Option<QuestionnaireErrorAttrs> {
        let state = self.item_state(item_name)?;
        Some(QuestionnaireErrorAttrs::new(
            rels.error_id(item_name),
            state.invalid,
            state.required,
        ))
    }

    pub fn previous_attrs(&self, disabled: bool) -> QuestionnairePreviousAttrs {
        QuestionnairePreviousAttrs::new(self.previous_navigation_state(disabled))
    }

    pub fn skip_attrs(&self, disabled: bool) -> QuestionnaireSkipAttrs {
        QuestionnaireSkipAttrs::new(self.skip_navigation_state(disabled))
    }

    pub fn next_attrs(&self, disabled: bool) -> QuestionnaireNextAttrs {
        QuestionnaireNextAttrs::new(self.next_navigation_state(disabled))
    }

    pub fn submit_attrs(&self, disabled: bool) -> QuestionnaireSubmitAttrs {
        QuestionnaireSubmitAttrs::new(self.submit_navigation_state(disabled))
    }

    fn active_item_status(&self) -> Option<QuestionnaireItemStatus> {
        let active = self.active_item_name()?;
        self.item_state(active).map(|s| s.status)
    }

    fn set_item_internal(&mut self, next_item: &str, focus_target: QuestionnaireFocusTarget) {
        self.pending_focus = Some(focus_target);
        if self.controlled_item.is_none() {
            self.uncontrolled_item = Some(String::from(next_item));
        }
    }

    fn enabled_answers(&self, item_name: &str) -> Vec<QuestionnaireAnswerTarget> {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return Vec::new();
        };
        if def.disabled {
            return Vec::new();
        }
        let mut answers: Vec<QuestionnaireAnswerTarget> = def
            .choices
            .iter()
            .filter(|c| !c.disabled)
            .map(|c| QuestionnaireAnswerTarget::Choice(c.value.clone()))
            .collect();
        if def.has_input {
            answers.push(QuestionnaireAnswerTarget::Input);
        }
        answers
    }

    fn move_answer_focus(
        &mut self,
        item_name: &str,
        focused_target: Option<&QuestionnaireAnswerTarget>,
        direction_next: bool,
        is_text_entry: bool,
        is_radio: bool,
        input_type: Option<QuestionnaireInputType>,
    ) -> QuestionnaireKeyOutcome {
        let answers = self.enabled_answers(item_name);
        if answers.is_empty() {
            return QuestionnaireKeyOutcome::Ignored;
        }

        let current_index = focused_target.and_then(|target| answers.iter().position(|a| a == target));

        if is_text_entry {
            let empty_navigable = matches!(focused_target, Some(QuestionnaireAnswerTarget::Input))
                && input_type.unwrap_or_default().is_empty_navigable()
                && self
                    .item_states
                    .get(item_name)
                    .is_some_and(|r| !r.input_filled());
            if !empty_navigable {
                return QuestionnaireKeyOutcome::Ignored;
            }
        }

        let next_target = match current_index {
            None => {
                // Focus first filled answer, or first/last answer depending on direction.
                let first_filled = answers.iter().find(|target| match target {
                    QuestionnaireAnswerTarget::Choice(v) => self
                        .choice_state(item_name, v)
                        .is_some_and(|s| s.checked),
                    QuestionnaireAnswerTarget::Input => self
                        .item_states
                        .get(item_name)
                        .is_some_and(|r| r.input_selected && r.input_filled()),
                });
                match first_filled {
                    Some(target) => target.clone(),
                    None if direction_next => answers[0].clone(),
                    None => answers[answers.len() - 1].clone(),
                }
            }
            Some(idx) => {
                let len = answers.len();
                let next_idx = if direction_next {
                    (idx + 1) % len
                } else {
                    (idx + len - 1) % len
                };
                if next_idx == idx {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                answers[next_idx].clone()
            }
        };

        let def_multiple = self
            .collection
            .item_by_name(item_name)
            .is_some_and(|d| d.multiple);
        let next_is_radio =
            !def_multiple && matches!(next_target, QuestionnaireAnswerTarget::Choice(_));

        if current_index.is_some() && is_radio && next_is_radio {
            return QuestionnaireKeyOutcome::Ignored;
        }

        if next_is_radio {
            if let QuestionnaireAnswerTarget::Choice(ref choice_value) = next_target {
                self.select_choice(item_name, choice_value, true);
            }
        }

        QuestionnaireKeyOutcome::MoveAnswerFocus {
            item_name: String::from(item_name),
            target: next_target,
            select_radio: next_is_radio,
        }
    }
}
