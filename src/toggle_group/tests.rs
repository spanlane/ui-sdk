use alloc::{
    string::{String, ToString},
    vec,
};

use crate::foundation::{
    shared::{CollectionRegistry, ScopeHandle},
    state::DataState,
};

use super::{
    state::ToggleGroup,
    types::{ToggleGroupItemRegistration, ToggleGroupMode, ToggleGroupOrientation},
};

fn create_registry() -> CollectionRegistry<String, ToggleGroupItemRegistration> {
    let mut reg = CollectionRegistry::new();
    reg.register(
        "bold".to_string(),
        ToggleGroupItemRegistration {
            value: "bold".to_string(),
            id: "tg-bold".to_string(),
            disabled: false,
        },
    );
    reg.register(
        "italic".to_string(),
        ToggleGroupItemRegistration {
            value: "italic".to_string(),
            id: "tg-italic".to_string(),
            disabled: true,
        },
    );
    reg.register(
        "underline".to_string(),
        ToggleGroupItemRegistration {
            value: "underline".to_string(),
            id: "tg-underline".to_string(),
            disabled: false,
        },
    );
    reg
}

#[test]
fn test_toggle_group_single_and_multiple_transitions() {
    let mut single = ToggleGroup::new(ScopeHandle::root("tg-single"), ToggleGroupMode::Single);
    assert_eq!(single.toggle_single("bold"), "bold");
    assert!(single.is_item_pressed("bold"));
    assert_eq!(single.toggle_single("bold"), "");
    assert!(!single.is_item_pressed("bold"));

    let mut multi = ToggleGroup::new(ScopeHandle::root("tg-multi"), ToggleGroupMode::Multiple);
    assert_eq!(multi.toggle_multiple("bold"), vec!["bold".to_string()]);
    assert_eq!(
        multi.toggle_multiple("underline"),
        vec!["bold".to_string(), "underline".to_string()]
    );
    assert_eq!(
        multi.toggle_multiple("bold"),
        vec!["underline".to_string()]
    );
}

#[test]
fn test_toggle_group_navigation_and_attributes() {
    let reg = create_registry();
    let group = ToggleGroup::new(ScopeHandle::root("tg-nav"), ToggleGroupMode::Single)
        .with_orientation(ToggleGroupOrientation::Horizontal)
        .with_single_value("bold");

    assert_eq!(
        group.navigate_key(&reg, "bold", "ArrowRight", false, false, false, false),
        Some("underline".to_string())
    );
    assert_eq!(
        group.navigate_key(&reg, "bold", "ArrowDown", false, false, false, false),
        None
    );

    let root = group
        .root_attributes(None)
        .with_invalid(true)
        .with_aria_describedby(Some("   ".to_string()));
    assert_eq!(root.role(), "radiogroup");
    assert_eq!(root.aria_invalid(), Some("true"));
    assert_eq!(root.data_invalid(), Some(""));
    assert_eq!(root.aria_describedby(), None);

    let root_described = root.with_aria_describedby(Some("desc-1 err-1".to_string()));
    assert_eq!(root_described.aria_describedby(), Some("desc-1 err-1"));

    let item = group
        .item_attributes("bold", None, false, Some("bold"))
        .with_invalid(true);
    assert_eq!(item.role(), Some("radio"));
    assert_eq!(item.aria_checked(), Some("true"));
    assert_eq!(item.aria_pressed(), None);
    assert_eq!(item.tabindex(), 0);
    assert_eq!(item.data_state(), DataState::On);
    assert_eq!(item.data_invalid(), Some(""));
}
