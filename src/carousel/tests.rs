use alloc::{format, string::String, vec};

use crate::{
    foundation::shared::{Direction, ScopeHandle},
    kernel::{KeyModifiers, NavKey},
};

use super::*;

#[test]
fn track_translate_percent_handles_horizontal_ltr_rtl_and_vertical() {
    assert_eq!(
        track_translate_percent(0, CarouselOrientation::Horizontal, Direction::Ltr),
        (0.0, 0.0)
    );
    assert_eq!(
        track_translate_percent(2, CarouselOrientation::Horizontal, Direction::Ltr),
        (-200.0, 0.0)
    );
    assert_eq!(
        track_translate_percent(2, CarouselOrientation::Horizontal, Direction::Rtl),
        (200.0, 0.0)
    );
    assert_eq!(
        track_translate_percent(0, CarouselOrientation::Vertical, Direction::Ltr),
        (0.0, 0.0)
    );
    assert_eq!(
        track_translate_percent(3, CarouselOrientation::Vertical, Direction::Ltr),
        (0.0, -300.0)
    );
    assert_eq!(
        track_translate_percent(3, CarouselOrientation::Vertical, Direction::Rtl),
        (0.0, -300.0)
    );

    let state = CarouselState::new(
        4,
        CarouselOptions::new()
            .with_orientation(CarouselOrientation::Horizontal)
            .with_direction(Direction::Ltr)
            .with_start_index(1),
    );
    assert_eq!(state.track_transform_css(), "translate3d(-100%, 0%, 0)");
}

#[test]
fn clamped_navigation_respects_bounds_and_can_scroll_flags() {
    let mut state = CarouselState::new(3, CarouselOptions::new());
    assert_eq!(state.selected_scroll_snap(), 0);
    assert_eq!(state.snap_count(), 3);
    assert!(!state.can_scroll_prev());
    assert!(state.can_scroll_next());
    assert_eq!(state.progress(), 0.0);

    // At start, prev is a no-op.
    let t = state.scroll_prev();
    assert!(!t.changed);
    assert_eq!(t.active_index, 0);
    assert_eq!(t.reason, None);

    // Advance to index 1.
    let t = state.scroll_next();
    assert!(t.changed);
    assert_eq!(t.previous_index, 0);
    assert_eq!(t.active_index, 1);
    assert_eq!(t.reason, Some(CarouselChangeReason::NextPress));
    assert!(state.can_scroll_prev());
    assert!(state.can_scroll_next());
    assert_eq!(state.progress(), 0.5);

    // Advance to index 2 (last).
    let t = state.scroll_next();
    assert!(t.changed);
    assert_eq!(t.active_index, 2);
    assert!(state.can_scroll_prev());
    assert!(!state.can_scroll_next());
    assert_eq!(state.progress(), 1.0);

    // At end, next is a no-op.
    let t = state.scroll_next();
    assert!(!t.changed);
    assert_eq!(t.active_index, 2);

    // Clamped scroll_to beyond bounds clamps to last index.
    let t = state.scroll_to(99);
    assert!(!t.changed);
    assert_eq!(t.active_index, 2);

    let t = state.scroll_to(0);
    assert!(t.changed);
    assert_eq!(t.active_index, 0);
    assert_eq!(t.reason, Some(CarouselChangeReason::Imperative));
}

#[test]
fn looping_navigation_wraps_at_both_ends_and_on_scroll_to() {
    let mut state = CarouselState::new(3, CarouselOptions::new().with_loop(true));
    assert!(state.can_scroll_prev());
    assert!(state.can_scroll_next());

    // Wrap backwards from 0 -> 2.
    let t = state.scroll_prev();
    assert!(t.changed);
    assert_eq!(t.active_index, 2);

    // Wrap forwards from 2 -> 0.
    let t = state.scroll_next();
    assert!(t.changed);
    assert_eq!(t.active_index, 0);

    // Modular wrap on scroll_to.
    let t = state.scroll_to(5);
    assert!(t.changed);
    assert_eq!(t.active_index, 2);
}

