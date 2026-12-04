use alloc::{string::ToString, vec, vec::Vec};

use super::{
    CardinalSide, CloseFocusLocation, DismissLayer, FOCUS_HISTORY_CAPACITY, FloatingLayer,
    FloatingReadiness, FocusGuards, FocusHistory, FocusReturnCandidates, FocusReturnMode,
    FocusScope, NestedOverlayState, OutsidePressPolicy, OverlayCoordinator, OverlayLayerSpec,
    PlacementAlign, PlacementSide, Point2D, PortalHost, Presence, PresenceController,
    PresenceState, Rect, Rect2D, Size, StickyStrategy, TransitionStatus, compute_available_size,
    create_grace_area, get_convex_hull, get_exit_side_from_rect, get_padded_exit_points,
    is_point_in_polygon, is_point_on_segment, resolve_inline_align,
};
use crate::foundation::shared::Direction;
use crate::kernel::ChangeSource;

#[test]
fn portal_hosts_resolve_local_then_inherited_then_default_host() {
    let inherited = PortalHost::named("dialog-root");

    assert_eq!(
        PortalHost::resolve(Some(PortalHost::named("popover-root")), Some(&inherited)),
        PortalHost::named("popover-root"),
    );
    assert_eq!(PortalHost::resolve(None, Some(&inherited)), inherited);
    assert_eq!(PortalHost::resolve(None, None), PortalHost::default_host());
    assert!(PortalHost::default_host().is_default_host());
    assert!(!PortalHost::default_host().is_inline());
    assert!(PortalHost::default_host().is_portalled());
    assert_eq!(PortalHost::default_host().host_attr_value(), "default");
    assert_eq!(PortalHost::default_host().as_str(), "default");
    assert_eq!(PortalHost::default_host().id(), None);

    let inline = PortalHost::inline();
    assert!(inline.is_inline());
    assert!(!inline.is_portalled());
    assert_eq!(inline.host_attr_value(), "inline");
    assert_eq!(inline.as_str(), "inline");
    assert_eq!(inline.id(), None);

    let named = PortalHost::named("custom-portal");
    assert!(!named.is_inline());
    assert!(named.is_portalled());
    assert_eq!(named.host_attr_value(), "custom-portal");
    assert_eq!(named.as_str(), "custom-portal");
    assert_eq!(named.id(), Some("custom-portal"));
}

#[test]
fn retained_presence_waits_for_completion_before_unmounting() {
    let mut presence = Presence::new(true).with_retained_mount(true);

    assert_eq!(presence.sync(false), PresenceState::Suspended);
    assert!(presence.is_mounted());
    assert!(presence.complete_unmount());
    assert_eq!(presence.state(), PresenceState::Unmounted);
    assert!(!presence.is_mounted());
    assert!(!presence.complete_unmount());

    assert_eq!(presence.sync(true), PresenceState::Mounted);
    assert!(presence.is_mounted());
}

#[test]
fn presence_controller_preserves_close_cycles_and_rejects_stale_completion_after_reopen() {
    let mut controller = PresenceController::new(true).with_retained_mount(true);

    let close = controller.sync(false);
    let first_cycle = close.started_close_cycle().unwrap();
    assert_eq!(close.state(), PresenceState::Suspended);
    assert!(close.should_render());
    assert_eq!(close.active_close_cycle(), Some(first_cycle));
    assert_eq!(controller.active_close_cycle(), Some(first_cycle));
    assert_eq!(controller.transition_status(), TransitionStatus::Ending);

    let rerender = controller.sync(false);
    assert_eq!(rerender.state(), PresenceState::Suspended);
    assert_eq!(rerender.started_close_cycle(), None);
    assert_eq!(rerender.active_close_cycle(), Some(first_cycle));

    let reopen = controller.sync(true);
    assert_eq!(reopen.state(), PresenceState::Mounted);
    assert_eq!(reopen.invalidated_close_cycle(), Some(first_cycle));
    assert_eq!(controller.active_close_cycle(), None);
    assert_ne!(controller.transition_status(), TransitionStatus::Ending);

    let second_cycle = controller.sync(false).started_close_cycle().unwrap();
    assert_ne!(second_cycle, first_cycle);
    assert!(!controller.complete_close_cycle(first_cycle));
    assert_eq!(controller.state(), PresenceState::Suspended);
    assert!(controller.complete_close_cycle(second_cycle));
    assert_eq!(controller.state(), PresenceState::Unmounted);
    assert!(!controller.should_render());
}

#[test]
fn focus_scope_tracks_activation_restore_and_branch_state() {
    let mut scope = FocusScope::new("content")
        .with_trap_focus(true)
        .with_loop_focus(true);
    scope.capture_restore_target(Some("trigger"));
    scope.set_autofocus_target(Some("content"));

    assert!(scope.register_branch("portal"));
    assert!(scope.activate().is_some());
    assert!(scope.is_active());
    assert!(scope.is_parent_paused());
    assert!(scope.focus("portal"));
    assert_eq!(scope.last_focused(), Some(&"portal"));
    assert_eq!(scope.restore_focus(), Some("trigger"));
    assert!(!scope.focus("outside"));
    assert_eq!(scope.deactivate(), Some("trigger"));
    assert!(!scope.is_active());
    assert!(!scope.is_parent_paused());
}

#[test]
fn focus_history_is_bounded_at_20_and_skips_hidden_inert_or_disconnected_targets() {
    let mut history = FocusHistory::new();
    assert_eq!(history.max_len(), FOCUS_HISTORY_CAPACITY);
    assert_eq!(FOCUS_HISTORY_CAPACITY, 20);

    for idx in 0..25_u32 {
        history.push(idx);
    }
    assert_eq!(history.len(), 20);
    assert_eq!(history.entries().first(), Some(&5));
    assert_eq!(history.latest(), Some(&24));

    // Re-pushing an existing item moves it to the top without increasing length.
    history.push(10);
    assert_eq!(history.len(), 20);
    assert_eq!(history.latest(), Some(&10));

    // Predicate skips hidden/inert/disconnected nodes (10, 24, 23) and picks 22.
    assert_eq!(
        history.resolve_focusable(|id| !matches!(*id, 10 | 24 | 23)),
        Some(&22)
    );

    // FocusScope distinguishes explicit_return_focus vs focus_still_inside_tree.
    let mut scope = FocusScope::new(100_u32);
    scope.capture_restore_target(Some(24)); // disconnected
    scope.register_branch(101);
    assert!(scope.is_focus_inside_tree(Some(&101)));
    assert!(!scope.is_focus_inside_tree(Some(&999)));

    // Focus already moved outside tree and no explicit return target -> do not steal focus.
    assert_eq!(
        scope.resolve_restore_focus(false, Some(&history), |id| *id != 24),
        None
    );

    // Focus still inside tree -> restore_target(24) is ineligible, falls back to FocusHistory -> 10.
    assert_eq!(
        scope.resolve_restore_focus(true, Some(&history), |id| *id != 24),
        Some(10)
    );

    // explicit_return_focus overrides even when focus already left the tree.
    scope.set_explicit_return_focus(Some(500));
    assert_eq!(
        scope.resolve_restore_focus(false, Some(&history), |id| *id == 500),
        Some(500)
    );
}

