use alloc::vec;

use crate::{
    foundation::{
        overlay::PresenceState,
        shared::ScopeHandle,
        state::DataState,
    },
    kernel::{KeyModifiers, NavKey},
};

use super::{
    DrawerDef, DrawerDirection, DrawerDragPhysics, DrawerDragReleaseInput, DrawerHandleAction,
    DrawerHandleKeyIntent, DrawerMode, DrawerOpenChangeReason, DrawerOutletAttributes,
    DrawerReleaseDecision, DrawerSnapContext, DrawerSnapPoint, DrawerSnapPointChangeReason,
    DrawerState, DrawerVelocityTracker, choose_snap_target, evaluate_drag_release, find_snap_index,
    is_snap_at_or_below, resolve_snap_points, rubber_band, rubber_band_dampen, rubber_band_inverse,
    rubber_band_slope, step_snap_index,
};

#[test]
fn direction_axes_and_dismiss_signs() {
    assert!(DrawerDirection::Bottom.is_vertical());
    assert!(DrawerDirection::Top.is_vertical());
    assert!(DrawerDirection::Left.is_horizontal());
    assert!(DrawerDirection::Right.is_horizontal());

    assert_eq!(DrawerDirection::Bottom.dismiss_sign(), 1.0);
    assert_eq!(DrawerDirection::Top.dismiss_sign(), -1.0);
    assert_eq!(DrawerDirection::Right.dismiss_sign(), 1.0);
    assert_eq!(DrawerDirection::Left.dismiss_sign(), -1.0);
    assert_eq!(DrawerDirection::Bottom.expand_sign(), -1.0);
}

#[test]
fn snap_point_parsing_and_formatting() {
    assert_eq!(
        DrawerSnapPoint::parse("content"),
        Some(DrawerSnapPoint::Content)
    );
    assert_eq!(
        DrawerSnapPoint::parse("0.5"),
        Some(DrawerSnapPoint::Fraction(0.5))
    );
    assert_eq!(
        DrawerSnapPoint::parse("240"),
        Some(DrawerSnapPoint::Pixels(240.0))
    );
    assert_eq!(
        DrawerSnapPoint::parse("240px"),
        Some(DrawerSnapPoint::Pixels(240.0))
    );
    assert_eq!(
        DrawerSnapPoint::parse("50%"),
        Some(DrawerSnapPoint::Percent(50.0))
    );
    assert_eq!(
        DrawerSnapPoint::parse("16rem"),
        Some(DrawerSnapPoint::Rem(16.0))
    );
    assert_eq!(DrawerSnapPoint::parse(""), None);
    assert_eq!(DrawerSnapPoint::parse("invalid"), None);

    assert_eq!(DrawerSnapPoint::Content.id(), "content");
    assert_eq!(DrawerSnapPoint::Fraction(0.5).id(), "0.5");
    assert_eq!(DrawerSnapPoint::Pixels(240.0).id(), "240px");
    assert_eq!(DrawerSnapPoint::Percent(50.0).id(), "50%");
    assert_eq!(DrawerSnapPoint::Rem(16.0).id(), "16rem");
}

#[test]
fn resolve_snap_points_sorts_caps_and_merges_within_one_pixel() {
    let ctx = DrawerSnapContext::new(800.0, 600.0).with_root_font_size(16.0);
    let points = [
        DrawerSnapPoint::Fraction(1.0), // 800 -> capped to 600
        DrawerSnapPoint::Rem(10.0),     // 160
        DrawerSnapPoint::Pixels(160.4), // within 1px of 160 -> merges, later id wins
        DrawerSnapPoint::Percent(50.0), // 400
        DrawerSnapPoint::Content,       // 600 -> merges with Fraction(1.0), later id wins
    ];

    let resolved = resolve_snap_points(&points, ctx);
    assert_eq!(resolved.len(), 3);

    assert_eq!(resolved[0].id(), "160.4px");
    assert_eq!(resolved[0].ids(), &["10rem", "160.4px"]);
    assert!((resolved[0].extent() - 160.4).abs() < 1e-6);

    assert_eq!(resolved[1].id(), "50%");
    assert!((resolved[1].extent() - 400.0).abs() < 1e-6);

    assert_eq!(resolved[2].id(), "content");
    assert_eq!(resolved[2].ids(), &["1", "content"]);
    assert!((resolved[2].extent() - 600.0).abs() < 1e-6);

    // Merged snap points still resolve to the same index.
    assert_eq!(
        find_snap_index(&resolved, Some(&DrawerSnapPoint::Rem(10.0))),
        Some(0)
    );
    assert_eq!(
        find_snap_index(&resolved, Some(&DrawerSnapPoint::Fraction(1.0))),
        Some(2)
    );
    assert!(is_snap_at_or_below(
        &resolved,
        Some(&DrawerSnapPoint::Rem(10.0)),
        Some(&DrawerSnapPoint::Percent(50.0)),
    ));
    assert!(!is_snap_at_or_below(
        &resolved,
        Some(&DrawerSnapPoint::Content),
        Some(&DrawerSnapPoint::Percent(50.0)),
    ));
}

