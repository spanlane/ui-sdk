use crate::foundation::{
    overlay::{DismissBehavior, FloatingLayer, PlacementSide, PortalHost},
    shared::ScopeHandle,
};

use super::*;

#[test]
fn popover_exposes_all_nine_parts() {
    assert_eq!(POPOVER_PARTS.len(), 9);
    assert!(POPOVER_PARTS.contains(&PopoverPart::Anchor));
    assert!(POPOVER_PARTS.contains(&PopoverPart::Title));
    assert!(POPOVER_PARTS.contains(&PopoverPart::Description));
}

#[test]
fn popover_modal_and_non_modal_contracts_are_distinct() {
    let scope = ScopeHandle::root("tests").child("popover-policy");
    let non_modal = Popover::new(scope.clone(), true);
    let modal = Popover::new_modal(scope, true);
    assert!(
        !non_modal
            .lifecycle()
            .dismiss_layer()
            .blocks_outside_interaction()
    );
    assert!(
        modal
            .lifecycle()
            .dismiss_layer()
            .blocks_outside_interaction()
    );
    assert!(modal.lifecycle().focus_scope().traps_focus());
    assert!(modal.lifecycle().scroll_lock_policy().is_enabled());
}

#[test]
fn popover_relationships_and_attribute_requests_are_stable() {
    let popover = Popover::new(ScopeHandle::root("tests").child("popover"), false)
        .with_trigger_id("custom-trigger")
        .with_content_id("custom-content")
        .with_portal_host(PortalHost::named("toolbar-overlay"));
    assert_eq!(popover.relationships().trigger_id(), "custom-trigger");
    assert_eq!(popover.relationships().content_id(), "custom-content");
    assert_eq!(
        popover.portal().host(),
        &PortalHost::named("toolbar-overlay")
    );
    assert!(PopoverStateRequest::Toggle.next_open(false));
    assert!(!PopoverStateRequest::Close.next_open(true));
}

#[test]
fn popover_custom_side_flows_to_content_and_arrow() {
    let mut popover = Popover::new(ScopeHandle::root("tests").child("position"), true)
        .with_floating(FloatingLayer::new(PlacementSide::Right));
    assert_eq!(popover.content().data_side(), "right");
    assert_eq!(popover.arrow().data_side(), "right");

    popover.set_floating(FloatingLayer::new(PlacementSide::Top));
    popover.set_portal_host(PortalHost::inline());
    assert_eq!(popover.content().data_side(), "top");
    assert_eq!(popover.portal().host(), &PortalHost::inline());
}

#[test]
fn popover_outside_dismiss_behavior_maps_into_foundation_dismiss_behavior() {
    assert_eq!(
        DismissBehavior::from(PopoverOutsideDismissBehavior::Dismiss),
        DismissBehavior::Close
    );
    assert_eq!(
        DismissBehavior::from(PopoverOutsideDismissBehavior::Ignore),
        DismissBehavior::Ignore
    );
}

#[test]
fn popover_instant_type_and_patient_click_threshold_match_contract() {
    assert_eq!(POPOVER_PATIENT_CLICK_THRESHOLD_MS, 500);
    assert_eq!(PopoverInstantType::Dismiss.as_str(), "dismiss");
    assert_eq!(PopoverInstantType::Click.as_str(), "click");
    assert_eq!(PopoverInstantType::Focus.as_str(), "focus");
    assert_eq!(PopoverInstantType::TriggerChange.as_str(), "trigger-change");

    assert_eq!(
        PopoverInstantType::TriggerChange.resolve_for_open(true),
        Some(PopoverInstantType::TriggerChange)
    );
    assert_eq!(
        PopoverInstantType::TriggerChange.resolve_for_open(false),
        None
    );
    assert_eq!(
        PopoverInstantType::Dismiss.resolve_for_open(false),
        Some(PopoverInstantType::Dismiss)
    );
}

#[test]
fn popover_trigger_ownership_handles_multi_trigger_and_patient_click_rules() {
    let mut ownership = PopoverTriggerOwnership::new().with_trigger_count(1);
    assert!(ownership.stick_if_open);

    // Default/programmatic open with a sole registered trigger implicitly associates it.
    assert!(ownership.trigger_owns_open_popup_or_is_only_trigger(true, Some("t1")));
    assert!(!ownership.is_opened_by_trigger(true, Some("t1")));

    // Explicit open without trigger prevents implicit association with the lone trigger.
    ownership.record_open_change(true, None, false);
    assert!(ownership.opened_without_trigger);
    assert!(!ownership.trigger_owns_open_popup_or_is_only_trigger(true, Some("t1")));

    // Hover open on trigger "t1" arms stick_if_open and assigns explicit ownership.
    ownership.set_trigger_count(2);
    ownership.record_open_change(true, Some("t1"), true);
    assert!(!ownership.opened_without_trigger);
    assert!(ownership.is_opened_by_trigger(true, Some("t1")));
    assert!(!ownership.is_opened_by_trigger(true, Some("t2")));
    assert!(ownership.stick_if_open);

    // Impatient click on hover-opened trigger keeps the popover open.
    assert!(ownership.next_open_on_trigger_press(true, "t1", true, false));
    // Pressing another trigger moves the popup and keeps it open.
    assert!(ownership.next_open_on_trigger_press(true, "t2", true, true));

    // After the patient-click timeout elapses, clicking the active trigger closes it.
    ownership.clear_stick_if_open();
    assert!(!ownership.stick_if_open);
    assert!(!ownership.next_open_on_trigger_press(true, "t1", true, false));
    // Non-toggle mode never closes on trigger press.
    assert!(ownership.next_open_on_trigger_press(true, "t1", false, true));

    // Closing preserves active_trigger_id for exit/focus restoration until unmount reset.
    ownership.record_open_change(false, None, false);
    assert_eq!(ownership.active_trigger_id.as_deref(), Some("t1"));
    ownership.reset_on_unmount();
    assert_eq!(ownership.active_trigger_id, None);
    assert!(ownership.stick_if_open);
}
