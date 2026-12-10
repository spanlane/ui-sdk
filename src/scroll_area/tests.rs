use crate::foundation::shared::{Direction, Orientation, ScopeHandle};

use super::{
    attrs::{
        ScrollAreaContentAttributes, ScrollAreaCornerAttributes, ScrollAreaRootAttributes,
        ScrollAreaScrollbarAttributes, ScrollAreaThumbAttributes, ScrollAreaViewportAttributes,
    },
    relationships::ScrollAreaRelationships,
    state::{
        ScrollArea, clamp, effective_scroll_direction, get_scroll_position_from_pointer,
        get_scroll_position_from_pointer_for_orientation, get_thumb_offset_from_scroll,
        get_thumb_offset_from_scroll_for_orientation, get_thumb_size, has_corner, has_thumb,
        is_overflowing, is_scrollbar_visible, is_scrolling_within_scrollbar_bounds, linear_scale,
        thumb_ratio, transition_scroll_state,
    },
    types::{
        DEFAULT_SCROLL_HIDE_DELAY_MS, SCROLL_AREA_MIN_THUMB_SIZE, SCROLL_AREA_PARTS,
        ScrollAreaPart, ScrollAreaSizes, ScrollAreaStateEvent, ScrollAreaType,
        ScrollAreaVisibilityState, ScrollbarPadding,
    },
};

#[test]
fn test_scroll_area_parts_enum_and_constants() {
    assert_eq!(SCROLL_AREA_PARTS.len(), 6);
    assert_eq!(ScrollAreaPart::Root.as_str(), "root");
    assert_eq!(ScrollAreaPart::Viewport.as_str(), "viewport");
    assert_eq!(ScrollAreaPart::Content.as_str(), "content");
    assert_eq!(ScrollAreaPart::Scrollbar.as_str(), "scrollbar");
    assert_eq!(ScrollAreaPart::Thumb.as_str(), "thumb");
    assert_eq!(ScrollAreaPart::Corner.as_str(), "corner");

    assert_eq!(SCROLL_AREA_MIN_THUMB_SIZE, 18.0);
    assert_eq!(DEFAULT_SCROLL_HIDE_DELAY_MS, 600);

    assert_eq!(ScrollAreaType::default(), ScrollAreaType::Hover);
    assert_eq!(ScrollAreaType::Hover.as_str(), "hover");
    assert_eq!(ScrollAreaType::Scroll.as_str(), "scroll");
    assert_eq!(ScrollAreaType::Auto.as_str(), "auto");
    assert_eq!(ScrollAreaType::Always.as_str(), "always");

    assert_eq!(
        ScrollAreaVisibilityState::default(),
        ScrollAreaVisibilityState::Hidden
    );
    assert_eq!(ScrollAreaVisibilityState::Hidden.as_str(), "hidden");
    assert_eq!(ScrollAreaVisibilityState::Showing.as_str(), "showing");
    assert_eq!(ScrollAreaVisibilityState::Scrolling.as_str(), "scrolling");
    assert_eq!(
        ScrollAreaVisibilityState::Interacting.as_str(),
        "interacting"
    );
    assert_eq!(ScrollAreaVisibilityState::Idle.as_str(), "idle");
    assert_eq!(ScrollAreaVisibilityState::Visible.as_str(), "visible");

    assert!(!ScrollAreaVisibilityState::Hidden.is_visible());
    assert!(ScrollAreaVisibilityState::Scrolling.is_visible());
    assert!(ScrollAreaVisibilityState::Interacting.is_visible());
    assert!(ScrollAreaVisibilityState::Idle.is_visible());
    assert!(ScrollAreaVisibilityState::Visible.is_visible());
}

