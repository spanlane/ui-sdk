use alloc::{string::String, vec};

use crate::{
    foundation::shared::{Direction, Orientation, ScopeHandle},
    kernel::{KeyModifiers, NavKey},
};

use super::{
    PanelConstraints, PanelSizes, ResizableDirection, ResizableHandleInteractionState,
    ResizableKeyIntent, ResizableLayoutChangeReason, ResizableOrientation, ResizableSize,
    ResizableState, all_handle_bounds, carry_layout, fit_layout, handle_bounds, initial_layout,
    is_collapsed, key_delta, load_saved_layout, resizable_storage_key, resize_at, resize_panel,
    round_layout_3dp, same_layout, save_layout_into, settle, start_layout, toggle_target,
};

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn orientation_direction_size_conversions_and_nan_guards() {
    assert_eq!(ResizableOrientation::Horizontal.as_str(), "horizontal");
    assert_eq!(
        ResizableOrientation::Horizontal.separator_aria_orientation(),
        "vertical"
    );
    assert_eq!(ResizableOrientation::Vertical.as_str(), "vertical");
    assert_eq!(
        ResizableOrientation::Vertical.separator_aria_orientation(),
        "horizontal"
    );

    assert_eq!(
        Orientation::from(ResizableOrientation::Horizontal),
        Orientation::Horizontal
    );
    assert_eq!(
        Orientation::from(ResizableOrientation::Vertical),
        Orientation::Vertical
    );
    assert_eq!(
        ResizableOrientation::try_from(Orientation::Horizontal),
        Ok(ResizableOrientation::Horizontal)
    );
    assert_eq!(
        ResizableOrientation::try_from(Orientation::Vertical),
        Ok(ResizableOrientation::Vertical)
    );
    assert_eq!(ResizableOrientation::try_from(Orientation::Both), Err(()));

    // ResizableDirection aliases foundation::shared::Direction.
    let dir: ResizableDirection = Direction::Rtl;
    assert!(dir.is_rtl());
    assert_eq!(dir.as_str(), "rtl");

    // From<f64> for ResizableSize.
    assert_eq!(ResizableSize::from(30.0), ResizableSize::Percent(30.0));
    assert_eq!(ResizableSize::Percent(30.0).to_css(), "30%");
    assert_eq!(ResizableSize::Pixels(240.0).to_css(), "240px");
    assert_eq!(ResizableSize::Rem(12.5).to_css(), "12.5rem");

    assert_eq!(ResizableSize::parse("30"), Some(ResizableSize::Percent(30.0)));
    assert_eq!(ResizableSize::parse("30%"), Some(ResizableSize::Percent(30.0)));
    assert_eq!(ResizableSize::parse("200px"), Some(ResizableSize::Pixels(200.0)));
    assert_eq!(ResizableSize::parse("10rem"), Some(ResizableSize::Rem(10.0)));

    assert_eq!(ResizableSize::Pixels(200.0).to_percent(800.0, 16.0), Some(25.0));
    assert_eq!(ResizableSize::Pixels(200.0).to_percent(0.0, 16.0), None);
    assert_eq!(ResizableSize::Rem(10.0).to_percent(800.0, 16.0), Some(20.0));

    let sizes = PanelSizes::new()
        .with_default_size(ResizableSize::Pixels(200.0))
        .with_min_size(ResizableSize::Pixels(80.0))
        .with_max_size(ResizableSize::Percent(60.0))
        .with_collapsible(true)
        .with_collapsed_size(ResizableSize::Percent(0.0));
    assert!(sizes.has_absolute_constraints());
    let c = PanelConstraints::from_sizes(&sizes, 800.0, 16.0);
    assert!(approx(c.min, 10.0));
    assert!(approx(c.max, 60.0));
    assert_eq!(c.initial, Some(25.0));
    assert!(c.collapsible);
    assert!(approx(c.collapsed, 0.0));

    // NaN and Inf guards in PanelConstraints builders never propagate non-finite values.
    let guarded = PanelConstraints::new()
        .with_min(15.0)
        .with_max(80.0)
        .with_collapsed(5.0)
        .with_initial(40.0)
        .with_min(f64::NAN)
        .with_min(f64::INFINITY)
        .with_max(f64::NAN)
        .with_max(f64::NEG_INFINITY)
        .with_collapsed(f64::NAN)
        .with_collapsed(f64::INFINITY)
        .with_initial(f64::NAN)
        .with_initial(f64::INFINITY);
    assert!(approx(guarded.min, 15.0));
    assert!(approx(guarded.max, 80.0));
    assert!(approx(guarded.collapsed, 5.0));
    assert_eq!(guarded.initial, Some(40.0));
}

