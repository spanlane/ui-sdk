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
    AXIS_LOCK_BIAS, AXIS_LOCK_SLOP, DEFAULT_SWIPE_OPEN_RATIO, DRAWER_CONTENT_DATA_ATTR,
    DRAWER_CSS_VAR_FRONTMOST_HEIGHT, DRAWER_CSS_VAR_HEIGHT, DRAWER_CSS_VAR_NESTED_DRAWERS,
    DRAWER_CSS_VAR_SNAP_POINT_OFFSET, DRAWER_CSS_VAR_SWIPE_MOVEMENT_X,
    DRAWER_CSS_VAR_SWIPE_MOVEMENT_Y, DRAWER_CSS_VAR_SWIPE_PROGRESS, DRAWER_CSS_VAR_SWIPE_STRENGTH,
    DRAWER_PARTS, DrawerCloseFocusPolicy, DrawerDef, DrawerDirection, DrawerDragPhysics,
    DrawerDragReleaseInput, DrawerHandleAction, DrawerHandleKeyIntent, DrawerMode,
    DrawerOpenChangeReason, DrawerOpenFocusPolicy, DrawerOutletAttributes, DrawerPart,
    DrawerReleaseDecision, DrawerSnapContext, DrawerSnapPoint, DrawerSnapPointChangeReason,
    DrawerState, DrawerSwipeDirection, DrawerVelocityTracker, FALLBACK_SWIPE_OPEN_THRESHOLD,
    MIN_SWIPE_START_DISTANCE, REVERSE_CANCEL_THRESHOLD, SWIPE_OPEN_VELOCITY_THRESHOLD,
    SwipeOpenFrame, choose_snap_target, compute_snap_swipe_progress, compute_swipe_open_movement,
    compute_swipe_progress, compute_swipe_release_strength, evaluate_drag_release,
    evaluate_swipe_open_release, find_snap_index, get_snap_point_swipe_movement,
    is_at_dismiss_edge, is_snap_at_or_below, resolve_snap_points, resolve_swipe_open_threshold,
    rubber_band, rubber_band_dampen, rubber_band_inverse, rubber_band_slope,
    should_skip_popup_height_update, should_yield_cross_axis,
    should_yield_cross_axis_for_direction, step_snap_index,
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

#[test]
fn drawer_parts_swipe_direction_mode_and_focus_policies() {
    let parts = DrawerState::parts();
    assert!(parts.contains(&DrawerPart::Provider));
    assert!(parts.contains(&DrawerPart::Backdrop));
    assert!(parts.contains(&DrawerPart::Overlay));
    assert!(parts.contains(&DrawerPart::Viewport));
    assert!(parts.contains(&DrawerPart::Popup));
    assert!(parts.contains(&DrawerPart::SwipeHandle));
    assert!(parts.contains(&DrawerPart::Indent));
    assert!(parts.contains(&DrawerPart::IndentBackground));
    assert_eq!(DrawerPart::SwipeHandle.as_str(), "swipe-handle");
    assert_eq!(DrawerPart::IndentBackground.as_str(), "indent-background");

    // Lossless DrawerDirection <-> DrawerSwipeDirection conversions and axis strings.
    let pairs = [
        (DrawerDirection::Bottom, DrawerSwipeDirection::Down, "down", "y"),
        (DrawerDirection::Top, DrawerSwipeDirection::Up, "up", "y"),
        (DrawerDirection::Left, DrawerSwipeDirection::Left, "left", "x"),
        (DrawerDirection::Right, DrawerSwipeDirection::Right, "right", "x"),
    ];
    for (dir, swipe, dir_str, axis_str) in pairs {
        assert_eq!(DrawerSwipeDirection::from(dir), swipe);
        assert_eq!(DrawerDirection::from(swipe), dir);
        assert_eq!(swipe.swipe_direction_str(), dir_str);
        assert_eq!(swipe.swipe_axis_str(), axis_str);
        assert_eq!(dir.swipe_direction_str(), dir_str);
        assert_eq!(dir.swipe_axis_str(), axis_str);
    }

    assert_eq!(DrawerMode::from(true), DrawerMode::Modal);
    assert_eq!(DrawerMode::from(false), DrawerMode::NonModal);
    assert_eq!(DrawerOpenFocusPolicy::default(), DrawerOpenFocusPolicy::Popup);
    assert_eq!(DrawerCloseFocusPolicy::default(), DrawerCloseFocusPolicy::Trigger);
    assert_ne!(
        DrawerOpenChangeReason::FocusOut,
        DrawerOpenChangeReason::CloseWatcher
    );
}