#[test]
fn resolve_snap_points_guards_zero_content_and_deduplicates_ids() {
    let zero_ctx = DrawerSnapContext::new(800.0, 0.0);
    assert!(resolve_snap_points(&[DrawerSnapPoint::Fraction(0.5)], zero_ctx).is_empty());

    let neg_ctx = DrawerSnapContext::new(800.0, -10.0);
    assert!(resolve_snap_points(&[DrawerSnapPoint::Content], neg_ctx).is_empty());

    let nan_ctx = DrawerSnapContext::new(800.0, f64::NAN);
    assert!(resolve_snap_points(&[DrawerSnapPoint::Content], nan_ctx).is_empty());

    // Duplicate snap points must not produce duplicate IDs in `ids`.
    let ctx = DrawerSnapContext::new(1000.0, 800.0);
    let resolved = resolve_snap_points(
        &[
            DrawerSnapPoint::Fraction(0.5),
            DrawerSnapPoint::Fraction(0.5),
            DrawerSnapPoint::Percent(50.0),
            DrawerSnapPoint::Percent(50.0),
        ],
        ctx,
    );
    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved[0].ids(), &["0.5", "50%"]);
    assert_eq!(resolved[0].id(), "50%");
}

#[test]
fn step_snap_index_handles_all_actions() {
    assert_eq!(step_snap_index(Some(0), 0, DrawerHandleAction::Cycle), None);
    assert_eq!(
        step_snap_index(Some(0), 3, DrawerHandleAction::Cycle),
        Some(1)
    );
    assert_eq!(
        step_snap_index(Some(2), 3, DrawerHandleAction::Cycle),
        Some(0)
    );
    assert_eq!(
        step_snap_index(Some(2), 3, DrawerHandleAction::Expand),
        Some(2)
    );
    assert_eq!(
        step_snap_index(Some(0), 3, DrawerHandleAction::Expand),
        Some(1)
    );
    assert_eq!(
        step_snap_index(Some(0), 3, DrawerHandleAction::Collapse),
        Some(0)
    );
    assert_eq!(
        step_snap_index(Some(2), 3, DrawerHandleAction::Collapse),
        Some(1)
    );
    assert_eq!(
        step_snap_index(Some(1), 3, DrawerHandleAction::First),
        Some(0)
    );
    assert_eq!(
        step_snap_index(Some(1), 3, DrawerHandleAction::Last),
        Some(2)
    );
}

#[test]
fn rubber_band_dampening_is_monotonic_bounded_and_invertible() {
    let physics = DrawerDragPhysics::ios_default();
    assert_eq!(rubber_band_dampen(0.0, &physics), 0.0);

    let d1 = rubber_band(10.0, 24.0, 0.55);
    let d2 = rubber_band(50.0, 24.0, 0.55);
    let d3 = rubber_band(500.0, 24.0, 0.55);
    assert!(d1 > 0.0 && d1 < d2 && d2 < d3 && d3 < 24.0);

    let recovered = rubber_band_inverse(d2, 24.0, 0.55);
    assert!((recovered - 50.0).abs() < 1e-6);

    let slope = rubber_band_slope(10.0, 24.0, 0.55);
    assert!(slope > 0.0 && slope < 1.0);

    assert!(rubber_band_dampen(-40.0, &physics) < 0.0);
    assert!(rubber_band_dampen(40.0, &physics) > 0.0);
}