#[test]
fn focus_guards_reference_count_their_lifecycle() {
    let mut guards = FocusGuards::new("before", "after");

    assert_eq!(guards.retain_count(), 0);
    assert!(!guards.is_installed());
    assert_eq!(guards.retain(), 1);
    assert!(guards.is_installed());
    assert_eq!(guards.release(), 0);
    assert!(!guards.is_installed());
}

#[test]
fn dismiss_layers_account_for_stack_position_branch_exceptions_and_modal_state() {
    let mut dialog = DismissLayer::new("dialog").with_modal(true);
    let mut popover = DismissLayer::new("popover");
    let stack = ["dialog", "popover"];

    assert!(dialog.register_branch("dialog-portal"));
    assert!(dialog.contains(&"dialog-portal"));
    assert!(dialog.blocks_outside_interaction());
    assert!(dialog.should_dismiss_escape(&["dialog"]));
    assert!(!dialog.should_dismiss_escape(&stack));
    assert!(popover.register_branch("popover-branch"));
    assert!(popover.should_dismiss_escape(&["popover"]));
    assert!(popover.should_dismiss_outside_pointer(Some(&"outside"), &["popover"]));
    assert!(!popover.should_dismiss_outside_pointer(Some(&"popover-branch"), &["popover"]));
    assert!(popover.should_dismiss_outside_focus(Some(&"outside"), &["popover"]));
}

#[test]
fn overlay_coordinator_prevents_remount_order_stealing_and_preserves_lifo_repromotion() {
    let mut coord = OverlayCoordinator::new();
    // Empty-stack topmost compatibility.
    assert!(coord.is_empty());
    assert!(coord.is_topmost("any-layer"));

    // Open parent dialog, then child select inside it.
    let dialog_session = coord.open_or_promote(OverlayLayerSpec::new("dialog").with_modal(true));
    let select_session = coord.open_or_promote(
        OverlayLayerSpec::new("select").with_parent(Some("dialog")),
    );
    assert_eq!(
        coord.active_layers_snapshot(),
        vec!["dialog".to_string(), "select".to_string()]
    );
    assert!(coord.has_blocking_child("dialog"));
    assert!(coord.is_topmost("select"));
    assert!(!coord.is_topmost("dialog"));

    // Remounting / re-syncing older parent dialog via ensure_open MUST NOT steal topmost order.
    let kept_session = coord.ensure_open(OverlayLayerSpec::new("dialog").with_modal(true));
    assert_eq!(kept_session, dialog_session);
    assert_eq!(
        coord.active_layers_snapshot(),
        vec!["dialog".to_string(), "select".to_string()]
    );
    assert!(coord.is_topmost("select"));

    // Escape dismisses child Select first, NOT parent Dialog.
    let esc1 = coord.handle_escape();
    assert_eq!(esc1.dismissed_layers, vec!["select".to_string()]);
    assert!(esc1.consumed);

    // Explicit open_or_promote DOES promote an existing layer without duplicating it.
    let promoted_session = coord.open_or_promote(OverlayLayerSpec::new("dialog").with_modal(true));
    assert_ne!(promoted_session, dialog_session);
    assert_ne!(promoted_session, select_session);
    assert_eq!(
        coord.active_layers_snapshot(),
        vec!["select".to_string(), "dialog".to_string()]
    );
    assert!(coord.is_topmost("dialog"));
    assert!(!coord.is_topmost("select"));

    // Rename in place preserves stack order and child parent_id linkage.
    assert!(coord.rename_layer("dialog", "dialog-v2"));
    assert_eq!(
        coord.active_layers_snapshot(),
        vec!["select".to_string(), "dialog-v2".to_string()]
    );
    assert_eq!(
        coord.spec("select").and_then(|s| s.parent_id.as_deref()),
        Some("dialog-v2")
    );

    assert!(coord.close_layer("dialog-v2"));
    assert!(coord.close_layer("select"));
    assert!(coord.is_empty());
    assert!(coord.is_topmost("dialog-v2"));
}

#[test]
fn overlay_coordinator_press_gesture_guards_pre_open_click_inside_drag_and_virtual_clicks() {
    let mut coord = OverlayCoordinator::new();
    coord.open_or_promote(
        OverlayLayerSpec::new("popover")
            .with_outside_press_policy(OutsidePressPolicy::Intentional),
    );
    assert!(coord.register_branch("popover", "popover-portal"));

    // 1. Trailing pointer click from a pointerdown BEFORE OpenSessionId began (saw_press_while_open == false)
    //    must be ignored.
    let stale_click = coord.handle_outside_click(Some("outside"), ChangeSource::Mouse);
    assert!(stale_click.is_empty());
    assert!(stale_click.suppressed);

    // 2. Press-less virtual / keyboard outside click is honored immediately even when saw_press_while_open == false.
    let virtual_click = coord.handle_outside_click(Some("outside"), ChangeSource::Virtual);
    assert_eq!(virtual_click.dismissed_layers, vec!["popover".to_string()]);
    assert!(virtual_click.consumed);
    assert!(!virtual_click.suppressed);

    // 3. Inside-started pointer drag ending outside absorbs ONLY the single trailing outside click.
    let inside_down = coord.handle_pointer_down(Some("popover-portal"));
    assert!(inside_down.is_empty());
    let gesture = coord.press_gesture("popover").unwrap();
    assert!(gesture.saw_press_while_open);
    assert!(gesture.press_started_inside);
    assert!(gesture.suppress_next_outside_click);

    let absorbed = coord.handle_outside_click(Some("outside"), ChangeSource::Mouse);
    assert!(absorbed.is_empty());
    assert!(absorbed.suppressed);
    assert!(absorbed.consumed);
    assert!(!coord.press_gesture("popover").unwrap().suppress_next_outside_click);

    // Subsequent outside pointerdown + click dismisses cleanly under Intentional policy.
    let out_down = coord.handle_pointer_down(Some("outside"));
    assert!(out_down.is_empty());
    let out_click = coord.handle_outside_click(Some("outside"), ChangeSource::Mouse);
    assert_eq!(out_click.dismissed_layers, vec!["popover".to_string()]);
    assert!(out_click.consumed);
    assert!(!out_click.suppressed);
}