#[test]
fn non_snap_drawer_is_never_expanded() {
    let mut state = DrawerState::new(ScopeHandle::root("drawer"), DrawerDef::new(), true);
    assert!(!state.has_snap_points());
    assert!(!state.is_expanded());
    assert_eq!(state.popup().data_expanded(), None);
    assert_eq!(state.content().data_expanded(), None);
    assert_eq!(state.swipe_handle(false).data_expanded(), None);

    state.resolve_snaps(DrawerSnapContext::new(1000.0, 600.0));
    assert!(!state.is_expanded());
    assert_eq!(state.popup().data_expanded(), None);

    // Multi-snap vertical drawer is expanded strictly at its maximum snap point.
    let snap_def = DrawerDef::new()
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.5),
            DrawerSnapPoint::Fraction(1.0),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.5)));
    let mut snap_state = DrawerState::new(ScopeHandle::root("snap-drawer"), snap_def, true);
    snap_state.resolve_snaps(DrawerSnapContext::new(1000.0, 900.0));
    assert!(snap_state.has_snap_points());
    assert!(!snap_state.is_expanded());
    assert_eq!(snap_state.popup().data_expanded(), None);

    snap_state.set_snap_point(
        DrawerSnapPoint::Fraction(1.0),
        DrawerSnapPointChangeReason::Imperative,
    );
    assert!(snap_state.is_expanded());
    assert_eq!(snap_state.popup().data_expanded(), Some(""));
}

#[test]
fn trap_focus_mode_and_disable_pointer_dismissal_policies() {
    // TrapFocus traps focus without locking scroll or making outside pointer-inert.
    let trap_def = DrawerDef::new().with_mode(DrawerMode::TrapFocus);
    let trap_state = DrawerState::new(ScopeHandle::root("trap-drawer"), trap_def, true);
    assert!(trap_state.focus_scope().traps_focus());
    assert!(!trap_state.locks_scroll());
    assert!(!trap_state.is_pointer_inert());
    assert!(!trap_state.is_modal_layer());
    assert!(!trap_state.dismiss_layer().is_modal());

    // Modal locks scroll and pointer-inert, and traps focus.
    let modal_state = DrawerState::new(ScopeHandle::root("modal-drawer"), DrawerDef::new(), true);
    assert!(modal_state.focus_scope().traps_focus());
    assert!(modal_state.locks_scroll());
    assert!(modal_state.is_pointer_inert());
    assert!(modal_state.is_modal_layer());

    // disable_pointer_dismissal blocks OutsidePress and FocusOut while permitting EscapeKey and Swipe.
    let no_ptr_def = DrawerDef::new()
        .with_mode(DrawerMode::NonModal)
        .with_disable_pointer_dismissal(true);
    let mut state = DrawerState::new(ScopeHandle::root("no-ptr-drawer"), no_ptr_def, true);
    let stack = vec![state.relationships().content_id().into()];
    assert!(!state.dismiss_layer().should_dismiss_outside_pointer(None, &stack));
    assert!(!state.dismiss_layer().should_dismiss_outside_focus(None, &stack));
    assert!(state.dismiss_layer().should_dismiss_escape(&stack));

    assert!(!state.set_open(false, DrawerOpenChangeReason::OutsidePress));
    assert!(!state.set_open(false, DrawerOpenChangeReason::FocusOut));
    assert!(state.is_open());

    assert!(state.set_open(false, DrawerOpenChangeReason::EscapeKey));
    assert!(!state.is_open());

    assert!(state.set_open(true, DrawerOpenChangeReason::Trigger));
    assert!(state.set_open(false, DrawerOpenChangeReason::Swipe));
    assert!(!state.is_open());
}