#[test]
fn scroll_snap_list_and_progress_cover_empty_single_and_multi() {
    let empty = CarouselState::new(0, CarouselOptions::new());
    assert_eq!(empty.snap_count(), 0);
    assert!(empty.scroll_snap_list().is_empty());
    assert_eq!(empty.progress(), 0.0);
    assert!(!empty.can_scroll_prev());
    assert!(!empty.can_scroll_next());

    let single = CarouselState::new(1, CarouselOptions::new().with_loop(true));
    assert_eq!(single.snap_count(), 1);
    assert_eq!(single.scroll_snap_list(), vec![0.0]);
    assert_eq!(single.progress(), 0.0);
    assert!(!single.can_scroll_prev());
    assert!(!single.can_scroll_next());

    let five = CarouselState::new(5, CarouselOptions::new());
    assert_eq!(five.scroll_snap_list(), vec![0.0, 0.25, 0.5, 0.75, 1.0]);

    let grouped = CarouselState::new(
        5,
        CarouselOptions::new().with_slides_per_move(CarouselSlidesPerMove::Count(2)),
    );
    assert_eq!(grouped.snap_count(), 3);
    assert_eq!(grouped.scroll_snap_list(), vec![0.0, 0.5, 1.0]);
    assert!(grouped.is_slide_active(0));
    assert!(grouped.is_slide_active(1));
    assert!(!grouped.is_slide_active(2));
}

#[test]
fn keyboard_intents_respect_orientation_and_direction() {
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowRight", CarouselOrientation::Horizontal, Direction::Ltr),
        Some(CarouselKeyIntent::Next)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowLeft", CarouselOrientation::Horizontal, Direction::Ltr),
        Some(CarouselKeyIntent::Previous)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowRight", CarouselOrientation::Horizontal, Direction::Rtl),
        Some(CarouselKeyIntent::Previous)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowLeft", CarouselOrientation::Horizontal, Direction::Rtl),
        Some(CarouselKeyIntent::Next)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowDown", CarouselOrientation::Horizontal, Direction::Ltr),
        None
    );

    assert_eq!(
        CarouselKeyIntent::from_key("ArrowDown", CarouselOrientation::Vertical, Direction::Ltr),
        Some(CarouselKeyIntent::Next)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowUp", CarouselOrientation::Vertical, Direction::Ltr),
        Some(CarouselKeyIntent::Previous)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowLeft", CarouselOrientation::Vertical, Direction::Ltr),
        None
    );
    assert_eq!(
        CarouselKeyIntent::from_key("Home", CarouselOrientation::Vertical, Direction::Ltr),
        Some(CarouselKeyIntent::First)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("End", CarouselOrientation::Horizontal, Direction::Rtl),
        Some(CarouselKeyIntent::Last)
    );

    // Indicator keys accept both axes.
    assert_eq!(
        CarouselKeyIntent::from_indicator_key("ArrowUp", Direction::Ltr),
        Some(CarouselKeyIntent::Previous)
    );
    assert_eq!(
        CarouselKeyIntent::from_indicator_key("ArrowLeft", Direction::Rtl),
        Some(CarouselKeyIntent::Next)
    );

    let mut state = CarouselState::new(4, CarouselOptions::new().with_autoplay(true));
    assert!(state.is_playing());
    let t = state.handle_key("End");
    assert!(t.changed);
    assert_eq!(t.active_index, 3);
    assert_eq!(t.reason, Some(CarouselChangeReason::ListNavigation));
    assert!(t.playing_changed);
    assert!(!state.is_playing());

    let t = state.handle_key("Home");
    assert!(t.changed);
    assert_eq!(t.active_index, 0);
}