#[test]
fn overlay_coordinator_alert_dialog_locks_modal_and_disables_pointer_dismissal() {
    let mut coord = OverlayCoordinator::new();
    let spec = OverlayLayerSpec::alert_dialog("confirm-delete");
    assert!(spec.modal);
    assert!(spec.disable_pointer_dismissal);
    assert!(!spec.dismiss_on_outside_press);

    coord.open_or_promote(spec);
    let ptr = coord.handle_pointer_down(Some("outside"));
    assert!(ptr.is_empty());
    assert!(ptr.consumed);

    let clk = coord.handle_outside_click(Some("outside"), ChangeSource::Mouse);
    assert!(clk.is_empty());
    assert!(clk.consumed);

    let esc = coord.handle_escape();
    assert_eq!(esc.dismissed_layers, vec!["confirm-delete".to_string()]);
}

#[test]
fn floating_layers_publish_namespaced_geometry_variables() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_direction(Direction::Rtl)
        .with_side_offset(8.0)
        .with_align_offset(4.0)
        .with_available_space(Size::new(120.0, 80.0))
        .with_namespace("dialog");
    let geometry = layer.geometry_vars(Rect::new(10.0, 20.0, 40.0, 16.0), Size::new(30.0, 12.0));

    assert_eq!(layer.data_side(), "bottom");
    assert_eq!(layer.data_align(), "start");
    assert_eq!(geometry.namespace(), "dialog");
    assert_eq!(geometry.x(), 24.0);
    assert_eq!(geometry.y(), 44.0);
    assert_eq!(geometry.transform_origin_x(), 26.0);
    assert_eq!(geometry.transform_origin_y(), 0.0);
    assert_eq!(geometry.available_width(), 120.0);
    assert_eq!(geometry.available_height(), 36.0);
    assert_eq!(geometry.get("--ui-dialog-floating-x"), Some(24.0));
    assert_eq!(geometry.get("--ui-dialog-available-width"), Some(120.0));
    assert_eq!(
        geometry.iter().collect::<Vec<_>>(),
        vec![
            ("--ui-dialog-floating-x".to_string(), 24.0),
            ("--ui-dialog-floating-y".to_string(), 44.0),
            ("--ui-dialog-transform-origin-x".to_string(), 26.0),
            ("--ui-dialog-transform-origin-y".to_string(), 0.0),
            ("--ui-dialog-available-width".to_string(), 120.0),
            ("--ui-dialog-available-height".to_string(), 36.0),
            ("--ui-dialog-anchor-width".to_string(), 40.0),
            ("--ui-dialog-anchor-height".to_string(), 16.0),
            ("--ui-dialog-content-width".to_string(), 30.0),
            ("--ui-dialog-content-height".to_string(), 12.0),
        ],
    );
}

#[test]
fn floating_readiness_exposes_measurement_and_positioning_labels() {
    let measuring = FloatingReadiness::default();

    assert_eq!(measuring, FloatingReadiness::Measuring);
    assert_eq!(measuring.as_str(), "measuring");
    assert_eq!(measuring.positioning_state(), "unpositioned");
    assert!(!measuring.is_positioned());

    let ready = FloatingReadiness::from_is_positioned(true);
    assert_eq!(ready, FloatingReadiness::Ready);
    assert_eq!(ready.as_str(), "ready");
    assert_eq!(ready.positioning_state(), "positioned");
    assert!(ready.is_positioned());

    assert_eq!(
        FloatingReadiness::from_is_positioned(false),
        FloatingReadiness::Measuring,
    );

    let unpositioned = FloatingReadiness::unpositioned_style();
    assert!(unpositioned.contains("left: 0px"));
    assert!(unpositioned.contains("top: 0px"));
    assert!(unpositioned.contains("min-width: max-content"));
    assert!(unpositioned.contains("width: max-content"));
    assert!(unpositioned.contains("visibility: hidden"));
    assert!(unpositioned.contains("pointer-events: none"));

    assert_eq!(measuring.position_style(None), unpositioned);
    assert_eq!(ready.position_style(None), unpositioned);

    let placement = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_direction(Direction::Rtl)
        .with_side_offset(8.0)
        .with_align_offset(4.0)
        .with_available_space(Size::new(120.0, 80.0))
        .position(Rect::new(10.0, 20.0, 40.0, 16.0), Size::new(30.0, 12.0));
    let positioned = ready.position_style(Some(&placement));
    assert_eq!(
        positioned,
        "position: fixed; left: 0px; top: 0px; transform: translate(24px, 44px); visibility: visible; pointer-events: auto;",
    );
    let wrapper = placement.wrapper_style(FloatingReadiness::Ready, Some("50"));
    assert_eq!(
        wrapper,
        "position: fixed; left: 0px; top: 0px; transform: translate(24px, 44px); visibility: visible; pointer-events: auto; min-width: max-content; z-index: 50;",
    );
}

#[test]
fn geometry_vars_publish_css_values_and_compatibility_aliases() {
    let geometry = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_direction(Direction::Rtl)
        .with_side_offset(8.0)
        .with_align_offset(4.0)
        .with_available_space(Size::new(120.0, 80.0))
        .with_namespace("dialog")
        .geometry_vars(Rect::new(10.0, 20.0, 40.0, 16.0), Size::new(30.0, 12.0));

    assert_eq!(
        geometry.css_get("--ui-dialog-floating-x"),
        Some("24px".to_string())
    );
    assert_eq!(
        geometry.css_get("--ui-dialog-transform-origin-y"),
        Some("0px".to_string())
    );
    assert_eq!(geometry.transform_origin_css_value(), "26px 0px");
    assert_eq!(
        geometry.css_iter().collect::<Vec<_>>(),
        vec![
            ("--ui-dialog-floating-x".to_string(), "24px".to_string()),
            ("--ui-dialog-floating-y".to_string(), "44px".to_string()),
            (
                "--ui-dialog-transform-origin-x".to_string(),
                "26px".to_string(),
            ),
            (
                "--ui-dialog-transform-origin-y".to_string(),
                "0px".to_string(),
            ),
            ("--ui-dialog-available-width".to_string(), "120px".to_string()),
            ("--ui-dialog-available-height".to_string(), "36px".to_string()),
            ("--ui-dialog-anchor-width".to_string(), "40px".to_string()),
            ("--ui-dialog-anchor-height".to_string(), "16px".to_string()),
            ("--ui-dialog-content-width".to_string(), "30px".to_string()),
            ("--ui-dialog-content-height".to_string(), "12px".to_string()),
        ],
    );
    assert_eq!(
        geometry
            .compatibility_alias_iter("compat-popover", "trigger")
            .collect::<Vec<_>>(),
        vec![
            (
                "--compat-popover-content-transform-origin".to_string(),
                "26px 0px".to_string(),
            ),
            (
                "--compat-popover-content-available-width".to_string(),
                "120px".to_string(),
            ),
            (
                "--compat-popover-content-available-height".to_string(),
                "36px".to_string(),
            ),
            (
                "--compat-popover-trigger-width".to_string(),
                "40px".to_string(),
            ),
            (
                "--compat-popover-trigger-height".to_string(),
                "16px".to_string(),
            ),
        ],
    );
}

