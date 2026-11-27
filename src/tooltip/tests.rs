use alloc::string::ToString;

use crate::foundation::{
    overlay::{FloatingLayer, PlacementSide, PortalHost},
    shared::ScopeHandle,
};

use super::*;

#[test]
fn tooltip_exposes_all_six_parts() {
    assert_eq!(TOOLTIP_PARTS.len(), 6);
    assert!(TOOLTIP_PARTS.contains(&TooltipPart::Provider));
    assert!(TOOLTIP_PARTS.contains(&TooltipPart::Arrow));
}

#[test]
fn tooltip_provider_defaults_match_standard_delays() {
    let provider = TooltipProvider::new(ScopeHandle::root("tests").child("provider"));
    assert_eq!(provider.delay_duration_ms(), 700);
    assert_eq!(provider.skip_delay_duration_ms(), 300);
    assert!(provider.close_on_trigger_click());
    assert!(provider.ignore_non_keyboard_focus());
}

#[test]
fn tooltip_provider_configuration_is_explicit() {
    let provider = TooltipProvider::new(ScopeHandle::root("tests").child("provider"))
        .with_delay_duration_ms(50)
        .with_skip_delay_duration_ms(10)
        .with_disable_hoverable_content(true);
    assert_eq!(provider.delay_duration_ms(), 50);
    assert_eq!(provider.skip_delay_duration_ms(), 10);
    assert!(provider.disable_hoverable_content());
}

#[test]
fn tooltip_state_requests_are_deterministic() {
    assert!(TooltipStateRequest::Open.next_open());
    assert!(!TooltipStateRequest::Close.next_open());
}

#[test]
fn tooltip_content_supports_aria_label_and_setter_hooks() {
    let mut tooltip = Tooltip::new(ScopeHandle::root("tests").child("aria"), true);
    let content = tooltip.content().with_aria_label(Some("Help text".into()));
    assert_eq!(content.aria_label(), Some("Help text"));

    tooltip.set_portal_host(PortalHost::inline());
    tooltip.set_floating(FloatingLayer::new(PlacementSide::Bottom));
    tooltip.set_content_id("custom-tooltip-content");
    assert_eq!(tooltip.portal().host(), &PortalHost::inline());
    assert_eq!(tooltip.content().data_side(), "bottom");
    assert_eq!(tooltip.content().id(), "custom-tooltip-content");
    assert_eq!(
        tooltip.lifecycle().dismiss_layer().id(),
        "custom-tooltip-content"
    );
}

#[test]
fn tooltip_delay_group_coordinates_sibling_handoff_and_timeout_reset() {
    let provider = TooltipProvider::new(ScopeHandle::root("tests").child("group"))
        .with_delay_duration_ms(600)
        .with_skip_delay_duration_ms(250);
    let mut group = provider.delay_group_state();
    assert_eq!(group.effective_open_delay_ms(), 600);
    assert_eq!(group.timeout_ms(), 250);
    assert!(!group.is_instant_phase());

    // First tooltip opens: warms group (open delay drops to 0) without instant handoff.
    let first_open = group.on_tooltip_open("tip-1");
    assert_eq!(first_open.previous_tooltip_to_close, None);
    assert!(!first_open.is_instant_phase);
    assert_eq!(first_open.effective_open_delay_ms, 0);
    assert!(first_open.cancel_reset_timeout);

    // Second tooltip opens while first is active: instant phase + closes first sibling.
    let second_open = group.on_tooltip_open("tip-2");
    assert_eq!(
        second_open.previous_tooltip_to_close,
        Some("tip-1".to_string())
    );
    assert!(second_open.is_instant_phase);
    assert_eq!(second_open.effective_open_delay_ms, 0);
    assert!(group.is_instant_phase());

    // Stale close of tip-1 does not disturb tip-2's active group ownership.
    let stale_close = group.on_tooltip_close("tip-1");
    assert_eq!(stale_close.schedule_reset_timeout_ms, None);
    assert_eq!(group.active_tooltip_id(), Some("tip-2"));

    // Closing tip-2 schedules warm-group reset timeout while keeping 0ms open delay.
    let active_close = group.on_tooltip_close("tip-2");
    assert_eq!(active_close.schedule_reset_timeout_ms, Some(250));
    assert!(!active_close.is_instant_phase);
    assert_eq!(group.effective_open_delay_ms(), 0);

    // Timeout is ignored if tooltip reopened or another tooltip took over.
    assert!(!group.on_group_timeout("tip-2", true));
    assert!(!group.on_group_timeout("tip-1", false));
    assert_eq!(group.active_tooltip_id(), Some("tip-2"));

    // Timeout resets group back to initial open delay when tip-2 remains closed.
    assert!(group.on_group_timeout("tip-2", false));
    assert_eq!(group.active_tooltip_id(), None);
    assert_eq!(group.effective_open_delay_ms(), 600);

    // Zero-timeout group resets immediately on close.
    let mut immediate = TooltipDelayGroupState::new(500, 100, 0);
    immediate.on_tooltip_open("tip-a");
    let closed = immediate.on_tooltip_close("tip-a");
    assert_eq!(closed.schedule_reset_timeout_ms, None);
    assert!(closed.cancel_reset_timeout);
    assert_eq!(immediate.effective_open_delay_ms(), 500);
}

#[test]
fn tooltip_instant_transition_resolution_covers_all_modes() {
    assert_eq!(TooltipInstantTransition::Delay.as_str(), "delay");
    assert_eq!(TooltipInstantTransition::Dismiss.as_str(), "dismiss");
    assert_eq!(TooltipInstantTransition::Focus.as_str(), "focus");
    assert_eq!(
        TooltipInstantTransition::TrackingCursor.as_str(),
        "tracking-cursor"
    );

    assert_eq!(
        resolve_tooltip_instant_type(TooltipInstantTransitionInput {
            tracking_cursor: true,
            ..Default::default()
        }),
        Some(TooltipInstantTransition::TrackingCursor)
    );
    assert_eq!(
        resolve_tooltip_instant_type(TooltipInstantTransitionInput {
            next_open: true,
            is_instant_phase: true,
            ..Default::default()
        }),
        Some(TooltipInstantTransition::Delay)
    );
    assert_eq!(
        resolve_tooltip_instant_type(TooltipInstantTransitionInput {
            is_ending: true,
            closed_for_sibling: true,
            ..Default::default()
        }),
        Some(TooltipInstantTransition::Delay)
    );
    assert_eq!(
        resolve_tooltip_instant_type(TooltipInstantTransitionInput {
            next_open: true,
            opened_via_focus: true,
            ..Default::default()
        }),
        Some(TooltipInstantTransition::Focus)
    );
    assert_eq!(
        resolve_tooltip_instant_type(TooltipInstantTransitionInput {
            next_open: false,
            dismissed_by_escape_or_press: true,
            ..Default::default()
        }),
        Some(TooltipInstantTransition::Dismiss)
    );
    assert_eq!(
        resolve_tooltip_instant_type(TooltipInstantTransitionInput {
            next_open: true,
            ..Default::default()
        }),
        None
    );
}