#[test]
fn snap_to_sequential_points_advances_at_most_one_adjacent_stop() {
    let ctx = DrawerSnapContext::new(1000.0, 900.0);
    let def = DrawerDef::new()
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.25),
            DrawerSnapPoint::Fraction(0.5),
            DrawerSnapPoint::Fraction(0.9),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.9)))
        .with_snap_to_sequential_points(true);

    let mut state = DrawerState::new(ScopeHandle::root("seq-drawer"), def, true);
    state.resolve_snaps(ctx);
    assert_eq!(state.active_snap_index(), Some(2));

    // High flick velocity (3.0 px/ms) from snap 2 must stop at snap 1 (not dismiss).
    assert!(state.start_drag());
    state.update_drag(40.0);
    let first = state.end_drag(3.0);
    assert_eq!(
        first,
        DrawerReleaseDecision::SnapTo {
            index: 1,
            point: DrawerSnapPoint::Fraction(0.5),
        }
    );
    assert!(state.is_open());
    assert_eq!(state.active_snap_index(), Some(1));

    // Next high flick from snap 1 must stop at snap 0 (not dismiss).
    assert!(state.start_drag());
    state.update_drag(40.0);
    let second = state.end_drag(3.0);
    assert_eq!(
        second,
        DrawerReleaseDecision::SnapTo {
            index: 0,
            point: DrawerSnapPoint::Fraction(0.25),
        }
    );
    assert!(state.is_open());
    assert_eq!(state.active_snap_index(), Some(0));

    // Flick from snap 0 now dismisses.
    assert!(state.start_drag());
    state.update_drag(40.0);
    let third = state.end_drag(3.0);
    assert_eq!(third, DrawerReleaseDecision::Dismiss);
    assert!(!state.is_open());
}

#[test]
fn horizontal_drawer_ignores_configured_snap_points() {
    let ctx = DrawerSnapContext::new(1000.0, 800.0);
    for swipe_dir in [DrawerSwipeDirection::Left, DrawerSwipeDirection::Right] {
        let def = DrawerDef::new()
            .with_swipe_direction(swipe_dir)
            .with_snap_points(vec![
                DrawerSnapPoint::Fraction(0.3),
                DrawerSnapPoint::Fraction(0.6),
                DrawerSnapPoint::Fraction(0.9),
            ])
            .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.6)));
        let mut state = DrawerState::new(ScopeHandle::root("horiz-drawer"), def, true);
        assert!(!state.has_snap_points());
        assert!(state.effective_snap_points().is_empty());
        assert!(state.resolve_snaps(ctx).is_empty());
        assert!(state.resolved_snap_points().is_empty());
        assert_eq!(state.active_snap_point(), None);
        assert!(!state.is_expanded());
        assert!(!state.can_expand());
        assert!(!state.can_collapse());
        assert_eq!(state.popup().data_snap_points(), None);
        assert_eq!(state.backdrop().data_snap_points(), None);
        assert_eq!(
            state.step_handle(
                DrawerHandleAction::Expand,
                DrawerSnapPointChangeReason::HandlePress,
            ),
            None
        );
    }
}

#[test]
fn swipe_progress_release_strength_damping_and_height_skip_math() {
    assert_eq!(compute_swipe_progress(0.0, 400.0), 0.0);
    assert!((compute_swipe_progress(200.0, 400.0) - 0.5).abs() < 1e-6);
    assert_eq!(compute_swipe_progress(400.0, 400.0), 1.0);
    assert_eq!(compute_swipe_progress(600.0, 400.0), 1.0);
    assert_eq!(compute_swipe_progress(-50.0, 400.0), 0.0);
    assert_eq!(compute_swipe_progress(f64::NAN, 400.0), 0.0);

    // Multi-snap resting progress interpolation across top two stops (500 and 900 on 900px popup).
    let resolved = resolve_snap_points(
        &[
            DrawerSnapPoint::Fraction(0.25),
            DrawerSnapPoint::Fraction(0.5),
            DrawerSnapPoint::Fraction(0.9),
        ],
        DrawerSnapContext::new(1000.0, 900.0),
    );
    // min_offset = 0 (at 900), next_offset = 400 (at 500), range = 400.
    assert_eq!(compute_snap_swipe_progress(&resolved, 900.0, 0.0, 0.0), Some(0.0));
    assert_eq!(compute_snap_swipe_progress(&resolved, 900.0, 200.0, 0.0), Some(0.5));
    assert_eq!(compute_snap_swipe_progress(&resolved, 900.0, 400.0, 0.0), Some(1.0));

    // compute_swipe_release_strength stays strictly within [0.1, 1.0].
    for rem in [0.0, 10.0, 100.0, 300.0, 2000.0, f64::NAN] {
        for vel in [0.0, 0.1, 0.5, 1.5, 4.0, 20.0, f64::NAN] {
            let s = compute_swipe_release_strength(rem, vel);
            assert!(
                (0.1..=1.0).contains(&s),
                "strength {s} out of [0.1, 1.0] for rem={rem}, vel={vel}"
            );
        }
    }
    // Exact check: rem=200, v=1.0 -> duration=200ms -> 200/400 = 0.5.
    assert!((compute_swipe_release_strength(200.0, 1.0) - 0.5).abs() < 1e-6);

    // sqrt overshoot damping.
    assert_eq!(get_snap_point_swipe_movement(100.0, 50.0), 50.0);
    assert_eq!(get_snap_point_swipe_movement(100.0, -100.0), -100.0);
    // base_offset=10, movement=-19 => next_offset=-9 => -sqrt(9) - 10 = -13.
    assert!((get_snap_point_swipe_movement(10.0, -19.0) - (-13.0)).abs() < 1e-6);
    assert_eq!(REVERSE_CANCEL_THRESHOLD, 10.0);

    // Height-stretch loop prevention.
    assert!(!should_skip_popup_height_update(true, 500.0, 0.0, 400.0));
    assert!(should_skip_popup_height_update(true, 300.0, 400.0, 400.0));
    assert!(should_skip_popup_height_update(false, 500.0, 400.0, 450.0));
    assert!(!should_skip_popup_height_update(false, 500.0, 400.0, 380.0));
    assert!(!should_skip_popup_height_update(false, 350.0, 400.0, 450.0));
}

