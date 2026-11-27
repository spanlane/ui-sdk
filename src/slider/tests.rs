use alloc::{string::ToString, vec};

use crate::foundation::shared::ScopeHandle;

use super::*;

#[test]
fn test_decimal_count() {
    assert_eq!(get_decimal_count(1.0), 0);
    assert_eq!(get_decimal_count(10.0), 0);
    assert_eq!(get_decimal_count(0.5), 1);
    assert_eq!(get_decimal_count(0.01), 2);
    assert_eq!(get_decimal_count(0.005), 3);
    assert_eq!(get_decimal_count(0.0001), 4);
    assert_eq!(get_decimal_count(1e-5), 5);
    assert_eq!(get_decimal_count(1.23e-4), 6);
    assert_eq!(get_decimal_count(1e-7), 7);
    assert_eq!(get_decimal_count(f64::NAN), 0);
    assert_eq!(get_decimal_count(f64::INFINITY), 0);
}

#[test]
fn test_round_to_precision_and_subnormal_guards() {
    assert_eq!(round_to_precision(0.1 + 0.2, 1), 0.3);
    assert_eq!(round_to_precision(1.23456, 2), 1.23);
    assert_eq!(round_to_precision(1.23556, 2), 1.24);
    assert_eq!(round_to_precision(-0.0, 2), 0.0);
    assert_eq!(round_to_precision(42.0, 0), 42.0);
    // Extreme decimal counts must not overflow 10^n to Inf/NaN.
    let subnormal = round_to_precision(3e-309, 309);
    assert!(subnormal.is_finite());
    assert!(subnormal > 0.0);

    // round_value_to_step preserves both step and min precision and subnormal steps.
    assert_eq!(round_value_to_step(0.30000000000000004, 0.1, 0.0), 0.3);
    assert_eq!(round_value_to_step(0.35, 0.1, 0.25), 0.35);
    let tiny = round_value_to_step(3e-309, 1e-309, 0.0);
    assert!(tiny.is_finite() && tiny > 0.0);
}

#[test]
fn test_validate_and_normalize_bounds() {
    let (min, max, step) = validate_and_normalize_bounds(0.0, 100.0, 1.0);
    assert_eq!(min, 0.0);
    assert_eq!(max, 100.0);
    assert_eq!(step, 1.0);

    let (min, max, step) = validate_and_normalize_bounds(f64::NAN, f64::NAN, -5.0);
    assert_eq!(min, 0.0);
    assert_eq!(max, 100.0);
    assert_eq!(step, 1.0);

    let (min, max, step) = validate_and_normalize_bounds(50.0, 10.0, 0.0);
    assert_eq!(min, 50.0);
    assert_eq!(max, 150.0);
    assert_eq!(step, 1.0);
}

#[test]
fn test_normalize_custom_steps() {
    let raw = vec![50.0, 10.0, 50.0, -5.0, 120.0, 25.0, f64::NAN];
    let normalized = normalize_custom_steps(&raw, 0.0, 100.0);
    assert_eq!(normalized, vec![10.0, 25.0, 50.0]);
}

#[test]
fn test_snap_to_steps() {
    let steps = vec![0.0, 25.0, 50.0, 75.0, 100.0];
    assert_eq!(snap_to_steps(22.0, &steps), 25.0);
    assert_eq!(snap_to_steps(12.0, &steps), 0.0);
    assert_eq!(snap_to_steps(80.0, &steps), 75.0);
    assert_eq!(snap_to_steps(90.0, &steps), 100.0);
}