#[test]
fn key_intent_aligns_with_nav_key_and_rejects_alt_ctrl_meta() {
    let none = KeyModifiers::none();
    let shift = KeyModifiers { shift: true, ..none };
    let alt = KeyModifiers { alt: true, ..none };
    let ctrl = KeyModifiers { ctrl: true, ..none };
    let meta = KeyModifiers { meta: true, ..none };

    assert_eq!(
        ResizableKeyIntent::from_nav_key(NavKey::ArrowRight, none),
        Some(ResizableKeyIntent::ArrowRight)
    );
    assert_eq!(
        ResizableKeyIntent::from_nav_key(NavKey::ArrowLeft, shift),
        Some(ResizableKeyIntent::ArrowLeft)
    );
    assert_eq!(
        ResizableKeyIntent::from_key_str("Esc", none),
        Some(ResizableKeyIntent::Escape)
    );
    assert_eq!(
        ResizableKeyIntent::from_key_str("Enter", none),
        Some(ResizableKeyIntent::Enter)
    );
    assert_eq!(ResizableKeyIntent::from_key_str("a", none), None);

    for blocked in [alt, ctrl, meta] {
        for key in [
            NavKey::ArrowLeft,
            NavKey::ArrowRight,
            NavKey::ArrowUp,
            NavKey::ArrowDown,
            NavKey::Home,
            NavKey::End,
            NavKey::Enter,
            NavKey::Escape,
        ] {
            assert_eq!(ResizableKeyIntent::from_nav_key(key, blocked), None);
        }
        assert_eq!(ResizableKeyIntent::from_key_str("ArrowRight", blocked), None);
    }
}