#[test]
fn cross_axis_yield_and_dismiss_edge_checks() {
    assert_eq!(AXIS_LOCK_SLOP, 6.0);
    assert_eq!(AXIS_LOCK_BIAS, 2.0);

    // Yields strictly when abs_cross >= 6.0 && abs_cross > abs_drawer + 2.0.
    assert!(should_yield_cross_axis(6.0, 3.0, 6.0, 2.0));
    assert!(should_yield_cross_axis(-10.0, -4.0, 6.0, 2.0));
    assert!(!should_yield_cross_axis(5.9, 0.0, 6.0, 2.0));
    assert!(!should_yield_cross_axis(7.0, 5.0, 6.0, 2.0));
    assert!(!should_yield_cross_axis(2.0, 12.0, 6.0, 2.0));

    // Horizontal drawer flips cross/drawer axes.
    assert!(should_yield_cross_axis_for_direction(
        2.0,
        10.0,
        DrawerSwipeDirection::Right,
        6.0,
        2.0
    ));
    assert!(!should_yield_cross_axis_for_direction(
        10.0,
        2.0,
        DrawerSwipeDirection::Right,
        6.0,
        2.0
    ));

    // Dismiss edge checks for all 4 directions.
    assert!(is_at_dismiss_edge(0.0, 200.0, DrawerSwipeDirection::Down));
    assert!(!is_at_dismiss_edge(1.0, 200.0, DrawerSwipeDirection::Down));

    assert!(is_at_dismiss_edge(200.0, 200.0, DrawerSwipeDirection::Up));
    assert!(!is_at_dismiss_edge(199.0, 200.0, DrawerSwipeDirection::Up));

    assert!(is_at_dismiss_edge(0.0, 200.0, DrawerSwipeDirection::Right));
    assert!(!is_at_dismiss_edge(1.0, 200.0, DrawerSwipeDirection::Right));

    assert!(is_at_dismiss_edge(200.0, 200.0, DrawerSwipeDirection::Left));
    assert!(!is_at_dismiss_edge(199.0, 200.0, DrawerSwipeDirection::Left));
}