#[test]
fn test_off_grid_step_recovery() {
    let next_up = get_next_step_value(23.0, 0.0, 100.0, 10.0, 1, 1);
    assert_eq!(next_up, 30.0);

    let next_down = get_next_step_value(23.0, 0.0, 100.0, 10.0, -1, 1);
    assert_eq!(next_down, 20.0);

    let next_aligned_up = get_next_step_value(20.0, 0.0, 100.0, 10.0, 1, 1);
    assert_eq!(next_aligned_up, 30.0);

    let next_aligned_down = get_next_step_value(20.0, 0.0, 100.0, 10.0, -1, 1);
    assert_eq!(next_aligned_down, 10.0);

    let page_up = get_next_step_value(23.0, 0.0, 100.0, 10.0, 1, 10);
    assert_eq!(page_up, 100.0);

    let frac_step = get_next_step_value(0.005, 0.0, 1.0, 0.01, 1, 1);
    assert_eq!(frac_step, 0.01);
}

#[test]
fn test_get_next_custom_step_value() {
    let steps = vec![0.0, 10.0, 25.0, 50.0, 100.0];

    assert_eq!(get_next_custom_step_value(15.0, &steps, 1, 1), 25.0);
    assert_eq!(get_next_custom_step_value(15.0, &steps, -1, 1), 10.0);

    assert_eq!(get_next_custom_step_value(25.0, &steps, 1, 1), 50.0);
    assert_eq!(get_next_custom_step_value(25.0, &steps, -1, 1), 10.0);

    assert_eq!(get_next_custom_step_value(0.0, &steps, 1, 3), 50.0);
}

#[test]
fn test_value_to_percent_and_percent_to_value() {
    assert_eq!(value_to_percent(50.0, 0.0, 100.0), 50.0);
    assert_eq!(value_to_percent(0.0, 0.0, 100.0), 0.0);
    assert_eq!(value_to_percent(100.0, 0.0, 100.0), 100.0);
    assert_eq!(value_to_percent(-10.0, 0.0, 100.0), 0.0);
    assert_eq!(value_to_percent(150.0, 0.0, 100.0), 100.0);

    assert_eq!(value_to_percent(0.0, -50.0, 50.0), 50.0);
    assert_eq!(value_to_percent(-25.0, -50.0, 50.0), 25.0);

    assert_eq!(percent_to_value(50.0, 0.0, 100.0), 50.0);
    assert_eq!(percent_to_value(25.0, -50.0, 50.0), -25.0);
}

#[test]
fn test_get_contained_percent() {
    assert_eq!(
        get_contained_percent(0.0, SliderThumbAlignment::Exact, Some(5.0), None, None),
        0.0
    );
    assert_eq!(
        get_contained_percent(50.0, SliderThumbAlignment::Exact, Some(5.0), None, None),
        50.0
    );

    assert_eq!(
        get_contained_percent(0.0, SliderThumbAlignment::Contain, Some(5.0), None, None),
        5.0
    );
    assert_eq!(
        get_contained_percent(100.0, SliderThumbAlignment::Contain, Some(5.0), None, None),
        95.0
    );
    assert_eq!(
        get_contained_percent(50.0, SliderThumbAlignment::Contain, Some(5.0), None, None),
        50.0
    );

    assert_eq!(
        get_contained_percent(
            0.0,
            SliderThumbAlignment::Contain,
            None,
            Some(200.0),
            Some(20.0)
        ),
        5.0
    );
}

#[test]
fn test_thumb_order_policy_preserve() {
    let values = vec![20.0, 80.0];
    let min_steps = 2;
    let step = 5.0;

    let (new_vals, active_idx) = update_thumb_value(
        &values,
        0,
        75.0,
        0.0,
        100.0,
        step,
        None,
        min_steps,
        SliderThumbOrderPolicy::Preserve,
    );
    assert_eq!(new_vals, vec![70.0, 80.0]);
    assert_eq!(active_idx, 0);

    let (new_vals, active_idx) = update_thumb_value(
        &values,
        1,
        25.0,
        0.0,
        100.0,
        step,
        None,
        min_steps,
        SliderThumbOrderPolicy::Preserve,
    );
    assert_eq!(new_vals, vec![20.0, 30.0]);
    assert_eq!(active_idx, 1);
}

