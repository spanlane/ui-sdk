use alloc::{
    string::{String, ToString},
    vec,
};
use core::ops::Deref;

use crate::kernel::PreventableEvent;

use super::{
    attrs::{ToastActionAttrs, ToastCloseAttrs, ToastRootAttrs, ToastViewportAttrs},
    types::{
        SwipeDirection, TOAST_PARTS, ToastActionEvent, ToastClassNames, ToastConfig, ToastPart,
        ToastPhase, ToastPosition, ToastType,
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
    assert_eq!(TOAST_PARTS.len(), 7);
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