#[test]
fn evaluate_drag_release_unified_single_snap_midpoint_fling_and_attempt_dismiss() {
    let physics = DrawerDragPhysics::ios_default();

    // Small slow drag (below 50% midpoint of 400 = 200) springs back.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 120.0,
            velocity_px_per_ms: 0.0,
            dismissible: true,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::SpringBack
    );

    // Drag past 50% midpoint (220 > 200) dismisses under unified choose_snap_target.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 220.0,
            velocity_px_per_ms: 0.0,
            dismissible: true,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::Dismiss
    );

    // Fast downward fling dismisses even before midpoint.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 20.0,
            velocity_px_per_ms: 0.8,
            dismissible: true,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::Dismiss
    );

    // Downward fling from expanded negative drag_offset_px dismisses under unified choose_snap_target.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: -10.0,
            velocity_px_per_ms: 5.0,
            dismissible: true,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::Dismiss
    );

    // Non-dismissible fast downward swipe returns AttemptDismiss.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 15.0,
            velocity_px_per_ms: 2.0,
            dismissible: false,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::AttemptDismiss
    );

    // Non-dismissible small slow drag springs back (not a dismiss attempt).
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 5.0,
            velocity_px_per_ms: 0.0,
            dismissible: false,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::SpringBack
    );
}

#[test]
fn evaluate_drag_release_guards_nan_and_infinity_velocity_and_extent() {
    let physics = DrawerDragPhysics::ios_default();
    let ctx = DrawerSnapContext::new(1000.0, 900.0);
    let resolved = resolve_snap_points(
        &[
            DrawerSnapPoint::Fraction(0.25),
            DrawerSnapPoint::Fraction(0.5),
            DrawerSnapPoint::Fraction(0.9),
        ],
        ctx,
    );

    // choose_snap_target guards non-finite extent and velocity.
    assert_eq!(
        choose_snap_target(f64::NAN, 1.0, &[0.0, 400.0], 0.99, 0.5, true),
        None
    );
    assert_eq!(
        choose_snap_target(f64::INFINITY, 1.0, &[0.0, 400.0], 0.99, 0.5, true),
        None
    );
    assert_eq!(
        choose_snap_target(380.0, f64::NAN, &[0.0, 400.0], 0.99, 0.5, true),
        Some(1)
    );
    assert_eq!(
        choose_snap_target(380.0, f64::INFINITY, &[0.0, 400.0], 0.99, 0.5, true),
        Some(1)
    );
    assert_eq!(
        choose_snap_target(380.0, f64::NEG_INFINITY, &[0.0, 400.0], 0.99, 0.5, true),
        Some(1)
    );

    // Single-snap: NaN/Inf velocity near open extent must SpringBack, never Dismiss.
    for bad_vel in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            evaluate_drag_release(DrawerDragReleaseInput {
                active_extent_px: 400.0,
                drag_offset_px: 10.0,
                velocity_px_per_ms: bad_vel,
                dismissible: true,
                resolved_snaps: &[],
                physics,
            }),
            DrawerReleaseDecision::SpringBack
        );
    }

    // Multi-snap: NaN/Inf velocity at 500px stays at 500px (index 1), never collapses/dismisses.
    for bad_vel in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            evaluate_drag_release(DrawerDragReleaseInput {
                active_extent_px: 500.0,
                drag_offset_px: 10.0,
                velocity_px_per_ms: bad_vel,
                dismissible: true,
                resolved_snaps: &resolved,
                physics,
            }),
            DrawerReleaseDecision::SnapTo {
                index: 1,
                point: DrawerSnapPoint::Fraction(0.5),
            }
        );
    }

    // Non-finite extent or drag_offset returns SpringBack.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: f64::NAN,
            drag_offset_px: 0.0,
            velocity_px_per_ms: 1.0,
            dismissible: true,
            resolved_snaps: &resolved,
            physics,
        }),
        DrawerReleaseDecision::SpringBack
    );
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: f64::INFINITY,
            velocity_px_per_ms: 1.0,
            dismissible: true,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::SpringBack
    );
}