#[test]
fn test_thumb_order_policy_swap() {
    let values = vec![20.0, 80.0];

    let (new_vals, active_idx) = update_thumb_value(
        &values,
        0,
        90.0,
        0.0,
        100.0,
        1.0,
        None,
        0,
        SliderThumbOrderPolicy::Swap,
    );
    assert_eq!(new_vals, vec![80.0, 90.0]);
    assert_eq!(active_idx, 1);

    let (new_vals, active_idx) = update_thumb_value(
        &values,
        1,
        10.0,
        0.0,
        100.0,
        1.0,
        None,
        0,
        SliderThumbOrderPolicy::Swap,
    );
    assert_eq!(new_vals, vec![10.0, 20.0]);
    assert_eq!(active_idx, 0);
}

#[test]
fn test_validate_minimum_distance() {
    assert!(validate_minimum_distance(&[], 1.0, 5.0));
    assert!(validate_minimum_distance(&[50.0], 1.0, 5.0));
    assert!(validate_minimum_distance(&[20.0, 25.0, 30.0], 1.0, 5.0));
    assert!(!validate_minimum_distance(&[20.0, 24.0, 30.0], 1.0, 5.0));
    assert!(validate_minimum_distance(&[1.4, 1.8], 1.0, 0.4));
    assert!(!validate_minimum_distance(&[1.4, 1.79], 1.0, 0.4));
    assert!(!validate_minimum_distance(&[0.0, f64::NAN], 1.0, 0.0));
}

#[test]
fn test_get_pushed_thumb_values_cascade_and_restoration() {
    assert_eq!(
        get_pushed_thumb_values(&[20.0, 40.0], 0, 70.0, 0.0, 100.0, 1.0, 0.0, None),
        vec![70.0, 70.0]
    );
    assert_eq!(
        get_pushed_thumb_values(&[20.0, 40.0], 0, 60.0, 0.0, 100.0, 1.0, 5.0, None),
        vec![60.0, 65.0]
    );
    assert_eq!(
        get_pushed_thumb_values(&[20.0, 40.0], 1, -10.0, 0.0, 100.0, 1.0, 0.0, None),
        vec![0.0, 0.0]
    );
    assert_eq!(
        get_pushed_thumb_values(&[10.0, 50.0, 90.0], 1, 95.0, 0.0, 100.0, 1.0, 5.0, None),
        vec![10.0, 95.0, 100.0]
    );
    // Fractional minimum step separation.
    assert_eq!(
        get_pushed_thumb_values(&[0.0, 1.0], 0, 1.4, 0.0, 10.0, 1.0, 0.4, None),
        vec![1.4, 1.8]
    );
    // Restoration toward initial_values when space re-opens.
    let initial = [30.0, 50.0];
    let pushed = get_pushed_thumb_values(&initial, 1, 20.0, 0.0, 100.0, 1.0, 0.0, Some(&initial));
    assert_eq!(pushed, vec![20.0, 20.0]);
    let restored =
        get_pushed_thumb_values(&pushed, 1, 35.0, 0.0, 100.0, 1.0, 0.0, Some(&initial));
    assert_eq!(restored, vec![30.0, 35.0]);
}

