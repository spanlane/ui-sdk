use alloc::{string::ToString, vec};

use crate::{
    foundation::{
        overlay::{DismissBehavior, PlacementAlign, PlacementSide, PortalHost, Presence, PresenceState},
        shared::ScopeHandle,
    },
    kernel::SelectionMode,
};

use super::*;

#[test]
fn select_mode_is_unit_enum_and_preserves_builder_order_with_allow_deselect() {
    let scope = ScopeHandle::root("select").child("order");

    assert_eq!(SelectMode::default(), SelectMode::Single);
    assert!(SelectMode::Single.is_single());
    assert!(!SelectMode::Single.is_multiple());
    assert!(SelectMode::Multiple.is_multiple());
    assert_eq!(SelectionMode::from(SelectMode::Single), SelectionMode::Single);
    assert_eq!(
        SelectionMode::from(SelectMode::Multiple),
        SelectionMode::Multiple
    );

    // Calling with_allow_deselect after with_multiple must NOT clobber Multiple mode.
    let multi_then_deselect = Select::new(scope.clone())
        .with_multiple(true)
        .with_allow_deselect(false);
    assert_eq!(multi_then_deselect.mode(), SelectMode::Multiple);
    assert!(multi_then_deselect.is_multiple());
    assert!(!multi_then_deselect.allows_deselect());

    // Calling with_multiple(false) after with_allow_deselect(true) must NOT clobber allow_deselect.
    let deselect_then_single = Select::new(scope)
        .with_allow_deselect(true)
        .with_multiple(false);
    assert_eq!(deselect_then_single.mode(), SelectMode::Single);
    assert!(deselect_then_single.allows_deselect());
}

#[test]
fn select_lifecycle_delegates_open_portal_presence_and_dismiss_policy() {
    let scope = ScopeHandle::root("select").child("lifecycle");
    let mut select = Select::new(scope)
        .with_open(true)
        .with_portal_host(PortalHost::named("overlay-root"))
        .with_retained_mount(true)
        .with_escape_key_down_behavior(DismissBehavior::DeferOtherwiseClose)
        .with_interact_outside_behavior(DismissBehavior::Ignore);

    assert!(select.is_open());
    assert!(select.lifecycle().is_open());
    assert_eq!(select.portal_host().as_str(), "overlay-root");
    assert_eq!(select.portal_attributes().host().as_str(), "overlay-root");
    assert_eq!(select.presence().state(), PresenceState::Mounted);
    assert!(select.presence().retain_mount());
    assert_eq!(
        select.escape_key_down_behavior(),
        DismissBehavior::DeferOtherwiseClose
    );
    assert_eq!(select.interact_outside_behavior(), DismissBehavior::Ignore);

    // Closing with retained mount suspends presence via SelectLifecycle.
    select.lifecycle_mut().set_open(false);
    assert!(!select.is_open());
    assert_eq!(select.presence().state(), PresenceState::Suspended);
    assert_eq!(select.root_attributes().data_state_str(), "closed");

    let custom_presence = Presence::new(false).with_retained_mount(false);
    let replaced = select.with_presence(custom_presence);
    assert_eq!(replaced.presence().state(), PresenceState::Unmounted);
    assert!(!replaced.presence().retain_mount());
}

