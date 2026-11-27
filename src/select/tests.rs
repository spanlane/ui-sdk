use alloc::{string::ToString, vec};

use crate::{
    foundation::{
        overlay::{DismissBehavior, PlacementAlign, PlacementSide, PortalHost, Presence, PresenceState},
        shared::ScopeHandle,
    },
    kernel::SelectionMode,
};

use super::*;

#[test]
fn select_mode_is_unit_enum_and_preserves_builder_order_with_allow_deselect() {
    let scope = ScopeHandle::root("select").child("order");

    assert_eq!(SelectMode::default(), SelectMode::Single);
    assert!(SelectMode::Single.is_single());
    assert!(!SelectMode::Single.is_multiple());
    assert!(SelectMode::Multiple.is_multiple());
    assert_eq!(SelectionMode::from(SelectMode::Single), SelectionMode::Single);
    assert_eq!(
        SelectionMode::from(SelectMode::Multiple),
        SelectionMode::Multiple
    );

    // Calling with_allow_deselect after with_multiple must NOT clobber Multiple mode.
    let multi_then_deselect = Select::new(scope.clone())
        .with_multiple(true)
        .with_allow_deselect(false);
    assert_eq!(multi_then_deselect.mode(), SelectMode::Multiple);
    assert!(multi_then_deselect.is_multiple());
    assert!(!multi_then_deselect.allows_deselect());

    // Calling with_multiple(false) after with_allow_deselect(true) must NOT clobber allow_deselect.
    let deselect_then_single = Select::new(scope)
        .with_allow_deselect(true)
        .with_multiple(false);
    assert_eq!(deselect_then_single.mode(), SelectMode::Single);
    assert!(deselect_then_single.allows_deselect());
}

#[test]
fn select_lifecycle_delegates_open_portal_presence_and_dismiss_policy() {
    let scope = ScopeHandle::root("select").child("lifecycle");
    let mut select = Select::new(scope)
        .with_open(true)
        .with_portal_host(PortalHost::named("overlay-root"))
        .with_retained_mount(true)
        .with_escape_key_down_behavior(DismissBehavior::DeferOtherwiseClose)
        .with_interact_outside_behavior(DismissBehavior::Ignore);

    assert!(select.is_open());
    assert!(select.lifecycle().is_open());
    assert_eq!(select.portal_host().as_str(), "overlay-root");
    assert_eq!(select.portal_attributes().host().as_str(), "overlay-root");
    assert_eq!(select.presence().state(), PresenceState::Mounted);
    assert!(select.presence().retain_mount());
    assert_eq!(
        select.escape_key_down_behavior(),
        DismissBehavior::DeferOtherwiseClose
    );
    assert_eq!(select.interact_outside_behavior(), DismissBehavior::Ignore);

    // Closing with retained mount suspends presence via SelectLifecycle.
    select.lifecycle_mut().set_open(false);
    assert!(!select.is_open());
    assert_eq!(select.presence().state(), PresenceState::Suspended);
    assert_eq!(select.root_attributes().data_state_str(), "closed");

    let custom_presence = Presence::new(false).with_retained_mount(false);
    let replaced = select.with_presence(custom_presence);
    assert_eq!(replaced.presence().state(), PresenceState::Unmounted);
    assert!(!replaced.presence().retain_mount());
}