#[test]
fn pure_layout_helpers_group_align_merge_and_detect_visibility() {
    // 5 slides, each 100px wide, 0 gap, viewport 300px, max_scroll = 200px.
    let slides = [
        CarouselSlideBox::new(0.0, 100.0),
        CarouselSlideBox::new(100.0, 100.0),
        CarouselSlideBox::new(200.0, 100.0),
        CarouselSlideBox::new(300.0, 100.0),
        CarouselSlideBox::new(400.0, 100.0),
    ];

    assert_eq!(
        group_slides(&slides, 300.0, CarouselSlidesPerMove::Count(2)),
        vec![vec![0, 1], vec![2, 3], vec![4]]
    );
    assert_eq!(
        group_slides(&slides, 300.0, CarouselSlidesPerMove::Auto),
        vec![vec![0, 1, 2], vec![3, 4]]
    );

    assert_eq!(align_offset(CarouselAlign::Start, 300.0, 100.0), 0.0);
    assert_eq!(align_offset(CarouselAlign::Center, 300.0, 100.0), 100.0);
    assert_eq!(align_offset(CarouselAlign::End, 300.0, 100.0), 200.0);

    // Five 100px slides in a 300px viewport with slides_per_move = 1 merge the
    // last 3 slides onto max_scroll = 200.0, yielding 3 pages.
    let pages = carousel_pages(
        &slides,
        300.0,
        0.0,
        200.0,
        CarouselAlign::Start,
        CarouselSlidesPerMove::Count(1),
    );
    assert_eq!(pages.len(), 3);
    assert_eq!(pages[0].slides, vec![0]);
    assert_eq!(pages[0].position, 0.0);
    assert_eq!(pages[1].slides, vec![1]);
    assert_eq!(pages[1].position, 100.0);
    assert_eq!(pages[2].slides, vec![2, 3, 4]);
    assert_eq!(pages[2].position, 200.0);

    assert_eq!(nearest_page(&pages, 0.0), Some(0));
    assert_eq!(nearest_page(&pages, 140.0), Some(1));
    assert_eq!(nearest_page(&pages, 160.0), Some(2));
    assert_eq!(nearest_page(&[], 50.0), None);

    assert!(is_slide_in_view(slides[0], 0.0, 300.0));
    assert!(is_slide_in_view(slides[2], 0.0, 300.0));
    assert!(!is_slide_in_view(slides[3], 0.0, 300.0));
    assert!(is_slide_in_view(slides[3], 50.0, 300.0));
    assert!(!is_slide_in_view(slides[0], 0.0, 0.0));

    assert_eq!(step_page(0, -1, 3, false), 0);
    assert_eq!(step_page(0, -1, 3, true), 2);
    assert_eq!(step_page(2, 1, 3, true), 0);
    assert_eq!(step_page(2, 1, 3, false), 2);
    assert_eq!(step_page(0, 1, 0, true), 0);
}

#[test]
fn wai_aria_attributes_and_relationships_are_consistent() {
    let scope = ScopeHandle::root("gallery");
    let rel = CarouselRelationships::new(scope);
    let mut state = CarouselState::new(3, CarouselOptions::new());

    let root = state.root_attrs(&rel);
    assert_eq!(root.id, rel.root_id());
    assert_eq!(root.role, Some("region"));
    assert_eq!(root.aria_roledescription, Some("carousel"));
    assert_eq!(root.data_orientation, "horizontal");
    assert_eq!(root.data_playing, None);
    assert_eq!(root.data_paused, None);
    assert_eq!(root.data_disabled, None);

    let viewport = state.viewport_attrs(&rel);
    assert_eq!(viewport.id, rel.viewport_id());
    assert_eq!(viewport.data_dragging, None);

    let content = state.content_attrs(&rel);
    assert_eq!(content.id, rel.content_id());
    assert_eq!(content.aria_live, Some("polite"));
    assert_eq!(content.aria_atomic, Some("false"));

    let active_item = state.item_attrs(&rel, 0, true);
    assert_eq!(active_item.id, rel.slide_id(0));
    assert_eq!(active_item.role, Some("group"));
    assert_eq!(active_item.aria_roledescription, Some("slide"));
    assert_eq!(active_item.aria_label, Some(String::from("1 of 3")));
    assert_eq!(active_item.aria_hidden, None);
    assert!(!active_item.inert);
    assert_eq!(active_item.data_active, Some(""));
    assert_eq!(active_item.data_in_view, Some(""));

    let hidden_item = state.item_attrs(&rel, 2, false);
    assert_eq!(hidden_item.aria_label, Some(String::from("3 of 3")));
    assert_eq!(hidden_item.aria_hidden, Some("true"));
    assert!(hidden_item.inert);
    assert_eq!(hidden_item.data_active, None);
    assert_eq!(hidden_item.data_in_view, None);

    let prev = state.previous_attrs(&rel);
    assert!(prev.is_disabled());
    assert_eq!(prev.button_type, "button");
    assert_eq!(prev.aria_disabled, Some("true"));
    assert_eq!(prev.data_disabled, Some(""));
    assert_eq!(prev.aria_controls, rel.content_id());

    let next = state.next_attrs(&rel);
    assert!(!next.is_disabled());
    assert_eq!(next.aria_disabled, None);
    assert_eq!(next.data_disabled, None);

    let group = state.indicator_group_attrs(&rel);
    assert_eq!(group.role, "tablist");
    assert!(!group.hidden);

    let ind0 = state.indicator_attrs(&rel, 0);
    assert_eq!(ind0.role, "tab");
    assert_eq!(ind0.tabindex, 0);
    assert_eq!(ind0.aria_selected, "true");
    assert_eq!(ind0.aria_controls, rel.slide_id(0));
    assert_eq!(ind0.data_selected, Some(""));

    let ind1 = state.indicator_attrs(&rel, 1);
    assert_eq!(ind1.tabindex, -1);
    assert_eq!(ind1.aria_selected, "false");
    assert_eq!(ind1.data_selected, None);

    // Playing switches content aria-live to "off" and sets data-playing.
    state.set_playing(true);
    state.set_paused(true);
    assert_eq!(state.content_attrs(&rel).aria_live, Some("off"));
    assert_eq!(state.root_attrs(&rel).data_playing, Some(""));
    assert_eq!(state.root_attrs(&rel).data_paused, Some(""));

    // Disabled drops carousel roles, strips auto slide aria-label, and hides controls.
    state.set_options(CarouselOptions::new().with_disabled(true));
    let disabled_root = state.root_attrs(&rel);
    assert_eq!(disabled_root.role, None);
    assert_eq!(disabled_root.aria_roledescription, None);
    assert_eq!(disabled_root.data_disabled, Some(""));
    let disabled_item = state.item_attrs(&rel, 0, false);
    assert_eq!(disabled_item.role, None);
    assert_eq!(disabled_item.aria_roledescription, None);
    assert_eq!(disabled_item.aria_label, None);
    assert_eq!(disabled_item.aria_hidden, None);
    assert!(!disabled_item.inert);
    assert!(state.previous_attrs(&rel).hidden);
    assert!(state.indicator_group_attrs(&rel).hidden);
    assert!(state.play_toggle_attrs(&rel).hidden);
}