#[test]
fn floating_layers_flip_to_the_opposite_side_and_publish_runtime_arrow_geometry() {
    let layer = FloatingLayer::new(PlacementSide::Top)
        .with_align(PlacementAlign::Start)
        .with_side_offset(8.0)
        .with_namespace("tooltip");
    let placement = layer.position_with_available_size(
        Rect::new(24.0, 8.0, 120.0, 38.0),
        Size::new(184.0, 72.0),
        Size::new(240.0, 140.0),
    );

    assert_eq!(placement.side(), PlacementSide::Bottom);
    assert_eq!(placement.align(), PlacementAlign::Start);
    assert_eq!(placement.geometry().x(), 24.0);
    assert_eq!(placement.geometry().y(), 54.0);
    assert_eq!(placement.arrow().x(), Some(60.0));
    assert_eq!(placement.arrow().y(), None);
    assert!(!placement.arrow().hidden());
    assert!(!placement.reference_hidden());
}

#[test]
fn floating_layers_flip_left_right_collision() {
    let layer = FloatingLayer::new(PlacementSide::Left)
        .with_side_offset(4.0)
        .with_avoid_collisions(true);
    let placement = layer.position_with_available_size(
        Rect::new(10.0, 100.0, 50.0, 50.0),
        Size::new(80.0, 40.0),
        Size::new(300.0, 300.0),
    );

    assert_eq!(placement.side(), PlacementSide::Right);
    assert_eq!(placement.geometry().x(), 64.0);
}

#[test]
fn floating_layers_boundary_and_limit_shift_clamping() {
    let layer = FloatingLayer::new(PlacementSide::Top)
        .with_align(PlacementAlign::Start)
        .with_side_offset(5.0)
        .with_collision_padding(10.0)
        .with_sticky(StickyStrategy::Partial);

    let placement = layer.position_in_boundary(
        Rect::new(0.0, 100.0, 30.0, 30.0),
        Size::new(80.0, 40.0),
        Rect::new(0.0, 0.0, 200.0, 200.0),
    );

    assert_eq!(placement.geometry().x(), 10.0);
    assert_eq!(placement.geometry().y(), 55.0);
}

#[test]
fn floating_layers_rtl_inline_align_flip() {
    assert_eq!(
        resolve_inline_align(PlacementAlign::Start, Direction::Rtl),
        PlacementAlign::End
    );
    assert_eq!(
        resolve_inline_align(PlacementAlign::End, Direction::Rtl),
        PlacementAlign::Start
    );
    assert_eq!(
        resolve_inline_align(PlacementAlign::Center, Direction::Rtl),
        PlacementAlign::Center
    );
    assert_eq!(
        resolve_inline_align(PlacementAlign::Start, Direction::Ltr),
        PlacementAlign::Start
    );
}

#[test]
fn floating_layers_arrow_margin_and_hidden_guard() {
    let layer = FloatingLayer::new(PlacementSide::Bottom);
    let placement = layer.position_with_available_size(
        Rect::new(50.0, 20.0, 40.0, 20.0),
        Size::new(100.0, 30.0),
        Size::new(300.0, 300.0),
    );
    assert!(!placement.arrow().hidden());
    assert_eq!(placement.arrow().x(), Some(50.0));

    let narrow_placement = layer.position_with_available_size(
        Rect::new(50.0, 20.0, 20.0, 20.0),
        Size::new(20.0, 30.0),
        Size::new(300.0, 300.0),
    );
    assert!(narrow_placement.arrow().hidden());
    assert_eq!(narrow_placement.arrow().x(), None);
}

#[test]
fn floating_layers_hide_the_arrow_when_the_live_geometry_cannot_center_it() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Center)
        .with_side_offset(8.0);
    let placement = layer.position_with_available_size(
        Rect::new(0.0, 30.0, 16.0, 20.0),
        Size::new(100.0, 40.0),
        Size::new(120.0, 120.0),
    );

    assert_eq!(placement.side(), PlacementSide::Bottom);
    assert!(placement.arrow().hidden());
    assert_eq!(placement.arrow().x(), None);
    assert_eq!(placement.arrow().y(), None);
    assert!(!placement.reference_hidden());
}

#[test]
fn floating_layers_can_hide_when_the_reference_detaches_from_the_viewport() {
    let visible = FloatingLayer::new(PlacementSide::Bottom).position_with_available_size(
        Rect::new(24.0, -8.0, 120.0, 38.0),
        Size::new(184.0, 72.0),
        Size::new(240.0, 140.0),
    );
    let hidden = FloatingLayer::new(PlacementSide::Bottom)
        .with_hide_when_detached(true)
        .position_with_available_size(
            Rect::new(24.0, -80.0, 120.0, 38.0),
            Size::new(184.0, 72.0),
            Size::new(240.0, 140.0),
        );

    assert!(!visible.reference_hidden());
    assert!(hidden.reference_hidden());
    assert!(hidden.arrow().hidden());
    assert_eq!(hidden.arrow().x(), None);
    assert_eq!(hidden.arrow().y(), None);
}

#[test]
fn floating_layers_keep_attached_popovers_offscreen_with_their_anchor() {
    let placement = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(12.0)
        .position_with_available_size(
            Rect::new(24.0, -198.0, 120.0, 35.0),
            Size::new(184.0, 209.0),
            Size::new(1280.0, 720.0),
        );

    assert_eq!(placement.side(), PlacementSide::Bottom);
    assert!(placement.geometry().y() < 0.0);
    assert_eq!(placement.geometry().y(), -151.0);
    assert!(!placement.reference_hidden());
}