#[test]
fn evaluate_drag_release_multi_snap_skip_policy_and_non_dismissible() {
    let ctx = DrawerSnapContext::new(1000.0, 900.0);
    let resolved = resolve_snap_points(
        &[
            DrawerSnapPoint::Fraction(0.25), // 250
            DrawerSnapPoint::Fraction(0.5),  // 500
            DrawerSnapPoint::Fraction(0.9),  // 900
        ],
        ctx,
    );
    let mut physics = DrawerDragPhysics::ios_default();

    // Fling upward from 250 with skip_snap_points = true jumps to 900.
    // Projected extent = 300 + 5.0 * 0.99 / 0.01 = 795 -> nearest snap is 900.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 250.0,
            drag_offset_px: -50.0,
            velocity_px_per_ms: -5.0,
            dismissible: true,
            resolved_snaps: &resolved,
            physics,
        }),
        DrawerReleaseDecision::SnapTo {
            index: 2,
            point: DrawerSnapPoint::Fraction(0.9),
        }
    );

    // With skip_snap_points = false, the same fling stops at the next snap (500).
    physics.skip_snap_points = false;
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 250.0,
            drag_offset_px: -50.0,
            velocity_px_per_ms: -5.0,
            dismissible: true,
            resolved_snaps: &resolved,
            physics,
        }),
        DrawerReleaseDecision::SnapTo {
            index: 1,
            point: DrawerSnapPoint::Fraction(0.5),
        }
    );

    // Fling downward from 250 dismisses when dismissible.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 250.0,
            drag_offset_px: 40.0,
            velocity_px_per_ms: 1.5,
            dismissible: true,
            resolved_snaps: &resolved,
            physics,
        }),
        DrawerReleaseDecision::Dismiss
    );

    // Non-dismissible fast downward fling from 250 emits AttemptDismiss.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 250.0,
            drag_offset_px: 10.0,
            velocity_px_per_ms: 2.0,
            dismissible: false,
            resolved_snaps: &resolved,
            physics,
        }),
        DrawerReleaseDecision::AttemptDismiss
    );
}

#[test]
fn velocity_tracker_computes_linear_quadratic_horizon_stale_and_clamp() {
    let mut tracker = DrawerVelocityTracker::new();
    assert!(tracker.is_empty());
    assert_eq!(tracker.velocity_at(100.0), 0.0);

    // Single sample -> 0.0
    tracker.push(10.0, 100.0);
    assert_eq!(tracker.len(), 1);
    assert_eq!(tracker.velocity_at(100.0), 0.0);

    // 2 samples (linear): 20px over 10ms = 2.0 px/ms
    tracker.push(30.0, 110.0);
    assert!((tracker.velocity_at(110.0) - 2.0).abs() < 1e-6);

    // Stale sample (> 40ms after newest 110.0) -> 0.0
    assert_eq!(tracker.velocity_at(151.0), 0.0);
    // Just within stale window (150.0 - 110.0 == 40.0) -> still valid
    assert!((tracker.velocity_at(150.0) - 2.0).abs() < 1e-6);

    // Non-finite and non-increasing timestamps ignored.
    tracker.push(f64::NAN, 120.0);
    tracker.push(50.0, f64::INFINITY);
    tracker.push(50.0, 110.0);
    tracker.push(50.0, 105.0);
    assert_eq!(tracker.len(), 2);

    // Quadratic fit (>= 4 samples) across 70ms horizon:
    // Old slow drift before horizon (t = 0..20) should be excluded once newest is at t = 150.
    tracker.reset();
    assert!(tracker.is_empty());
    tracker.push(0.0, 0.0);
    tracker.push(1.0, 20.0);
    // Constant velocity 1.5 px/ms over t = 100..150 (all within 70ms horizon of t = 150)
    tracker.push(100.0, 100.0);
    tracker.push(115.0, 110.0);
    tracker.push(130.0, 120.0);
    tracker.push(145.0, 130.0);
    tracker.push(160.0, 140.0);
    tracker.push(175.0, 150.0);
    let v = tracker.velocity_at(155.0);
    assert!((v - 1.5).abs() < 1e-6, "expected ~1.5 px/ms, got {v}");

    // Clamping to [-max_speed, max_speed] (default 8.0 px/ms)
    tracker.reset();
    for i in 0..25 {
        let t = (i as f64) * 2.0;
        let x = t * 25.0; // 25 px/ms -> clamped to 8.0
        tracker.push(x, t);
    }
    assert_eq!(tracker.len(), 20);
    assert_eq!(tracker.velocity_at(48.0), 8.0);
}