#[test]
fn slides_per_move_uniform_translation_and_indicator_aria_controls() {
    let scope = ScopeHandle::root("multi");
    let rel = CarouselRelationships::new(scope);
    let mut state = CarouselState::new(
        5,
        CarouselOptions::new().with_slides_per_move(CarouselSlidesPerMove::Count(2)),
    );

    assert_eq!(state.snap_count(), 3);
    assert_eq!(state.page_slides(0), vec![0, 1]);
    assert_eq!(state.page_slides(1), vec![2, 3]);
    assert_eq!(state.page_slides(2), vec![4]);
    assert_eq!(
        state.indicator_attrs(&rel, 1).aria_controls,
        format!("{} {}", rel.slide_id(2), rel.slide_id(3))
    );

    state.scroll_to(1);
    assert_eq!(state.track_translate_percent(), (-200.0, 0.0));
    assert_eq!(state.track_transform_css(), "translate3d(-200%, 0%, 0)");

    // Clamps cleanly on final partial page.
    state.scroll_to(2);
    assert_eq!(state.track_translate_percent(), (-400.0, 0.0));

    // RTL flips horizontal sign.
    let mut rtl = CarouselState::new(
        5,
        CarouselOptions::new()
            .with_direction(Direction::Rtl)
            .with_slides_per_move(CarouselSlidesPerMove::Count(2)),
    );
    rtl.scroll_to(1);
    assert_eq!(rtl.track_translate_percent(), (200.0, 0.0));
}