#[test]
fn test_resolve_thumb_collision_modes_and_mid_drag_guards() {
    // None mode stops at neighbor.
    let none_res = resolve_thumb_collision(
        SliderThumbCollisionBehavior::None,
        &[20.0, 40.0],
        None,
        None,
        0,
        70.0,
        0.0,
        100.0,
        1.0,
        0.0,
    );
    assert_eq!(
        none_res,
        ThumbCollisionResult {
            values: vec![40.0, 40.0],
            thumb_index: 0,
            did_swap: false,
        }
    );

    // Push mode pushes without cling when moving backward.
    let start = [20.0, 40.0];
    let pushed = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Push,
        &start,
        Some(&start),
        Some(&start),
        0,
        70.0,
        0.0,
        100.0,
        1.0,
        0.0,
    );
    assert_eq!(pushed.values, vec![70.0, 70.0]);
    assert_eq!(pushed.thumb_index, 0);
    assert!(!pushed.did_swap);

    let moved_back = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Push,
        &pushed.values,
        Some(&pushed.values),
        Some(&start),
        0,
        30.0,
        0.0,
        100.0,
        1.0,
        0.0,
    );
    assert_eq!(moved_back.values, vec![30.0, 70.0]);
    assert_eq!(moved_back.thumb_index, 0);
    assert!(!moved_back.did_swap);

    // Swap mode crosses neighbor and maintains minimum step continuity.
    let swap_basic = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &[20.0, 40.0],
        None,
        None,
        0,
        65.0,
        0.0,
        100.0,
        1.0,
        0.0,
    );
    assert_eq!(
        swap_basic,
        ThumbCollisionResult {
            values: vec![40.0, 65.0],
            thumb_index: 1,
            did_swap: true,
        }
    );

    let swap_start = [20.0, 80.0];
    let swap_first = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &swap_start,
        Some(&swap_start),
        Some(&swap_start),
        0,
        85.0,
        0.0,
        100.0,
        1.0,
        10.0,
    );
    assert_eq!(swap_first.values, vec![70.0, 85.0]);
    assert_eq!(swap_first.thumb_index, 1);
    assert!(swap_first.did_swap);

    let swap_cont = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &swap_start,
        Some(&swap_first.values),
        Some(&swap_start),
        swap_first.thumb_index,
        95.0,
        0.0,
        100.0,
        1.0,
        10.0,
    );
    assert_eq!(swap_cont.values, vec![70.0, 95.0]);
    assert_eq!(swap_cont.thumb_index, 1);
    assert!(!swap_cont.did_swap);

    // Swap threshold respects neighbor boundary with minimum steps.
    let before_threshold = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &[25.0, 45.0],
        Some(&[40.0, 45.0]),
        Some(&[25.0, 45.0]),
        0,
        44.0,
        0.0,
        100.0,
        1.0,
        5.0,
    );
    assert_eq!(before_threshold.values, vec![40.0, 45.0]);
    assert_eq!(before_threshold.thumb_index, 0);
    assert!(!before_threshold.did_swap);

    let at_threshold = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &[25.0, 45.0],
        Some(&[40.0, 45.0]),
        Some(&[25.0, 45.0]),
        0,
        45.0,
        0.0,
        100.0,
        1.0,
        5.0,
    );
    assert_eq!(at_threshold.values, vec![40.0, 45.0]);
    assert_eq!(at_threshold.thumb_index, 1);
    assert!(at_threshold.did_swap);

    let backward_at_threshold = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &[25.0, 45.0],
        Some(&[25.0, 40.0]),
        Some(&[25.0, 45.0]),
        1,
        25.0,
        0.0,
        100.0,
        1.0,
        5.0,
    );
    assert_eq!(backward_at_threshold.values, vec![25.0, 30.0]);
    assert_eq!(backward_at_threshold.thumb_index, 0);
    assert!(backward_at_threshold.did_swap);

    // Controlled range grows mid-drag during swap.
    let grown = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &[20.0, 40.0],
        Some(&[20.0, 40.0, 60.0]),
        Some(&[20.0, 40.0]),
        1,
        70.0,
        0.0,
        100.0,
        1.0,
        0.0,
    );
    assert_eq!(
        grown,
        ThumbCollisionResult {
            values: vec![20.0, 60.0, 70.0],
            thumb_index: 2,
            did_swap: true,
        }
    );

    // Live values shrink to single thumb mid-drag.
    let shrunk = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Push,
        &[20.0, 40.0],
        Some(&[20.0]),
        Some(&[20.0, 40.0]),
        0,
        30.0,
        0.0,
        100.0,
        1.0,
        0.0,
    );
    assert_eq!(
        shrunk,
        ThumbCollisionResult {
            values: vec![30.0],
            thumb_index: 0,
            did_swap: false,
        }
    );

    // Out-of-bounds pressed_index after mid-drag shrink does not panic.
    let oob = resolve_thumb_collision(
        SliderThumbCollisionBehavior::Swap,
        &[10.0, 50.0, 90.0],
        Some(&[10.0, 50.0]),
        Some(&[10.0, 50.0, 90.0]),
        2,
        75.0,
        0.0,
        100.0,
        1.0,
        0.0,
    );
    assert_eq!(oob.values, vec![10.0, 50.0]);
    assert_eq!(oob.thumb_index, 1);
    assert!(!oob.did_swap);
}

