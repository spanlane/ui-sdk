use alloc::{collections::BTreeSet, string::String, vec};

use super::*;

fn sample_viewport(scroll_top: f64, client_height: f64, scroll_height: f64) -> ViewportMetrics {
    ViewportMetrics::new(0.0, client_height, client_height, scroll_height, scroll_top)
}

fn sample_items(count: usize, item_height: f64, scroll_top: f64) -> alloc::vec::Vec<ItemGeometry> {
    (0..count)
        .map(|index| {
            let doc_top = (index as f64) * item_height;
            let top = doc_top - scroll_top;
            ItemGeometry::new(top, item_height).with_message_id(alloc::format!("m{index}"))
        })
        .collect()
}

#[test]
fn geometry_content_bottom_and_scrollable_edges() {
    let padding = BlockPadding::new(10.0, 20.0);
    let viewport = sample_viewport(0.0, 200.0, 530.0);
    let items = vec![
        ItemGeometry::new(10.0, 100.0).with_message_id("m1"),
        ItemGeometry::new(110.0, 400.0).with_message_id("m2"),
    ];

    assert_eq!(content_bottom(&items, &viewport, padding), 530.0);
    let scrollable = compute_scrollable(&items, &viewport, padding, DEFAULT_SCROLL_EDGE_THRESHOLD);
    assert_eq!(scrollable, MessageScrollerScrollable::new(false, true));
    assert_eq!(scrollable.to_data_attr(), Some("end"));

    let mid_viewport = sample_viewport(100.0, 200.0, 530.0);
    let mid_items = vec![
        ItemGeometry::new(-90.0, 100.0).with_message_id("m1"),
        ItemGeometry::new(10.0, 400.0).with_message_id("m2"),
    ];
    let mid_scrollable =
        compute_scrollable(&mid_items, &mid_viewport, padding, DEFAULT_SCROLL_EDGE_THRESHOLD);
    assert_eq!(mid_scrollable, MessageScrollerScrollable::new(true, true));
    assert_eq!(mid_scrollable.to_data_attr(), Some("start end"));

    let bottom_viewport = sample_viewport(330.0, 200.0, 530.0);
    let bottom_items = vec![
        ItemGeometry::new(-320.0, 100.0).with_message_id("m1"),
        ItemGeometry::new(-220.0, 400.0).with_message_id("m2"),
    ];
    let bottom_scrollable = compute_scrollable(
        &bottom_items,
        &bottom_viewport,
        padding,
        DEFAULT_SCROLL_EDGE_THRESHOLD,
    );
    assert_eq!(bottom_scrollable, MessageScrollerScrollable::new(true, false));
    assert_eq!(bottom_scrollable.to_data_attr(), Some("start"));
}

#[test]
fn geometry_element_scroll_top_alignments() {
    let viewport = sample_viewport(100.0, 300.0, 1000.0);
    let padding = BlockPadding::new(16.0, 24.0);
    // doc top = 250.0, viewport top = 150.0, height = 80.0
    let item = ItemGeometry::new(150.0, 80.0).with_message_id("m3");

    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::Start, 10.0),
        250.0 - 16.0 - 10.0
    );
    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::End, 10.0),
        250.0 - 300.0 + 80.0 + 24.0 + 10.0
    );
    // inset_height = 300 - 16 - 24 = 260; (260 - 80)/2 = 90
    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::Center, 0.0),
        250.0 - 16.0 - 90.0
    );
    // Nearest when already inside [116, 376] -> unchanged scroll_top (100.0)
    assert_eq!(
        element_scroll_top(&item, &viewport, padding, ScrollAlign::Nearest, 0.0),
        100.0
    );
    // Nearest when above viewport
    let above = ItemGeometry::new(-50.0, 40.0); // doc top = 50
    assert_eq!(
        element_scroll_top(&above, &viewport, padding, ScrollAlign::Nearest, 5.0),
        50.0 - 16.0 - 5.0
    );
}

