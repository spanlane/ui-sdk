use alloc::{borrow::ToOwned, string::ToString, vec::Vec};

use crate::foundation::{
    overlay::{DismissBehavior, PortalHost},
    shared::ScopeHandle,
    state::DataState,
};

use super::*;

#[test]
fn part_inventory_is_exact_and_relationships_are_deterministic() {
    assert_eq!(
        Dialog::parts()
            .iter()
            .map(DialogPart::as_str)
            .collect::<Vec<_>>(),
        [
            "root",
            "trigger",
            "portal",
            "overlay",
            "content",
            "title",
            "description",
            "close",
        ]
    );

    let scope = ScopeHandle::root("dialog").child("main");
    let rel = DialogRelationships::new(scope.clone());
    assert_eq!(rel.root_id(), scope.token());
    assert_eq!(rel.trigger_id(), scope.qualify("trigger"));
    assert_eq!(rel.content_id(), scope.qualify("content"));
    assert_eq!(rel.title_id(), scope.qualify("title"));
    assert_eq!(rel.description_id(), scope.qualify("description"));
    assert_eq!(
        rel.focus_guard_before_id(),
        scope.qualify("focus-guard-before")
    );
    assert_eq!(
        rel.focus_guard_after_id(),
        scope.qualify("focus-guard-after")
    );
}

#[test]
fn focusable_selector_uses_neutral_ui_autofocus_attribute() {
    assert!(DIALOG_FOCUSABLE_SELECTOR.starts_with("[data-ui-autofocus],"));
    assert!(DIALOG_FOCUSABLE_SELECTOR.contains("[autofocus]"));
}

#[test]
fn attributes_and_modal_policies_publish_closed_and_open_contracts() {
    let scope = ScopeHandle::root("dialog").child("policies");
    let closed = Dialog::new(scope.clone(), false);
    assert_eq!(closed.trigger().aria_controls(), None);
    assert_eq!(closed.trigger().data_disabled(), None);
    assert!(!closed.trigger().aria_expanded());
    assert!(closed.lifecycle().mode().is_modal());
    assert!(
        closed
            .lifecycle()
            .dismiss_layer()
            .should_dismiss_escape(&[closed.relationships().content_id().to_owned()])
    );
    assert!(
        closed
            .lifecycle()
            .outside_interaction_policy()
            .pointer_down_outside()
            .dismisses()
    );
    assert!(
        !closed
            .lifecycle()
            .outside_interaction_policy()
            .focus_outside()
            .dismisses()
    );

    let open = Dialog::new_non_modal(scope, true);
    assert_eq!(
        open.trigger().aria_controls(),
        Some(open.relationships().content_id())
    );
    assert!(!open.content().aria_modal());
    assert!(
        open.lifecycle()
            .outside_interaction_policy()
            .focus_outside()
            .dismisses()
    );
}

#[test]
fn focus_policies_and_trigger_overrides_work_via_public_api() {
    let scope = ScopeHandle::root("dialog").child("lifecycle");
    let dialog = Dialog::new(scope, true)
        .with_portal_host(PortalHost::named("layers"))
        .with_open_focus_policy(DialogOpenFocusPolicy::Target("cancel".into()))
        .with_close_focus_policy(DialogCloseFocusPolicy::Target("trigger".into()));

    assert_eq!(
        dialog.lifecycle().open_focus_policy(),
        &DialogOpenFocusPolicy::Target("cancel".into())
    );
    assert_eq!(
        dialog.lifecycle().focus_scope().restore_target(),
        Some(&"trigger".to_string())
    );
    assert_eq!(dialog.portal().host(), &PortalHost::named("layers"));

    let trigger = dialog
        .trigger()
        .with_target_content_id("custom-content")
        .with_aria_controls(Some("custom-content".to_string()));
    assert_eq!(trigger.target_content_id(), "custom-content");
    assert_eq!(trigger.aria_controls(), Some("custom-content"));
}

#[test]
fn outside_dismiss_behavior_maps_into_foundation_dismiss_behavior() {
    assert_eq!(
        DismissBehavior::from(DialogOutsideDismissBehavior::Dismiss),
        DismissBehavior::Close
    );
    assert_eq!(
        DismissBehavior::from(DialogOutsideDismissBehavior::Ignore),
        DismissBehavior::Ignore
    );
}