#[test]
fn test_resolve_pressed_thumb_index_and_commit_guard() {
    assert_eq!(resolve_pressed_thumb_index(&[], None, 50.0, 100.0), None);
    // Stacked at max: pressing top thumb walks down to lowest index at max.
    assert_eq!(
        resolve_pressed_thumb_index(&[100.0, 100.0], Some(1), 100.0, 100.0),
        Some(0)
    );
    assert_eq!(
        resolve_pressed_thumb_index(&[20.0, 100.0, 100.0], Some(2), 100.0, 100.0),
        Some(1)
    );
    // Track press on stacked-at-max thumbs also picks lowest index at max.
    assert_eq!(
        resolve_pressed_thumb_index(&[100.0, 100.0], None, 60.0, 100.0),
        Some(0)
    );
    // Stacked at min: track press breaks tie toward higher index so upward drag is unblocked.
    assert_eq!(
        resolve_pressed_thumb_index(&[0.0, 0.0], None, 40.0, 100.0),
        Some(1)
    );
    // Track press chooses nearest thumb.
    assert_eq!(
        resolve_pressed_thumb_index(&[20.0, 80.0], None, 30.0, 100.0),
        Some(0)
    );
    assert_eq!(
        resolve_pressed_thumb_index(&[20.0, 80.0], None, 70.0, 100.0),
        Some(1)
    );

    // Drag commit guard.
    assert!(!should_commit_drag_values(None, &[50.0]));
    assert!(!should_commit_drag_values(Some(&[]), &[]));
    assert!(should_commit_drag_values(Some(&[20.0, 80.0]), &[20.0, 80.0]));
    assert!(!should_commit_drag_values(Some(&[20.0, 80.0]), &[20.0]));
    assert!(!should_commit_drag_values(Some(&[f64::NAN]), &[50.0]));
}

#[test]
fn test_pointer_fraction_for_axis() {
    // Horizontal LTR
    assert_eq!(
        pointer_fraction_for_axis(100.0, 100.0, 200.0, 0.0, 0.0, 0.0, Orientation::Horizontal, Direction::Ltr, false),
        0.0
    );
    assert_eq!(
        pointer_fraction_for_axis(200.0, 100.0, 200.0, 0.0, 0.0, 0.0, Orientation::Horizontal, Direction::Ltr, false),
        0.5
    );
    assert_eq!(
        pointer_fraction_for_axis(350.0, 100.0, 200.0, 0.0, 0.0, 0.0, Orientation::Horizontal, Direction::Ltr, false),
        1.0
    );
    // Horizontal RTL
    assert_eq!(
        pointer_fraction_for_axis(250.0, 100.0, 200.0, 0.0, 0.0, 0.0, Orientation::Horizontal, Direction::Rtl, false),
        0.25
    );
    // Horizontal RTL + inverted matches LTR
    assert_eq!(
        pointer_fraction_for_axis(150.0, 100.0, 200.0, 0.0, 0.0, 0.0, Orientation::Horizontal, Direction::Rtl, true),
        0.25
    );
    // Vertical !inverted (bottom -> top)
    assert_eq!(
        pointer_fraction_for_axis(250.0, 50.0, 200.0, 0.0, 0.0, 0.0, Orientation::Vertical, Direction::Ltr, false),
        0.0
    );
    assert_eq!(
        pointer_fraction_for_axis(50.0, 50.0, 200.0, 0.0, 0.0, 0.0, Orientation::Vertical, Direction::Ltr, false),
        1.0
    );
    // Vertical inverted (top -> bottom)
    assert_eq!(
        pointer_fraction_for_axis(100.0, 50.0, 200.0, 0.0, 0.0, 0.0, Orientation::Vertical, Direction::Ltr, true),
        0.25
    );
    // Inset thumb offset + zero-width safety
    assert_eq!(
        pointer_fraction_for_axis(100.0, 0.0, 200.0, 0.0, 0.0, 10.0, Orientation::Horizontal, Direction::Ltr, false),
        0.5
    );
    assert_eq!(
        pointer_fraction_for_axis(50.0, 0.0, 0.0, 0.0, 0.0, 0.0, Orientation::Horizontal, Direction::Ltr, false),
        0.0
    );
}