#[test]
fn apply_toggle_single_multiple_clear_disabled_and_read_only() {
    let scope = ScopeHandle::root("select").child("toggle");

    // Single mode without allow_deselect: select changes, re-clicking same value is no-op but closes.
    let single_empty = Select::new(scope.clone());
    assert!(!single_empty.has_selected_value());
    let picked = single_empty.apply_toggle("apple");
    assert_eq!(picked.next_value.as_deref(), Some("apple"));
    assert_eq!(picked.next_values, vec!["apple"]);
    assert!(picked.changed);
    assert!(picked.should_close);

    let single_selected = single_empty.with_value(Some("apple".to_string()));
    assert!(single_selected.has_selected_value());
    assert!(single_selected.is_value_selected("apple"));
    assert!(!single_selected.is_value_selected("banana"));
    assert!(!single_selected.is_value_selected(""));

    let reclick_locked = single_selected.apply_toggle("apple");
    assert_eq!(reclick_locked.next_value.as_deref(), Some("apple"));
    assert!(!reclick_locked.changed);
    assert!(reclick_locked.should_close);

    // Single mode with allow_deselect: re-clicking selected item clears value and closes.
    let single_deselectable = single_selected.clone().with_allow_deselect(true);
    let deselected = single_deselectable.apply_toggle("apple");
    assert_eq!(deselected.next_value, None);
    assert!(deselected.next_values.is_empty());
    assert!(deselected.changed);
    assert!(deselected.should_close);

    // Empty string clears selection in both single and multiple modes.
    let cleared = single_selected.apply_toggle("");
    assert_eq!(cleared.next_value, None);
    assert!(cleared.next_values.is_empty());
    assert!(cleared.changed);
    assert!(cleared.should_close);

    // Multiple mode toggles membership and keeps popup open.
    let multi = Select::new(scope.clone())
        .with_multiple(true)
        .with_values(vec!["a".to_string()]);
    assert!(multi.has_selected_value());
    assert!(multi.is_value_selected("a"));

    let added = multi.apply_toggle("b");
    assert_eq!(added.next_value.as_deref(), Some("a"));
    assert_eq!(added.next_values, vec!["a", "b"]);
    assert!(added.changed);
    assert!(!added.should_close);

    let removed_last = multi.apply_toggle("a");
    assert_eq!(removed_last.next_value, None);
    assert!(removed_last.next_values.is_empty());
    assert!(removed_last.changed);
    assert!(!removed_last.should_close);

    // Read-only and disabled block selection changes while keeping state intact.
    let read_only = single_selected.clone().with_read_only(true);
    assert!(read_only.is_read_only());
    let ro_outcome = read_only.apply_toggle("banana");
    assert_eq!(ro_outcome.next_value.as_deref(), Some("apple"));
    assert!(!ro_outcome.changed);
    assert!(!ro_outcome.should_close);

    let disabled = single_selected.with_disabled(true);
    let dis_outcome = disabled.apply_toggle("banana");
    assert_eq!(dis_outcome.next_value.as_deref(), Some("apple"));
    assert!(!dis_outcome.changed);
    assert!(!dis_outcome.should_close);
}

#[test]
fn select_hover_highlight_attrs_and_relationships_contract() {
    let scope = ScopeHandle::root("select").child("attrs");
    let select = Select::new(scope.clone())
        .with_open(true)
        .with_required(true)
        .with_highlight_item_on_hover(false)
        .with_value(Some("opt-1".to_string()));

    assert!(!select.highlight_item_on_hover());
    assert_eq!(Select::parts().len(), 16);

    let trigger = select.trigger_attributes();
    assert_eq!(trigger.role(), "combobox");
    assert_eq!(trigger.aria_haspopup(), "listbox");
    assert_eq!(trigger.aria_expanded(), "true");
    assert_eq!(trigger.aria_controls(), Some(select.relationships().content_id()));
    assert_eq!(trigger.aria_required(), Some("true"));
    assert!(!trigger.is_placeholder());

    let content = select.content_attributes_with_side_and_align(
        Some(select.relationships().item_id("opt-1")),
        PlacementSide::Top,
        PlacementAlign::End,
    );
    assert_eq!(content.role(), "listbox");
    assert_eq!(content.data_side_str(), "top");
    assert_eq!(content.data_align_str(), "end");

    let selected_item = select.item_attributes("opt-1", true, false);
    assert_eq!(selected_item.aria_selected(), "true");
    assert_eq!(selected_item.data_state(), "checked");
    assert!(selected_item.is_highlighted());
    assert_eq!(selected_item.data_disabled(), None);

    let disabled_item = select.item_attributes("opt-2", false, true);
    assert_eq!(disabled_item.aria_selected(), "false");
    assert_eq!(disabled_item.aria_disabled(), Some("true"));
    assert_eq!(disabled_item.data_disabled(), Some(""));
}