#[test]
fn geometry_visibility_and_anchor_selectors() {
    let viewport = sample_viewport(0.0, 300.0, 800.0);
    let items = vec![
        ItemGeometry::new(0.0, 50.0)
            .with_message_id("a1")
            .with_scroll_anchor(true),
        ItemGeometry::new(60.0, 80.0)
            .with_message_id("a2")
            .with_scroll_anchor(true),
        ItemGeometry::new(150.0, 100.0).with_message_id("m3"),
        ItemGeometry::new(320.0, 100.0)
            .with_message_id("a4")
            .with_scroll_anchor(true),
    ];

    // Reading line = 0 + 0 + 64 = 64.
    // a1 ends at 50 <= 64 (not visible), top 0 <= 64.5 (anchor)
    // a2 is [60, 140]: bottom 140 > 64 (visible), top 60 <= 64.5 (overrides current anchor -> a2)
    // m3 is [150, 250]: visible
    // a4 is [320, 420]: below viewport bottom 300 (not visible, not <= 64.5)
    let vis = compute_visibility_state(&items, &viewport, 0.0, 64.0, None);
    assert_eq!(vis.current_anchor_id.as_deref(), Some("a2"));
    assert_eq!(vis.visible_message_ids, vec!["a2", "m3"]);

    // With explicit observer set
    let mut observed = BTreeSet::new();
    observed.insert(String::from("m3"));
    let obs_vis = compute_visibility_state(&items, &viewport, 0.0, 64.0, Some(&observed));
    assert_eq!(obs_vis.current_anchor_id.as_deref(), Some("a2"));
    assert_eq!(obs_vis.visible_message_ids, vec!["m3"]);

    assert_eq!(
        last_scroll_anchor(&items).and_then(|i| i.message_id.as_deref()),
        Some("a4")
    );
    assert_eq!(
        new_scroll_anchor(&items, 1).and_then(|i| i.message_id.as_deref()),
        Some("a2")
    );
    assert!(has_multiple_new_scroll_anchors(&items, 1));
    assert!(!has_multiple_new_scroll_anchors(&items, 2));
}

#[test]
fn geometry_tail_spacer_and_prepend_restore_delta() {
    let viewport = sample_viewport(0.0, 400.0, 500.0);
    let items = vec![ItemGeometry::new(0.0, 250.0).with_message_id("m1")];
    assert_eq!(tail_spacer_height(&items, &viewport, BlockPadding::ZERO, 200.0), 350.0);
    assert_eq!(tail_spacer_height(&items, &viewport, BlockPadding::ZERO, 0.0), 150.0);
    assert_eq!(max_scroll_top(&viewport), 100.0);

    assert_eq!(prepend_restore_delta(40.0, 40.3), None);
    assert_eq!(prepend_restore_delta(40.0, 140.0), Some(100.0));
}

#[test]
fn state_follow_mode_reconcile_and_published_mask() {
    let mut state = MessageScrollerState::new().with_auto_scroll(true);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);

    // Content grows while following bottom: scroll_top did not decrease, so stay following
    state.reconcile_follow_mode(MessageScrollerScrollable::new(true, true), 300.0);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);
    assert_eq!(
        state.published_scrollable(MessageScrollerScrollable::new(true, true)),
        MessageScrollerScrollable::new(true, false)
    );

    // User drags scrollbar up (scroll_top decreases) -> releases to FreeScrolling
    state.reconcile_follow_mode(MessageScrollerScrollable::new(true, true), 250.0);
    assert_eq!(state.mode(), MessageScrollerMode::FreeScrolling);
    assert_eq!(
        state.published_scrollable(MessageScrollerScrollable::new(true, true)),
        MessageScrollerScrollable::new(true, true)
    );

    // User scrolls back to bottom -> re-arms FollowingBottom
    state.reconcile_follow_mode(MessageScrollerScrollable::new(true, false), 400.0);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);

    // Deliberate key intent releases FollowingBottom
    assert!(state.handle_key_down("PageUp"));
    assert_eq!(state.mode(), MessageScrollerMode::FreeScrolling);
    assert!(!state.handle_key_down("a"));
}

#[test]
fn state_content_change_default_position_prepend_and_anchor_handoff() {
    let mut state = MessageScrollerState::new()
        .with_auto_scroll(true)
        .with_default_scroll_position(Some(DefaultScrollPosition::End));

    let vp = sample_viewport(0.0, 300.0, 600.0);
    let items = sample_items(6, 100.0, 0.0);

    // Initial non-empty content applies DefaultScrollPosition::End
    let cmds = state.handle_content_change(&items, &vp, BlockPadding::ZERO);
    assert!(state.is_default_scroll_position_applied());
    assert!(!state.is_pending_default_scroll());
    assert!(cmds.iter().any(|c| matches!(
        c,
        MessageScrollerCommand::ScrollTo {
            top,
            autoscrolling: true,
            ..
        } if (*top - 300.0).abs() < 0.01
    )));

    // Append a single new scroll anchor -> anchors to that turn with tail spacer
    let vp_at_end = sample_viewport(300.0, 300.0, 700.0);
    let mut items_with_anchor = sample_items(6, 100.0, 300.0);
    items_with_anchor.push(
        ItemGeometry::new(300.0, 100.0)
            .with_message_id("turn-2")
            .with_scroll_anchor(true),
    );
    let anchor_cmds = state.handle_content_change(&items_with_anchor, &vp_at_end, BlockPadding::ZERO);
    assert_eq!(state.mode(), MessageScrollerMode::AnchoredToMessage);
    assert_eq!(state.anchored_message_id(), Some("turn-2"));
    assert!(state.spacer_height() > 0.0);
    assert!(anchor_cmds
        .iter()
        .any(|c| matches!(c, MessageScrollerCommand::SetTailSpacerHeight { height } if *height > 0.0)));

    // Streaming reply grows content below anchor until spacer hits 0 -> hands off to FollowingBottom
    let vp_grown = sample_viewport(536.0, 300.0, 1100.0);
    let mut grown_items = sample_items(6, 100.0, 536.0);
    grown_items.push(
        ItemGeometry::new(64.0, 100.0)
            .with_message_id("turn-2")
            .with_scroll_anchor(true),
    );
    grown_items.push(ItemGeometry::new(164.0, 400.0).with_message_id("reply-2"));
    let resize_cmds = state.handle_resize(&grown_items, &vp_grown, BlockPadding::ZERO);
    assert_eq!(state.spacer_height(), 0.0);
    assert_eq!(state.mode(), MessageScrollerMode::FollowingBottom);
    assert!(resize_cmds
        .iter()
        .any(|c| matches!(c, MessageScrollerCommand::ScrollTo { autoscrolling: true, .. })));
}

