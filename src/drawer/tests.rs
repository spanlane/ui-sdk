use alloc::vec;

use crate::foundation::{shared::ScopeHandle, state::DataState};

use super::{
    DrawerDef, DrawerDirection, DrawerDragPhysics, DrawerDragReleaseInput, DrawerHandleAction,
    DrawerHandleKeyIntent, DrawerMode, DrawerOpenChangeReason, DrawerReleaseDecision,
    DrawerSnapContext, DrawerSnapPoint, DrawerSnapPointChangeReason, DrawerState,
    evaluate_drag_release, find_snap_index, is_snap_at_or_below, resolve_snap_points,
    rubber_band, rubber_band_dampen, rubber_band_inverse, rubber_band_slope, step_snap_index,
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
    assert_eq!(DrawerSnapPoint::parse("content"), Some(DrawerSnapPoint::Content));
    assert_eq!(DrawerSnapPoint::parse("0.5"), Some(DrawerSnapPoint::Fraction(0.5)));
    assert_eq!(DrawerSnapPoint::parse("240"), Some(DrawerSnapPoint::Pixels(240.0)));
    assert_eq!(DrawerSnapPoint::parse("240px"), Some(DrawerSnapPoint::Pixels(240.0)));
    assert_eq!(DrawerSnapPoint::parse("50%"), Some(DrawerSnapPoint::Percent(50.0)));
    assert_eq!(DrawerSnapPoint::parse("16rem"), Some(DrawerSnapPoint::Rem(16.0)));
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
        DrawerSnapPoint::Fraction(1.0),    // 800 -> capped to 600
        DrawerSnapPoint::Rem(10.0),        // 160
        DrawerSnapPoint::Pixels(160.4),    // within 1px of 160 -> merges, later id wins
        DrawerSnapPoint::Percent(50.0),    // 400
        DrawerSnapPoint::Content,          // 600 -> merges with Fraction(1.0), later id wins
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
fn step_snap_index_handles_all_actions() {
    assert_eq!(step_snap_index(Some(0), 0, DrawerHandleAction::Cycle), None);
    assert_eq!(step_snap_index(Some(0), 3, DrawerHandleAction::Cycle), Some(1));
    assert_eq!(step_snap_index(Some(2), 3, DrawerHandleAction::Cycle), Some(0));
    assert_eq!(step_snap_index(Some(2), 3, DrawerHandleAction::Expand), Some(2));
    assert_eq!(step_snap_index(Some(0), 3, DrawerHandleAction::Expand), Some(1));
    assert_eq!(step_snap_index(Some(0), 3, DrawerHandleAction::Collapse), Some(0));
    assert_eq!(step_snap_index(Some(2), 3, DrawerHandleAction::Collapse), Some(1));
    assert_eq!(step_snap_index(Some(1), 3, DrawerHandleAction::First), Some(0));
    assert_eq!(step_snap_index(Some(1), 3, DrawerHandleAction::Last), Some(2));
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
fn evaluate_drag_release_single_snap_velocity_and_threshold() {
    let physics = DrawerDragPhysics::ios_default();

    // Small slow drag springs back.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 40.0,
            velocity_px_per_ms: 0.1,
            dismissible: true,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::SpringBack
    );

    // Drag past close_threshold (0.25 * 400 = 100) dismisses.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 120.0,
            velocity_px_per_ms: 0.0,
            dismissible: true,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::Dismiss
    );

    // Fast downward fling dismisses even before close_threshold.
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

    // Non-dismissible drawer always springs back.
    assert_eq!(
        evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px: 400.0,
            drag_offset_px: 300.0,
            velocity_px_per_ms: 2.0,
            dismissible: false,
            resolved_snaps: &[],
            physics,
        }),
        DrawerReleaseDecision::SpringBack
    );
}

#[test]
fn evaluate_drag_release_multi_snap_and_skip_policy() {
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
    assert_eq!(content.aria_describedby(), state.relationships().description_id());

    // ArrowUp on a bottom drawer expands to 0.8 -> becomes modal & expanded.
    assert_eq!(
        state.handle_key(DrawerHandleKeyIntent::ArrowUp),
        Some(DrawerSnapPoint::Fraction(0.8))
    );
    assert_eq!(state.last_snap_reason(), Some(DrawerSnapPointChangeReason::HandleKey));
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