#[test]
fn compute_available_size_and_floating_layer_cover_all_four_sides_with_offset_and_padding() {
    let boundary = Rect::new(0.0, 0.0, 800.0, 600.0);
    let anchor = Rect::new(200.0, 150.0, 100.0, 40.0);
    let content = Size::new(120.0, 60.0);

    let bottom = FloatingLayer::new(PlacementSide::Bottom)
        .with_side_offset(10.0)
        .with_collision_padding(8.0)
        .position_in_boundary(anchor, content, boundary);
    assert_eq!(bottom.side(), PlacementSide::Bottom);
    assert_eq!(bottom.geometry().available_width(), 784.0);
    assert_eq!(bottom.geometry().available_height(), 392.0);

    let top = FloatingLayer::new(PlacementSide::Top)
        .with_side_offset(10.0)
        .with_collision_padding(8.0)
        .position_in_boundary(anchor, content, boundary);
    assert_eq!(top.side(), PlacementSide::Top);
    assert_eq!(top.geometry().available_width(), 784.0);
    assert_eq!(top.geometry().available_height(), 132.0);

    let right = FloatingLayer::new(PlacementSide::Right)
        .with_side_offset(10.0)
        .with_collision_padding(8.0)
        .position_in_boundary(anchor, content, boundary);
    assert_eq!(right.side(), PlacementSide::Right);
    assert_eq!(right.geometry().available_width(), 482.0);
    assert_eq!(right.geometry().available_height(), 584.0);

    let left = FloatingLayer::new(PlacementSide::Left)
        .with_side_offset(10.0)
        .with_collision_padding(8.0)
        .position_in_boundary(anchor, content, boundary);
    assert_eq!(left.side(), PlacementSide::Left);
    assert_eq!(left.geometry().available_width(), 182.0);
    assert_eq!(left.geometry().available_height(), 584.0);

    // Non-zero boundary origin is honored directly.
    let offset_avail = compute_available_size(
        PlacementSide::Bottom,
        PlacementAlign::Start,
        Direction::Ltr,
        Rect::new(100.0, 120.0, 80.0, 50.0),
        Rect::new(20.0, 30.0, 400.0, 300.0),
        8.0,
        true,
        false,
    );
    assert_eq!(offset_avail, Size::new(384.0, 202.0));
}

#[test]
fn compute_available_size_unshifted_alignment_in_ltr_and_rtl() {
    let boundary = Rect::new(0.0, 0.0, 400.0, 300.0);
    let anchor = Rect::new(100.0, 50.0, 60.0, 20.0);
    let content = Size::new(80.0, 40.0);

    let cases = [
        (Direction::Ltr, PlacementAlign::Start, 290.0),
        (Direction::Ltr, PlacementAlign::End, 150.0),
        (Direction::Ltr, PlacementAlign::Center, 240.0),
        (Direction::Rtl, PlacementAlign::Start, 150.0),
        (Direction::Rtl, PlacementAlign::End, 290.0),
        (Direction::Rtl, PlacementAlign::Center, 240.0),
    ];

    for (direction, align, expected_w) in cases {
        let placement = FloatingLayer::new(PlacementSide::Bottom)
            .with_align(align)
            .with_direction(direction)
            .with_side_offset(4.0)
            .with_collision_padding(10.0)
            .with_avoid_collisions(false)
            .position_in_boundary(anchor, content, boundary);
        assert_eq!(placement.geometry().available_width(), expected_w);
        assert_eq!(placement.geometry().available_height(), 216.0);
    }

    let side_anchor = Rect::new(50.0, 80.0, 40.0, 40.0);
    let side_content = Size::new(60.0, 60.0);
    let side_cases = [
        (PlacementAlign::Start, 210.0),
        (PlacementAlign::End, 110.0),
        (PlacementAlign::Center, 180.0),
    ];

    for (align, expected_h) in side_cases {
        let placement = FloatingLayer::new(PlacementSide::Right)
            .with_align(align)
            .with_collision_padding(10.0)
            .with_avoid_collisions(false)
            .position_in_boundary(side_anchor, side_content, boundary);
        assert_eq!(placement.geometry().available_width(), 300.0);
        assert_eq!(placement.geometry().available_height(), expected_h);
    }
}

#[test]
fn compute_available_size_caps_at_max_clip_and_floors_at_zero() {
    let boundary = Rect::new(0.0, 0.0, 800.0, 600.0);
    let content = Size::new(100.0, 40.0);

    // Anchor scrolled past opposite (top) edge: Bottom available height caps at max_clip_h (580).
    let scrolled_above = FloatingLayer::new(PlacementSide::Bottom)
        .with_side_offset(10.0)
        .with_collision_padding(10.0)
        .position_in_boundary(Rect::new(100.0, -100.0, 80.0, 30.0), content, boundary);
    assert_eq!(scrolled_above.geometry().available_width(), 780.0);
    assert_eq!(scrolled_above.geometry().available_height(), 580.0);

    // Anchor scrolled past opposite (bottom) edge: Top available height caps at max_clip_h (580).
    let scrolled_below_top = FloatingLayer::new(PlacementSide::Top)
        .with_side_offset(10.0)
        .with_collision_padding(10.0)
        .with_avoid_collisions(false)
        .position_in_boundary(Rect::new(100.0, 700.0, 80.0, 30.0), content, boundary);
    assert_eq!(scrolled_below_top.geometry().available_height(), 580.0);

    // Anchor completely past bottom edge: Bottom available height floors at 0.0.
    let past_bottom = FloatingLayer::new(PlacementSide::Bottom)
        .with_collision_padding(10.0)
        .with_avoid_collisions(false)
        .position_in_boundary(Rect::new(100.0, 620.0, 80.0, 30.0), content, boundary);
    assert_eq!(past_bottom.geometry().available_height(), 0.0);

    // Anchor completely past top edge: Top available height floors at 0.0.
    let past_top = FloatingLayer::new(PlacementSide::Top)
        .with_collision_padding(10.0)
        .with_avoid_collisions(false)
        .position_in_boundary(Rect::new(100.0, -50.0, 80.0, 30.0), content, boundary);
    assert_eq!(past_top.geometry().available_height(), 0.0);

    // Padding exceeding half boundary floors both axes at 0.0.
    let collapsed = compute_available_size(
        PlacementSide::Bottom,
        PlacementAlign::Start,
        Direction::Ltr,
        Rect::new(10.0, 10.0, 50.0, 50.0),
        boundary,
        500.0,
        true,
        false,
    );
    assert_eq!(collapsed, Size::new(0.0, 0.0));
}