#[test]
fn apply_toggle_single_multiple_clear_disabled_and_read_only() {
    let scope = ScopeHandle::root("select").child("toggle");

    // Single mode without allow_deselect: select changes, re-clicking same value is no-op but closes.
    let single_empty = Select::new(scope.clone());
    assert!(!single_empty.has_selected_value());
    let picked = single_empty.apply_toggle("apple");
    assert_eq!(picked.next_value.as_deref(), Some("apple"));
    assert_eq!(picked.next_values, vec!["apple"]);
    assert!(picked.changed);
    assert!(picked.should_close);

    let single_selected = single_empty.with_value(Some("apple".to_string()));
    assert!(single_selected.has_selected_value());
    assert!(single_selected.is_value_selected("apple"));
    assert!(!single_selected.is_value_selected("banana"));
    assert!(!single_selected.is_value_selected(""));

    let reclick_locked = single_selected.apply_toggle("apple");
    assert_eq!(reclick_locked.next_value.as_deref(), Some("apple"));
    assert!(!reclick_locked.changed);
    assert!(reclick_locked.should_close);

    // Single mode with allow_deselect: re-clicking selected item clears value and closes.
    let single_deselectable = single_selected.clone().with_allow_deselect(true);
    let deselected = single_deselectable.apply_toggle("apple");
    assert_eq!(deselected.next_value, None);
    assert!(deselected.next_values.is_empty());
    assert!(deselected.changed);
    assert!(deselected.should_close);

    // Empty string clears selection in both single and multiple modes.
    let cleared = single_selected.apply_toggle("");
    assert_eq!(cleared.next_value, None);
    assert!(cleared.next_values.is_empty());
    assert!(cleared.changed);
    assert!(cleared.should_close);

    // Multiple mode toggles membership and keeps popup open.
    let multi = Select::new(scope.clone())
        .with_multiple(true)
        .with_values(vec!["a".to_string()]);
    assert!(multi.has_selected_value());
    assert!(multi.is_value_selected("a"));

    let added = multi.apply_toggle("b");
    assert_eq!(added.next_value.as_deref(), Some("a"));
    assert_eq!(added.next_values, vec!["a", "b"]);
    assert!(added.changed);
    assert!(!added.should_close);

    let removed_last = multi.apply_toggle("a");
    assert_eq!(removed_last.next_value, None);
    assert!(removed_last.next_values.is_empty());
    assert!(removed_last.changed);
    assert!(!removed_last.should_close);

    // Read-only and disabled block selection changes while keeping state intact.
    let read_only = single_selected.clone().with_read_only(true);
    assert!(read_only.is_read_only());
    let ro_outcome = read_only.apply_toggle("banana");
    assert_eq!(ro_outcome.next_value.as_deref(), Some("apple"));
    assert!(!ro_outcome.changed);
    assert!(!ro_outcome.should_close);

    let disabled = single_selected.with_disabled(true);
    let dis_outcome = disabled.apply_toggle("banana");
    assert_eq!(dis_outcome.next_value.as_deref(), Some("apple"));
    assert!(!dis_outcome.changed);
    assert!(!dis_outcome.should_close);
}

#[test]
fn select_hover_highlight_attrs_and_relationships_contract() {
    let scope = ScopeHandle::root("select").child("attrs");
    let select = Select::new(scope.clone())
        .with_open(true)
        .with_required(true)
        .with_highlight_item_on_hover(false)
        .with_value(Some("opt-1".to_string()));

    assert!(!select.highlight_item_on_hover());
    assert_eq!(Select::parts().len(), 16);

    let trigger = select.trigger_attributes();
    assert_eq!(trigger.role(), "combobox");
    assert_eq!(trigger.aria_haspopup(), "listbox");
    assert_eq!(trigger.aria_expanded(), "true");
    assert_eq!(trigger.aria_controls(), Some(select.relationships().content_id()));
    assert_eq!(trigger.aria_required(), Some("true"));
    assert!(!trigger.is_placeholder());

    let content = select.content_attributes_with_side_and_align(
        Some(select.relationships().item_id("opt-1")),
        PlacementSide::Top,
        PlacementAlign::End,
    );
    assert_eq!(content.role(), "listbox");
    assert_eq!(content.data_side_str(), "top");
    assert_eq!(content.data_align_str(), "end");

    let selected_item = select.item_attributes("opt-1", true, false);
    assert_eq!(selected_item.aria_selected(), "true");
    assert_eq!(selected_item.data_state(), "checked");
    assert!(selected_item.is_highlighted());
    assert_eq!(selected_item.data_disabled(), None);

    let disabled_item = select.item_attributes("opt-2", false, true);
    assert_eq!(disabled_item.aria_selected(), "false");
    assert_eq!(disabled_item.aria_disabled(), Some("true"));
    assert_eq!(disabled_item.data_disabled(), Some(""));
}

#[test]
fn select_position_enum_defaults_to_item_aligned_and_maps_strings() {
    assert_eq!(SelectPosition::default(), SelectPosition::ItemAligned);
    assert_eq!(SelectPosition::ItemAligned.as_str(), "item-aligned");
    assert!(SelectPosition::ItemAligned.is_item_aligned());
    assert!(!SelectPosition::ItemAligned.is_popper());

    assert_eq!(SelectPosition::Popper.as_str(), "popper");
    assert!(SelectPosition::Popper.is_popper());
    assert!(!SelectPosition::Popper.is_item_aligned());
}

