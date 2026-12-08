use alloc::{
    string::{String, ToString},
    vec,
};
use core::ops::Deref;

use crate::kernel::PreventableEvent;

use super::{
    attrs::{ToastActionAttrs, ToastCloseAttrs, ToastRootAttrs, ToastViewportAttrs},
    state::{ToastQueue, ToastQueueItem, ToastUpdateOutcome},
    types::{
        SwipeDirection, TOAST_PARTS, ToastActionEvent, ToastClassNames, ToastConfig, ToastId,
        ToastPart, ToastPhase, ToastPosition, ToastType,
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
fn toast_attrs_emit_brand_neutral_aria_and_data_attributes() {
    assert_eq!(TOAST_PARTS.len(), 8);
    assert_eq!(ToastPart::Portal.as_str(), "portal");
    assert_eq!(ToastPart::Close.as_str(), "close");

    let config = ToastConfig::default();
    assert_eq!(
        config.effective_swipe_directions(),
        vec![SwipeDirection::Bottom, SwipeDirection::Right]
    );

    let viewport =
        ToastViewportAttrs::with_position_and_front_height(&config, true, "ltr", ToastPosition::TopLeft, Some(72.0));
    assert_eq!(viewport.role, "region");
    assert_eq!(viewport.aria_label, "Notifications (F8)");
    assert_eq!(viewport.tabindex, "-1");
    assert_eq!(viewport.data_expanded, "true");
    assert_eq!(viewport.data_position, "top-left");
    assert_eq!(viewport.data_x_position, "left");
    assert_eq!(viewport.data_y_position, "top");
    assert!(viewport.style.contains("--front-toast-height: 72px;"));
    assert!(viewport.style.contains("--width: 356px;"));
    assert!(viewport.style.contains("--gap: 14px;"));

    let error_root = ToastRootAttrs::new(
        ToastType::Error,
        ToastPhase::Active,
        0,
        3,
        Some("err-toast".to_string()),
    );
    assert_eq!(error_root.role, "alert");
    assert_eq!(error_root.aria_live, "assertive");
    assert_eq!(error_root.aria_atomic, "true");
    assert_eq!(error_root.data_state, "open");
    assert_eq!(error_root.data_front, "true");
    assert_eq!(error_root.data_visible, "true");
    assert_eq!(error_root.data_dismissible, "true");
    assert_eq!(error_root.data_testid.as_deref(), Some("err-toast"));

    let loading_root = ToastRootAttrs::new(ToastType::Loading, ToastPhase::Dismissing, 3, 3, None);
    assert_eq!(loading_root.role, "status");
    assert_eq!(loading_root.aria_live, "polite");
    assert_eq!(loading_root.data_state, "closed");
    assert_eq!(loading_root.data_front, "false");
    assert_eq!(loading_root.data_visible, "false");
    assert_eq!(loading_root.data_dismissible, "false");

    let action = ToastActionAttrs::new(String::from("Undo action"));
    assert_eq!(action.r#type, "button");
    assert_eq!(action.aria_label, "Undo action");

    let mut close = ToastCloseAttrs::new(&config);
    assert_eq!(close.r#type, "button");
    assert_eq!(close.aria_label, "Close notification");
    assert_eq!(close.data_toast_announce_exclude, "true");
    assert!(close.announce_exclude());

    close.data_toast_announce_exclude = "false";
    assert!(!close.announce_exclude());
}

#[test]
fn toast_queue_toaster_id_filtered_visibility_and_loading_update_transition() {
    use core::time::Duration;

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
            Duration::from_millis(4000),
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
            Duration::from_millis(4000),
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
            Duration::from_millis(4000),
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

    // Updating non-existent toast returns NOT_FOUND
    assert_eq!(
        queue.update_with(ToastId(999), 500, |_| {}),
        ToastUpdateOutcome::NOT_FOUND
    );

    // Transition Loading -> Success must bump generation & content_generation and arm timer
    let outcome = queue.update_with(br1, 600, |item| {
        item.toast_type = ToastType::Success;
        item.title = String::from("Saved");
    });
    assert!(outcome.updated);
    assert!(outcome.should_arm_timer);
    assert_eq!(outcome.generation, 1);

    let updated = queue.toasts.iter().find(|t| t.id == br1).unwrap();
    assert_eq!(updated.toast_type, ToastType::Success);
    assert_eq!(updated.title, "Saved");
    assert_eq!(updated.content_generation, 1);
    assert_eq!(updated.generation, 1);
    assert_eq!(updated.remaining_duration, Duration::from_millis(2500));
    assert_eq!(updated.last_started_at, 600);

    // Content-only update on an Active non-Loading toast increments content_generation
    // without restarting timer generation
    let content_only = queue.update_with(br1, 700, |item| {
        item.description = Some(String::from("Details"));
    });
    assert!(content_only.updated);
    assert!(!content_only.should_arm_timer);
    assert_eq!(content_only.generation, 1);
    let updated2 = queue.toasts.iter().find(|t| t.id == br1).unwrap();
    assert_eq!(updated2.content_generation, 2);

    // Transition Success -> Loading bumps generation to cancel old timer and does NOT arm timer
    let back_to_loading = queue.update_with(br1, 800, |item| {
        item.toast_type = ToastType::Loading;
    });
    assert!(back_to_loading.updated);
    assert!(!back_to_loading.should_arm_timer);
    assert_eq!(back_to_loading.generation, 2);
}