#[test]
fn handle_key_intent_nav_key_and_modifier_rejection() {
    let none = KeyModifiers::none();
    let shift = KeyModifiers { shift: true, ..none };
    let ctrl = KeyModifiers { ctrl: true, ..none };
    let alt = KeyModifiers { alt: true, ..none };
    let meta = KeyModifiers { meta: true, ..none };

    assert_eq!(
        DrawerHandleKeyIntent::from_nav_key(NavKey::ArrowUp, none),
        Some(DrawerHandleKeyIntent::ArrowUp)
    );
    assert_eq!(
        DrawerHandleKeyIntent::from_nav_key(NavKey::ArrowDown, shift),
        Some(DrawerHandleKeyIntent::ArrowDown)
    );
    assert_eq!(
        DrawerHandleKeyIntent::from_nav_key(NavKey::Home, none),
        Some(DrawerHandleKeyIntent::Home)
    );
    assert_eq!(
        DrawerHandleKeyIntent::from_nav_key(NavKey::End, none),
        Some(DrawerHandleKeyIntent::End)
    );
    assert_eq!(
        DrawerHandleKeyIntent::from_nav_key(NavKey::Enter, none),
        None
    );

    // Alt / Ctrl / Meta must be rejected.
    for mods in [ctrl, alt, meta] {
        assert_eq!(
            DrawerHandleKeyIntent::from_nav_key(NavKey::ArrowUp, mods),
            None
        );
        assert_eq!(DrawerHandleKeyIntent::from_key_str("ArrowUp", mods), None);
    }

    assert_eq!(
        DrawerHandleKeyIntent::from_key_str("ArrowLeft", none),
        Some(DrawerHandleKeyIntent::ArrowLeft)
    );
    assert_eq!(
        DrawerHandleKeyIntent::from_key_str("ArrowRight", none),
        Some(DrawerHandleKeyIntent::ArrowRight)
    );
    assert_eq!(DrawerHandleKeyIntent::from_key_str("Unknown", none), None);
}

