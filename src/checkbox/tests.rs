use alloc::string::ToString;

use crate::foundation::state::DataState;

use super::{
    attrs::{CheckboxGroupAttributes, CheckboxIndicatorAttributes, CheckboxRootAttributes},
    state::{CheckboxGroupState, CheckboxState},
    types::CheckedState,
};

#[test]
fn test_checked_state_transitions() {
    assert_eq!(CheckedState::Unchecked.toggle(), CheckedState::Checked);
    assert_eq!(CheckedState::Checked.toggle(), CheckedState::Unchecked);
    assert_eq!(CheckedState::Indeterminate.toggle(), CheckedState::Checked);

    assert_eq!(CheckedState::from(true), CheckedState::Checked);
    assert_eq!(CheckedState::from(false), CheckedState::Unchecked);
}

#[test]
fn test_checkbox_state_toggle_and_guard() {
    let mut state = CheckboxState::new();
    assert_eq!(state.checked(), CheckedState::Unchecked);

    assert!(state.toggle());
    assert_eq!(state.checked(), CheckedState::Checked);

    assert!(state.toggle());
    assert_eq!(state.checked(), CheckedState::Unchecked);

    // Disabled guard
    let mut disabled_state = CheckboxState::new().with_disabled(true);
    assert!(!disabled_state.toggle());
    assert_eq!(disabled_state.checked(), CheckedState::Unchecked);
    assert!(!disabled_state.set_checked(CheckedState::Checked));

    // Read-only guard
    let mut readonly_state = CheckboxState::new().with_read_only(true);
    assert!(!readonly_state.toggle());
    assert_eq!(readonly_state.checked(), CheckedState::Unchecked);
    assert!(!readonly_state.set_checked(CheckedState::Checked));
}

#[test]
fn test_checkbox_group_state_manipulation() {
    let mut group = CheckboxGroupState::new();
    assert!(!group.contains("apple"));

    assert!(group.add_value("apple"));
    assert!(group.contains("apple"));
    assert!(!group.add_value("apple")); // duplicate no-op

    assert!(group.toggle_value("banana"));
    assert!(group.contains("banana"));

    assert!(group.toggle_value("apple"));
    assert!(!group.contains("apple"));

    assert_eq!(group.values(), &["banana".to_string()]);

    // Disabled group
    let mut disabled_group = group.clone().with_disabled(true);
    assert!(!disabled_group.add_value("cherry"));
    assert!(!disabled_group.remove_value("banana"));
    assert!(!disabled_group.toggle_value("banana"));
}

#[test]
fn test_checkbox_root_attributes_truth_table() {
    // Default unchecked enabled
    let attrs = CheckboxRootAttributes::new(
        Some("cb-1".to_string()),
        "button",
        CheckedState::Unchecked,
        false,
        false,
        false,
    );
    assert_eq!(attrs.role, "checkbox");
    assert_eq!(attrs.aria_checked, "false");
    assert_eq!(attrs.aria_required, None);
    assert_eq!(attrs.aria_readonly, None);
    assert_eq!(attrs.aria_invalid, None);
    assert_eq!(attrs.aria_describedby, None);
    assert_eq!(attrs.data_state, DataState::Unchecked);
    assert_eq!(attrs.data_disabled, None);
    assert_eq!(attrs.data_required, None);
    assert_eq!(attrs.data_readonly, None);
    assert_eq!(attrs.data_invalid, None);
    assert_eq!(attrs.data_checkbox_root, "");
    assert!(!attrs.disabled);

    // Invalid + blank aria-describedby filtering
    let invalid_attrs = attrs
        .with_invalid(true)
        .with_aria_describedby(Some("   ".to_string()));
    assert_eq!(invalid_attrs.aria_invalid, Some("true"));
    assert_eq!(invalid_attrs.data_invalid, Some(""));
    assert_eq!(invalid_attrs.aria_describedby, None);

    let described_attrs = invalid_attrs.with_aria_describedby(Some("desc-1 err-1".to_string()));
    assert_eq!(
        described_attrs.aria_describedby.as_deref(),
        Some("desc-1 err-1")
    );

    // Checked enabled
    let checked_attrs = CheckboxRootAttributes::new(
        Some("cb-2".to_string()),
        "button",
        CheckedState::Checked,
        false,
        true,
        false,
    );
    assert_eq!(checked_attrs.aria_checked, "true");
    assert_eq!(checked_attrs.aria_required, Some("true"));
    assert_eq!(checked_attrs.data_required, Some(""));
    assert_eq!(checked_attrs.data_state, DataState::Checked);

    // Indeterminate
    let ind_attrs = CheckboxRootAttributes::new(
        Some("cb-3".to_string()),
        "button",
        CheckedState::Indeterminate,
        false,
        false,
        false,
    );
    assert_eq!(ind_attrs.aria_checked, "mixed");
    assert_eq!(ind_attrs.data_state, DataState::Indeterminate);

    // Disabled
    let dis_attrs = CheckboxRootAttributes::new(
        Some("cb-4".to_string()),
        "button",
        CheckedState::Checked,
        true,
        true,
        true,
    );
    assert!(dis_attrs.disabled);
    assert_eq!(dis_attrs.data_disabled, Some(""));
    assert_eq!(dis_attrs.aria_readonly, None); // omitted when disabled
    assert_eq!(dis_attrs.data_readonly, None);

    // Read-only
    let ro_attrs = CheckboxRootAttributes::new(
        Some("cb-5".to_string()),
        "button",
        CheckedState::Checked,
        false,
        false,
        true,
    );
    assert!(!ro_attrs.disabled);
    assert_eq!(ro_attrs.aria_readonly, Some("true"));
    assert_eq!(ro_attrs.data_readonly, Some(""));
    assert_eq!(ro_attrs.data_disabled, None);
}

#[test]
fn test_checkbox_indicator_attributes_pointer_events_style() {
    let ind1 = CheckboxIndicatorAttributes::new(
        Some("ind-1".to_string()),
        CheckedState::Checked,
        false,
        false,
        None,
    );
    assert_eq!(ind1.style, "pointer-events: none;");
    assert_eq!(ind1.data_checkbox_indicator, "");
    assert_eq!(ind1.data_invalid, None);
    assert_eq!(ind1.with_invalid(true).data_invalid, Some(""));

    let ind2 = CheckboxIndicatorAttributes::new(
        Some("ind-2".to_string()),
        CheckedState::Indeterminate,
        false,
        false,
        Some("color: red;"),
    );
    assert_eq!(ind2.style, "pointer-events: none; color: red;");
}

#[test]
fn test_checkbox_group_conditional_aria_labelledby() {
    let group_without_label =
        CheckboxGroupAttributes::new(Some("grp-1".to_string()), None, false, false, false);
    assert_eq!(group_without_label.aria_labelledby, None);

    let group_with_label = CheckboxGroupAttributes::new(
        Some("grp-2".to_string()),
        Some("grp-2-label".to_string()),
        false,
        false,
        false,
    )
    .with_invalid(true)
    .with_aria_describedby(Some("  ".to_string()));
    assert_eq!(
        group_with_label.aria_labelledby.as_deref(),
        Some("grp-2-label")
    );
    assert_eq!(group_with_label.aria_invalid, Some("true"));
    assert_eq!(group_with_label.data_invalid, Some(""));
    assert_eq!(group_with_label.aria_describedby, None);
}