#[test]
fn relationships_presence_only_attrs_and_css_vars() {
    let def = DrawerDef::new()
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.5),
            DrawerSnapPoint::Fraction(1.0),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(1.0)))
        .with_nested(true);
    let mut state = DrawerState::new(ScopeHandle::root("drawer"), def, true);
    state.set_nested_open_count(2);

    let rel = state.relationships();
    assert_eq!(rel.viewport_id(), rel.scope().qualify("viewport"));
    assert_eq!(rel.popup_id(), rel.scope().qualify("popup"));
    assert_eq!(rel.backdrop_id(), rel.scope().qualify("backdrop"));
    assert_eq!(rel.swipe_handle_id(), rel.scope().qualify("swipe-handle"));
    assert_eq!(rel.indent_id(), rel.scope().qualify("indent"));
    assert_eq!(
        rel.indent_background_id(),
        rel.scope().qualify("indent-background")
    );

    let backdrop = state
        .backdrop()
        .with_starting_style(true)
        .with_ending_style(false)
        .with_swipe_dismiss(true)
        .with_swipe_progress(0.4)
        .with_swipe_strength(Some(0.5))
        .with_drawer_height(Some(420.0));
    assert_eq!(backdrop.data_open(), Some(""));
    assert_eq!(backdrop.data_closed(), None);
    assert_eq!(backdrop.data_starting_style(), Some(""));
    assert_eq!(backdrop.data_ending_style(), None);
    assert_eq!(backdrop.data_swipe_dismiss(), Some(""));
    assert_eq!(backdrop.data_snap_points(), Some(""));
    let backdrop_vars = backdrop.inline_style_vars();
    assert!(backdrop_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_SWIPE_PROGRESS && v == "0.4"));
    assert!(backdrop_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_SWIPE_STRENGTH && v == "0.5"));
    assert!(backdrop_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_HEIGHT && v == "420px"));

    let viewport = state.viewport();
    assert_eq!(viewport.data_open(), Some(""));
    assert_eq!(viewport.data_closed(), None);
    assert_eq!(viewport.data_nested(), Some(""));
    assert_eq!(viewport.data_modal(), Some(""));

    let popup = state
        .popup()
        .with_nested_drawer_swiping(true)
        .with_swipe_movement(0.0, 24.0)
        .with_snap_point_offset(Some(120.0))
        .with_swipe_progress(0.25)
        .with_swipe_strength(Some(0.75))
        .with_drawer_height(Some(500.0))
        .with_frontmost_height(Some(460.0));
    assert_eq!(popup.role(), "dialog");
    assert_eq!(popup.tabindex(), -1);
    assert_eq!(popup.data_open(), Some(""));
    assert_eq!(popup.data_closed(), None);
    assert_eq!(popup.data_swipe_direction(), "down");
    assert_eq!(popup.data_swipe_axis(), "y");
    assert_eq!(popup.data_expanded(), Some(""));
    assert_eq!(popup.data_nested(), Some(""));
    assert_eq!(popup.data_nested_drawer_open(), Some(""));
    assert_eq!(popup.data_nested_drawer_swiping(), Some(""));
    assert_eq!(popup.data_snap_points(), Some(""));
    let popup_vars = popup.inline_style_vars();
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_SWIPE_MOVEMENT_X && v == "0px"));
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_SWIPE_MOVEMENT_Y && v == "24px"));
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_SNAP_POINT_OFFSET && v == "120px"));
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_SWIPE_PROGRESS && v == "0.25"));
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_SWIPE_STRENGTH && v == "0.75"));
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_HEIGHT && v == "500px"));
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_FRONTMOST_HEIGHT && v == "460px"));
    assert!(popup_vars.iter().any(|(k, v)| *k == DRAWER_CSS_VAR_NESTED_DRAWERS && v == "2"));

    assert_eq!(DRAWER_CONTENT_DATA_ATTR, "data-drawer-content");
    assert_eq!(state.content().data_drawer_content(), "");

    let decorative_handle = state.swipe_handle(false);
    assert_eq!(decorative_handle.aria_hidden(), Some("true"));
    assert_eq!(decorative_handle.button_type(), None);
    let interactive_handle = state.swipe_handle(true);
    assert_eq!(interactive_handle.aria_hidden(), None);
    assert_eq!(interactive_handle.button_type(), Some("button"));

    let indent_active = state
        .indent(true)
        .with_swipe_progress(0.3)
        .with_drawer_height(Some(400.0));
    assert_eq!(indent_active.data_active(), Some(""));
    assert_eq!(indent_active.data_inactive(), None);
    let indent_bg_inactive = state.indent_background(false);
    assert_eq!(indent_bg_inactive.data_active(), None);
    assert_eq!(indent_bg_inactive.data_inactive(), Some(""));
}