#[test]
fn nested_dialog_state_tracks_hierarchy_counts_and_parent_reports() {
    let mut nested = DialogNestedState::new(true);
    assert!(nested.is_nested());
    assert!(nested.is_topmost());
    assert!(!nested.has_nested_open_dialog());
    assert!(!nested.should_render_backdrop(false));
    assert!(nested.should_render_backdrop(true));

    // Ignored when closed and unmounted so stale counts never leak into the next open session.
    assert!(!nested.on_nested_dialog_open(2, 1, false));
    assert!(nested.is_topmost());
    assert_eq!(nested.nested_open_dialog_count, 0);
    assert_eq!(nested.nested_open_drawer_count, 0);

    // Accepted when open or mounted.
    assert!(nested.on_nested_dialog_open(2, 1, true));
    assert!(!nested.is_topmost());
    assert!(nested.has_nested_open_dialog());
    assert_eq!(nested.nested_open_dialog_count(), 2);
    assert_eq!(nested.nested_open_drawer_count(), 1);

    // Parent report increments self + drawer count when open, and zeroes when closed.
    assert_eq!(nested.parent_counts_to_report(true, false), (3, 1));
    assert_eq!(nested.parent_counts_to_report(true, true), (3, 2));
    assert_eq!(nested.parent_counts_to_report(false, true), (0, 0));

    nested.reset_nested_counts();
    assert!(nested.is_topmost());
    assert!(!nested.has_nested_open_dialog());
}

#[test]
fn backdrop_press_enforces_owning_backdrop_and_topmost_invariants() {
    let scope = ScopeHandle::root("dialog").child("backdrop");
    let mut dialog = Dialog::new(scope.clone(), true);

    // Modal with owning backdrop: dismisses only on owning backdrop or non-portal container.
    assert!(
        dialog
            .lifecycle()
            .should_dismiss_for_backdrop_press(true, true, false)
    );
    assert!(
        dialog
            .lifecycle()
            .should_dismiss_for_backdrop_press(true, false, true)
    );
    assert!(
        !dialog
            .lifecycle()
            .should_dismiss_for_backdrop_press(true, false, false)
    );
    // Modal without backdrop still dismisses on outside press.
    assert!(
        dialog
            .lifecycle()
            .should_dismiss_for_backdrop_press(false, false, false)
    );

    // Nested open dialog prevents parent backdrop press from dismissing parent.
    dialog
        .nested_state_mut()
        .on_nested_dialog_open(1, 0, true);
    assert!(
        !dialog
            .lifecycle()
            .should_dismiss_for_backdrop_press(true, true, true)
    );
    dialog.nested_state_mut().reset_nested_counts();

    // Alert policy (pointer dismissal disabled) blocks backdrop dismissal.
    dialog
        .lifecycle_mut()
        .set_outside_interaction_policy(DialogOutsideInteractionPolicy::alert_default());
    assert!(
        !dialog
            .lifecycle()
            .should_dismiss_for_backdrop_press(true, true, true)
    );

    // Non-modal dialog dismisses regardless of backdrop ownership when pointer dismissal is enabled.
    let non_modal = Dialog::new_non_modal(scope, true);
    assert!(
        non_modal
            .lifecycle()
            .should_dismiss_for_backdrop_press(true, false, false)
    );
}

#[test]
fn content_attributes_project_nested_markers_and_default_to_none_in_new() {
    let manual = DialogContentAttributes::new(
        "c1",
        "dialog",
        true,
        "t1",
        "d1",
        DataState::Open,
    );
    assert_eq!(manual.data_nested(), None);
    assert_eq!(manual.data_nested_dialog_open(), None);

    let decorated = manual.with_nested(true).with_nested_dialog_open(true);
    assert_eq!(decorated.data_nested(), Some(""));
    assert_eq!(decorated.data_nested_dialog_open(), Some(""));

    let scope = ScopeHandle::root("dialog").child("nested-attrs");
    let mut dialog = Dialog::new(scope, true);
    assert_eq!(dialog.content().data_nested(), None);
    assert_eq!(dialog.content().data_nested_dialog_open(), None);

    dialog.set_nested(true);
    dialog.nested_state_mut().on_nested_dialog_open(1, 0, true);
    dialog.set_portal_host(PortalHost::inline());
    dialog.set_content_id("custom-dialog-content");
    dialog.set_trigger_id("custom-dialog-trigger");

    let content = dialog.content();
    assert_eq!(content.id(), "custom-dialog-content");
    assert_eq!(content.data_nested(), Some(""));
    assert_eq!(content.data_nested_dialog_open(), Some(""));
    assert_eq!(dialog.portal().host(), &PortalHost::inline());
    assert_eq!(dialog.relationships().trigger_id(), "custom-dialog-trigger");
    assert_eq!(
        dialog.lifecycle().focus_scope().restore_target(),
        Some(&"custom-dialog-trigger".to_string())
    );
}