#[test]
fn test_thumb_ratio_and_has_thumb() {
    assert_eq!(thumb_ratio(0.0, 100.0), 0.0);
    assert_eq!(thumb_ratio(100.0, 0.0), 0.0);
    assert_eq!(thumb_ratio(-50.0, 100.0), 0.0);
    assert_eq!(thumb_ratio(100.0, -50.0), 0.0);

    let sizes_overflow = ScrollAreaSizes::new(1000.0, 200.0, 200.0, ScrollbarPadding::default());
    assert!(has_thumb(sizes_overflow));
    assert!(is_overflowing(sizes_overflow));

    let sizes_no_overflow = ScrollAreaSizes::new(200.0, 200.0, 200.0, ScrollbarPadding::default());
    assert!(!has_thumb(sizes_no_overflow));
    assert!(!is_overflowing(sizes_no_overflow));

    let sizes_content_smaller =
        ScrollAreaSizes::new(100.0, 200.0, 200.0, ScrollbarPadding::default());
    assert!(!has_thumb(sizes_content_smaller));
    assert!(!is_overflowing(sizes_content_smaller));
}

#[test]
fn test_thumb_size_minimum_18px_clamp() {
    let huge_content_sizes =
        ScrollAreaSizes::new(100_000.0, 100.0, 100.0, ScrollbarPadding::default());
    let thumb_size = get_thumb_size(huge_content_sizes);
    assert_eq!(thumb_size, 18.0);

    let normal_sizes = ScrollAreaSizes::new(400.0, 200.0, 200.0, ScrollbarPadding::default());
    assert_eq!(get_thumb_size(normal_sizes), 100.0);

    let padded_sizes = ScrollAreaSizes::new(400.0, 200.0, 200.0, ScrollbarPadding::new(10.0, 10.0));
    assert_eq!(get_thumb_size(padded_sizes), 90.0);
}

#[test]
fn test_linear_scale_and_clamp() {
    assert_eq!(linear_scale((0.0, 100.0), (0.0, 50.0), 50.0), 25.0);
    assert_eq!(linear_scale((0.0, 100.0), (0.0, 50.0), 0.0), 0.0);
    assert_eq!(linear_scale((0.0, 100.0), (0.0, 50.0), 100.0), 50.0);

    assert_eq!(linear_scale((50.0, 50.0), (0.0, 100.0), 50.0), 0.0);
    assert_eq!(linear_scale((0.0, 100.0), (50.0, 50.0), 25.0), 50.0);

    assert_eq!(clamp(50.0, 0.0, 100.0), 50.0);
    assert_eq!(clamp(-10.0, 0.0, 100.0), 0.0);
    assert_eq!(clamp(150.0, 0.0, 100.0), 100.0);
    assert_eq!(clamp(50.0, 100.0, 0.0), 50.0);
}

#[test]
fn test_thumb_offset_from_scroll_ltr_and_rtl() {
    let sizes = ScrollAreaSizes::new(1000.0, 200.0, 200.0, ScrollbarPadding::default());

    assert_eq!(
        get_thumb_offset_from_scroll(0.0, sizes, Direction::Ltr),
        0.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(400.0, sizes, Direction::Ltr),
        80.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(800.0, sizes, Direction::Ltr),
        160.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(1000.0, sizes, Direction::Ltr),
        160.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(-50.0, sizes, Direction::Ltr),
        0.0
    );

    assert_eq!(
        get_thumb_offset_from_scroll(0.0, sizes, Direction::Rtl),
        0.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(-400.0, sizes, Direction::Rtl),
        -80.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(-800.0, sizes, Direction::Rtl),
        -160.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(-1000.0, sizes, Direction::Rtl),
        -160.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll(50.0, sizes, Direction::Rtl),
        0.0
    );
}

#[test]
fn test_scroll_position_from_pointer_ltr_and_rtl() {
    let sizes = ScrollAreaSizes::new(1000.0, 200.0, 200.0, ScrollbarPadding::default());

    assert_eq!(
        get_scroll_position_from_pointer(20.0, 0.0, sizes, Direction::Ltr),
        0.0
    );
    assert_eq!(
        get_scroll_position_from_pointer(100.0, 0.0, sizes, Direction::Ltr),
        400.0
    );
    assert_eq!(
        get_scroll_position_from_pointer(180.0, 0.0, sizes, Direction::Ltr),
        800.0
    );

    assert_eq!(
        get_scroll_position_from_pointer(20.0, 0.0, sizes, Direction::Rtl),
        -800.0
    );
    assert_eq!(
        get_scroll_position_from_pointer(100.0, 0.0, sizes, Direction::Rtl),
        -400.0
    );
    assert_eq!(
        get_scroll_position_from_pointer(180.0, 0.0, sizes, Direction::Rtl),
        0.0
    );
}