#[test]
fn floating_layer_flipped_side_computes_available_size_for_resolved_side() {
    let boundary = Rect::new(0.0, 0.0, 400.0, 300.0);

    // Top flips to Bottom: available_height uses resolved Bottom side (292 - 56 = 236).
    let flipped_vertical = FloatingLayer::new(PlacementSide::Top)
        .with_side_offset(6.0)
        .with_collision_padding(8.0)
        .with_avoid_collisions(true)
        .position_in_boundary(
            Rect::new(50.0, 20.0, 100.0, 30.0),
            Size::new(120.0, 80.0),
            boundary,
        );
    assert_eq!(flipped_vertical.side(), PlacementSide::Bottom);
    assert_eq!(flipped_vertical.geometry().y(), 56.0);
    assert_eq!(flipped_vertical.geometry().available_width(), 384.0);
    assert_eq!(flipped_vertical.geometry().available_height(), 236.0);

    // Left flips to Right: available_width uses resolved Right side (392 - 60 = 332).
    let flipped_horizontal = FloatingLayer::new(PlacementSide::Left)
        .with_side_offset(4.0)
        .with_collision_padding(8.0)
        .with_avoid_collisions(true)
        .position_in_boundary(
            Rect::new(16.0, 100.0, 40.0, 30.0),
            Size::new(100.0, 40.0),
            boundary,
        );
    assert_eq!(flipped_horizontal.side(), PlacementSide::Right);
    assert_eq!(flipped_horizontal.geometry().x(), 60.0);
    assert_eq!(flipped_horizontal.geometry().available_width(), 332.0);
    assert_eq!(flipped_horizontal.geometry().available_height(), 284.0);
}

#[test]
fn grace_rect2d_corners_contains_and_from_rect() {
    let rect = Rect2D::new(10.0, 20.0, 100.0, 50.0);
    assert_eq!(rect.left(), 10.0);
    assert_eq!(rect.top(), 20.0);
    assert_eq!(rect.right(), 110.0);
    assert_eq!(rect.bottom(), 70.0);

    let corners = rect.corners();
    assert_eq!(
        corners,
        [
            Point2D::new(10.0, 20.0),
            Point2D::new(110.0, 20.0),
            Point2D::new(110.0, 70.0),
            Point2D::new(10.0, 70.0),
        ]
    );

    assert!(rect.contains_point(Point2D::new(50.0, 40.0)));
    assert!(rect.contains_point(Point2D::new(10.0, 20.0)));
    assert!(rect.contains_point(Point2D::new(110.0, 70.0)));
    assert!(!rect.contains_point(Point2D::new(9.9, 40.0)));
    assert!(!rect.contains_point(Point2D::new(110.1, 40.0)));

    let pure_rect = Rect::new(10.0, 20.0, 100.0, 50.0);
    let from_rect: Rect2D = pure_rect.into();
    assert_eq!(rect, from_rect);
}

#[test]
fn grace_convex_hull_and_is_point_in_polygon() {
    let points = [
        Point2D::new(0.0, 0.0),
        Point2D::new(10.0, 0.0),
        Point2D::new(10.0, 10.0),
        Point2D::new(0.0, 10.0),
        Point2D::new(5.0, 5.0),
    ];

    let hull = get_convex_hull(&points);
    assert_eq!(hull.len(), 4);

    assert!(is_point_in_polygon(Point2D::new(5.0, 5.0), &hull));
    assert!(is_point_in_polygon(Point2D::new(0.0, 5.0), &hull));
    assert!(!is_point_in_polygon(Point2D::new(15.0, 5.0), &hull));
    assert!(is_point_on_segment(
        Point2D::new(5.0, 0.0),
        Point2D::new(0.0, 0.0),
        Point2D::new(10.0, 0.0),
        1e-9
    ));
}

#[test]
fn grace_corridor_creation() {
    let trigger = Rect2D::new(100.0, 100.0, 100.0, 50.0);
    let tooltip = Rect2D::new(100.0, 160.0, 100.0, 50.0);

    let exit_point = Point2D::new(150.0, 151.0);
    assert_eq!(
        get_exit_side_from_rect(exit_point, &trigger),
        CardinalSide::Bottom
    );

    let padded = get_padded_exit_points(exit_point, CardinalSide::Bottom, 5.0);
    assert_eq!(padded.len(), 3);

    let corridor = create_grace_area(exit_point, &trigger, &tooltip, Some(5.0));
    assert!(corridor.len() >= 4);

    assert!(is_point_in_polygon(Point2D::new(150.0, 155.0), &corridor));
}

#[test]
fn coordinator_spec_preserving_registration_rename_merge_and_escape_epochs() {
    use alloc::string::String;

    use super::coordinator::{OverlayCoordinator, OverlayLayerSpec, OutsidePressPolicy};
    use super::dismiss::DismissBehavior;
    use crate::kernel::ChangeSource;

    let mut coord = OverlayCoordinator::new();
    let parent_spec = OverlayLayerSpec::new("dialog")
        .with_modal(true)
        .with_outside_press_policy(OutsidePressPolicy::Intentional);
    let s1 = coord.open_or_promote(parent_spec.clone());
    assert_eq!(coord.ensure_registered("dialog"), s1);
    assert_eq!(coord.spec("dialog"), Some(&parent_spec));

    let child_spec = OverlayLayerSpec::new("popover")
        .with_parent(Some("dialog"))
        .with_escape_behavior(DismissBehavior::DeferOtherwiseIgnore)
        .with_outside_press_behavior(DismissBehavior::DeferOtherwiseIgnore);
    coord.open_or_promote(child_spec);

    // DeferOtherwiseIgnore walks ancestor without dismissing child.
    let esc = coord.handle_escape();
    assert_eq!(esc.dismissed_layers(), &[String::from("dialog")]);
    assert!(esc.consumed);

    // promote_or_open preserves existing spec.
    coord.promote_or_open("dialog");
    assert_eq!(coord.spec("dialog"), Some(&parent_spec));
    assert!(coord.is_topmost("dialog"));

    // rename_layer merges branches when target already exists.
    assert!(coord.register_branch("popover", "popover-branch"));
    assert!(coord.rename_layer("popover", "dialog"));
    assert!(coord.contains_in_tree("dialog", "popover-branch"));

    // Path-aware containment + Sloppy double-fire suppression.
    let mut sloppy = OverlayCoordinator::new();
    sloppy.open_or_promote(OverlayLayerSpec::new("menu"));
    assert!(sloppy.register_branch("menu", "menu-trigger"));
    assert!(sloppy.contains_path_in_tree(
        "menu",
        &[String::from("leaf-span"), String::from("menu-trigger")]
    ));
    let pd = sloppy.handle_pointer_down_path(&[String::from("outside-btn")]);
    assert_eq!(pd.dismissed_layers(), &[String::from("menu")]);
    let clk = sloppy.handle_outside_click_path(&[String::from("outside-btn")], ChangeSource::Mouse);
    assert!(clk.is_empty());
    assert!(clk.suppressed);

    // Synchronous Escape epoch lifecycle.
    assert!(!coord.is_escape_consumed());
    let e1 = coord.begin_escape_event();
    assert_eq!(coord.mark_escape_consumed(), e1);
    assert!(coord.is_escape_consumed());
    let e2 = coord.begin_escape_event();
    assert_ne!(e1, e2);
    assert!(!coord.is_escape_consumed());
    assert!(!coord.reset_escape_consumed_if_epoch(e1));
    assert_eq!(coord.mark_escape_consumed(), e2);
    assert!(coord.reset_escape_consumed_if_epoch(e2));
    assert!(!coord.is_escape_consumed());

    // DismissBehavior round-trip.
    for (b, s, d, bub) in [
        (DismissBehavior::Close, "close", true, false),
        (
            DismissBehavior::DeferOtherwiseClose,
            "defer-otherwise-close",
            true,
            true,
        ),
        (
            DismissBehavior::DeferOtherwiseIgnore,
            "defer-otherwise-ignore",
            false,
            true,
        ),
        (DismissBehavior::Ignore, "ignore", false, false),
    ] {
        assert_eq!(b.as_str(), s);
        assert_eq!(b.to_flags(), (d, bub));
        assert_eq!(DismissBehavior::from_flags(d, bub), b);
    }
}

