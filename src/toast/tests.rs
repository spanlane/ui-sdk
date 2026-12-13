use alloc::{string::String, vec};
use core::{ops::Deref, time::Duration};

use crate::{
    foundation::overlay::{
        FloatingArrowPosition, FloatingCollisionAvoidance, FloatingPositionMethod, PlacementAlign,
        PlacementSide, Point2D,
    },
    kernel::PreventableEvent,
};

use super::{
    attrs::{
        ToastActionAttrs, ToastArrowAttrs, ToastCloseAttrs, ToastContentAttrs,
        ToastPositionerAttrs, ToastPositionerAttrsInput, ToastRootAttrs, ToastRootAttrsInput,
        ToastViewportAttrs,
    },
    gesture::{SwipeAction, SwipeGestureReducer, SwipeReducerConfig, apply_directional_damping},
    layout::ToastStackLayout,
    state::{ToastQueue, ToastQueueItem},
    types::{
        SwipeDirection, TOAST_PARTS, ToastActionEvent, ToastClassNames, ToastConfig, ToastId,
        ToastPart, ToastPhase, ToastPosition, ToastPositionerConfig, ToastPositionerResolved,
        ToastPriority, ToastTransitionStatus, ToastType,
    },
};

#[test]
fn toast_action_event_wraps_preventable_event_with_shared_cancellation() {
    let event = ToastActionEvent::new();
    let cloned = event.clone();
    assert!(!event.is_default_prevented());
    assert!(!cloned.is_default_prevented());
    assert_eq!(event, cloned);

    let inner_ref: &PreventableEvent<()> = event.deref();
    assert!(!inner_ref.is_default_prevented());

    cloned.prevent_default();
    assert!(event.is_default_prevented());
    assert!(inner_ref.is_default_prevented());
    assert_eq!(event, cloned);

    let default_evt = ToastActionEvent::default();
    assert!(!default_evt.is_default_prevented());
    assert_ne!(event, default_evt);

    let from_inner = ToastActionEvent::from(PreventableEvent::empty());
    assert!(!from_inner.is_default_prevented());
    let back_to_inner: PreventableEvent<()> = from_inner.into();
    assert!(!back_to_inner.is_default_prevented());
}

#[test]
fn toast_class_names_default_to_unstyled_empty_strings() {
    let classes = ToastClassNames::default();
    assert_eq!(classes.toast.as_deref(), Some(""));
    assert_eq!(classes.title.as_deref(), Some(""));
    assert_eq!(classes.description.as_deref(), Some(""));
    assert_eq!(classes.action_button.as_deref(), Some(""));
    assert_eq!(classes.cancel_button.as_deref(), Some(""));
    assert_eq!(classes.close_button.as_deref(), Some(""));
    assert_eq!(classes.default.as_deref(), Some(""));
    assert_eq!(classes.success.as_deref(), Some(""));
    assert_eq!(classes.info.as_deref(), Some(""));
    assert_eq!(classes.warning.as_deref(), Some(""));
    assert_eq!(classes.error.as_deref(), Some(""));
    assert_eq!(classes.loading.as_deref(), Some(""));
    assert_eq!(classes.expanded, None);
    assert_eq!(classes.collapsed_behind, None);
}

#[test]
fn toast_parts_defaults_and_swipe_direction_base_strings() {
    assert_eq!(TOAST_PARTS.len(), 11);
    assert!(TOAST_PARTS.contains(&ToastPart::Content));
    assert!(TOAST_PARTS.contains(&ToastPart::Positioner));
    assert!(TOAST_PARTS.contains(&ToastPart::Arrow));
    assert_eq!(ToastPart::Content.as_str(), "content");
    assert_eq!(ToastPart::Portal.as_str(), "portal");
    assert_eq!(ToastPart::Positioner.as_str(), "positioner");
    assert_eq!(ToastPart::Arrow.as_str(), "arrow");
    assert_eq!(ToastPart::Close.as_str(), "close");

    assert_eq!(ToastPriority::default(), ToastPriority::Low);
    assert_eq!(ToastPriority::Low.as_str(), "low");
    assert_eq!(ToastPriority::High.as_str(), "high");

    assert_eq!(ToastTransitionStatus::default(), ToastTransitionStatus::Starting);
    assert_eq!(ToastTransitionStatus::Starting.as_str(), "starting");
    assert_eq!(ToastTransitionStatus::Active.as_str(), "active");
    assert_eq!(ToastTransitionStatus::Ending.as_str(), "ending");

    assert_eq!(SwipeDirection::Top.as_base_str(), "up");
    assert_eq!(SwipeDirection::Bottom.as_base_str(), "down");
    assert_eq!(SwipeDirection::Left.as_base_str(), "left");
    assert_eq!(SwipeDirection::Right.as_base_str(), "right");

    let config = ToastConfig::default();
    assert_eq!(config.duration, Duration::from_millis(5000));
    assert_eq!(config.visible_toasts, 3);
    assert_eq!(config.hotkey, "F6");
    assert_eq!(config.swipe_threshold, 40.0);
    assert_eq!(
        config.effective_swipe_directions(),
        vec![SwipeDirection::Bottom, SwipeDirection::Right]
    );
}

