use alloc::{string::String, vec};

use crate::foundation::shared::ScopeHandle;

use super::*;

fn sample_definitions() -> alloc::vec::Vec<QuestionnaireItemDefinition> {
    vec![
        QuestionnaireItemDefinition::new("role")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("eng"),
                QuestionnaireChoiceDefinition::new("blocked").with_disabled(true),
                QuestionnaireChoiceDefinition::new("design"),
            ]),
        QuestionnaireItemDefinition::new("stack")
            .with_multiple(true)
            .with_required(false)
            .with_has_input(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("rust"),
                QuestionnaireChoiceDefinition::new("ts"),
            ]),
        QuestionnaireItemDefinition::new("disabled-step").with_disabled(true),
        QuestionnaireItemDefinition::new("notes")
            .with_required(true)
            .with_has_input(true),
    ]
}

#[test]
fn collection_initial_item_and_shortcut_assignment() {
    let items = sample_definitions();
    let collection = QuestionnaireCollection::new(items);

    assert_eq!(collection.len(), 4);
    assert_eq!(collection.enabled_len(), 3);
    assert_eq!(
        initial_item_name(&collection, None).as_deref(),
        Some("role")
    );
    assert_eq!(
        initial_item_name(&collection, Some("disabled-step")).as_deref(),
        Some("role")
    );
    assert_eq!(
        initial_item_name(&collection, Some("stack")).as_deref(),
        Some("stack")
    );

    let role = collection.item_by_name("role").unwrap();
    let letters = shortcut_by_choice_value(role, Some(QuestionnaireShortcutMode::Letters));
    assert_eq!(letters.get("eng").map(String::as_str), Some("A"));
    assert_eq!(letters.get("blocked"), None);
    assert_eq!(letters.get("design").map(String::as_str), Some("B"));

    let numbers = shortcut_by_choice_value(role, Some(QuestionnaireShortcutMode::Numbers));
    assert_eq!(numbers.get("eng").map(String::as_str), Some("1"));
    assert_eq!(numbers.get("design").map(String::as_str), Some("2"));

    assert_eq!(
        shortcut_from_char('b', QuestionnaireShortcutMode::Letters).as_deref(),
        Some("B")
    );
    assert_eq!(
        shortcut_from_char('0', QuestionnaireShortcutMode::Numbers),
        None
    );
    assert_eq!(answer_key_shortcuts(Some("A"), true).as_deref(), Some("A Enter"));
    assert_eq!(answer_key_shortcuts(None, true).as_deref(), Some("Enter"));
    assert_eq!(answer_key_shortcuts(None, false), None);
}

#[test]
fn state_navigation_validation_skip_and_submit() {
    let mut state = QuestionnaireState::new(sample_definitions())
        .with_shortcuts(Some(QuestionnaireShortcutMode::Letters));

    assert_eq!(state.active_item_name(), Some("role"));
    assert_eq!(
        state.root_state(),
        QuestionnaireRootState {
            current: 1,
            first: true,
            last: false,
            total: 3,
        }
    );

    // Cannot advance past unanswered required item
    assert_eq!(
        state.go_next(),
        QuestionnaireKeyOutcome::FocusInvalid {
            item_name: String::from("role")
        }
    );
    assert!(state.item_state("role").unwrap().invalid);

    // Required item cannot be skipped
    assert_eq!(state.skip_current(), QuestionnaireKeyOutcome::Ignored);

    // Select via shortcut 'b' -> selects "design"
    let shortcut_outcome = state.resolve_key_intent(
        QuestionnaireKeyIntent::Shortcut('b'),
        None,
        false,
        false,
        None,
    );
    assert_eq!(
        shortcut_outcome,
        QuestionnaireKeyOutcome::ActivatedChoice {
            item_name: String::from("role"),
            choice_value: String::from("design"),
        }
    );
    assert_eq!(
        state.item_state("role").unwrap().status,
        QuestionnaireItemStatus::Answered
    );

    // Confirm with Enter on filled choice advances to "stack"
    assert_eq!(
        state.resolve_key_intent(
            QuestionnaireKeyIntent::Enter,
            Some(&QuestionnaireAnswerTarget::Choice(String::from("design"))),
            false,
            true,
            None,
        ),
        QuestionnaireKeyOutcome::Navigated {
            item_name: String::from("stack")
        }
    );
    assert_eq!(state.active_item_name(), Some("stack"));

    // Optional item "stack" can be skipped -> advances to "notes"
    assert_eq!(
        state.skip_current(),
        QuestionnaireKeyOutcome::Navigated {
            item_name: String::from("notes")
        }
    );
    assert_eq!(
        state.item_state("stack").unwrap().status,
        QuestionnaireItemStatus::Skipped
    );

    // Submit while "notes" is unanswered -> Invalid jumps to "notes"
    assert_eq!(
        state.validate_all_and_submit(),
        QuestionnaireSubmitOutcome::Invalid {
            first_invalid_item: String::from("notes")
        }
    );

    // Fill free-text input on "notes" -> submit succeeds
    assert!(state.set_input_value("notes", "Looks good"));
    assert_eq!(
        state.validate_all_and_submit(),
        QuestionnaireSubmitOutcome::Valid
    );

    // Reset restores defaults and initial step
    state.reset();
    assert_eq!(state.active_item_name(), Some("role"));
    assert_eq!(
        state.item_state("role").unwrap().status,
        QuestionnaireItemStatus::Unanswered
    );
    assert_eq!(
        state.item_state("stack").unwrap().status,
        QuestionnaireItemStatus::Unanswered
    );
    assert_eq!(state.input_value("notes"), Some(""));
}