#[test]
fn drawer_swipe_area_parts_directions_and_attributes() {
    assert_eq!(DRAWER_PARTS.len(), 17);
    assert!(DRAWER_PARTS.contains(&DrawerPart::SwipeArea));
    assert_eq!(DrawerPart::SwipeArea.as_str(), "swipe-area");

    assert_eq!(DrawerSwipeDirection::Down.opposite(), DrawerSwipeDirection::Up);
    assert_eq!(DrawerSwipeDirection::Up.opposite(), DrawerSwipeDirection::Down);
    assert_eq!(DrawerSwipeDirection::Left.opposite(), DrawerSwipeDirection::Right);
    assert_eq!(DrawerSwipeDirection::Right.opposite(), DrawerSwipeDirection::Left);

    assert_eq!(DrawerSwipeDirection::Down.touch_action_str(), "pan-x");
    assert_eq!(DrawerSwipeDirection::Up.touch_action_str(), "pan-x");
    assert_eq!(DrawerSwipeDirection::Left.touch_action_str(), "pan-y");
    assert_eq!(DrawerSwipeDirection::Right.touch_action_str(), "pan-y");

    assert_eq!(DEFAULT_SWIPE_OPEN_RATIO, 0.5);
    assert_eq!(MIN_SWIPE_START_DISTANCE, 1.0);
    assert_eq!(SWIPE_OPEN_VELOCITY_THRESHOLD, 0.1);
    assert_eq!(FALLBACK_SWIPE_OPEN_THRESHOLD, 40.0);

    let closed_state = DrawerState::new(ScopeHandle::root("drawer"), DrawerDef::new(), false);
    assert_eq!(
        closed_state.relationships().swipe_area_id(),
        closed_state.relationships().scope().qualify("swipe-area")
    );

    let closed_area = closed_state.swipe_area(DrawerSwipeDirection::Up, false, false);
    assert_eq!(closed_area.id(), closed_state.relationships().swipe_area_id());
    assert_eq!(closed_area.role(), "presentation");
    assert_eq!(closed_area.aria_hidden(), "true");
    assert_eq!(closed_area.data_open(), None);
    assert_eq!(closed_area.data_closed(), Some(""));
    assert_eq!(closed_area.data_swiping(), None);
    assert_eq!(closed_area.data_swipe_direction(), "up");
    assert_eq!(closed_area.data_disabled(), None);
    assert_eq!(closed_area.touch_action(), "pan-x");
    assert!(!closed_area.pointer_events_none());
    assert!(closed_area.is_enabled());

    let disabled_area = closed_state.swipe_area(DrawerSwipeDirection::Right, false, true);
    assert_eq!(disabled_area.data_disabled(), Some(""));
    assert_eq!(disabled_area.touch_action(), "pan-y");
    assert!(disabled_area.pointer_events_none());
    assert!(!disabled_area.is_enabled());

    let open_state = DrawerState::new(ScopeHandle::root("drawer"), DrawerDef::new(), true);
    let open_idle = open_state.swipe_area(DrawerSwipeDirection::Up, false, false);
    assert_eq!(open_idle.data_open(), Some(""));
    assert_eq!(open_idle.data_closed(), None);
    assert!(open_idle.pointer_events_none());

    // Remains pointer-interactive while actively swiping open unless disabled.
    let open_swiping = open_state.swipe_area(DrawerSwipeDirection::Up, true, false);
    assert_eq!(open_swiping.data_swiping(), Some(""));
    assert!(!open_swiping.pointer_events_none());

    let open_swiping_disabled = open_state.swipe_area(DrawerSwipeDirection::Up, true, true);
    assert_eq!(open_swiping_disabled.data_disabled(), Some(""));
    assert!(open_swiping_disabled.pointer_events_none());
}