#[test]
fn test_keyboard_step_matrix() {
    assert_eq!(
        resolve_keyboard_step_direction(
            "ArrowRight",
            Orientation::Horizontal,
            Direction::Ltr,
            false
        ),
        Some((1, 1))
    );
    assert_eq!(
        resolve_keyboard_step_direction(
            "ArrowLeft",
            Orientation::Horizontal,
            Direction::Ltr,
            false
        ),
        Some((-1, 1))
    );

    assert_eq!(
        resolve_keyboard_step_direction(
            "ArrowRight",
            Orientation::Horizontal,
            Direction::Rtl,
            false
        ),
        Some((-1, 1))
    );
    assert_eq!(
        resolve_keyboard_step_direction(
            "ArrowLeft",
            Orientation::Horizontal,
            Direction::Rtl,
            false
        ),
        Some((1, 1))
    );

    assert_eq!(
        resolve_keyboard_step_direction("ArrowUp", Orientation::Vertical, Direction::Ltr, false),
        Some((1, 1))
    );
    assert_eq!(
        resolve_keyboard_step_direction("ArrowDown", Orientation::Vertical, Direction::Ltr, false),
        Some((-1, 1))
    );

    assert_eq!(
        resolve_keyboard_step_direction("ArrowUp", Orientation::Vertical, Direction::Ltr, true),
        Some((-1, 1))
    );
    assert_eq!(
        resolve_keyboard_step_direction("ArrowDown", Orientation::Vertical, Direction::Ltr, true),
        Some((1, 1))
    );

    assert_eq!(
        resolve_keyboard_step_direction("PageUp", Orientation::Horizontal, Direction::Ltr, false),
        Some((1, 10))
    );
    assert_eq!(
        resolve_keyboard_step_direction("PageDown", Orientation::Horizontal, Direction::Ltr, false),
        Some((-1, 10))
    );
}

#[test]
fn test_slider_relationships() {
    let scope = ScopeHandle::root("test-slider");
    let rels = SliderRelationships::new(scope);

    assert_eq!(rels.root_id(), "11:test-slider");
    assert_eq!(rels.track_id(), "11:test-slider|5:track");
    assert_eq!(rels.range_id(), "11:test-slider|5:range");
    assert_eq!(rels.thumb_id(0), "11:test-slider|7:thumb-0");
    assert_eq!(rels.thumb_id(1), "11:test-slider|7:thumb-1");
    assert_eq!(rels.input_id(0), "11:test-slider|7:input-0");
    assert_eq!(rels.tick_id(5), "11:test-slider|6:tick-5");
    assert_eq!(rels.tick_label_id(5), "11:test-slider|12:tick-label-5");
    assert_eq!(rels.thumb_label_id(0), "11:test-slider|13:thumb-label-0");
}