#[test]
fn test_effective_scroll_direction() {
    assert_eq!(
        effective_scroll_direction(Orientation::Horizontal, Direction::Ltr),
        Direction::Ltr
    );
    assert_eq!(
        effective_scroll_direction(Orientation::Horizontal, Direction::Rtl),
        Direction::Rtl
    );
    assert_eq!(
        effective_scroll_direction(Orientation::Vertical, Direction::Ltr),
        Direction::Ltr
    );
    assert_eq!(
        effective_scroll_direction(Orientation::Vertical, Direction::Rtl),
        Direction::Ltr
    );
    assert_eq!(
        effective_scroll_direction(Orientation::Both, Direction::Ltr),
        Direction::Ltr
    );
    assert_eq!(
        effective_scroll_direction(Orientation::Both, Direction::Rtl),
        Direction::Ltr
    );
}

#[test]
fn test_orientation_aware_thumb_offset_and_pointer_scroll_ltr_and_rtl() {
    let sizes = ScrollAreaSizes::new(1000.0, 200.0, 200.0, ScrollbarPadding::default());

    // Vertical LTR and Vertical RTL both map [0, max_scroll] <-> [0, max_thumb].
    for dir in [Direction::Ltr, Direction::Rtl] {
        assert_eq!(
            get_thumb_offset_from_scroll_for_orientation(0.0, sizes, Orientation::Vertical, dir),
            0.0
        );
        assert_eq!(
            get_thumb_offset_from_scroll_for_orientation(400.0, sizes, Orientation::Vertical, dir),
            80.0
        );
        assert_eq!(
            get_thumb_offset_from_scroll_for_orientation(800.0, sizes, Orientation::Vertical, dir),
            160.0
        );
        assert_eq!(
            get_thumb_offset_from_scroll_for_orientation(1000.0, sizes, Orientation::Vertical, dir),
            160.0
        );
        assert_eq!(
            get_thumb_offset_from_scroll_for_orientation(-50.0, sizes, Orientation::Vertical, dir),
            0.0
        );

        assert_eq!(
            get_scroll_position_from_pointer_for_orientation(
                20.0,
                0.0,
                sizes,
                Orientation::Vertical,
                dir
            ),
            0.0
        );
        assert_eq!(
            get_scroll_position_from_pointer_for_orientation(
                100.0,
                0.0,
                sizes,
                Orientation::Vertical,
                dir
            ),
            400.0
        );
        assert_eq!(
            get_scroll_position_from_pointer_for_orientation(
                180.0,
                0.0,
                sizes,
                Orientation::Vertical,
                dir
            ),
            800.0
        );
    }

    // Horizontal LTR maps [0, max_scroll] <-> [0, max_thumb].
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Ltr
        ),
        0.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            400.0,
            sizes,
            Orientation::Horizontal,
            Direction::Ltr
        ),
        80.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            800.0,
            sizes,
            Orientation::Horizontal,
            Direction::Ltr
        ),
        160.0
    );
    assert_eq!(
        get_scroll_position_from_pointer_for_orientation(
            20.0,
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Ltr
        ),
        0.0
    );
    assert_eq!(
        get_scroll_position_from_pointer_for_orientation(
            100.0,
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Ltr
        ),
        400.0
    );
    assert_eq!(
        get_scroll_position_from_pointer_for_orientation(
            180.0,
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Ltr
        ),
        800.0
    );

    // Horizontal RTL maps [-max_scroll, 0] <-> [-max_thumb, 0] (right-edge origin).
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        0.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            -400.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        -80.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            -800.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        -160.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            -1000.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        -160.0
    );
    assert_eq!(
        get_thumb_offset_from_scroll_for_orientation(
            50.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        0.0
    );
    assert_eq!(
        get_scroll_position_from_pointer_for_orientation(
            20.0,
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        -800.0
    );
    assert_eq!(
        get_scroll_position_from_pointer_for_orientation(
            100.0,
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        -400.0
    );
    assert_eq!(
        get_scroll_position_from_pointer_for_orientation(
            180.0,
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl
        ),
        0.0
    );
}

#[test]
fn test_orientation_aware_drag_round_trip_ltr_and_rtl() {
    let sizes = ScrollAreaSizes::new(1000.0, 200.0, 200.0, ScrollbarPadding::new(10.0, 10.0));
    let thumb_size = get_thumb_size(sizes);
    let max_thumb = (sizes.scrollbar_size - sizes.padding.total()) - thumb_size;
    let min_pointer = sizes.padding.start + thumb_size / 2.0;

    for frac in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let pointer_pos = min_pointer + frac * max_thumb;

        // Vertical LTR, Vertical RTL, Horizontal LTR round-trip directly to [0, max_thumb].
        for (orientation, dir) in [
            (Orientation::Vertical, Direction::Ltr),
            (Orientation::Vertical, Direction::Rtl),
            (Orientation::Horizontal, Direction::Ltr),
        ] {
            let scroll = get_scroll_position_from_pointer_for_orientation(
                pointer_pos,
                0.0,
                sizes,
                orientation,
                dir,
            );
            let offset =
                get_thumb_offset_from_scroll_for_orientation(scroll, sizes, orientation, dir);
            assert!(
                (offset - frac * max_thumb).abs() < 1e-9,
                "expected offset {} for ({orientation:?}, {dir:?}, frac={frac}), got {offset}",
                frac * max_thumb
            );
        }

        // Horizontal RTL round-trips to [-max_thumb, 0] relative to right-edge origin:
        // visual position from track start is `max_thumb + offset == frac * max_thumb`.
        let rtl_scroll = get_scroll_position_from_pointer_for_orientation(
            pointer_pos,
            0.0,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl,
        );
        let rtl_offset = get_thumb_offset_from_scroll_for_orientation(
            rtl_scroll,
            sizes,
            Orientation::Horizontal,
            Direction::Rtl,
        );
        let visual_from_left = max_thumb + rtl_offset;
        assert!(
            (visual_from_left - frac * max_thumb).abs() < 1e-9,
            "expected RTL visual position {} for frac={frac}, got {visual_from_left} (offset={rtl_offset})",
            frac * max_thumb
        );
    }
}

#[test]
fn test_is_scrolling_within_scrollbar_bounds() {
    assert!(is_scrolling_within_scrollbar_bounds(50.0, 100.0));
    assert!(!is_scrolling_within_scrollbar_bounds(0.0, 100.0));
    assert!(!is_scrolling_within_scrollbar_bounds(100.0, 100.0));
    assert!(!is_scrolling_within_scrollbar_bounds(-10.0, 100.0));
    assert!(!is_scrolling_within_scrollbar_bounds(120.0, 100.0));
}

#[test]
fn test_scroll_state_machine_transitions() {
    let mut state = ScrollAreaVisibilityState::Hidden;

    state = transition_scroll_state(state, ScrollAreaStateEvent::Scroll);
    assert_eq!(state, ScrollAreaVisibilityState::Scrolling);

    state = transition_scroll_state(state, ScrollAreaStateEvent::PointerEnter);
    assert_eq!(state, ScrollAreaVisibilityState::Interacting);

    state = transition_scroll_state(state, ScrollAreaStateEvent::Scroll);
    assert_eq!(state, ScrollAreaVisibilityState::Interacting);

    state = transition_scroll_state(state, ScrollAreaStateEvent::PointerLeave);
    assert_eq!(state, ScrollAreaVisibilityState::Idle);

    state = transition_scroll_state(state, ScrollAreaStateEvent::Scroll);
    assert_eq!(state, ScrollAreaVisibilityState::Scrolling);

    state = transition_scroll_state(state, ScrollAreaStateEvent::ScrollEnd);
    assert_eq!(state, ScrollAreaVisibilityState::Idle);

    state = transition_scroll_state(state, ScrollAreaStateEvent::Hide);
    assert_eq!(state, ScrollAreaVisibilityState::Hidden);
}

#[test]
fn test_visibility_across_all_scroll_area_types() {
    assert!(!is_scrollbar_visible(
        ScrollAreaType::Hover,
        ScrollAreaVisibilityState::Hidden,
        false,
        true
    ));
    assert!(!is_scrollbar_visible(
        ScrollAreaType::Hover,
        ScrollAreaVisibilityState::Hidden,
        true,
        false
    ));
    assert!(is_scrollbar_visible(
        ScrollAreaType::Hover,
        ScrollAreaVisibilityState::Hidden,
        true,
        true
    ));

    assert!(!is_scrollbar_visible(
        ScrollAreaType::Scroll,
        ScrollAreaVisibilityState::Hidden,
        false,
        true
    ));
    assert!(is_scrollbar_visible(
        ScrollAreaType::Scroll,
        ScrollAreaVisibilityState::Scrolling,
        false,
        true
    ));
    assert!(is_scrollbar_visible(
        ScrollAreaType::Scroll,
        ScrollAreaVisibilityState::Interacting,
        false,
        true
    ));
    assert!(is_scrollbar_visible(
        ScrollAreaType::Scroll,
        ScrollAreaVisibilityState::Idle,
        false,
        true
    ));

    assert!(!is_scrollbar_visible(
        ScrollAreaType::Auto,
        ScrollAreaVisibilityState::Hidden,
        false,
        false
    ));
    assert!(is_scrollbar_visible(
        ScrollAreaType::Auto,
        ScrollAreaVisibilityState::Hidden,
        false,
        true
    ));

    assert!(is_scrollbar_visible(
        ScrollAreaType::Always,
        ScrollAreaVisibilityState::Hidden,
        false,
        false
    ));
}

#[test]
fn test_corner_visibility_conditions() {
    assert!(has_corner(ScrollAreaType::Auto, true, true));
    assert!(!has_corner(ScrollAreaType::Auto, true, false));
    assert!(!has_corner(ScrollAreaType::Auto, false, true));
    assert!(!has_corner(ScrollAreaType::Auto, false, false));

    // Scroll mode never renders corner.
    assert!(!has_corner(ScrollAreaType::Scroll, true, true));

    assert!(has_corner(ScrollAreaType::Always, true, true));
}

#[test]
fn test_relationships_deterministic_ids() {
    let scope = ScopeHandle::root("scroll-area").child("test-instance");
    let rels = ScrollAreaRelationships::new(scope.clone());

    assert_eq!(rels.scope(), &scope);
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(rels.viewport_id(), scope.qualify("viewport"));
    assert_eq!(rels.content_id(), scope.qualify("content"));
    assert_eq!(rels.scrollbar_x_id(), scope.qualify("scrollbar-x"));
    assert_eq!(rels.scrollbar_y_id(), scope.qualify("scrollbar-y"));
    assert_eq!(rels.thumb_x_id(), scope.qualify("thumb-x"));
    assert_eq!(rels.thumb_y_id(), scope.qualify("thumb-y"));
    assert_eq!(rels.corner_id(), scope.qualify("corner"));

    assert_eq!(
        rels.scrollbar_id(Orientation::Horizontal),
        scope.qualify("scrollbar-x")
    );
    assert_eq!(
        rels.scrollbar_id(Orientation::Vertical),
        scope.qualify("scrollbar-y")
    );
    assert_eq!(
        rels.thumb_id(Orientation::Horizontal),
        scope.qualify("thumb-x")
    );
    assert_eq!(
        rels.thumb_id(Orientation::Vertical),
        scope.qualify("thumb-y")
    );
}

#[test]
fn test_attributes_contracts_and_strict_disabled_omission() {
    let root = ScrollAreaRootAttributes::new("root-id")
        .with_dir(Some(Direction::Ltr))
        .with_disabled(false);
    assert_eq!(root.id(), "root-id");
    assert_eq!(root.dir_str(), Some("ltr"));
    assert_eq!(root.data_disabled(), None);

    let root_disabled = ScrollAreaRootAttributes::new("root-id").with_disabled(true);
    assert_eq!(root_disabled.data_disabled(), Some(""));

    let viewport = ScrollAreaViewportAttributes::new("vp-id");
    assert_eq!(viewport.id(), "vp-id");
    assert_eq!(viewport.tabindex(), 0);
    assert_eq!(viewport.data_disabled(), None);

    let content = ScrollAreaContentAttributes::new("content-id");
    assert_eq!(content.id(), "content-id");
    assert_eq!(content.role(), "presentation");

    let scrollbar = ScrollAreaScrollbarAttributes::new("sb-id", Orientation::Vertical, "vp-id")
        .with_visible(true)
        .with_disabled(false);
    assert_eq!(scrollbar.role(), "scrollbar");
    assert_eq!(scrollbar.aria_orientation(), "vertical");
    assert_eq!(scrollbar.aria_controls(), "vp-id");
    assert_eq!(scrollbar.data_orientation(), "vertical");
    assert_eq!(scrollbar.data_state(), "visible");
    assert_eq!(scrollbar.data_disabled(), None);

    let thumb = ScrollAreaThumbAttributes::new("th-id").with_visible(false);
    assert_eq!(thumb.id(), "th-id");
    assert_eq!(thumb.data_state(), "hidden");
    assert_eq!(thumb.data_disabled(), None);

    let corner = ScrollAreaCornerAttributes::new("cn-id");
    assert_eq!(corner.id(), "cn-id");
    assert_eq!(corner.data_state(), "visible");
}

#[test]
fn test_scroll_area_pure_state_builder() {
    let scope = ScopeHandle::root("scroll-area").child("demo");
    let rels = ScrollAreaRelationships::new(scope);

    let sizes_x = ScrollAreaSizes::new(800.0, 200.0, 200.0, ScrollbarPadding::default());
    let sizes_y = ScrollAreaSizes::new(1200.0, 300.0, 300.0, ScrollbarPadding::default());

    let area = ScrollArea::new(rels.clone(), ScrollAreaType::Hover)
        .with_dir(Direction::Rtl)
        .with_scroll_hide_delay(800)
        .with_sizes(Orientation::Horizontal, sizes_x)
        .with_sizes(Orientation::Vertical, sizes_y)
        .with_scrollbar_enabled(Orientation::Horizontal, true)
        .with_scrollbar_enabled(Orientation::Vertical, true)
        .with_hover_visible(true);

    assert_eq!(area.dir(), Direction::Rtl);
    assert_eq!(area.scroll_hide_delay(), 800);
    assert!(area.is_scrollbar_enabled(Orientation::Horizontal));
    assert!(area.is_scrollbar_enabled(Orientation::Vertical));
    assert!(area.is_overflowing(Orientation::Horizontal));
    assert!(area.is_overflowing(Orientation::Vertical));
    assert!(area.is_scrollbar_visible(Orientation::Horizontal));
    assert!(area.is_scrollbar_visible(Orientation::Vertical));
    assert!(area.has_corner());
    assert_eq!(area.thumb_size(Orientation::Horizontal), 50.0);
    assert_eq!(area.thumb_size(Orientation::Vertical), 75.0);

    let area_both = ScrollArea::new(rels, ScrollAreaType::Hover)
        .with_sizes(Orientation::Both, sizes_x)
        .with_scrollbar_enabled(Orientation::Both, true);
    assert!(area_both.is_scrollbar_enabled(Orientation::Both));
    assert_eq!(area_both.sizes(Orientation::Both), sizes_x);
}