#[test]
fn state_prepend_restore_and_pending_scroll_to_message() {
    let mut state = MessageScrollerState::new();
    let vp = sample_viewport(0.0, 300.0, 300.0);

    // Queue scroll_to_message while empty
    let queued = state.scroll_to_message("async-m2", &[], &vp, BlockPadding::ZERO, ScrollOptions::new());
    assert!(queued.is_some());
    assert!(state.pending_scroll_to_message().is_some());

    // Content arrives with async-m2 -> flushes pending jump
    let items = vec![
        ItemGeometry::new(0.0, 120.0).with_message_id("async-m1"),
        ItemGeometry::new(120.0, 120.0).with_message_id("async-m2"),
    ];
    let flush_cmds = state.handle_content_change(&items, &vp, BlockPadding::ZERO);
    assert!(state.pending_scroll_to_message().is_none());
    assert_eq!(state.mode(), MessageScrollerMode::SettlingJump);
    assert!(flush_cmds
        .iter()
        .any(|c| matches!(c, MessageScrollerCommand::ScrollTo { top, .. } if (*top - 120.0).abs() < 0.01)));

    // Prepend an older message shifting async-m1 down by 80px
    let prepended_items = vec![
        ItemGeometry::new(0.0, 80.0).with_message_id("older-0"),
        ItemGeometry::new(80.0, 120.0).with_message_id("async-m1"),
        ItemGeometry::new(200.0, 120.0).with_message_id("async-m2"),
    ];
    let prepend_cmds = state.handle_content_change(&prepended_items, &vp, BlockPadding::ZERO);
    assert!(prepend_cmds
        .iter()
        .any(|c| matches!(c, MessageScrollerCommand::AdjustScrollTop { delta } if (*delta - 80.0).abs() < 0.01)));
}

#[test]
fn attrs_projections_match_contract() {
    let mut state = MessageScrollerState::new();
    let vp = sample_viewport(50.0, 200.0, 600.0);
    let items = sample_items(6, 100.0, 50.0);
    state.commit_scroll_state(&items, &vp, BlockPadding::ZERO);
    state.set_autoscrolling(true);

    let root = state.root_attrs();
    assert_eq!(root.data_scrollable(), Some("start end"));
    assert_eq!(root.data_autoscrolling(), Some(""));
    assert_eq!(root.data_pending_scroll(), Some(""));

    let viewport = state.viewport_attrs();
    assert_eq!(viewport.role(), "region");
    assert_eq!(viewport.aria_label(), "Messages");
    assert_eq!(viewport.tabindex(), 0);
    assert_eq!(viewport.data_scrollable(), Some("start end"));

    let content = state.content_attrs();
    assert_eq!(content.role(), "log");
    assert_eq!(content.aria_relevant(), "additions");

    let item = state.item_attrs(Some(String::from("m1")), true);
    assert_eq!(item.data_message_id(), Some("m1"));
    assert_eq!(item.data_scroll_anchor(), "true");

    let end_btn = state.button_attrs(ButtonDirection::End);
    assert_eq!(end_btn.button_type(), "button");
    assert!(!end_btn.is_inert());
    assert_eq!(end_btn.tabindex(), None);
    assert_eq!(end_btn.data_active(), "true");
    assert_eq!(end_btn.data_direction(), "end");

    let inactive_btn = MessageScrollerButtonAttrs::new(ButtonDirection::Start, false);
    assert!(inactive_btn.is_inert());
    assert_eq!(inactive_btn.tabindex(), Some(-1));
    assert_eq!(inactive_btn.data_active(), "false");
    assert_eq!(inactive_btn.data_direction(), "start");
}