#[test]
fn drawer_state_lifecycle_nested_reset_reopen_and_outlet() {
    let def = DrawerDef::new()
        .with_direction(DrawerDirection::Bottom)
        .with_mode(DrawerMode::Modal)
        .with_should_scale_background(true)
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.3),
            DrawerSnapPoint::Fraction(0.8),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.3)))
        .with_modal_above(Some(DrawerSnapPoint::Fraction(0.3)))
        .with_nested(true);

    let mut state = DrawerState::new(ScopeHandle::root("drawer"), def, true);
    state.resolve_snaps(DrawerSnapContext::new(1000.0, 800.0));

    // Focus guards wired from DrawerRelationships.
    assert_eq!(
        state.focus_guard_before_id(),
        state.relationships().focus_guard_before_id()
    );
    assert_eq!(
        state.focus_guard_after_id(),
        state.relationships().focus_guard_after_id()
    );
    assert_eq!(state.presence().state(), PresenceState::Mounted);

    // At 0.3 (<= modal_above), drawer is interactive and non-modal; lifecycle reflects this.
    assert!(state.is_interactive());
    assert!(!state.is_modal());
    assert!(!state.dismiss_layer().is_modal());

    // Nested open count updates while open.
    state.set_nested_open_count(2);
    assert_eq!(state.nested_open_count(), 2);
    assert!(state.has_nested_open());
    assert!(!state.nested_state().is_topmost());

    // Outlet attributes at 0.3 (min snap = 300, max snap = 800).
    let outlet_low = state.outlet(state.relationships());
    assert_eq!(outlet_low.id(), state.relationships().outlet_id());
    assert_eq!(outlet_low.data_state(), &DataState::Open);
    assert_eq!(outlet_low.data_open(), Some(""));
    assert_eq!(outlet_low.data_nested_open(), Some(""));
    assert!(outlet_low.should_scale_background());
    assert!((outlet_low.progress() - 0.375).abs() < 1e-6);
    assert!((outlet_low.expand() - 0.0).abs() < 1e-6);

    // Expand to 0.8 -> becomes modal & expanded.
    assert_eq!(
        state.handle_key(DrawerHandleKeyIntent::ArrowUp),
        Some(DrawerSnapPoint::Fraction(0.8))
    );
    assert!(state.is_modal());
    assert!(state.dismiss_layer().is_modal());
    let outlet_high = state.outlet(state.relationships());
    assert!((outlet_high.progress() - 1.0).abs() < 1e-6);
    assert!((outlet_high.expand() - 1.0).abs() < 1e-6);

    // Back step steps down from 0.8 -> 0.3 with Back reason; second call returns None.
    assert_eq!(
        state.step_down_for_back(),
        Some(DrawerSnapPoint::Fraction(0.3))
    );
    assert_eq!(
        state.last_snap_reason(),
        Some(DrawerSnapPointChangeReason::Back)
    );
    assert_eq!(state.step_down_for_back(), None);

    // Move back to 0.8, then close: nested_open_count resets to 0 and presence suspends.
    state.set_snap_point(
        DrawerSnapPoint::Fraction(0.8),
        DrawerSnapPointChangeReason::Imperative,
    );
    assert!(state.set_open(false, DrawerOpenChangeReason::CloseButton));
    assert_eq!(state.nested_open_count(), 0);
    assert!(!state.has_nested_open());
    assert_eq!(state.presence().state(), PresenceState::Suspended);
    assert_eq!(state.active_snap_point(), None);

    // Nested open count updates while closed must be ignored.
    state.set_nested_open_count(3);
    assert_eq!(state.nested_open_count(), 0);
    assert!(!state.has_nested_open());

    // Outlet while closed reports progress/expand = 0.0 and data_open = None.
    let outlet_closed = state.outlet(state.relationships());
    assert_eq!(outlet_closed.data_state(), &DataState::Closed);
    assert_eq!(outlet_closed.data_open(), None);
    assert_eq!(outlet_closed.data_nested_open(), None);
    assert_eq!(outlet_closed.progress(), 0.0);
    assert_eq!(outlet_closed.expand(), 0.0);

    // Reopen restores default_snap_point (0.3).
    assert!(state.set_open(true, DrawerOpenChangeReason::Trigger));
    assert_eq!(state.active_snap_point(), Some(DrawerSnapPoint::Fraction(0.3)));
    assert_eq!(state.presence().state(), PresenceState::Mounted);

    // Direct constructor sanity check.
    let manual = DrawerOutletAttributes::new(
        "outlet-1",
        DataState::Open,
        Some(""),
        None,
        true,
        0.5,
        0.25,
    );
    assert_eq!(manual.id(), "outlet-1");
    assert_eq!(manual.progress(), 0.5);
    assert_eq!(manual.expand(), 0.25);
}

#[test]
fn drawer_state_set_snap_points_reconciles_removed_active_snap() {
    let ctx = DrawerSnapContext::new(1000.0, 900.0);
    let def = DrawerDef::new()
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.3),
            DrawerSnapPoint::Fraction(0.6),
            DrawerSnapPoint::Fraction(0.9),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.6)));

    let mut state = DrawerState::new(ScopeHandle::root("drawer"), def, true);
    state.resolve_snaps(ctx);
    assert_eq!(state.active_snap_point(), Some(DrawerSnapPoint::Fraction(0.6)));

    // Move to 0.9, then remove 0.9 while keeping default 0.6 -> reconciles to default 0.6.
    state.set_snap_point(
        DrawerSnapPoint::Fraction(0.9),
        DrawerSnapPointChangeReason::Imperative,
    );
    assert!(state.set_snap_points(
        vec![
            DrawerSnapPoint::Fraction(0.3),
            DrawerSnapPoint::Fraction(0.6),
        ],
        ctx,
    ));
    assert_eq!(state.active_snap_point(), Some(DrawerSnapPoint::Fraction(0.6)));
    assert_eq!(
        state.last_snap_reason(),
        Some(DrawerSnapPointChangeReason::ContentResize)
    );

    // Remove default 0.6 too -> reconciles to first remaining snap (0.4).
    assert!(state.set_snap_points(
        vec![
            DrawerSnapPoint::Fraction(0.4),
            DrawerSnapPoint::Fraction(0.8),
        ],
        ctx,
    ));
    assert_eq!(state.active_snap_point(), Some(DrawerSnapPoint::Fraction(0.4)));
}