#[test]
fn close_focus_location_and_focus_return_mode_policies() {
    assert!(CloseFocusLocation::Inside.allows_restore());
    assert!(CloseFocusLocation::LostToBody.allows_restore());
    assert!(!CloseFocusLocation::Outside.allows_restore());

    assert_eq!(FocusReturnMode::default(), FocusReturnMode::Immediate);

    // Exhaustive truth table for FocusReturnMode::from_outside_press(is_pointer_down, target_focusable, consumed).
    assert_eq!(
        FocusReturnMode::from_outside_press(false, false, false),
        FocusReturnMode::Immediate
    );
    assert_eq!(
        FocusReturnMode::from_outside_press(false, false, true),
        FocusReturnMode::Immediate
    );
    assert_eq!(
        FocusReturnMode::from_outside_press(false, true, false),
        FocusReturnMode::Never
    );
    assert_eq!(
        FocusReturnMode::from_outside_press(false, true, true),
        FocusReturnMode::Immediate
    );
    assert_eq!(
        FocusReturnMode::from_outside_press(true, false, false),
        FocusReturnMode::Later
    );
    assert_eq!(
        FocusReturnMode::from_outside_press(true, false, true),
        FocusReturnMode::Later
    );
    assert_eq!(
        FocusReturnMode::from_outside_press(true, true, false),
        FocusReturnMode::Never
    );
    assert_eq!(
        FocusReturnMode::from_outside_press(true, true, true),
        FocusReturnMode::Later
    );
}

#[test]
fn focus_return_candidates_respect_location_mode_priority_and_history_fallback() {
    let mut history = FocusHistory::new();
    history.push("hist-old");
    history.push("hist-disabled");
    history.push("hist-live");

    let base = FocusReturnCandidates::new()
        .with_before(Some("before"))
        .with_upstream(Some("upstream"))
        .with_return_trigger(Some("return-trigger"))
        .with_neighbour(Some("neighbour"))
        .with_trigger(Some("trigger"));

    // Inside and LostToBody both allow ambient restoration; default (opened_without_trigger == false)
    // prefers return_trigger -> before -> upstream -> neighbour -> trigger.
    assert_eq!(
        base.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |_| true,
        ),
        Some("return-trigger")
    );
    assert_eq!(
        base.resolve(
            CloseFocusLocation::LostToBody,
            FocusReturnMode::Immediate,
            Some(&history),
            |_| true,
        ),
        Some("return-trigger")
    );

    // Outside blocks ambient restoration when explicit is absent.
    assert_eq!(
        base.resolve(
            CloseFocusLocation::Outside,
            FocusReturnMode::Immediate,
            Some(&history),
            |_| true,
        ),
        None
    );

    // Explicit target overrides Outside location, unless FocusReturnMode::Never is set.
    let with_explicit = base.clone().with_explicit(Some("explicit"));
    assert_eq!(
        with_explicit.resolve(
            CloseFocusLocation::Outside,
            FocusReturnMode::Immediate,
            Some(&history),
            |_| true,
        ),
        Some("explicit")
    );
    assert_eq!(
        with_explicit.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Never,
            Some(&history),
            |_| true,
        ),
        None
    );
    assert_eq!(
        with_explicit.resolve(
            CloseFocusLocation::Outside,
            FocusReturnMode::Never,
            Some(&history),
            |_| true,
        ),
        None
    );

    // Ineligible explicit target on Outside does not fall through to ambient chain.
    assert_eq!(
        with_explicit.resolve(
            CloseFocusLocation::Outside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| *id != "explicit",
        ),
        None
    );

    // opened_without_trigger == false exact skip chain:
    // return_trigger -> before -> upstream -> neighbour -> trigger -> history.
    assert_eq!(
        base.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| *id != "return-trigger",
        ),
        Some("before")
    );
    assert_eq!(
        base.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| !matches!(*id, "return-trigger" | "before"),
        ),
        Some("upstream")
    );
    assert_eq!(
        base.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| !matches!(*id, "return-trigger" | "before" | "upstream"),
        ),
        Some("neighbour")
    );
    assert_eq!(
        base.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| !matches!(*id, "return-trigger" | "before" | "upstream" | "neighbour"),
        ),
        Some("trigger")
    );
    assert_eq!(
        base.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| !matches!(
                *id,
                "return-trigger" | "before" | "upstream" | "neighbour" | "trigger" | "hist-live"
                    | "hist-disabled"
            ),
        ),
        Some("hist-old")
    );

    // opened_without_trigger == true exact priority order:
    // before -> upstream -> return_trigger -> neighbour -> trigger -> history.
    let triggerless = base.with_opened_without_trigger(true);
    assert_eq!(
        triggerless.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |_| true,
        ),
        Some("before")
    );
    assert_eq!(
        triggerless.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| *id != "before",
        ),
        Some("upstream")
    );
    assert_eq!(
        triggerless.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| !matches!(*id, "before" | "upstream"),
        ),
        Some("return-trigger")
    );
    assert_eq!(
        triggerless.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| !matches!(*id, "before" | "upstream" | "return-trigger"),
        ),
        Some("neighbour")
    );
    assert_eq!(
        triggerless.resolve(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&history),
            |id| !matches!(*id, "before" | "upstream" | "return-trigger" | "neighbour"),
        ),
        Some("trigger")
    );
    assert_eq!(
        triggerless.resolve(
            CloseFocusLocation::LostToBody,
            FocusReturnMode::UnlessMoved,
            Some(&history),
            |id| !matches!(
                *id,
                "before" | "upstream" | "return-trigger" | "neighbour" | "trigger"
            ),
        ),
        Some("hist-live")
    );
}