#[test]
fn measured_layout_ownership_clamps_pages_and_computes_visibility() {
    let scope = ScopeHandle::root("measured");
    let rel = CarouselRelationships::new(scope);
    let slides = vec![
        CarouselSlideBox::new(0.0, 100.0),
        CarouselSlideBox::new(100.0, 100.0),
        CarouselSlideBox::new(200.0, 100.0),
        CarouselSlideBox::new(300.0, 100.0),
        CarouselSlideBox::new(400.0, 100.0),
    ];

    let mut state = CarouselState::new(5, CarouselOptions::new().with_start_index(4));
    assert_eq!(state.active_index(), 4);
    assert!(!state.has_measured_layout());
    assert_eq!(state.track_translate_px(), None);

    // 5 slides of 100px in a 300px viewport with max_scroll = 200px yields 3 pages,
    // clamping active_index from 4 -> 2 with ContentResize.
    let t = state.set_layout(slides, 300.0, 0.0, 200.0);
    assert!(t.changed);
    assert_eq!(t.previous_index, 4);
    assert_eq!(t.active_index, 2);
    assert_eq!(t.reason, Some(CarouselChangeReason::ContentResize));
    assert!(state.has_measured_layout());
    assert_eq!(state.snap_count(), 3);
    assert_eq!(state.scroll_snap_list(), vec![0.0, 0.5, 1.0]);
    assert_eq!(state.page_slides(2), vec![2, 3, 4]);
    assert_eq!(
        state.indicator_attrs(&rel, 2).aria_controls,
        format!(
            "{} {} {}",
            rel.slide_id(2),
            rel.slide_id(3),
            rel.slide_id(4)
        )
    );

    // At page 2 (position = 200px, viewport = 300px): slides 2, 3, 4 are in view.
    assert_eq!(state.track_translate_px(), Some((-200.0, 0.0)));
    assert_eq!(state.track_transform_css(), "translate3d(-200px, 0px, 0)");
    assert!(!state.is_slide_in_view(0));
    assert!(!state.is_slide_in_view(1));
    assert!(state.is_slide_in_view(2));
    assert!(state.is_slide_in_view(3));
    assert!(state.is_slide_in_view(4));

    // At page 0 (position = 0px, viewport = 300px): slides 0, 1, 2 are in view.
    state.scroll_to(0);
    assert!(state.is_slide_in_view(0));
    assert!(state.is_slide_in_view(1));
    assert!(state.is_slide_in_view(2));
    assert!(!state.is_slide_in_view(3));
    assert!(!state.is_slide_in_view(4));

    // Clearing layout returns cleanly to uniform math.
    state.clear_layout();
    assert!(!state.has_measured_layout());
    assert_eq!(state.snap_count(), 5);
    assert_eq!(state.track_translate_px(), None);
}

#[test]
fn non_loop_timeout_wraps_while_manual_next_clamps() {
    let mut state = CarouselState::new(
        3,
        CarouselOptions::new()
            .with_loop(false)
            .with_autoplay(true)
            .with_start_index(2),
    );
    assert_eq!(state.active_index(), 2);
    assert!(state.is_playing());
    assert!(!state.can_scroll_next());

    // Autoplay Timeout wraps even when loop_slides is false, keeping autoplay running.
    let tick = state.apply(CarouselAction::ScrollNext {
        reason: CarouselChangeReason::Timeout,
    });
    assert!(tick.changed);
    assert_eq!(tick.previous_index, 2);
    assert_eq!(tick.active_index, 0);
    assert_eq!(tick.reason, Some(CarouselChangeReason::Timeout));
    assert!(!tick.playing_changed);
    assert!(state.is_playing());

    // Move back to last slide and attempt manual NextPress: stays clamped and stops autoplay.
    state.scroll_to(2);
    assert!(state.is_playing());
    let manual = state.scroll_next();
    assert!(!manual.changed);
    assert_eq!(manual.active_index, 2);
    assert!(manual.playing_changed);
    assert_eq!(
        manual.playing_reason,
        Some(CarouselPlayingChangeReason::UserNavigation)
    );
    assert!(!state.is_playing());
}

#[test]
fn pause_causes_stack_and_playing_change_reasons_are_reported() {
    let scope = ScopeHandle::root("autoplay");
    let rel = CarouselRelationships::new(scope);
    let mut state = CarouselState::new(4, CarouselOptions::new().with_autoplay(true));
    assert!(state.is_playing());
    assert!(!state.is_paused());

    // Stacking Hover + Drag keeps autoplay paused until both clear.
    state.add_pause_cause(CarouselPauseCause::Hover);
    assert!(state.is_paused());
    assert!(state.has_pause_cause(CarouselPauseCause::Hover));

    state.set_dragging(true);
    assert!(state.is_dragging());
    assert!(state.has_pause_cause(CarouselPauseCause::Drag));
    assert!(state.is_paused());

    let toggle = state.play_toggle_attrs(&rel);
    assert_eq!(toggle.id, rel.play_toggle_id());
    assert_eq!(toggle.button_type, "button");
    assert_eq!(toggle.aria_controls, rel.content_id());
    assert_eq!(toggle.data_playing, Some(""));
    assert_eq!(toggle.data_paused, Some(""));
    assert!(!toggle.hidden);

    state.remove_pause_cause(CarouselPauseCause::Hover);
    assert!(!state.has_pause_cause(CarouselPauseCause::Hover));
    assert!(state.is_paused());

    state.set_dragging(false);
    assert!(!state.is_dragging());
    assert!(!state.has_pause_cause(CarouselPauseCause::Drag));
    assert!(!state.is_paused());
    assert_eq!(state.play_toggle_attrs(&rel).data_paused, None);

    // FocusIn stops autoplay with FocusIn reason.
    let focus_stop = state.handle_focus_in();
    assert!(focus_stop.playing_changed);
    assert_eq!(
        focus_stop.playing_reason,
        Some(CarouselPlayingChangeReason::FocusIn)
    );
    assert!(!state.is_playing());
    assert_eq!(state.play_toggle_attrs(&rel).data_playing, None);

    // TogglePlaying restarts autoplay with TogglePress reason.
    let toggle_start = state.toggle_playing();
    assert!(toggle_start.playing_changed);
    assert_eq!(
        toggle_start.playing_reason,
        Some(CarouselPlayingChangeReason::TogglePress)
    );
    assert!(state.is_playing());
}