#[test]
fn drawer_state_end_drag_attempt_dismiss_keeps_open_at_first_snap() {
    let ctx = DrawerSnapContext::new(1000.0, 800.0);
    let def = DrawerDef::new()
        .with_dismissible(false)
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.3),
            DrawerSnapPoint::Fraction(0.8),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.8)));

    let mut state = DrawerState::new(ScopeHandle::root("drawer"), def, true);
    state.resolve_snaps(ctx);
    assert!(state.start_drag());
    state.update_drag(600.0);
    let decision = state.end_drag(3.0);
    assert_eq!(decision, DrawerReleaseDecision::AttemptDismiss);
    assert!(state.is_open());
    assert_eq!(state.active_snap_point(), Some(DrawerSnapPoint::Fraction(0.3)));
}

#[test]
fn drawer_state_modal_above_handle_keys_and_aria_attributes() {
    let def = DrawerDef::new()
        .with_direction(DrawerDirection::Bottom)
        .with_mode(DrawerMode::Modal)
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.3),
            DrawerSnapPoint::Fraction(0.8),
        ])
        .with_modal_above(Some(DrawerSnapPoint::Fraction(0.3)))
        .with_nested(true);

    let mut state = DrawerState::new(ScopeHandle::root("drawer"), def, true);
    state.resolve_snaps(DrawerSnapContext::new(1000.0, 800.0));
    state.set_nested_open_count(1);

    // At 0.3 (<= modal_above), drawer is interactive and non-modal.
    assert!(state.is_interactive());
    assert!(!state.is_modal());
    assert!(!state.is_expanded());
    assert!(state.can_expand());
    assert!(!state.can_collapse());

    let content = state.content();
    assert_eq!(content.role(), "dialog");
    assert!(!content.aria_modal());
    assert_eq!(content.data_state(), &DataState::Open);
    assert_eq!(content.data_drawer_direction(), "bottom");
    assert_eq!(content.data_side(), "bottom");
    assert_eq!(content.data_snap_point(), Some("0.3"));
    assert_eq!(content.data_expanded(), None);
    assert_eq!(content.data_interactive(), Some(""));
    assert_eq!(content.data_nested(), Some(""));
    assert_eq!(content.data_nested_open(), Some(""));
    assert_eq!(content.aria_labelledby(), state.relationships().title_id());
    assert_eq!(
        content.aria_describedby(),
        state.relationships().description_id()
    );

    // ArrowUp on a bottom drawer expands to 0.8 -> becomes modal & expanded.
    assert_eq!(
        state.handle_key(DrawerHandleKeyIntent::ArrowUp),
        Some(DrawerSnapPoint::Fraction(0.8))
    );
    assert_eq!(
        state.last_snap_reason(),
        Some(DrawerSnapPointChangeReason::HandleKey)
    );
    assert!(!state.is_interactive());
    assert!(state.is_modal());
    assert!(state.is_expanded());

    let content_expanded = state.content();
    assert!(content_expanded.aria_modal());
    assert_eq!(content_expanded.data_snap_point(), Some("0.8"));
    assert_eq!(content_expanded.data_expanded(), Some(""));
    assert_eq!(content_expanded.data_interactive(), None);

    // Drag updates data-dragging and rubber-bands past the top snap point.
    assert!(state.start_drag());
    let damped = state.update_drag(-100.0);
    assert!(damped < 0.0 && damped > -24.0);
    assert_eq!(state.content().data_dragging(), Some(""));
    assert_eq!(state.overlay().data_dragging(), Some(""));
    assert_eq!(state.handle().data_dragging(), Some(""));

    // Ending drag with fast dismiss fling from 0.8 steps down or dismisses.
    state.cancel_drag();
    assert!(!state.is_dragging());
    assert!(state.set_open(false, DrawerOpenChangeReason::CloseButton));
    assert_eq!(state.content().data_state(), &DataState::Closed);
}
