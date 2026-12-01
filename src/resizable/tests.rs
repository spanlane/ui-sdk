use alloc::{string::String, vec};

use crate::foundation::shared::ScopeHandle;

use super::{
    PanelConstraints, PanelSizes, ResizableDirection, ResizableHandleInteractionState,
    ResizableKeyIntent, ResizableLayoutChangeReason, ResizableOrientation, ResizableSize,
    ResizableState, all_handle_bounds, carry_layout, fit_layout, handle_bounds, initial_layout,
    is_collapsed, key_delta, resize_at, resize_panel, same_layout, settle, toggle_target,
};

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn orientation_and_size_conversions() {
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
    let c = PanelConstraints::from_sizes(&sizes, 800.0, 16.0);
    assert!(approx(c.min, 10.0));
    assert!(approx(c.max, 60.0));
    assert_eq!(c.initial, Some(25.0));
    assert!(c.collapsible);
    assert!(approx(c.collapsed, 0.0));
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
    assert_eq!(group.data_panel_group_direction(), "horizontal");
    assert_eq!(group.data_dragging(), None);

    let handle = state.handle_attrs(0).expect("handle 0");
    assert_eq!(handle.role(), "separator");
    assert_eq!(handle.tabindex(), Some(0));
    assert_eq!(handle.aria_orientation(), "vertical");
    assert_eq!(handle.aria_controls(), "sidebar");
    assert_eq!(handle.aria_valuenow(), 30);
    assert_eq!(handle.aria_valuemin(), 0);
    assert_eq!(handle.aria_valuemax(), 60);
    assert_eq!(handle.data_resize_handle_state(), "inactive");

    // Hover state.
    state.set_hovering_handle(Some(0));
    assert_eq!(
        state.handle_interaction_state(0),
        ResizableHandleInteractionState::Hover
    );
    assert_eq!(
        state.handle_attrs(0).unwrap().data_resize_handle_state(),
        "hover"
    );
    assert_eq!(state.handle_attrs(0).unwrap().data_hovering(), Some(""));

    // Drag then cancel with Escape restores base layout [30, 70].
    assert!(state.start_drag(0));
    assert!(state.drag_by(12.0));
    assert!(same_layout(state.layout(), &[42.0, 58.0]));
    assert_eq!(state.group_attrs().data_dragging(), Some(""));
    assert_eq!(
        state.handle_attrs(0).unwrap().data_resize_handle_state(),
        "drag"
    );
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
    assert_eq!(state.group_attrs().data_panel_group_direction(), "vertical");
    assert_eq!(state.handle_attrs(0).unwrap().aria_orientation(), "horizontal");

    // Disabled handle leaves tab order and exposes aria-disabled="true".
    state.set_handle_disabled(0, true);
    let disabled_handle = state.handle_attrs(0).unwrap();
    assert_eq!(disabled_handle.tabindex(), None);
    assert_eq!(disabled_handle.aria_disabled(), Some("true"));
    assert_eq!(disabled_handle.data_disabled(), Some(""));
}