#[test]
fn focus_scope_resolve_restore_focus_with_location_end_to_end() {
    let mut history = FocusHistory::new();
    history.push("hist-entry");

    let mut scope = FocusScope::new("dialog-root");
    assert!(!scope.opened_without_trigger());
    assert_eq!(scope.upstream_return_target(), None);

    scope.capture_restore_target(Some("trigger-btn"));
    scope.set_upstream_return_target(Some("parent-trigger"));
    assert_eq!(scope.upstream_return_target(), Some(&"parent-trigger"));
    assert!(scope.focus("dialog-root"));

    // Standard trigger-opened scope prefers restore_focus_to over before/upstream.
    assert_eq!(
        scope.resolve_restore_focus_with_location(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&"external-before"),
            Some(&"neighbour-btn"),
            Some(&history),
            |_| true,
        ),
        Some("trigger-btn")
    );

    // Triggerless scope prefers before -> upstream -> restore_focus_to -> neighbour -> history -> last_focused.
    scope.set_opened_without_trigger(true);
    assert!(scope.opened_without_trigger());
    assert_eq!(
        scope.resolve_restore_focus_with_location(
            CloseFocusLocation::LostToBody,
            FocusReturnMode::Later,
            Some(&"external-before"),
            Some(&"neighbour-btn"),
            Some(&history),
            |_| true,
        ),
        Some("external-before")
    );
    assert_eq!(
        scope.resolve_restore_focus_with_location(
            CloseFocusLocation::LostToBody,
            FocusReturnMode::Immediate,
            Some(&"external-before"),
            Some(&"neighbour-btn"),
            Some(&history),
            |id| *id != "external-before",
        ),
        Some("parent-trigger")
    );

    // Falls back to last_focused when candidate chain and history are exhausted and restore is allowed.
    assert_eq!(
        scope.resolve_restore_focus_with_location(
            CloseFocusLocation::Inside,
            FocusReturnMode::Immediate,
            Some(&"external-before"),
            Some(&"neighbour-btn"),
            Some(&history),
            |id| *id == "dialog-root",
        ),
        Some("dialog-root")
    );

    // Outside blocks ambient candidates and last_focused fallback.
    assert_eq!(
        scope.resolve_restore_focus_with_location(
            CloseFocusLocation::Outside,
            FocusReturnMode::Immediate,
            Some(&"external-before"),
            Some(&"neighbour-btn"),
            Some(&history),
            |_| true,
        ),
        None
    );

    // Explicit return focus overrides Outside, but FocusReturnMode::Never still suppresses it.
    scope.set_explicit_return_focus(Some("explicit-target"));
    assert_eq!(
        scope.resolve_restore_focus_with_location(
            CloseFocusLocation::Outside,
            FocusReturnMode::Immediate,
            Some(&"external-before"),
            Some(&"neighbour-btn"),
            Some(&history),
            |_| true,
        ),
        Some("explicit-target")
    );
    assert_eq!(
        scope.resolve_restore_focus_with_location(
            CloseFocusLocation::Inside,
            FocusReturnMode::Never,
            Some(&"external-before"),
            Some(&"neighbour-btn"),
            Some(&history),
            |_| true,
        ),
        None
    );
}

#[test]
fn nested_overlay_state_tracks_dialog_and_drawer_counts_and_backdrop_policy() {
    let mut nested = NestedOverlayState::new(true);
    assert!(nested.is_nested());
    assert!(nested.is_topmost());
    assert!(!nested.has_nested_open());
    assert!(!nested.has_nested_open_dialog());
    assert!(!nested.has_nested_open_drawer());
    assert!(!nested.should_render_backdrop(false));
    assert!(nested.should_render_backdrop(true));

    // Ignored when closed and unmounted.
    assert!(!nested.on_nested_dialog_open(2, 1, false));
    assert!(!nested.on_nested_drawer_open(1, false));
    assert!(nested.is_topmost());
    assert_eq!(nested.nested_open_dialog_count(), 0);
    assert_eq!(nested.nested_open_drawer_count(), 0);

    // Accepted when open or mounted.
    assert!(nested.on_nested_dialog_open(2, 1, true));
    assert!(!nested.is_topmost());
    assert!(nested.has_nested_open());
    assert!(nested.has_nested_open_dialog());
    assert!(nested.has_nested_open_drawer());
    assert_eq!(nested.nested_open_dialog_count(), 2);
    assert_eq!(nested.nested_open_drawer_count(), 1);
    assert_eq!(nested.parent_counts_to_report(true, false), (3, 1));
    assert_eq!(nested.parent_counts_to_report(true, true), (3, 2));
    assert_eq!(nested.parent_counts_to_report(false, true), (0, 0));

    // Closing dialogs decrements saturating at 0; drawer-only nesting keeps topmost false.
    nested.on_nested_dialog_close();
    assert_eq!(nested.nested_open_dialog_count(), 1);
    nested.on_nested_dialog_close();
    nested.on_nested_dialog_close();
    assert_eq!(nested.nested_open_dialog_count(), 0);
    assert!(!nested.has_nested_open_dialog());
    assert!(nested.has_nested_open_drawer());
    assert!(nested.has_nested_open());
    assert!(!nested.is_topmost());

    // Drawer open/close notifications.
    assert!(nested.on_nested_drawer_open(2, true));
    assert_eq!(nested.nested_open_drawer_count(), 2);
    nested.on_nested_drawer_close();
    assert_eq!(nested.nested_open_drawer_count(), 1);
    nested.on_nested_drawer_close();
    nested.on_nested_drawer_close();
    assert_eq!(nested.nested_open_drawer_count(), 0);
    assert!(nested.is_topmost());
    assert!(!nested.has_nested_open());

    // Reset clears both counters.
    assert!(nested.on_nested_dialog_open(1, 2, true));
    nested.reset_nested_counts();
    assert!(nested.is_topmost());
    assert!(!nested.has_nested_open());
    assert_eq!(nested.nested_open_dialog_count(), 0);
    assert_eq!(nested.nested_open_drawer_count(), 0);

    // Non-nested root renders backdrop without force_render.
    nested.set_nested(false);
    assert!(!nested.is_nested());
    assert!(nested.should_render_backdrop(false));
}
