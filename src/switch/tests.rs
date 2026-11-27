use alloc::string::ToString;

use crate::foundation::state::DataState;

use super::{
    attrs::{SwitchRootAttributes, SwitchThumbAttributes},
    state::SwitchState,
};

#[test]
fn test_switch_state_toggle_and_guards() {
    let mut state = SwitchState::new();
    assert!(!state.is_checked());

    assert!(state.toggle());
    assert!(state.is_checked());

    assert!(state.toggle());
    assert!(!state.is_checked());

    // Disabled
    let mut disabled_state = SwitchState::new().with_disabled(true);
    assert!(!disabled_state.toggle());
    assert!(!disabled_state.is_checked());
    assert!(!disabled_state.set_checked(true));

    // Read-only
    let mut readonly_state = SwitchState::new().with_read_only(true);
    assert!(!readonly_state.toggle());
    assert!(!readonly_state.is_checked());
    assert!(!readonly_state.set_checked(true));
}

#[test]
fn test_switch_root_and_thumb_attributes_truth_table() {
    let root_attrs = SwitchRootAttributes::new(
        Some("sw-1".to_string()),
        "button",
        false,
        false,
        false,
        false,
    );
    assert_eq!(root_attrs.role, "switch");
    assert_eq!(root_attrs.aria_checked, "false");
    assert_eq!(root_attrs.data_state, DataState::Unchecked);
    assert_eq!(root_attrs.data_state_str(), "unchecked");
    assert_eq!(root_attrs.aria_required, None);
    assert_eq!(root_attrs.aria_readonly, None);
    assert_eq!(root_attrs.aria_invalid, None);
    assert_eq!(root_attrs.aria_describedby, None);
    assert_eq!(root_attrs.data_disabled, None);
    assert_eq!(root_attrs.data_required, None);
    assert_eq!(root_attrs.data_readonly, None);
    assert_eq!(root_attrs.data_invalid, None);
    assert_eq!(root_attrs.data_switch_root, "");
    assert!(!root_attrs.disabled);

    let invalid_root = root_attrs
        .with_invalid(true)
        .with_aria_describedby(Some("   ".to_string()));
    assert_eq!(invalid_root.aria_invalid, Some("true"));
    assert_eq!(invalid_root.data_invalid, Some(""));
    assert_eq!(invalid_root.aria_describedby, None);

    let described_root = invalid_root.with_aria_describedby(Some("desc-1 err-1".to_string()));
    assert_eq!(
        described_root.aria_describedby.as_deref(),
        Some("desc-1 err-1")
    );

    let thumb_attrs = SwitchThumbAttributes::new(
        Some("thumb-1".to_string()),
        false,
        false,
        false,
        false,
    );
    assert_eq!(thumb_attrs.data_state, DataState::Unchecked);
    assert_eq!(thumb_attrs.data_disabled, None);
    assert_eq!(thumb_attrs.data_required, None);
    assert_eq!(thumb_attrs.data_readonly, None);
    assert_eq!(thumb_attrs.data_invalid, None);
    assert_eq!(thumb_attrs.data_switch_thumb, "");
    assert_eq!(thumb_attrs.with_invalid(true).data_invalid, Some(""));

    // Checked, required, read-only
    let checked_root = SwitchRootAttributes::new(
        Some("sw-2".to_string()),
        "button",
        true,
        false,
        true,
        true,
    );
    assert_eq!(checked_root.aria_checked, "true");
    assert_eq!(checked_root.aria_required, Some("true"));
    assert_eq!(checked_root.aria_readonly, Some("true"));
    assert_eq!(checked_root.data_state, DataState::Checked);
    assert_eq!(checked_root.data_required, Some(""));
    assert_eq!(checked_root.data_readonly, Some(""));
    assert_eq!(checked_root.data_disabled, None);

    let checked_thumb = SwitchThumbAttributes::new(
        Some("thumb-2".to_string()),
        true,
        false,
        true,
        true,
    );
    assert_eq!(checked_thumb.data_state, DataState::Checked);
    assert_eq!(checked_thumb.data_required, Some(""));
    assert_eq!(checked_thumb.data_readonly, Some(""));
    assert_eq!(checked_thumb.data_disabled, None);
}