#[test]
fn focused_slide_is_exempt_from_inert_and_aria_hidden() {
    let scope = ScopeHandle::root("focus");
    let rel = CarouselRelationships::new(scope);
    let mut state = CarouselState::new(3, CarouselOptions::new());

    // Out-of-view slide is inert and aria-hidden by default.
    let hidden = state.item_attrs(&rel, 2, false);
    assert!(hidden.inert);
    assert_eq!(hidden.aria_hidden, Some("true"));

    // Focused out-of-view slide is exempt from inert and aria-hidden.
    state.set_focused_slide(Some(2));
    let exempt = state.item_attrs(&rel, 2, false);
    assert!(!exempt.inert);
    assert_eq!(exempt.aria_hidden, None);
    assert_eq!(exempt.data_in_view, None);

    // Clearing focus restores inert and aria-hidden.
    state.set_focused_slide(None);
    let restored = state.item_attrs(&rel, 2, false);
    assert!(restored.inert);
    assert_eq!(restored.aria_hidden, Some("true"));
}

#[test]
fn indicator_keys_always_wrap_and_nav_key_rejects_modifiers() {
    let mut state = CarouselState::new(3, CarouselOptions::new().with_loop(false));
    assert_eq!(state.active_index(), 0);

    // Viewport arrow key clamps when loop_slides is false.
    let vp_prev = state.handle_key("ArrowLeft");
    assert!(!vp_prev.changed);
    assert_eq!(state.active_index(), 0);

    // Indicator arrow key always wraps regardless of loop_slides.
    let ind_prev = state.handle_indicator_key("ArrowLeft");
    assert!(ind_prev.changed);
    assert_eq!(ind_prev.active_index, 2);

    let ind_next = state.handle_indicator_key("ArrowRight");
    assert!(ind_next.changed);
    assert_eq!(ind_next.active_index, 0);

    // Non-empty modifiers are rejected on both viewport and indicator NavKey parsers.
    let none = KeyModifiers::none();
    assert_eq!(
        CarouselKeyIntent::from_nav_key(
            NavKey::ArrowRight,
            none,
            CarouselOrientation::Horizontal,
            Direction::Ltr
        ),
        Some(CarouselKeyIntent::Next)
    );
    assert_eq!(
        CarouselKeyIntent::from_indicator_nav_key(NavKey::ArrowDown, none, Direction::Ltr),
        Some(CarouselKeyIntent::Next)
    );

    for mods in [
        KeyModifiers { shift: true, ..none },
        KeyModifiers { ctrl: true, ..none },
        KeyModifiers { alt: true, ..none },
        KeyModifiers { meta: true, ..none },
    ] {
        assert_eq!(
            CarouselKeyIntent::from_nav_key(
                NavKey::ArrowRight,
                mods,
                CarouselOrientation::Horizontal,
                Direction::Ltr
            ),
            None
        );
        assert_eq!(
            CarouselKeyIntent::from_indicator_nav_key(NavKey::ArrowRight, mods, Direction::Ltr),
            None
        );
        let unchanged = state.handle_nav_key(NavKey::ArrowRight, mods);
        assert!(!unchanged.changed);
        let unchanged_ind = state.handle_indicator_nav_key(NavKey::ArrowRight, mods);
        assert!(!unchanged_ind.changed);
    }
}