#[test]
fn swipe_open_movement_all_four_directions_and_overshoot_damping() {
    // Bottom drawer (dismiss = Down): starts at +400px, opens toward 0px, overshoots to -sqrt(overshoot).
    let down_mid = compute_swipe_open_movement(100.0, 400.0, DrawerSwipeDirection::Down);
    assert_eq!(
        down_mid,
        SwipeOpenFrame {
            movement_x: 0.0,
            movement_y: 300.0,
            open_progress: 0.25,
            backdrop_progress: 0.75,
        }
    );
    let down_over = compute_swipe_open_movement(416.0, 400.0, DrawerSwipeDirection::Down);
    assert_eq!(down_over.movement_x, 0.0);
    assert!((down_over.movement_y - (-4.0)).abs() < 1e-6);
    assert_eq!(down_over.open_progress, 1.0);
    assert_eq!(down_over.backdrop_progress, 0.0);

    // Top drawer (dismiss = Up): starts at -300px, opens toward 0px, overshoots to +sqrt(overshoot).
    let up_mid = compute_swipe_open_movement(150.0, 300.0, DrawerSwipeDirection::Up);
    assert_eq!(up_mid.movement_x, 0.0);
    assert!((up_mid.movement_y - (-150.0)).abs() < 1e-6);
    assert_eq!(up_mid.open_progress, 0.5);
    assert_eq!(up_mid.backdrop_progress, 0.5);
    let up_over = compute_swipe_open_movement(309.0, 300.0, DrawerSwipeDirection::Up);
    assert!((up_over.movement_y - 3.0).abs() < 1e-6);

    // Left drawer (dismiss = Left): starts at -300px, opens toward 0px, overshoots to +sqrt(overshoot).
    let left_mid = compute_swipe_open_movement(75.0, 300.0, DrawerSwipeDirection::Left);
    assert!((left_mid.movement_x - (-225.0)).abs() < 1e-6);
    assert_eq!(left_mid.movement_y, 0.0);
    assert_eq!(left_mid.open_progress, 0.25);
    assert_eq!(left_mid.backdrop_progress, 0.75);
    let left_over = compute_swipe_open_movement(325.0, 300.0, DrawerSwipeDirection::Left);
    assert!((left_over.movement_x - 5.0).abs() < 1e-6);

    // Right drawer (dismiss = Right): starts at +300px, opens toward 0px, overshoots to -sqrt(overshoot).
    let right_mid = compute_swipe_open_movement(300.0, 300.0, DrawerSwipeDirection::Right);
    assert_eq!(right_mid.movement_x, 0.0);
    assert_eq!(right_mid.movement_y, 0.0);
    assert_eq!(right_mid.open_progress, 1.0);
    assert_eq!(right_mid.backdrop_progress, 0.0);
    let right_over = compute_swipe_open_movement(316.0, 300.0, DrawerSwipeDirection::Right);
    assert!((right_over.movement_x - (-4.0)).abs() < 1e-6);

    // Negative displacement clamps to 0.0; non-positive closed_offset returns safe closed frame.
    let neg = compute_swipe_open_movement(-50.0, 200.0, DrawerSwipeDirection::Down);
    assert_eq!(neg.movement_y, 200.0);
    assert_eq!(neg.open_progress, 0.0);
    assert_eq!(neg.backdrop_progress, 1.0);

    let unmeasured = compute_swipe_open_movement(50.0, 0.0, DrawerSwipeDirection::Down);
    assert_eq!(unmeasured.movement_y, 0.0);
    assert_eq!(unmeasured.open_progress, 0.0);
    assert_eq!(unmeasured.backdrop_progress, 1.0);
}

#[test]
fn swipe_open_threshold_and_release_evaluation() {
    assert_eq!(resolve_swipe_open_threshold(Some(320.0)), 160.0);
    assert_eq!(resolve_swipe_open_threshold(None), 40.0);
    assert_eq!(resolve_swipe_open_threshold(Some(0.0)), 40.0);
    assert_eq!(resolve_swipe_open_threshold(Some(-10.0)), 40.0);
    assert_eq!(resolve_swipe_open_threshold(Some(f64::NAN)), 40.0);

    // Displacement >= 50% commits open.
    assert!(evaluate_swipe_open_release(true, 160.0, 0.0, Some(320.0), false));
    // Below 50% and below velocity threshold cancels open.
    assert!(!evaluate_swipe_open_release(true, 159.0, 0.05, Some(320.0), false));
    // Quick flick >= 0.1 px/ms commits open even with small displacement.
    assert!(evaluate_swipe_open_release(true, 12.0, 0.1, Some(320.0), false));
    // Fallback 40px threshold when popup size is unmeasured.
    assert!(evaluate_swipe_open_release(true, 40.0, 0.0, None, false));
    assert!(!evaluate_swipe_open_release(true, 39.0, 0.0, None, false));
    // Disabled or mismatched direction always rejects.
    assert!(!evaluate_swipe_open_release(true, 300.0, 1.0, Some(320.0), true));
    assert!(!evaluate_swipe_open_release(false, 300.0, 1.0, Some(320.0), false));
}