#[test]
fn state_keyboard_arrows_and_validate_all_jumps_to_first_invalid() {
    let mut state = QuestionnaireState::new(sample_definitions())
        .with_default_item(Some(String::from("notes")));

    assert_eq!(state.active_item_name(), Some("notes"));
    // Jumping from last step when first step "role" is invalid -> jumps back to "role"
    assert!(state.set_input_value("notes", "Filled"));
    assert_eq!(
        state.validate_all_and_submit(),
        QuestionnaireSubmitOutcome::Invalid {
            first_invalid_item: String::from("role")
        }
    );
    assert_eq!(state.active_item_name(), Some("role"));

    // ArrowDown from item container focuses first enabled choice ("eng") and selects radio
    let outcome = state.resolve_key_intent(
        QuestionnaireKeyIntent::ArrowDown,
        None,
        false,
        false,
        None,
    );
    assert_eq!(
        outcome,
        QuestionnaireKeyOutcome::MoveAnswerFocus {
            item_name: String::from("role"),
            target: QuestionnaireAnswerTarget::Choice(String::from("eng")),
            select_radio: true,
        }
    );
    assert!(state.choice_state("role", "eng").unwrap().checked);

    // ArrowRight on non-radio target when answered advances to "stack"
    assert_eq!(
        state.resolve_key_intent(
            QuestionnaireKeyIntent::ArrowRight,
            None,
            false,
            false,
            None,
        ),
        QuestionnaireKeyOutcome::Navigated {
            item_name: String::from("stack")
        }
    );

    // ArrowLeft returns to "role"
    assert_eq!(
        state.resolve_key_intent(
            QuestionnaireKeyIntent::ArrowLeft,
            None,
            false,
            false,
            None,
        ),
        QuestionnaireKeyOutcome::Navigated {
            item_name: String::from("role")
        }
    );
}

#[test]
fn relationships_and_all_16_attrs_projections() {
    let rels = QuestionnaireRelationships::new(ScopeHandle::root("q1"));
    let mut state = QuestionnaireState::new(sample_definitions())
        .with_shortcuts(Some(QuestionnaireShortcutMode::Letters));
    state.set_item_has_description("role", true);
    state.set_item_has_error("role", true);
    state.validate_item("role"); // triggers invalid

    let root = state.root_attrs(&rels);
    assert_eq!(root.data_shortcuts(), Some("letters"));
    assert!(root.no_validate());
    assert_eq!(root.data_first(), Some(""));
    assert_eq!(root.data_last(), None);

    let progress = state.progress_attrs(&rels);
    assert_eq!(progress.role(), "progressbar");
    assert_eq!(progress.aria_valuenow, Some(1));
    assert_eq!(progress.aria_valuemax, Some(3));
    assert_eq!(progress.default_label(), Some("Question 1 of 3"));

    let item = state.item_attrs(&rels, "role").unwrap();
    assert_eq!(item.data_active, Some(""));
    assert_eq!(item.aria_invalid(), Some("true"));
    assert!(item.aria_describedby().unwrap().contains("description-role"));
    assert!(item.aria_describedby().unwrap().contains("error-role"));

    let title = state.title_attrs(&rels, "role");
    assert!(title.id().contains("title-role"));
    let desc = state.description_attrs(&rels, "role");
    assert!(desc.id().contains("description-role"));
    let choices = state.choices_attrs();
    assert_eq!(choices.data_shortcuts(), Some("letters"));

    let choice = state.choice_attrs(&rels, "role", "eng").unwrap();
    assert_eq!(choice.data_unchecked, Some(""));
    assert_eq!(choice.data_shortcut.as_deref(), Some("A"));
    assert_eq!(choice.data_type, "radio");

    let choice_input = state.choice_input_attrs(&rels, "role", "eng").unwrap();
    assert_eq!(choice_input.input_type, "radio");
    assert!(choice_input.required);
    assert_eq!(choice_input.aria_keyshortcuts.as_deref(), Some("A"));

    let choice_label = state.choice_label_attrs("role", "eng").unwrap();
    assert_eq!(choice_label.data_disabled, None);

    let choice_shortcut = state.choice_shortcut_attrs("role", "eng").unwrap();
    assert!(choice_shortcut.aria_hidden);
    assert!(!choice_shortcut.hidden);
    assert_eq!(choice_shortcut.shortcut(), Some("A"));

    let input = state
        .input_attrs(&rels, "notes", QuestionnaireInputType::Email)
        .unwrap();
    assert_eq!(input.input_type, "email");
    assert_eq!(input.data_empty, Some(""));
    assert_eq!(input.form, Some(""));

    let err = state.error_attrs(&rels, "role").unwrap();
    assert_eq!(err.role, Some("alert"));
    assert!(!err.hidden);
    assert_eq!(err.default_message, "Choose an answer to continue.");

    let prev = state.previous_attrs(false);
    assert!(prev.0.hidden);
    assert_eq!(prev.0.tabindex, Some(-1));

    let skip = state.skip_attrs(false);
    assert!(skip.0.hidden); // role is required

    let next = state.next_attrs(false);
    assert!(!next.0.hidden);
    assert_eq!(next.0.aria_keyshortcuts, Some("Enter"));

    let submit = state.submit_attrs(false);
    assert!(submit.0.hidden);
    assert_eq!(submit.0.button_type, "submit");
}