#[test]
fn test_attrs_publishers() {
    let root_attrs = SliderRootAttributes::new(
        "root-1".to_string(),
        Orientation::Horizontal,
        Direction::Ltr,
        false,
    )
    .with_required(true)
    .with_invalid(true)
    .with_aria_describedby(Some("hint-1".to_string()));
    assert_eq!(root_attrs.data_orientation(), "horizontal");
    assert_eq!(root_attrs.data_disabled(), None);
    assert_eq!(root_attrs.aria_disabled(), None);
    assert_eq!(root_attrs.data_required(), Some(""));
    assert_eq!(root_attrs.data_invalid(), Some(""));
    assert_eq!(root_attrs.aria_describedby(), Some("hint-1"));

    let disabled_root_attrs = SliderRootAttributes::new(
        "root-2".to_string(),
        Orientation::Vertical,
        Direction::Rtl,
        true,
    );
    assert_eq!(disabled_root_attrs.data_orientation(), "vertical");
    assert_eq!(disabled_root_attrs.data_disabled(), Some(""));
    assert_eq!(disabled_root_attrs.aria_disabled(), Some("true"));

    let thumb_attrs = SliderThumbAttributes::new(
        "thumb-0".to_string(),
        42.0,
        0.0,
        100.0,
        Orientation::Horizontal,
        Direction::Ltr,
        false,
        false,
        true,
        42.0,
        Some("Volume".to_string()),
        None,
        Some("42 percent".to_string()),
    )
    .with_required(true)
    .with_invalid(true)
    .with_aria_describedby(Some("err-1".to_string()));
    assert_eq!(thumb_attrs.role(), "slider");
    assert_eq!(thumb_attrs.tabindex(), 0);
    assert_eq!(thumb_attrs.aria_valuenow, 42.0);
    assert_eq!(thumb_attrs.aria_valuemin, 0.0);
    assert_eq!(thumb_attrs.aria_valuemax, 100.0);
    assert_eq!(thumb_attrs.aria_label.as_deref(), Some("Volume"));
    assert_eq!(thumb_attrs.aria_valuetext.as_deref(), Some("42 percent"));
    assert_eq!(thumb_attrs.aria_invalid(), Some("true"));
    assert_eq!(thumb_attrs.aria_describedby(), Some("err-1"));
    assert_eq!(thumb_attrs.data_required(), Some(""));
    assert_eq!(thumb_attrs.data_invalid(), Some(""));
    assert_eq!(thumb_attrs.data_active(), Some(""));
    assert_eq!(thumb_attrs.data_value(), "42");

    let tick_attrs = SliderTickAttributes::new(
        "tick-1".to_string(),
        50.0,
        Orientation::Horizontal,
        Direction::Ltr,
        false,
        false,
        true,
        false,
        50.0,
    );
    assert_eq!(tick_attrs.data_bounded(), Some(""));
    assert_eq!(tick_attrs.data_selected(), None);
}

#[test]
fn test_rtl_and_inverted_attributes_positioning() {
    let thumb_rtl = SliderThumbAttributes::new(
        "thumb-rtl".to_string(),
        20.0,
        0.0,
        100.0,
        Orientation::Horizontal,
        Direction::Rtl,
        false,
        false,
        false,
        20.0,
        None,
        None,
        None,
    );
    assert!(
        thumb_rtl.style().contains("right: 20%;"),
        "RTL thumb must contain 'right: 20%;', got {}",
        thumb_rtl.style()
    );

    let range_rtl = SliderRangeAttributes::new(
        "range-rtl".to_string(),
        Orientation::Horizontal,
        Direction::Rtl,
        false,
        false,
        0.0,
        20.0,
    );
    assert_eq!(
        range_rtl.style(),
        "position: absolute; right: 0%; width: 20%;"
    );

    let thumb_v_inv = SliderThumbAttributes::new(
        "thumb-v-inv".to_string(),
        20.0,
        0.0,
        100.0,
        Orientation::Vertical,
        Direction::Ltr,
        true,
        false,
        false,
        20.0,
        None,
        None,
        None,
    );
    assert!(
        thumb_v_inv.style().contains("top: 20%;"),
        "Inverted vertical thumb must contain 'top: 20%;', got {}",
        thumb_v_inv.style()
    );

    let range_v_inv = SliderRangeAttributes::new(
        "range-v-inv".to_string(),
        Orientation::Vertical,
        Direction::Ltr,
        true,
        false,
        0.0,
        20.0,
    );
    assert_eq!(
        range_v_inv.style(),
        "position: absolute; top: 0%; height: 20%;"
    );
}