#[test]
fn compute_item_aligned_position_aligns_ltr_rtl_scroll_and_fallback() {
    // 1. Exact LTR alignment when full content fits inside viewport.
    let ltr_input = ItemAlignedPositionInput {
        trigger_rect: Rect2D::new(200.0, 282.0, 180.0, 36.0), // middle_y = 300.0
        value_rect: Some(Rect2D::new(212.0, 290.0, 100.0, 20.0)),
        content_rect: Rect2D::new(0.0, 0.0, 180.0, 168.0),
        selected_item_rect: Some(Rect2D::new(4.0, 68.0, 172.0, 32.0)),
        selected_item_text_rect: Some(Rect2D::new(24.0, 74.0, 100.0, 20.0)), // offset 24px from content left
        viewport_scroll_height: 160.0,
        selected_item_offset_top: 64.0, // item #3 (index 2 * 32px), middle = 64 + 16 = 80
        content_border_top: 1.0,
        content_padding_top: 3.0, // chrome_top = 4.0 -> content_top_to_item_middle = 84.0
        content_padding_bottom: 3.0,
        content_border_bottom: 1.0, // full_content_height = 168.0
        window_width: 1280.0,
        window_height: 800.0,
        content_margin: SELECT_ITEM_ALIGNED_CONTENT_MARGIN,
        direction: Direction::Ltr,
    };
    let ltr = compute_item_aligned_position(&ltr_input);
    assert!(!ltr.fell_back_to_popper);
    // raw_left = value_rect.left (212) - item_text_offset (24) = 188
    assert_eq!(ltr.left, 188.0);
    // min_width = trigger.width (180) + (200 - 188) = 192
    assert_eq!(ltr.min_width, 192.0);
    // top = trigger_middle_y (300) - content_top_to_item_middle (84) = 216
    assert_eq!(ltr.top, 216.0);
    assert_eq!(ltr.height, 168.0);
    assert_eq!(ltr.scroll_top, 0.0);

    // 2. Long scrollable list with top overflow computes scroll_top to preserve item alignment.
    let long_input = ItemAlignedPositionInput {
        trigger_rect: Rect2D::new(200.0, 382.0, 180.0, 36.0), // middle_y = 400.0
        value_rect: None,
        content_rect: Rect2D::new(0.0, 0.0, 180.0, 960.0),
        selected_item_rect: Some(Rect2D::new(0.0, 480.0, 180.0, 32.0)),
        selected_item_text_rect: None,
        viewport_scroll_height: 960.0,
        selected_item_offset_top: 480.0, // middle = 496.0
        content_border_top: 0.0,
        content_padding_top: 0.0,
        content_padding_bottom: 0.0,
        content_border_bottom: 0.0,
        window_width: 1280.0,
        window_height: 800.0,
        content_margin: 10.0, // available_height = 780.0
        direction: Direction::Ltr,
    };
    let long_pos = compute_item_aligned_position(&long_input);
    assert!(!long_pos.fell_back_to_popper);
    assert_eq!(long_pos.top, 10.0);
    assert_eq!(long_pos.height, 780.0);
    // top (10) + content_top_to_item_middle (496) - scroll_top (106) == trigger_middle_y (400)
    assert_eq!(long_pos.scroll_top, 106.0);

    // 3. RTL horizontal alignment keeps content aligned with right edge of value text.
    let rtl_input = ItemAlignedPositionInput {
        trigger_rect: Rect2D::new(900.0, 282.0, 180.0, 36.0), // right = 1080
        value_rect: Some(Rect2D::new(968.0, 290.0, 100.0, 20.0)), // right = 1068
        content_rect: Rect2D::new(0.0, 0.0, 180.0, 160.0),    // right = 180
        selected_item_rect: Some(Rect2D::new(0.0, 32.0, 180.0, 32.0)),
        selected_item_text_rect: Some(Rect2D::new(56.0, 38.0, 100.0, 20.0)), // right = 156, offset from content right = 24
        viewport_scroll_height: 160.0,
        selected_item_offset_top: 32.0,
        content_border_top: 0.0,
        content_padding_top: 0.0,
        content_padding_bottom: 0.0,
        content_border_bottom: 0.0,
        window_width: 1280.0,
        window_height: 800.0,
        content_margin: 10.0,
        direction: Direction::Rtl,
    };
    let rtl = compute_item_aligned_position(&rtl_input);
    assert!(!rtl.fell_back_to_popper);
    // raw_right_edge = 1068 + 24 = 1092, right_delta = 1092 - 1080 = 12, min_width = 192
    // raw_left = 1092 - 192 = 900
    assert_eq!(rtl.min_width, 192.0);
    assert_eq!(rtl.left, 900.0);

    // 4. Missing selected item falls back to popper.
    let missing_item = ItemAlignedPositionInput {
        selected_item_rect: None,
        ..ltr_input
    };
    assert!(compute_item_aligned_position(&missing_item).fell_back_to_popper);

    // 5. Off-screen trigger falls back to popper.
    let offscreen = ItemAlignedPositionInput {
        trigger_rect: Rect2D::new(200.0, -100.0, 180.0, 36.0),
        ..ltr_input
    };
    assert!(compute_item_aligned_position(&offscreen).fell_back_to_popper);
}