#[test]
fn storage_codec_round_trip_corrupt_rejection_and_multi_key_preservation() {
    assert_eq!(resizable_storage_key("editor"), "resizable-layout:editor");

    assert_eq!(
        round_layout_3dp(&[33.3336, 66.6664, -0.0, f64::NAN]),
        vec![33.334, 66.666, 0.0, 0.0]
    );

    let two = vec![String::from("a"), String::from("b")];
    let three = vec![String::from("a"), String::from("b"), String::from("c")];
    let missing = vec![String::from("a"), String::from("c")];

    let raw1 = save_layout_into(None, &two, &[25.1234, 74.8766]);
    let raw2 = save_layout_into(Some(&raw1), &three, &[20.0, 60.0, 20.0]);

    assert_eq!(load_saved_layout(&raw2, &two), Some(vec![25.123, 74.877]));
    assert_eq!(load_saved_layout(&raw2, &three), Some(vec![20.0, 60.0, 20.0]));
    assert_eq!(load_saved_layout(&raw2, &missing), None);

    // Preserves unrelated keys in an existing JSON map.
    let with_extra = save_layout_into(Some(r#"{"meta":{"v":1},"x,y":[10,90]}"#), &two, &[40.0, 60.0]);
    assert_eq!(load_saved_layout(&with_extra, &two), Some(vec![40.0, 60.0]));
    assert_eq!(
        load_saved_layout(&with_extra, &[String::from("x"), String::from("y")]),
        Some(vec![10.0, 90.0])
    );

    // Escaped panel IDs round-trip cleanly.
    let quoted = vec![String::from("p\"1"), String::from("p\\2")];
    let raw_quoted = save_layout_into(None, &quoted, &[30.0, 70.0]);
    assert_eq!(load_saved_layout(&raw_quoted, &quoted), Some(vec![30.0, 70.0]));

    // Corrupt JSON, non-object JSON, wrong length, NaN/Inf literals, or empty ids return None.
    for corrupt in [
        "",
        "{",
        "[]",
        "null",
        r#"{"a,b":[25,75]} trailing"#,
        r#"{"a,b":[25]}"#,
        r#"{"a,b":[25,75,0]}"#,
        r#"{"a,b":[25,"75"]}"#,
        r#"{"a,b":[NaN,50]}"#,
        r#"{"a,b":[Infinity,50]}"#,
        r#"{"a,b":[+25,75]}"#,
    ] {
        assert_eq!(load_saved_layout(corrupt, &two), None, "expected None for {corrupt:?}");
    }
    assert_eq!(load_saved_layout(r#"{"":[]}"#, &[]), None);
}

#[test]
fn start_layout_honors_exact_five_tier_precedence() {
    let prev_ids = vec![String::from("a"), String::from("b")];
    let prev_layout = vec![25.0, 75.0];
    let next_ids = vec![String::from("a"), String::from("b"), String::from("c")];
    let panels = vec![
        PanelConstraints::new().with_min(10.0),
        PanelConstraints::new().with_min(10.0),
        PanelConstraints::new().with_initial(20.0).with_min(10.0),
    ];

    // Tier 1: controlled wins (returned directly, even without refitting).
    let tier1 = start_layout(
        &prev_ids,
        &prev_layout,
        &next_ids,
        &panels,
        Some(&[5.0, 45.0, 50.0]),
        Some(&[30.0, 30.0, 40.0]),
        Some(&[33.0, 33.0, 34.0]),
    );
    assert!(same_layout(&tier1, &[5.0, 45.0, 50.0]));

    // Tier 2: saved wins over carry/default/initial, and fits to constraints.
    let tier2 = start_layout(
        &prev_ids,
        &prev_layout,
        &next_ids,
        &panels,
        Some(&[50.0, 50.0]), // wrong length -> skipped
        Some(&[5.0, 50.0, 45.0]),
        Some(&[33.0, 33.0, 34.0]),
    );
    assert!(same_layout(&tier2, &[10.0, 45.0, 45.0]));

    // Tier 3: carry wins over default/initial when previous_ids is non-empty.
    let tier3 = start_layout(
        &prev_ids,
        &prev_layout,
        &next_ids,
        &panels,
        None,
        None,
        Some(&[33.0, 33.0, 34.0]),
    );
    assert!(same_layout(&tier3, &[20.0, 60.0, 20.0]));

    // Tier 4: default wins over initial when previous_ids is empty (fitted).
    let tier4 = start_layout(
        &[],
        &[],
        &next_ids,
        &panels,
        None,
        None,
        Some(&[5.0, 45.0, 50.0]),
    );
    assert!(same_layout(&tier4, &[10.0, 40.0, 50.0]));

    // Tier 5: initial_layout fallback.
    let tier5 = start_layout(&[], &[], &next_ids, &panels, None, None, None);
    assert!(same_layout(&tier5, &[40.0, 40.0, 20.0]));
}

#[test]
fn initial_fit_and_carry_layout() {
    let panels = vec![
        PanelConstraints::new().with_initial(25.0).with_min(10.0),
        PanelConstraints::new().with_min(10.0),
        PanelConstraints::new().with_min(10.0),
    ];
    let init = initial_layout(&panels);
    assert!(same_layout(&init, &[25.0, 37.5, 37.5]));

    // fit_layout scales non-100 sums and clamps into [min, max].
    let fitted = fit_layout(&[5.0, 95.0], &[
        PanelConstraints::new().with_min(20.0),
        PanelConstraints::new().with_min(20.0),
    ]);
    assert!(same_layout(&fitted, &[20.0, 80.0]));

    // carry_layout keeps relative proportions of surviving panels when a panel is added.
    let prev_ids = vec![String::from("a"), String::from("b")];
    let prev_layout = vec![20.0, 80.0];
    let next_ids = vec![String::from("a"), String::from("b"), String::from("c")];
    let next_panels = vec![
        PanelConstraints::new(),
        PanelConstraints::new(),
        PanelConstraints::new().with_initial(50.0),
    ];
    let carried = carry_layout(&prev_ids, &prev_layout, &next_ids, &next_panels);
    assert!(same_layout(&carried, &[10.0, 40.0, 50.0]));
}

#[test]
fn settle_and_resize_at_with_cascade_and_locked_handles() {
    let collapsible = PanelConstraints::new()
        .with_min(20.0)
        .with_collapsible(true)
        .with_collapsed(0.0);

    // Pointer threshold (0.5): below 10 snaps collapsed, above 10 stays at min.
    assert!(approx(settle(&collapsible, 9.0, 20.0, 0.5), 0.0));
    assert!(approx(settle(&collapsible, 11.0, 20.0, 0.5), 20.0));
    // Keyboard threshold (1.0): any step below min collapses; any step above collapsed opens.
    assert!(approx(settle(&collapsible, 19.0, 20.0, 1.0), 0.0));
    assert!(approx(settle(&collapsible, 1.0, 0.0, 1.0), 20.0));

    // Three panels: moving handle 0 right cascades into panel 2 once panel 1 hits min.
    let panels = vec![
        PanelConstraints::new().with_min(10.0),
        PanelConstraints::new().with_min(20.0),
        PanelConstraints::new().with_min(10.0),
    ];
    let layout = vec![30.0, 30.0, 40.0];
    let cascaded = resize_at(&layout, &panels, 0, 25.0, 0.5, &[false, false]);
    assert!(same_layout(&cascaded, &[55.0, 20.0, 25.0]));

    // When handle 1 is locked, panel 2 cannot give space, so handle 0 stops at +10.
    let blocked = resize_at(&layout, &panels, 0, 25.0, 0.5, &[false, true]);
    assert!(same_layout(&blocked, &[40.0, 20.0, 40.0]));

    // Handle bounds reflect locked handles.
    let bounds_unlocked = handle_bounds(&layout, &panels, 0, &[false, false]);
    assert!(approx(bounds_unlocked.min, 10.0));
    assert!(approx(bounds_unlocked.max, 70.0));

    let bounds_locked = all_handle_bounds(&layout, &panels, &[false, true]);
    assert_eq!(bounds_locked.len(), 2);
    assert!(approx(bounds_locked[0].min, 10.0));
    assert!(approx(bounds_locked[0].max, 40.0));
}

#[test]
fn resize_panel_and_toggle_target() {
    let panels = vec![
        PanelConstraints::new().with_min(15.0).with_collapsible(true),
        PanelConstraints::new().with_min(15.0),
        PanelConstraints::new().with_min(15.0).with_collapsible(true),
    ];
    assert_eq!(toggle_target(&panels, 0), Some(0));
    assert_eq!(toggle_target(&panels, 1), Some(2));

    let layout = vec![30.0, 40.0, 30.0];
    let collapsed = resize_panel(&layout, &panels, 2, 0.0, 1.0, &[false, false]);
    assert!(is_collapsed(&panels[2], collapsed[2]));
    assert!(same_layout(&collapsed, &[30.0, 70.0, 0.0]));
}

#[test]
fn key_delta_respects_orientation_rtl_and_shift() {
    assert_eq!(
        key_delta(
            ResizableKeyIntent::ArrowRight,
            ResizableOrientation::Horizontal,
            ResizableDirection::Ltr,
            1.0,
            10.0,
            false,
        ),
        Some(1.0)
    );
    assert_eq!(
        key_delta(
            ResizableKeyIntent::ArrowRight,
            ResizableOrientation::Horizontal,
            ResizableDirection::Ltr,
            1.0,
            10.0,
            true,
        ),
        Some(10.0)
    );
    assert_eq!(
        key_delta(
            ResizableKeyIntent::ArrowRight,
            ResizableOrientation::Horizontal,
            ResizableDirection::Rtl,
            1.0,
            10.0,
            false,
        ),
        Some(-1.0)
    );
    assert_eq!(
        key_delta(
            ResizableKeyIntent::ArrowDown,
            ResizableOrientation::Vertical,
            ResizableDirection::Ltr,
            2.0,
            15.0,
            false,
        ),
        Some(2.0)
    );
    assert_eq!(
        key_delta(
            ResizableKeyIntent::ArrowLeft,
            ResizableOrientation::Vertical,
            ResizableDirection::Ltr,
            2.0,
            15.0,
            false,
        ),
        None
    );
}

#[test]
fn set_space_with_px_and_rem_emits_resize_when_idle_and_defers_during_drag() {
    let ids = vec![String::from("a"), String::from("b")];
    let sizes = vec![
        PanelSizes::new()
            .with_default_size(ResizableSize::Percent(30.0))
            .with_min_size(ResizableSize::Pixels(300.0)),
        PanelSizes::new(),
    ];
    let mut state = ResizableState::from_sizes(ScopeHandle::root("px"), ids, sizes, 1000.0, 16.0);
    assert!(same_layout(state.layout(), &[30.0, 70.0]));

    // Shrinking container to 600px makes 300px = 50%, refitting immediately with Resize.
    assert!(state.set_space(600.0, 16.0));
    assert!(same_layout(state.layout(), &[50.0, 50.0]));
    assert_eq!(state.last_reason(), Some(ResizableLayoutChangeReason::Resize));

    // Invalid or unchanged space is ignored.
    assert!(!state.set_space(0.0, 16.0));
    assert!(!state.set_space(-100.0, 16.0));
    assert!(!state.set_space(f64::NAN, 16.0));
    assert!(!state.set_space(600.0, 16.0));

    // During an active drag, space change updates constraints but defers refit until end_drag.
    assert!(state.start_drag(0));
    assert!(!state.set_space(500.0, 16.0)); // 300px / 500px = 60%
    assert!(same_layout(state.layout(), &[50.0, 50.0]));
    assert!(state.end_drag());
    assert!(same_layout(state.layout(), &[60.0, 40.0]));
    assert_eq!(state.last_reason(), Some(ResizableLayoutChangeReason::Drag));

    // Rem constraints also respond to set_space / rem_size changes.
    let rem_sizes = vec![
        PanelSizes::new()
            .with_default_size(ResizableSize::Percent(20.0))
            .with_min_size(ResizableSize::Rem(10.0)),
        PanelSizes::new(),
    ];
    let mut rem_state = ResizableState::from_sizes(
        ScopeHandle::root("rem"),
        vec![String::from("left"), String::from("right")],
        rem_sizes,
        1000.0,
        16.0,
    );
    assert!(same_layout(rem_state.layout(), &[20.0, 80.0])); // 160/1000 = 16% <= 20%
    assert!(rem_state.set_space(400.0, 16.0)); // 160/400 = 40%
    assert!(same_layout(rem_state.layout(), &[40.0, 60.0]));
    assert_eq!(
        rem_state.last_reason(),
        Some(ResizableLayoutChangeReason::Resize)
    );
}

#[test]
fn set_panels_during_active_drag_and_mismatched_lengths_never_panic() {
    // Mismatched lengths in constructors and setters are normalized safely.
    let mut state = ResizableState::new(
        ScopeHandle::root("mismatch"),
        vec![String::from("a"), String::from("b"), String::from("c")],
        vec![PanelConstraints::new().with_min(10.0)],
    );
    assert_eq!(state.panel_ids().len(), 3);
    assert_eq!(state.constraints().len(), 3);
    assert_eq!(state.layout().len(), 3);

    // Same IDs + changed constraints during active drag defers refit until drag_by / end_drag.
    assert!(state.start_drag(0));
    assert_eq!(
        state.set_panels(
            vec![String::from("a"), String::from("b"), String::from("c")],
            vec![
                PanelConstraints::new().with_min(50.0),
                PanelConstraints::new(),
                PanelConstraints::new(),
            ],
        ),
        None
    );
    assert!(state.is_dragging());
    assert!(state.end_drag());
    assert!(approx(state.layout()[0], 50.0));

    // Topology change during active drag clears active_drag and remaps locked_handles cleanly.
    state.set_handle_disabled(1, true); // lock handle between ("b", "c")
    assert!(state.start_drag(0));
    assert_eq!(
        state.set_panels(
            vec![String::from("b"), String::from("c")],
            vec![PanelConstraints::new(), PanelConstraints::new()],
        ),
        None
    );
    assert!(!state.is_dragging());
    assert!(!state.drag_by(10.0));
    assert_eq!(state.locked_handles(), &[true]);
    assert!(state.handle_attrs(0).is_some());
    assert!(state.handle_attrs(1).is_none());
}

#[test]
fn disabling_group_or_handle_clears_hovering_handle() {
    let ids = vec![String::from("a"), String::from("b"), String::from("c")];
    let constraints = vec![
        PanelConstraints::new(),
        PanelConstraints::new(),
        PanelConstraints::new(),
    ];
    let mut state = ResizableState::new(ScopeHandle::root("hover"), ids, constraints);

    state.set_hovering_handle(Some(0));
    assert_eq!(state.hovering_handle(), Some(0));
    state.set_handle_disabled(0, true);
    assert_eq!(state.hovering_handle(), None);

    state.set_hovering_handle(Some(1));
    assert_eq!(state.hovering_handle(), Some(1));
    state.set_disabled(true);
    assert_eq!(state.hovering_handle(), None);
}

#[test]
fn resize_panel_by_id_step_mutators_and_non_mutating_previews() {
    let ids = vec![String::from("sidebar"), String::from("main")];
    let sizes = vec![
        PanelSizes::new()
            .with_default_size(ResizableSize::Percent(30.0))
            .with_min_size(ResizableSize::Percent(15.0))
            .with_collapsible(true),
        PanelSizes::new().with_min_size(ResizableSize::Percent(20.0)),
    ];
    let mut state = ResizableState::from_sizes(ScopeHandle::root("api"), ids, sizes, 1000.0, 16.0);

    // resize_panel_by_id supports pixel sizes against tracked space.
    let resized = state
        .resize_panel_by_id("sidebar", ResizableSize::Pixels(400.0))
        .expect("resized");
    assert!(same_layout(&resized, &[40.0, 60.0]));
    assert!(same_layout(state.layout(), &[40.0, 60.0]));

    // set_step and set_large_step update step values and ignore invalid ones.
    state.set_step(2.5);
    state.set_large_step(12.5);
    state.set_step(0.0);
    state.set_step(f64::NAN);
    state.set_large_step(-5.0);
    assert!(approx(state.step(), 2.5));
    assert!(approx(state.large_step(), 12.5));

    // Non-mutating previews compute proposed layouts without changing state.
    let (preview_key, reason) = state
        .preview_handle_key(0, ResizableKeyIntent::ArrowRight, false)
        .expect("preview key");
    assert_eq!(reason, ResizableLayoutChangeReason::StepKey);
    assert!(same_layout(&preview_key, &[42.5, 57.5]));
    assert!(same_layout(state.layout(), &[40.0, 60.0]));

    let preview_panel = state.preview_resize_panel(0, 50.0).expect("preview panel");
    assert!(same_layout(&preview_panel, &[50.0, 50.0]));
    assert!(same_layout(state.layout(), &[40.0, 60.0]));

    assert!(state.start_drag(0));
    let preview_drag = state.preview_drag_by(5.0).expect("preview drag");
    assert!(same_layout(&preview_drag, &[45.0, 55.0]));
    assert!(same_layout(state.layout(), &[40.0, 60.0]));
    assert!(!state.end_drag()); // layout never changed from drag start
}

#[test]
fn resizable_state_drag_escape_cancel_collapse_expand_and_aria() {
    let ids = vec![String::from("sidebar"), String::from("main")];
    let constraints = vec![
        PanelConstraints::new()
            .with_initial(30.0)
            .with_min(15.0)
            .with_max(60.0)
            .with_collapsible(true)
            .with_collapsed(0.0),
        PanelConstraints::new().with_min(20.0),
    ];

    let mut state = ResizableState::new(ScopeHandle::root("split"), ids, constraints)
        .with_orientation(ResizableOrientation::Horizontal)
        .with_step(5.0)
        .with_large_step(15.0);

    assert!(same_layout(state.layout(), &[30.0, 70.0]));

    // Group & handle ARIA attributes: horizontal group -> vertical separator.
    let group = state.group_attrs();
    assert_eq!(group.aria_orientation(), "horizontal");
    assert_eq!(group.data_orientation(), "horizontal");
    assert_eq!(group.data_dragging(), None);

    let handle = state.handle_attrs(0).expect("handle 0");
    assert_eq!(handle.role(), "separator");
    assert_eq!(handle.tabindex(), Some(0));
    assert_eq!(handle.aria_orientation(), "vertical");
    assert_eq!(handle.aria_controls(), "sidebar");
    assert_eq!(handle.aria_valuenow(), 30);
    assert_eq!(handle.aria_valuemin(), 0);
    assert_eq!(handle.aria_valuemax(), 60);

    // Hover state.
    state.set_hovering_handle(Some(0));
    assert_eq!(
        state.handle_interaction_state(0),
        ResizableHandleInteractionState::Hover
    );
    assert_eq!(state.handle_attrs(0).unwrap().data_hovering(), Some(""));

    // Drag then cancel with Escape restores base layout [30, 70].
    assert!(state.start_drag(0));
    assert!(state.drag_by(12.0));
    assert!(same_layout(state.layout(), &[42.0, 58.0]));
    assert_eq!(state.group_attrs().data_dragging(), Some(""));
    assert_eq!(state.handle_attrs(0).unwrap().data_dragging(), Some(""));
    assert_eq!(
        state.handle_key(0, ResizableKeyIntent::Escape, false),
        Some(ResizableLayoutChangeReason::Drag)
    );
    assert!(!state.is_dragging());
    assert!(same_layout(state.layout(), &[30.0, 70.0]));

    // Keyboard stepping with ArrowRight and Shift+ArrowRight.
    assert_eq!(
        state.handle_key(0, ResizableKeyIntent::ArrowRight, false),
        Some(ResizableLayoutChangeReason::StepKey)
    );
    assert!(same_layout(state.layout(), &[35.0, 65.0]));

    // Enter collapses sidebar and remembers 35.0; second Enter restores 35.0.
    assert_eq!(
        state.handle_key(0, ResizableKeyIntent::Enter, false),
        Some(ResizableLayoutChangeReason::Collapse)
    );
    assert!(state.is_panel_collapsed(0));
    assert!(same_layout(state.layout(), &[0.0, 100.0]));

    let collapsed_panel = state.panel_attrs(0).unwrap();
    assert_eq!(collapsed_panel.data_collapsed(), Some(""));
    assert!(collapsed_panel.inert());

    assert_eq!(
        state.handle_key(0, ResizableKeyIntent::Enter, false),
        Some(ResizableLayoutChangeReason::Collapse)
    );
    assert!(!state.is_panel_collapsed(0));
    assert!(same_layout(state.layout(), &[35.0, 65.0]));

    // Vertical group emits horizontal separator orientation.
    state.set_orientation(ResizableOrientation::Vertical);
    assert_eq!(state.group_attrs().aria_orientation(), "vertical");
    assert_eq!(state.handle_attrs(0).unwrap().aria_orientation(), "horizontal");

    // Disabled handle leaves tab order and exposes aria-disabled="true".
    state.set_handle_disabled(0, true);
    let disabled_handle = state.handle_attrs(0).unwrap();
    assert_eq!(disabled_handle.tabindex(), None);
    assert_eq!(disabled_handle.aria_disabled(), Some("true"));
    assert_eq!(disabled_handle.data_disabled(), Some(""));
}