#[test]
fn toast_aria_and_presence_only_attributes() {
    let config = ToastConfig::default();

    let viewport = ToastViewportAttrs::with_position_and_front_height(
        &config,
        true,
        "ltr",
        ToastPosition::TopLeft,
        Some(72.0),
    );
    assert_eq!(viewport.role, "region");
    assert_eq!(viewport.tabindex, "-1");
    assert_eq!(viewport.aria_live, "polite");
    assert_eq!(viewport.aria_atomic, "false");
    assert_eq!(viewport.aria_relevant, "additions text");
    assert_eq!(viewport.aria_label, "Notifications");
    assert_eq!(viewport.data_expanded, Some(""));
    assert!(viewport.style.contains("--toast-frontmost-height: 72px;"));

    let collapsed_viewport = ToastViewportAttrs::new(&config, false, "ltr");
    assert_eq!(collapsed_viewport.data_expanded, None);

    // ToastContentAttrs presence-only contract.
    let content_front = ToastContentAttrs::new(false, false);
    assert_eq!(content_front.data_expanded, None);
    assert_eq!(content_front.data_behind, None);

    let content_behind_expanded = ToastContentAttrs::new(true, true);
    assert_eq!(content_behind_expanded.data_expanded, Some(""));
    assert_eq!(content_behind_expanded.data_behind, Some(""));

    // High priority unfocused root emits role="alertdialog" and aria-hidden="true".
    let high_unfocused = ToastRootAttrs::from_input(&ToastRootAttrsInput {
        toast_type: ToastType::Error,
        priority: ToastPriority::High,
        transition_status: ToastTransitionStatus::Starting,
        dom_index: 0,
        visible_index: Some(0),
        offset_y: 0.0,
        height: Some(64.0),
        expanded: false,
        focused: false,
        limited: false,
        swiping: false,
        swipe_direction: None,
        swipe_movement_x: 0.0,
        swipe_movement_y: 0.0,
        aria_labelledby: Some(String::from("toast-1-title")),
        aria_describedby: Some(String::from("toast-1-desc")),
        test_id: Some(String::from("err-toast")),
    });
    assert_eq!(high_unfocused.role, "alertdialog");
    assert_eq!(high_unfocused.tabindex, "0");
    assert_eq!(high_unfocused.aria_modal, "false");
    assert_eq!(high_unfocused.aria_hidden, Some("true"));
    assert_eq!(high_unfocused.inert, None);
    assert_eq!(high_unfocused.data_type, "error");
    assert_eq!(high_unfocused.data_starting_style, Some(""));
    assert_eq!(high_unfocused.data_ending_style, None);
    assert_eq!(high_unfocused.data_expanded, None);
    assert_eq!(high_unfocused.data_limited, None);
    assert_eq!(high_unfocused.data_swiping, None);
    assert_eq!(high_unfocused.data_swipe_direction, None);
    assert!(high_unfocused.style.contains("--toast-index: 0;"));
    assert!(high_unfocused.style.contains("--toast-offset-y: 0px;"));
    assert!(high_unfocused.style.contains("--toast-height: 64px;"));
    assert!(high_unfocused.style.contains("--toast-swipe-movement-x: 0px;"));
    assert!(high_unfocused.style.contains("--toast-swipe-movement-y: 0px;"));

    // High priority focused root clears aria-hidden.
    let high_focused = ToastRootAttrs::from_input(&ToastRootAttrsInput {
        priority: ToastPriority::High,
        focused: true,
        ..ToastRootAttrsInput::default()
    });
    assert_eq!(high_focused.role, "alertdialog");
    assert_eq!(high_focused.aria_hidden, None);

    // Limited & ending toast emits inert="" and data-limited="", and uses dom_index for --toast-index.
    let limited_ending = ToastRootAttrs::from_input(&ToastRootAttrsInput {
        toast_type: ToastType::Info,
        priority: ToastPriority::Low,
        transition_status: ToastTransitionStatus::Ending,
        dom_index: 3,
        visible_index: None,
        offset_y: 120.0,
        height: None,
        expanded: true,
        focused: false,
        limited: true,
        swiping: true,
        swipe_direction: Some(SwipeDirection::Bottom),
        swipe_movement_x: 0.0,
        swipe_movement_y: 24.0,
        ..ToastRootAttrsInput::default()
    });
    assert_eq!(limited_ending.role, "dialog");
    assert_eq!(limited_ending.aria_hidden, None);
    assert_eq!(limited_ending.inert, Some(""));
    assert_eq!(limited_ending.data_limited, Some(""));
    assert_eq!(limited_ending.data_expanded, Some(""));
    assert_eq!(limited_ending.data_swiping, Some(""));
    assert_eq!(limited_ending.data_ending_style, Some(""));
    assert_eq!(limited_ending.data_starting_style, None);
    assert_eq!(limited_ending.data_swipe_direction, Some("down"));
    assert!(limited_ending.style.contains("--toast-index: 3;"));
    assert!(limited_ending.style.contains("--toast-offset-y: 120px;"));
    assert!(limited_ending.style.contains("--toast-swipe-movement-y: 24px;"));

    // ToastActionAttrs supports optional alt_text.
    let action_none = ToastActionAttrs::new(None);
    assert_eq!(action_none.r#type, "button");
    assert_eq!(action_none.aria_label, None);
    let action_some = ToastActionAttrs::with_type(Some(String::from("Undo")), ToastType::Success);
    assert_eq!(action_some.aria_label.as_deref(), Some("Undo"));
    assert_eq!(action_some.data_type, "success");

    // ToastCloseAttrs sets aria-hidden="true" when !expanded && !has_focus.
    let close_hidden = ToastCloseAttrs::with_state(&config, ToastType::Default, false, false);
    assert_eq!(close_hidden.aria_hidden, Some("true"));
    let close_expanded = ToastCloseAttrs::with_state(&config, ToastType::Default, true, false);
    assert_eq!(close_expanded.aria_hidden, None);
    let close_focused = ToastCloseAttrs::with_state(&config, ToastType::Default, false, true);
    assert_eq!(close_focused.aria_hidden, None);
}

#[test]
fn fm_t1_zero_duration_and_loading_toasts_are_persistent_with_no_timer() {
    let mut queue = ToastQueue::<(), u64>::new();

    let zero_item = ToastQueueItem::new(
        ToastId(0),
        ToastType::Default,
        "Persistent",
        None,
        Duration::ZERO,
        100,
        (),
    );
    assert!(!zero_item.has_timer());

    let (zero_id, timers_dirty) = queue.add_toast(zero_item, None, 100);
    assert!(!timers_dirty);
    assert!(!queue.has_active_timed_toasts());

    let loading_item = ToastQueueItem::new(
        ToastId(0),
        ToastType::Loading,
        "Loading",
        None,
        Duration::from_millis(5000),
        200,
        (),
    );
    assert!(!loading_item.has_timer());
    let (loading_id, loading_dirty) = queue.add_toast(loading_item, None, 200);
    assert!(!loading_dirty);
    assert!(!queue.has_active_timed_toasts());

    // Hovering does not enter paused state when no timed toasts exist.
    assert!(!queue.set_hovered(true, 300));
    assert!(!queue.paused);

    // Updating loading -> success with explicit Duration::ZERO still has no timer.
    let outcome = queue
        .update_with(loading_id, 400, |item| {
            item.toast_type = ToastType::Success;
            item.set_explicit_timeout(Duration::ZERO);
        })
        .expect("active toast should update");
    assert!(!outcome.should_arm_timer);
    assert!(!queue.toasts.iter().find(|t| t.id == loading_id).unwrap().has_timer());

    // Persistent zero-duration toast remains Duration::ZERO even after pause/resume attempts.
    let zero_toast = queue.toasts.iter().find(|t| t.id == zero_id).unwrap();
    assert_eq!(zero_toast.duration, Duration::ZERO);
    assert_eq!(zero_toast.remaining_duration, Duration::ZERO);
    assert!(!zero_toast.has_timer());
}

#[test]
fn fm_t2_update_ignores_dismissing_and_upsert_replaces_with_skip_on_remove() {
    let mut queue = ToastQueue::<(), u64>::new();
    let (id, _) = queue.add_toast(
        ToastQueueItem::new(
            ToastId(0),
            ToastType::Default,
            "Original",
            None,
            Duration::from_millis(5000),
            100,
            (),
        ),
        None,
        100,
    );

    // Explicit same timeout resets countdown timer and bumps update_key & generation.
    let reset_outcome = queue
        .update_with(id, 1500, |item| {
            item.set_explicit_timeout(Duration::from_millis(5000));
        })
        .expect("active toast should update");
    assert!(reset_outcome.updated);
    assert!(reset_outcome.should_arm_timer);
    assert_eq!(reset_outcome.generation, 1);
    assert_eq!(reset_outcome.update_key, 1);

    // Dismiss the toast.
    assert!(queue.dismiss_toast(id, 2000));
    let gen_before_upsert = queue.toasts[0].generation;

    // FM-T2: update_with on a Dismissing toast returns None and NEVER invokes updater closure.
    let mut closure_calls = 0usize;
    let ignored = queue.update_with(id, 2100, |item| {
        closure_calls += 1;
        item.title = String::from("Should not apply");
    });
    assert_eq!(ignored, None);
    assert_eq!(closure_calls, 0);

    // FM-T2: add_toast with the same Dismissing ID evicts with skip_on_remove == true
    // and inserts a fresh Starting toast with incremented generation.
    let upsert = queue.add_toast_detailed(
        ToastQueueItem::new(
            ToastId(0),
            ToastType::Success,
            "Fresh",
            None,
            Duration::from_millis(5000),
            2200,
            (),
        ),
        Some(id),
        2200,
    );
    assert_eq!(upsert.id, id);
    assert!(upsert.skip_on_remove);
    assert_eq!(upsert.generation, gen_before_upsert + 1);
    let evicted = upsert.evicted.expect("ending toast must be evicted");
    assert!(evicted.skip_on_remove);
    assert_eq!(queue.toasts.len(), 1);
    assert_eq!(queue.toasts[0].phase, ToastPhase::Active);
    assert_eq!(
        queue.toasts[0].transition_status,
        ToastTransitionStatus::Starting
    );
    assert_eq!(queue.toasts[0].generation, gen_before_upsert + 1);
}

#[test]
fn fm_t3_last_toast_close_clears_interaction_and_throttled_clock_jump_resumes_full_duration() {
    let mut queue = ToastQueue::<(), u64>::new();
    let (id, _) = queue.add_toast(
        ToastQueueItem::new(
            ToastId(0),
            ToastType::Default,
            "Timed",
            None,
            Duration::from_millis(5000),
            1000,
            (),
        ),
        None,
        1000,
    );

    // Simulate background-tab throttling: 8000ms elapsed (>= 5000ms remaining) before pause.
    assert!(queue.set_window_focused(false, 9000));
    assert!(queue.paused);
    assert_eq!(queue.toasts[0].remaining_duration, Duration::ZERO);

    // Resuming after throttled clock jump restores full item.duration (5000ms).
    assert!(queue.set_window_focused(true, 9500));
    assert!(!queue.paused);
    assert_eq!(
        queue.toasts[0].remaining_duration,
        Duration::from_millis(5000)
    );
    assert_eq!(queue.toasts[0].last_started_at, 9500);

    // Hover and focus while closing the last active timed toast -> clears hovered/focused/paused.
    assert!(queue.set_hovered(true, 10_000));
    assert!(!queue.set_focused(true, 10_100));
    assert!(queue.paused);
    assert!(queue.interaction_state.hovered);
    assert!(queue.interaction_state.focused);

    assert!(queue.dismiss_toast(id, 10_200));
    assert!(!queue.interaction_state.hovered);
    assert!(!queue.interaction_state.focused);
    assert!(!queue.paused);
    assert!(!queue.expanded);
}

#[test]
fn ending_toast_accounting_unlimits_fourth_toast_and_shifts_raw_offsets_without_gap() {
    let mut queue = ToastQueue::<(), u64>::new();
    queue.sync_provider_props(Duration::from_millis(5000), 3);

    // Add 4 toasts; newest is at index 0.
    let (t4, _) = queue.add_toast(
        ToastQueueItem::new(ToastId(0), ToastType::Default, "#4", None, Duration::from_millis(5000), 100, ()),
        None,
        100,
    );
    let (t3, _) = queue.add_toast(
        ToastQueueItem::new(ToastId(0), ToastType::Default, "#3", None, Duration::from_millis(5000), 200, ()),
        None,
        200,
    );
    let (t2, _) = queue.add_toast(
        ToastQueueItem::new(ToastId(0), ToastType::Default, "#2", None, Duration::from_millis(5000), 300, ()),
        None,
        300,
    );
    let (t1, _) = queue.add_toast(
        ToastQueueItem::new(ToastId(0), ToastType::Default, "#1", None, Duration::from_millis(5000), 400, ()),
        None,
        400,
    );

    // Order in queue: [t1 (#1), t2 (#2), t3 (#3), t4 (#4)].
    assert!(queue.set_toast_height(t1, 60.0));
    assert!(queue.set_toast_height(t2, 70.0));
    assert!(queue.set_toast_height(t3, 80.0));
    assert!(queue.set_toast_height(t4, 50.0));

    // Before dismiss: #4 is limited, raw offsets are 0, 60, 130, 210 (zero gap).
    assert!(!queue.toasts[0].limited);
    assert!(!queue.toasts[1].limited);
    assert!(!queue.toasts[2].limited);
    assert!(queue.toasts[3].limited);
    assert_eq!(queue.offset_y(t1), 0.0);
    assert_eq!(queue.offset_y(t2), 60.0);
    assert_eq!(queue.offset_y(t3), 130.0);
    assert_eq!(queue.offset_y(t4), 210.0);
    assert_eq!(queue.frontmost_height(), Some(60.0));

    // Close #1: #1.height becomes 0.0, visible_index becomes None/-1, #4 un-limited, #2..#4 shift with zero gap.
    assert!(queue.dismiss_toast(t1, 500));
    assert_eq!(queue.toasts[0].height, 0.0);
    assert_eq!(queue.toast_height(t1), Some(0.0));
    assert_eq!(queue.visible_index(t1), None);
    assert_eq!(queue.visible_index_isize(t1), -1);
    assert_eq!(queue.visible_index(t2), Some(0));
    assert_eq!(queue.visible_index(t3), Some(1));
    assert_eq!(queue.visible_index(t4), Some(2));
    assert!(!queue.toasts[3].limited);

    assert_eq!(queue.offset_y(t1), 0.0);
    assert_eq!(queue.offset_y(t2), 0.0);
    assert_eq!(queue.offset_y(t3), 70.0);
    assert_eq!(queue.offset_y(t4), 150.0);

    // Verify raw layout helper agrees.
    let raw = ToastStackLayout::compute_raw_offsets(&[(60.0, true), (70.0, false), (80.0, false), (50.0, false)]);
    assert_eq!(raw[0].visible_index_isize(), -1);
    assert_eq!(raw[1].offset_y, 0.0);
    assert_eq!(raw[2].offset_y, 70.0);
    assert_eq!(raw[3].offset_y, 150.0);

    // Syncing limit down to 2 re-limits #4 immediately.
    assert!(queue.sync_provider_props(Duration::from_millis(5000), 2));
    assert!(queue.toasts[3].limited);
}

#[test]
fn deferred_mouseleave_waits_for_dismissing_toast_and_touch_completion() {
    let mut queue = ToastQueue::<(), u64>::new();
    let (id1, _) = queue.add_toast(
        ToastQueueItem::new(ToastId(0), ToastType::Default, "A", None, Duration::from_millis(5000), 100, ()),
        None,
        100,
    );
    let (_id2, _) = queue.add_toast(
        ToastQueueItem::new(ToastId(0), ToastType::Default, "B", None, Duration::from_millis(5000), 200, ()),
        None,
        200,
    );

    assert!(queue.set_hovered(true, 300));
    assert!(queue.dismiss_toast(id1, 400));
    assert!(queue.has_dismissing_toasts());

    // Mouse leave while a dismissing toast is present must be deferred.
    assert!(!queue.handle_viewport_mouse_leave(450));
    assert!(queue.interaction_state.hovered);
    assert!(queue.expanded);

    // Removing the dismissing toast flushes the deferred mouseleave.
    let (removed, dirty) = queue.remove_toast_if_dismissing(id1, 500);
    assert!(removed.is_some());
    assert!(dirty);
    assert!(!queue.interaction_state.hovered);
    assert!(!queue.expanded);
    assert!(!queue.paused);

    // Touch active also defers mouseleave until touch ends.
    assert!(queue.set_hovered(true, 600));
    assert!(!queue.set_touch_active(true, 610));
    assert!(!queue.handle_viewport_mouse_leave(620));
    assert!(queue.interaction_state.hovered);
    assert!(queue.set_touch_active(false, 650));
    assert!(!queue.interaction_state.hovered);
    assert!(!queue.paused);
}

#[test]
fn swipe_reverse_cancel_sqrt_damping_and_live_direction() {
    let config = SwipeReducerConfig::default();
    assert_eq!(config.threshold, 40.0);
    assert_eq!(config.min_drag_threshold, 1.0);
    assert_eq!(config.reverse_cancel_threshold, 10.0);

    let mut reducer = SwipeGestureReducer::new(1, Point2D::new(0.0, 0.0), 0.0, config.clone());
    // Move right 25px -> live direction updates before release.
    let _ = reducer.handle_move(Point2D::new(25.0, 0.0));
    assert_eq!(reducer.current_swipe_direction(), Some(SwipeDirection::Right));
    assert!(!reducer.is_cancelled());

    // Reverse by 10px -> cancels active swipe.
    let _ = reducer.handle_move(Point2D::new(15.0, 0.0));
    assert!(reducer.is_cancelled());
    assert_eq!(reducer.handle_release(40.0), SwipeAction::SnapBack);

    // Disallowed axis applies sign(d) * sqrt(|d|) damping.
    let (dx, dy) = apply_directional_damping(-25.0, -16.0, &config.allowed_directions);
    assert!((dx - (-5.0)).abs() < 1e-6);
    assert!((dy - (-4.0)).abs() < 1e-6);
}

#[test]
fn toast_queue_toaster_id_filtered_visibility_and_loading_update_transition() {
    let mut queue = ToastQueue::<ToastPosition, u64>::with_toaster_id("custom-toaster");
    assert_eq!(queue.toaster_id(), Some("custom-toaster"));
    assert_eq!(ToastQueue::<(), u64>::with_toaster_id("").toaster_id(), None);

    queue.config.visible_toasts = 2;

    let (tl1, _) = queue.add_toast(
        ToastQueueItem::new(
            ToastId(0),
            ToastType::Default,
            "TL 1",
            None,
            Duration::from_millis(5000),
            100,
            ToastPosition::TopLeft,
        ),
        None,
        100,
    );
    let (br1, _) = queue.add_toast(
        ToastQueueItem::new(
            ToastId(0),
            ToastType::Loading,
            "Loading BR",
            None,
            Duration::from_millis(2500),
            200,
            ToastPosition::BottomRight,
        ),
        None,
        200,
    );
    let (tl2, _) = queue.add_toast(
        ToastQueueItem::new(
            ToastId(0),
            ToastType::Info,
            "TL 2",
            None,
            Duration::from_millis(5000),
            300,
            ToastPosition::TopLeft,
        ),
        None,
        300,
    );
    let (tl3, _) = queue.add_toast(
        ToastQueueItem::new(
            ToastId(0),
            ToastType::Success,
            "TL 3",
            None,
            Duration::from_millis(5000),
            400,
            ToastPosition::TopLeft,
        ),
        None,
        400,
    );

    let tl_slice = queue.visible_items_filtered(|item| item.meta == ToastPosition::TopLeft);
    assert_eq!(tl_slice.len(), 3);
    assert_eq!(tl_slice[0].0.id, tl3);
    assert!(tl_slice[0].1);
    assert_eq!(tl_slice[1].0.id, tl2);
    assert!(tl_slice[1].1);
    assert_eq!(tl_slice[2].0.id, tl1);
    assert!(!tl_slice[2].1);

    let br_slice = queue.visible_items_filtered(|item| item.meta == ToastPosition::BottomRight);
    assert_eq!(br_slice.len(), 1);
    assert_eq!(br_slice[0].0.id, br1);
    assert!(br_slice[0].1);

    // Updating non-existent toast returns None.
    assert_eq!(queue.update_with(ToastId(999), 500, |_| {}), None);

    // Transition Loading -> Success bumps generation, content_generation, update_key, and arms timer.
    let outcome = queue
        .update_with(br1, 600, |item| {
            item.toast_type = ToastType::Success;
            item.title = String::from("Saved");
        })
        .expect("loading toast should update");
    assert!(outcome.updated);
    assert!(outcome.should_arm_timer);
    assert_eq!(outcome.generation, 1);
    assert_eq!(outcome.update_key, 1);

    let updated = queue.toasts.iter().find(|t| t.id == br1).unwrap();
    assert_eq!(updated.toast_type, ToastType::Success);
    assert_eq!(updated.title, "Saved");
    assert_eq!(updated.content_generation, 1);
    assert_eq!(updated.update_key, 1);
    assert_eq!(updated.generation, 1);
    assert_eq!(updated.remaining_duration, Duration::from_millis(2500));
    assert_eq!(updated.last_started_at, 600);

    // Content-only update increments content_generation & update_key without restarting timer generation.
    let content_only = queue
        .update_with(br1, 700, |item| {
            item.description = Some(String::from("Details"));
        })
        .expect("active toast should update");
    assert!(content_only.updated);
    assert!(!content_only.should_arm_timer);
    assert_eq!(content_only.generation, 1);
    assert_eq!(content_only.update_key, 2);

    // Transition Success -> Loading bumps generation to cancel old timer and does NOT arm timer.
    let back_to_loading = queue
        .update_with(br1, 800, |item| {
            item.toast_type = ToastType::Loading;
        })
        .expect("active toast should update");
    assert!(back_to_loading.updated);
    assert!(!back_to_loading.should_arm_timer);
    assert_eq!(back_to_loading.generation, 2);
}

#[test]
fn toast_positioner_config_three_tier_precedence_and_defaults() {
    // Neither prop nor toast config -> concrete defaults.
    let empty = ToastPositionerConfig::default();
    let defaults = ToastPositionerConfig::resolve_with_override(&empty, None);
    assert_eq!(defaults, ToastPositionerResolved::default());
    assert_eq!(defaults.anchor, None);
    assert_eq!(defaults.position_method, FloatingPositionMethod::Absolute);
    assert_eq!(defaults.side, PlacementSide::Top);
    assert_eq!(defaults.align, PlacementAlign::Center);
    assert_eq!(defaults.side_offset, 0.0);
    assert_eq!(defaults.align_offset, 0.0);
    assert_eq!(defaults.collision_boundary, None);
    assert_eq!(defaults.collision_padding, 5.0);
    assert_eq!(defaults.arrow_padding, 5.0);
    assert!(!defaults.sticky);
    assert!(!defaults.disable_anchor_tracking);
    assert_eq!(defaults.collision_avoidance, FloatingCollisionAvoidance::popup());

    // Unset prop inherits toast config.
    let toast_cfg = ToastPositionerConfig::new()
        .with_anchor("save-btn")
        .with_position_method(FloatingPositionMethod::Fixed)
        .with_side(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(12.0)
        .with_align_offset(4.0)
        .with_collision_boundary("main-scroll")
        .with_collision_padding(16.0)
        .with_arrow_padding(8.0)
        .with_sticky(true)
        .with_disable_anchor_tracking(true)
        .with_collision_avoidance(FloatingCollisionAvoidance::shift_only());

    let inherited = ToastPositionerConfig::resolve_with_override(&empty, Some(&toast_cfg));
    assert_eq!(inherited.anchor.as_deref(), Some("save-btn"));
    assert_eq!(inherited.position_method, FloatingPositionMethod::Fixed);
    assert_eq!(inherited.side, PlacementSide::Bottom);
    assert_eq!(inherited.align, PlacementAlign::Start);
    assert_eq!(inherited.side_offset, 12.0);
    assert_eq!(inherited.align_offset, 4.0);
    assert_eq!(inherited.collision_boundary.as_deref(), Some("main-scroll"));
    assert_eq!(inherited.collision_padding, 16.0);
    assert_eq!(inherited.arrow_padding, 8.0);
    assert!(inherited.sticky);
    assert!(inherited.disable_anchor_tracking);
    assert_eq!(
        inherited.collision_avoidance,
        FloatingCollisionAvoidance::shift_only()
    );

    // Explicit prop overrides toast config while unset props still inherit.
    let prop_override = ToastPositionerConfig::new()
        .with_side(PlacementSide::Right)
        .with_side_offset(6.0)
        .with_sticky(false);
    let merged = toast_cfg.resolve_with(&prop_override);
    assert_eq!(merged.anchor.as_deref(), Some("save-btn"));
    assert_eq!(merged.side, PlacementSide::Right);
    assert_eq!(merged.align, PlacementAlign::Start);
    assert_eq!(merged.side_offset, 6.0);
    assert_eq!(merged.align_offset, 4.0);
    assert!(!merged.sticky);
    assert!(merged.disable_anchor_tracking);
}

#[test]
fn toast_positioner_and_arrow_attrs() {
    let starting = ToastPositionerAttrs::from_input(&ToastPositionerAttrsInput {
        side: PlacementSide::Bottom,
        align: PlacementAlign::End,
        anchor_hidden: true,
        toast_index: 2,
        transition_status: ToastTransitionStatus::Starting,
        floating_style: Some(String::from("position: absolute; top: 0px; left: 0px;")),
    });
    assert_eq!(starting.role, "presentation");
    assert_eq!(starting.data_side, "bottom");
    assert_eq!(starting.data_align, "end");
    assert_eq!(starting.data_anchor_hidden, Some(""));
    assert_eq!(starting.toast_index, 2);
    assert!(starting.is_starting);
    assert!(starting.style.contains("--toast-index: 2;"));
    assert!(starting.style.contains("transition: none;"));
    assert!(starting.style.contains("position: absolute; top: 0px; left: 0px;"));
    assert!(!starting.style.contains("data-starting-style"));
    assert!(!starting.style.contains("data-ending-style"));

    let active = ToastPositionerAttrs::from_input(&ToastPositionerAttrsInput {
        side: PlacementSide::Top,
        align: PlacementAlign::Center,
        anchor_hidden: false,
        toast_index: 0,
        transition_status: ToastTransitionStatus::Active,
        floating_style: None,
    });
    assert_eq!(active.data_anchor_hidden, None);
    assert!(!active.is_starting);
    assert_eq!(active.style, "--toast-index: 0;");
    assert!(!active.style.contains("transition: none;"));

    let ending = ToastPositionerAttrs::from_input(&ToastPositionerAttrsInput {
        toast_index: 3,
        transition_status: ToastTransitionStatus::Ending,
        ..ToastPositionerAttrsInput::default()
    });
    assert!(!ending.is_starting);
    assert_eq!(ending.style, "--toast-index: 3;");

    let centered_arrow = ToastArrowAttrs::from_arrow_position(
        PlacementSide::Top,
        PlacementAlign::Center,
        FloatingArrowPosition::new(Some(24.0), None, false),
    );
    assert_eq!(centered_arrow.aria_hidden, "true");
    assert_eq!(centered_arrow.data_side, "top");
    assert_eq!(centered_arrow.data_align, "center");
    assert_eq!(centered_arrow.data_uncentered, None);
    assert_eq!(centered_arrow.style, "position: absolute; left: 24px;");

    let clamped_arrow = ToastArrowAttrs::from_arrow_position(
        PlacementSide::Left,
        PlacementAlign::Start,
        FloatingArrowPosition::new(Some(10.5), Some(18.0), false).with_uncentered(true),
    );
    assert_eq!(clamped_arrow.aria_hidden, "true");
    assert_eq!(clamped_arrow.data_side, "left");
    assert_eq!(clamped_arrow.data_align, "start");
    assert_eq!(clamped_arrow.data_uncentered, Some(""));
    assert_eq!(
        clamped_arrow.style,
        "position: absolute; left: 10.5px; top: 18px;"
    );
}
