use alloc::string::{String, ToString};

use crate::foundation::{
    roving_focus::Direction,
    shared::{CollectionRegistry, ScopeHandle},
    state::DataState,
};

use super::{
    attrs::{RadioGroupIndicatorAttributes, RadioGroupItemAttributes, RadioGroupRootAttributes},
    state::RadioGroup,
    types::RadioGroupItemRegistration,
};

fn create_sample_registry() -> CollectionRegistry<String, RadioGroupItemRegistration> {
    let mut reg = CollectionRegistry::new();
    reg.register(
        "r1".to_string(),
        RadioGroupItemRegistration {
            value: "r1".to_string(),
            id: "id-r1".to_string(),
            disabled: false,
        },
    );
    reg.register(
        "r2".to_string(),
        RadioGroupItemRegistration {
            value: "r2".to_string(),
            id: "id-r2".to_string(),
            disabled: true, // disabled item
        },
    );
    reg.register(
        "r3".to_string(),
        RadioGroupItemRegistration {
            value: "r3".to_string(),
            id: "id-r3".to_string(),
            disabled: false,
        },
    );
    reg.register(
        "r4".to_string(),
        RadioGroupItemRegistration {
            value: "r4".to_string(),
            id: "id-r4".to_string(),
            disabled: false,
        },
    );
    reg
}

#[test]
fn test_radio_group_irreversible_selection() {
    let scope = ScopeHandle::root("rg-test-irrev");
    let mut rg = RadioGroup::new(scope);

    assert_eq!(rg.value(), None);
    assert!(!rg.is_item_checked("r1"));

    // First check -> true
    assert!(rg.check_item("r1"));
    assert_eq!(rg.value(), Some("r1"));
    assert_eq!(rg.current_tab_stop(), Some("r1"));
    assert!(rg.is_item_checked("r1"));

    // Second check on already-checked item -> false (no-op, never unchecks)
    assert!(!rg.check_item("r1"));
    assert_eq!(rg.value(), Some("r1"));

    // Selecting a different item -> true
    assert!(rg.check_item("r3"));
    assert_eq!(rg.value(), Some("r3"));
    assert!(!rg.is_item_checked("r1"));
    assert!(rg.is_item_checked("r3"));
}

#[test]
fn test_radio_group_disabled_and_readonly_guards() {
    let scope = ScopeHandle::root("rg-test-guards");
    let mut rg = RadioGroup::new(scope).with_disabled(true);

    // Disabled group blocks selection
    assert!(!rg.check_item("r1"));
    assert_eq!(rg.value(), None);

    // Read-only group blocks selection
    let mut rg_ro = RadioGroup::new(ScopeHandle::root("rg-test-ro")).with_read_only(true);
    assert!(!rg_ro.check_item("r1"));
    assert_eq!(rg_ro.value(), None);
}

#[test]
fn test_radio_group_roving_both_default_and_rtl() {
    let scope = ScopeHandle::root("rg-test-roving-both");
    let rg = RadioGroup::new(scope).with_loop_focus(true); // default orientation is None -> Both
    let reg = create_sample_registry();

    // ArrowRight advances, skipping disabled r2 to r3
    assert_eq!(
        rg.navigate_key(&reg, "r1", "ArrowRight", false, false, false, false),
        Some("r3".to_string())
    );
    // ArrowDown also advances (Both orientation)
    assert_eq!(
        rg.navigate_key(&reg, "r1", "ArrowDown", false, false, false, false),
        Some("r3".to_string())
    );
    // ArrowLeft loops back to r4
    assert_eq!(
        rg.navigate_key(&reg, "r1", "ArrowLeft", false, false, false, false),
        Some("r4".to_string())
    );
    // ArrowUp also loops back to r4
    assert_eq!(
        rg.navigate_key(&reg, "r1", "ArrowUp", false, false, false, false),
        Some("r4".to_string())
    );

    // RTL flips ArrowLeft and ArrowRight
    let rg_rtl = RadioGroup::new(ScopeHandle::root("rg-test-rtl"))
        .with_direction(Direction::Rtl)
        .with_loop_focus(true);

    // In RTL, ArrowRight goes previous (loops to r4)
    assert_eq!(
        rg_rtl.navigate_key(&reg, "r1", "ArrowRight", false, false, false, false),
        Some("r4".to_string())
    );
    // In RTL, ArrowLeft goes next (skips disabled r2 to r3)
    assert_eq!(
        rg_rtl.navigate_key(&reg, "r1", "ArrowLeft", false, false, false, false),
        Some("r3".to_string())
    );
}

#[test]
fn test_radio_group_tab_stop_priority() {
    let scope = ScopeHandle::root("rg-test-tabstop");
    let reg = create_sample_registry();

    // 1. Unselected group with no current_tab_stop -> falls back to first focusable item "r1"
    let rg_unselected = RadioGroup::new(scope.clone());
    let tab_stop = rg_unselected.resolve_tab_stop(&reg, |r| !r.disabled);
    assert_eq!(tab_stop, Some("r1".to_string()));

    // 2. Group with current_tab_stop "r4" -> resolves to "r4"
    let rg_with_curr =
        RadioGroup::new(scope.clone()).with_current_tab_stop(Some("r4".to_string()));
    let tab_stop = rg_with_curr.resolve_tab_stop(&reg, |r| !r.disabled);
    assert_eq!(tab_stop, Some("r4".to_string()));

    // 3. Group with checked item "r3" and no current_tab_stop -> resolves to checked "r3"
    let rg_checked = RadioGroup::new(scope.clone()).with_value(Some("r3".to_string()));
    let tab_stop = rg_checked.resolve_tab_stop(&reg, |r| !r.disabled);
    assert_eq!(tab_stop, Some("r3".to_string()));

    // 4. Disabled group -> resolves to None
    let rg_disabled = RadioGroup::new(scope).with_disabled(true);
    let tab_stop = rg_disabled.resolve_tab_stop(&reg, |r| !r.disabled);
    assert_eq!(tab_stop, None);
}

#[test]
fn test_radio_group_root_attributes_defaults() {
    let attrs = RadioGroupRootAttributes {
        id: "rg-root".to_string(),
        role: "radiogroup",
        dir: "ltr",
        aria_orientation: None,
        aria_required: None,
        aria_disabled: None,
        aria_readonly: None,
        aria_invalid: None,
        aria_describedby: None,
        data_orientation: None,
        data_disabled: None,
        data_required: None,
        data_readonly: None,
        data_invalid: None,
        data_radio_group_root: "",
    };

    assert_eq!(attrs.id(), "rg-root");
    assert_eq!(attrs.role(), "radiogroup");
    assert_eq!(attrs.dir(), "ltr");
    assert_eq!(attrs.aria_orientation(), None);
    assert_eq!(attrs.data_orientation(), None);
    assert_eq!(attrs.aria_disabled(), None);
    assert_eq!(attrs.data_disabled(), None);
    assert_eq!(attrs.aria_readonly(), None);
    assert_eq!(attrs.data_readonly(), None);
    assert_eq!(attrs.aria_invalid(), None);
    assert_eq!(attrs.aria_describedby(), None);
    assert_eq!(attrs.data_invalid(), None);
    assert_eq!(attrs.data_radio_group_root(), "");

    let blank_described = attrs
        .clone()
        .with_aria_describedby(Some("   ".to_string()));
    assert_eq!(blank_described.aria_describedby(), None);

    let invalid_attrs = attrs
        .with_invalid(true)
        .with_aria_describedby(Some("desc-1 err-1".to_string()));
    assert_eq!(invalid_attrs.aria_invalid(), Some("true"));
    assert_eq!(invalid_attrs.data_invalid(), Some(""));
    assert_eq!(invalid_attrs.aria_describedby(), Some("desc-1 err-1"));
}

#[test]
fn test_radio_group_item_attributes_checked_and_readonly() {
    let attrs = RadioGroupItemAttributes {
        id: "rg-item-1".to_string(),
        role: "radio",
        aria_checked: "true",
        tabindex: 0,
        disabled: false,
        data_state: DataState::Checked,
        data_disabled: None,
        data_readonly: Some(""),
        data_invalid: None,
        data_orientation: Some("vertical"),
        data_value: "opt1".to_string(),
        data_radio_group_item: "",
    };

    assert_eq!(attrs.role(), "radio");
    assert_eq!(attrs.aria_checked(), "true");
    assert_eq!(attrs.tabindex(), 0);
    assert!(!attrs.is_disabled());
    assert_eq!(attrs.data_state_str(), "checked");
    assert_eq!(attrs.data_readonly(), Some(""));
    assert_eq!(attrs.data_invalid(), None);
    assert_eq!(attrs.data_orientation(), Some("vertical"));
    assert_eq!(attrs.data_value(), "opt1");
    assert_eq!(attrs.with_invalid(true).data_invalid(), Some(""));
}

#[test]
fn test_radio_group_indicator_attributes() {
    let attrs = RadioGroupIndicatorAttributes {
        id: "rg-ind-1".to_string(),
        data_state: DataState::Checked,
        data_disabled: None,
        data_readonly: None,
        data_orientation: None,
        data_radio_group_indicator: "",
        style: "pointer-events: none;",
    };

    assert_eq!(attrs.data_state_str(), "checked");
    assert_eq!(attrs.data_radio_group_indicator(), "");
    assert_eq!(attrs.style(), "pointer-events: none;");
}
