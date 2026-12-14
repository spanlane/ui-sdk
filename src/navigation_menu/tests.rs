use alloc::{
    string::{String, ToString},
    vec,
};

use crate::foundation::{
    compose::{Slottable, project_attrs_as_child},
    overlay::{DismissBehavior, PlacementAlign, PlacementSide, Rect},
    shared::{Direction, Orientation, ScopeHandle},
    state::DataState,
};

use super::{
    relationships::NavigationMenuRelationships,
    state::{
        NavigationMenuDef, NavigationMenuFocusProxyDecision, NavigationMenuHoverAction,
        NavigationMenuHoverMachine, NavigationMenuPatientClickGuard,
        NavigationMenuPopupSizingState, NavigationMenuSubDef, NavigationMenuTimerCommand,
        compute_activation_direction, compute_motion_direction, is_content_entry_key,
        is_item_hover_enabled, is_origin_side, popup_origin_side_style,
        resolve_content_arrow_target, resolve_focus_proxy_decision,
        should_dismiss_on_focus_outside, should_restore_focus_on_close,
        should_stick_open_on_trigger_click,
    },
    types::{
        NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS, NAVIGATION_MENU_DEFAULT_DELAY_MS,
        NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK, NavigationMenuActivationDirection,
        NavigationMenuActivationMode, NavigationMenuFocusProxySide, NavigationMenuGeometryVars,
        NavigationMenuIndicatorPosition, NavigationMenuLinkSelectDetail,
        NavigationMenuLinkSelectEvent, NavigationMenuMotion, NavigationMenuOpenChangeReason,
        NavigationMenuOutsideBehavior, NavigationMenuPart, NavigationMenuPopupSize,
        NavigationMenuPopupSizeMode, NavigationMenuTransitionStatus, NavigationMenuViewportSize,
        PATIENT_CLICK_THRESHOLD_MS,
    },
};

#[test]
fn hover_machine_executes_3_timer_model_and_skip_delay_window() {
    let mut machine = NavigationMenuHoverMachine::new(200, 300, 150);
    assert!(machine.is_open_delayed());

    // Enter trigger "a" while delayed -> starts 200ms open timer.
    let t1 = machine.dispatch(NavigationMenuHoverAction::TriggerEnter {
        item_value: "a".to_string(),
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: None,
    });
    assert_eq!(t1.next_value, None);
    assert_eq!(
        t1.commands,
        vec![NavigationMenuTimerCommand::StartOpenTimer {
            item_value: "a".to_string(),
            delay_ms: 200,
            generation: 1,
        }]
    );

    // Leave trigger "a" early -> cancels open timer and starts 150ms close grace.
    let t2 = machine.dispatch(NavigationMenuHoverAction::TriggerLeave {
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: None,
    });
    assert_eq!(
        t2.commands,
        vec![
            NavigationMenuTimerCommand::CancelOpenTimer,
            NavigationMenuTimerCommand::StartCloseTimer {
                delay_ms: 150,
                generation: 1,
            },
        ]
    );

    // Stale OpenTimerFired(gen=1) is ignored after cancellation.
    let stale_open = machine.dispatch(NavigationMenuHoverAction::OpenTimerFired {
        item_value: "a".to_string(),
        generation: 1,
    });
    assert_eq!(stale_open.next_value, None);

    // Enter trigger "a" again and let open timer fire.
    let t3 = machine.dispatch(NavigationMenuHoverAction::TriggerEnter {
        item_value: "a".to_string(),
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: None,
    });
    let open_gen = match &t3.commands[0] {
        NavigationMenuTimerCommand::StartOpenTimer { generation, .. } => *generation,
        other => panic!("unexpected command: {other:?}"),
    };
    let t4 = machine.dispatch(NavigationMenuHoverAction::OpenTimerFired {
        item_value: "a".to_string(),
        generation: open_gen,
    });
    assert_eq!(t4.next_value.as_deref(), Some("a"));

    // ValueCommitted("a") disables open delay while skipDelayDuration > 0.
    machine.dispatch(NavigationMenuHoverAction::ValueCommitted {
        next_value: "a".to_string(),
    });
    assert!(!machine.is_open_delayed());

    // Leave trigger "a" -> close grace starts; entering content cancels it.
    let t5 = machine.dispatch(NavigationMenuHoverAction::TriggerLeave {
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: None,
    });
    assert!(matches!(
        t5.commands.as_slice(),
        [NavigationMenuTimerCommand::StartCloseTimer { delay_ms: 150, .. }]
    ));
    let t6 = machine.dispatch(NavigationMenuHoverAction::ContentEnter {
        activation_mode: NavigationMenuActivationMode::Automatic,
    });
    assert_eq!(
        t6.commands,
        vec![NavigationMenuTimerCommand::CancelCloseTimer]
    );

    // Immediate switch to sibling trigger "b" while open skips 200ms delay.
    let t7 = machine.dispatch(NavigationMenuHoverAction::TriggerEnter {
        item_value: "b".to_string(),
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: None,
    });
    assert_eq!(t7.next_value.as_deref(), Some("b"));
    assert!(t7.commands.is_empty());

    // Content leave -> close timer fires -> ValueCommitted("") starts 300ms skipDelayTimer.
    machine.dispatch(NavigationMenuHoverAction::ValueCommitted {
        next_value: "b".to_string(),
    });
    let t8 = machine.dispatch(NavigationMenuHoverAction::ContentLeave {
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: None,
    });
    let close_gen = match &t8.commands[0] {
        NavigationMenuTimerCommand::StartCloseTimer { generation, .. } => *generation,
        other => panic!("unexpected command: {other:?}"),
    };
    let t9 = machine.dispatch(NavigationMenuHoverAction::CloseTimerFired {
        generation: close_gen,
    });
    assert_eq!(t9.next_value.as_deref(), Some(""));
    let t10 = machine.dispatch(NavigationMenuHoverAction::ValueCommitted {
        next_value: String::new(),
    });
    assert!(!machine.is_open_delayed());
    let skip_gen = match &t10.commands[0] {
        NavigationMenuTimerCommand::StartSkipDelayTimer {
            delay_ms: 300,
            generation,
        } => *generation,
        other => panic!("unexpected command: {other:?}"),
    };

    // Entering within 300ms skip window opens immediately.
    let t11 = machine.dispatch(NavigationMenuHoverAction::TriggerEnter {
        item_value: "a".to_string(),
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: None,
    });
    assert_eq!(t11.next_value.as_deref(), Some("a"));
    machine.dispatch(NavigationMenuHoverAction::ValueCommitted {
        next_value: "a".to_string(),
    });

    // After skip timer fires when closed, delay is restored.
    let t_reclose = machine.dispatch(NavigationMenuHoverAction::ValueCommitted {
        next_value: String::new(),
    });
    let skip_gen_2 = match &t_reclose.commands[0] {
        NavigationMenuTimerCommand::StartSkipDelayTimer {
            delay_ms: 300,
            generation,
        } => *generation,
        other => panic!("unexpected command: {other:?}"),
    };
    assert!(skip_gen_2 > skip_gen);
    let t12 = machine.dispatch(NavigationMenuHoverAction::SkipDelayTimerFired {
        generation: skip_gen_2,
    });
    assert!(t12.commands.is_empty());
    assert!(machine.is_open_delayed());
}

#[test]
fn hover_machine_respects_manual_mode_and_open_on_hover_false() {
    let mut machine = NavigationMenuHoverMachine::default();

    let t_manual = machine.dispatch(NavigationMenuHoverAction::TriggerEnter {
        item_value: "a".to_string(),
        activation_mode: NavigationMenuActivationMode::Manual,
        item_open_on_hover: None,
    });
    assert_eq!(t_manual.next_value, None);
    assert!(t_manual.commands.is_empty());

    let t_item_off = machine.dispatch(NavigationMenuHoverAction::TriggerEnter {
        item_value: "a".to_string(),
        activation_mode: NavigationMenuActivationMode::Automatic,
        item_open_on_hover: Some(false),
    });
    assert_eq!(t_item_off.next_value, None);
    assert!(t_item_off.commands.is_empty());

    assert!(!is_item_hover_enabled(
        NavigationMenuActivationMode::Manual,
        None
    ));
    assert!(!is_item_hover_enabled(
        NavigationMenuActivationMode::Automatic,
        Some(false)
    ));
    assert!(is_item_hover_enabled(
        NavigationMenuActivationMode::Automatic,
        None
    ));
}

#[test]
fn motion_direction_handles_initial_open_close_ltr_rtl_and_3_item_preservation() {
    let items = vec!["a".to_string(), "b".to_string(), "c".to_string()];

    // Initial open -> None
    assert_eq!(
        compute_motion_direction(&items, Direction::Ltr, "a", "", "a", None),
        None
    );

    // Full close -> None
    assert_eq!(
        compute_motion_direction(
            &items,
            Direction::Ltr,
            "",
            "a",
            "a",
            Some(NavigationMenuMotion::FromStart)
        ),
        None
    );

    // Empty-state reset
    assert_eq!(
        compute_motion_direction(
            &items,
            Direction::Ltr,
            "",
            "",
            "c",
            Some(NavigationMenuMotion::FromEnd)
        ),
        None
    );

    // LTR: "a" -> "b"
    assert_eq!(
        compute_motion_direction(&items, Direction::Ltr, "b", "a", "b", None),
        Some(NavigationMenuMotion::FromEnd)
    );
    assert_eq!(
        compute_motion_direction(&items, Direction::Ltr, "b", "a", "a", None),
        Some(NavigationMenuMotion::ToStart)
    );
    // Uninvolved item "c" preserves prev_motion
    assert_eq!(
        compute_motion_direction(
            &items,
            Direction::Ltr,
            "b",
            "a",
            "c",
            Some(NavigationMenuMotion::ToEnd)
        ),
        Some(NavigationMenuMotion::ToEnd)
    );

    // LTR: "b" -> "a"
    assert_eq!(
        compute_motion_direction(&items, Direction::Ltr, "a", "b", "a", None),
        Some(NavigationMenuMotion::FromStart)
    );
    assert_eq!(
        compute_motion_direction(&items, Direction::Ltr, "a", "b", "b", None),
        Some(NavigationMenuMotion::ToEnd)
    );

    // RTL reversal: "a" -> "b" becomes FromStart / ToEnd
    assert_eq!(
        compute_motion_direction(&items, Direction::Rtl, "b", "a", "b", None),
        Some(NavigationMenuMotion::FromStart)
    );
    assert_eq!(
        compute_motion_direction(&items, Direction::Rtl, "b", "a", "a", None),
        Some(NavigationMenuMotion::ToEnd)
    );
}

#[test]
fn sub_menu_inherits_direction_and_activation_mode_and_honors_disable_toggle() {
    let root_scope = ScopeHandle::root("navigation-menu").child("main");
    let rels = NavigationMenuRelationships::new(root_scope);
    let sub_def = NavigationMenuSubDef::new(
        rels.sub_scope("nested"),
        Direction::Rtl,
        NavigationMenuActivationMode::Manual,
    )
    .with_value("sub-1")
    .into_def();

    assert!(!sub_def.is_root_menu());
    assert_eq!(sub_def.dir(), Direction::Rtl);
    assert_eq!(
        sub_def.activation_mode(),
        NavigationMenuActivationMode::Manual
    );
    assert!(sub_def.disable_toggle());
    assert_eq!(sub_def.aria_label(), None);

    // disable_toggle = true keeps active item open on re-click
    assert_eq!(sub_def.toggle_value("sub-1"), "sub-1");
    assert_eq!(sub_def.toggle_value("sub-2"), "sub-2");

    // disable_toggle = false allows closing on re-click
    let toggleable = sub_def.with_disable_toggle(false);
    assert_eq!(toggleable.toggle_value("sub-1"), "");

    // Override activation_mode
    let sub_auto = NavigationMenuSubDef::new(
        rels.sub_scope("nested-2"),
        Direction::Ltr,
        NavigationMenuActivationMode::Manual,
    )
    .with_activation_mode(Some(NavigationMenuActivationMode::Automatic))
    .into_def();
    assert_eq!(
        sub_auto.activation_mode(),
        NavigationMenuActivationMode::Automatic
    );
}

#[test]
fn attrs_relationships_css_vars_and_as_child_match_contract() {
    assert_eq!(NavigationMenuDef::parts().len(), 15);
    assert_eq!(NavigationMenuPart::Viewport.as_str(), "viewport");
    assert_eq!(NavigationMenuPart::Portal.as_str(), "portal");
    assert_eq!(NavigationMenuPart::Positioner.as_str(), "positioner");
    assert_eq!(NavigationMenuPart::Popup.as_str(), "popup");
    assert_eq!(NavigationMenuPart::Arrow.as_str(), "arrow");
    assert_eq!(NavigationMenuPart::Backdrop.as_str(), "backdrop");
    assert_eq!(NavigationMenuPart::Icon.as_str(), "icon");

    let scope = ScopeHandle::root("navigation-menu").child("nav");
    let def = NavigationMenuDef::new(scope)
        .with_orientation(Orientation::Horizontal)
        .with_dir(Direction::Ltr)
        .with_value("getting-started");

    let root_attrs = def.root_attributes(None);
    assert_eq!(root_attrs.aria_label(), Some("Main"));
    assert_eq!(root_attrs.data_orientation(), "horizontal");
    assert_eq!(root_attrs.dir(), "ltr");

    // Open trigger sets aria-expanded="true" and aria-controls; closed omits aria-controls; disabled emits data-disabled=""
    let open_trigger = def.trigger_attributes("getting-started", false, None, None);
    assert_eq!(open_trigger.aria_expanded(), "true");
    assert_eq!(
        open_trigger.aria_controls(),
        Some(def.relationships().content_id("getting-started").as_str())
    );
    assert_eq!(open_trigger.data_state(), &DataState::Open);
    assert_eq!(open_trigger.data_disabled(), None);

    let closed_trigger = def.trigger_attributes("components", true, None, None);
    assert_eq!(closed_trigger.aria_expanded(), "false");
    assert_eq!(closed_trigger.aria_controls(), None);
    assert_eq!(closed_trigger.data_state(), &DataState::Closed);
    assert_eq!(closed_trigger.data_disabled(), Some(""));

    // Link attrs
    let active_link = def.link_attributes(
        "intro",
        Some("/docs".to_string()),
        None,
        None,
        true,
        true,
        None,
    );
    assert_eq!(active_link.aria_current(), Some("page"));
    assert_eq!(active_link.data_active(), Some(""));
    assert_eq!(active_link.data_focused(), Some(""));
    assert_eq!(active_link.tabindex(), 0);

    // Viewport & Indicator brand-neutral --ui-* CSS variables by default
    let vp_attrs = def.viewport_attributes(
        false,
        Some(NavigationMenuViewportSize {
            width: 420.0,
            height: 240.0,
        }),
        None,
        None,
    );
    assert!(vp_attrs.style().contains("pointer-events: none;"));
    assert!(
        vp_attrs
            .style()
            .contains("--ui-navigation-menu-viewport-width: 420px;")
    );
    assert!(
        vp_attrs
            .style()
            .contains("--ui-navigation-menu-viewport-height: 240px;")
    );

    let ind_attrs = def.indicator_attributes(
        true,
        NavigationMenuIndicatorPosition {
            size: 110.0,
            offset: 48.0,
        },
        None,
        Some("transition: transform 200ms;"),
    );
    assert_eq!(ind_attrs.data_state(), "visible");
    assert!(ind_attrs.style().contains("position: absolute;"));
    assert!(ind_attrs.style().contains("width: 110px;"));
    assert!(ind_attrs.style().contains("translateX(48px)"));
    assert!(
        ind_attrs
            .style()
            .contains("--ui-navigation-menu-indicator-translate-x: 48px;")
    );
    assert!(ind_attrs.style().contains("transition: transform 200ms;"));

    // Geometry vars default prefix ("ui") and custom prefix parameterization
    let geom = NavigationMenuGeometryVars::new(Orientation::Vertical)
        .with_viewport_size(Some(NavigationMenuViewportSize {
            width: 300.0,
            height: 180.0,
        }))
        .with_indicator_position(Some(NavigationMenuIndicatorPosition {
            size: 32.0,
            offset: 64.0,
        }));
    assert_eq!(geom.css_prefix(), "ui");
    let ind_vars = geom.indicator_css_variables();
    assert_eq!(ind_vars.len(), 1);
    assert_eq!(ind_vars[0].0, "--ui-navigation-menu-indicator-translate-y");
    assert_eq!(ind_vars[0].1, "64px");

    let custom_ind_vars = geom.indicator_css_variables_with_prefix("app");
    assert_eq!(
        custom_ind_vars,
        vec![(
            "--app-navigation-menu-indicator-translate-y".to_string(),
            "64px".to_string()
        )]
    );

    let custom_vp_vars = geom
        .clone()
        .with_css_prefix("custom")
        .viewport_css_variables();
    assert_eq!(
        custom_vp_vars,
        vec![
            (
                "--custom-navigation-menu-viewport-width".to_string(),
                "300px".to_string()
            ),
            (
                "--custom-navigation-menu-viewport-height".to_string(),
                "180px".to_string()
            ),
        ]
    );
    assert_eq!(
        geom.viewport_css_variables_with_prefix("custom"),
        custom_vp_vars
    );

    // AsChild projections
    let (rt, ra, rc) = project_attrs_as_child(&root_attrs, "nav", Slottable::new("body"));
    assert_eq!(rt, "nav");
    assert_eq!(ra, root_attrs);
    assert_eq!(rc, "body");

    let (_, ta, _) = project_attrs_as_child(&open_trigger, "button", Slottable::new("t"));
    assert_eq!(ta, open_trigger);

    let content_attrs = def.content_attributes(
        "getting-started",
        true,
        Some(NavigationMenuMotion::FromEnd),
        true,
        None,
        None,
        None,
    );
    let (_, ca, _) = project_attrs_as_child(&content_attrs, "section", Slottable::new("c"));
    assert_eq!(ca.data_motion(), Some("from-end"));

    let (_, la, _) = project_attrs_as_child(&active_link, "a", Slottable::new("l"));
    assert_eq!(la, active_link);
    let (_, ia, _) = project_attrs_as_child(&ind_attrs, "div", Slottable::new("i"));
    assert_eq!(ia, ind_attrs);
    let (_, va, _) = project_attrs_as_child(&vp_attrs, "section", Slottable::new("v"));
    assert_eq!(va, vp_attrs);
}

#[test]
fn entry_keys_content_arrows_focus_proxy_link_select_and_outside_behavior() {
    assert!(is_content_entry_key(
        Orientation::Horizontal,
        Direction::Ltr,
        "ArrowDown"
    ));
    assert!(!is_content_entry_key(
        Orientation::Horizontal,
        Direction::Ltr,
        "ArrowRight"
    ));
    assert!(is_content_entry_key(
        Orientation::Vertical,
        Direction::Ltr,
        "ArrowRight"
    ));
    assert!(is_content_entry_key(
        Orientation::Vertical,
        Direction::Rtl,
        "ArrowLeft"
    ));

    let candidates = vec!["l1".to_string(), "l2".to_string(), "l3".to_string()];
    assert_eq!(
        resolve_content_arrow_target(&candidates, Some("l1"), "ArrowRight", Direction::Ltr),
        Some("l2".to_string())
    );
    assert_eq!(
        resolve_content_arrow_target(&candidates, Some("l1"), "ArrowDown", Direction::Ltr),
        Some("l2".to_string())
    );
    assert_eq!(
        resolve_content_arrow_target(&candidates, Some("l1"), "ArrowUp", Direction::Ltr),
        None
    );
    assert_eq!(
        resolve_content_arrow_target(&candidates, Some("l1"), "End", Direction::Ltr),
        Some("l3".to_string())
    );

    assert_eq!(
        resolve_focus_proxy_decision(Some("trig-1"), "trig-1", false),
        NavigationMenuFocusProxyDecision::Enter(NavigationMenuFocusProxySide::Start)
    );
    assert_eq!(
        resolve_focus_proxy_decision(Some("next-btn"), "trig-1", false),
        NavigationMenuFocusProxyDecision::Enter(NavigationMenuFocusProxySide::End)
    );
    assert_eq!(
        resolve_focus_proxy_decision(Some("inner-link"), "trig-1", true),
        NavigationMenuFocusProxyDecision::Ignore
    );

    assert!(!should_dismiss_on_focus_outside(true, true));
    assert!(!should_dismiss_on_focus_outside(false, false));
    assert!(should_dismiss_on_focus_outside(false, true));

    // Unified PreventableEvent<NavigationMenuLinkSelectDetail>
    let evt = NavigationMenuLinkSelectEvent::new(NavigationMenuLinkSelectDetail {
        href: Some("/docs".to_string()),
        meta_key: false,
    });
    assert_eq!(evt.detail().href.as_deref(), Some("/docs"));
    assert!(!evt.detail().meta_key);
    assert!(evt.detail().should_dismiss_root(evt.is_default_prevented()));

    let evt_clone = evt.clone();
    evt_clone.prevent_default();
    assert!(evt.is_default_prevented());
    assert!(!evt.detail().should_dismiss_root(evt.is_default_prevented()));

    let meta_evt = NavigationMenuLinkSelectEvent::new(NavigationMenuLinkSelectDetail {
        href: Some("/docs".to_string()),
        meta_key: true,
    });
    assert!(
        !meta_evt
            .detail()
            .should_dismiss_root(meta_evt.is_default_prevented())
    );

    // DismissBehavior conversion
    assert_eq!(
        DismissBehavior::from(NavigationMenuOutsideBehavior::Close),
        DismissBehavior::Close
    );
    assert_eq!(
        DismissBehavior::from(NavigationMenuOutsideBehavior::Ignore),
        DismissBehavior::Ignore
    );
}

#[test]
fn defaults_and_extended_relationships_match_ratified_contract() {
    assert_eq!(NAVIGATION_MENU_DEFAULT_DELAY_MS, 50);
    assert_eq!(NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS, 50);
    assert_eq!(PATIENT_CLICK_THRESHOLD_MS, 500);
    const { assert!(!NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK) };

    let scope = ScopeHandle::root("navigation-menu").child("primary");
    let def = NavigationMenuDef::new(scope);
    assert_eq!(def.delay_ms(), 50);
    assert_eq!(def.delay_duration_ms(), 50);
    assert_eq!(def.close_delay_ms(), 50);
    assert_eq!(def.close_grace_ms(), 50);
    assert!(!def.link_close_on_click());

    let rels = def.relationships();
    assert!(rels.portal_id().ends_with("portal"));
    assert!(rels.positioner_id().ends_with("positioner"));
    assert!(rels.popup_id().ends_with("popup"));
    assert!(rels.arrow_id().ends_with("arrow"));
    assert!(rels.backdrop_id().ends_with("backdrop"));
    assert!(rels.icon_id("docs").contains("icon"));
    assert!(rels.icon_id("docs").ends_with("docs"));
    assert_ne!(rels.icon_id("docs"), rels.icon_id("guides"));
}

#[test]
fn compute_activation_direction_uses_physical_rect_deltas() {
    let left_trigger = Rect::new(100.0, 10.0, 80.0, 36.0);
    let right_trigger = Rect::new(220.0, 10.0, 80.0, 36.0);

    // Horizontal: physical left -> right is Right; right -> left is Left (RTL-consistent).
    assert_eq!(
        compute_activation_direction(Orientation::Horizontal, left_trigger, right_trigger),
        Some(NavigationMenuActivationDirection::Right)
    );
    assert_eq!(
        compute_activation_direction(Orientation::Horizontal, right_trigger, left_trigger),
        Some(NavigationMenuActivationDirection::Left)
    );
    assert_eq!(
        compute_activation_direction(Orientation::Horizontal, left_trigger, left_trigger),
        None
    );

    let top_trigger = Rect::new(10.0, 40.0, 120.0, 36.0);
    let bottom_trigger = Rect::new(10.0, 100.0, 120.0, 36.0);

    // Vertical: physical top -> bottom is Down; bottom -> top is Up.
    assert_eq!(
        compute_activation_direction(Orientation::Vertical, top_trigger, bottom_trigger),
        Some(NavigationMenuActivationDirection::Down)
    );
    assert_eq!(
        compute_activation_direction(Orientation::Vertical, bottom_trigger, top_trigger),
        Some(NavigationMenuActivationDirection::Up)
    );
    assert_eq!(
        compute_activation_direction(Orientation::Vertical, top_trigger, top_trigger),
        None
    );

    assert_eq!(NavigationMenuActivationDirection::Left.as_str(), "left");
    assert_eq!(NavigationMenuActivationDirection::Right.as_str(), "right");
    assert_eq!(NavigationMenuActivationDirection::Up.as_str(), "up");
    assert_eq!(NavigationMenuActivationDirection::Down.as_str(), "down");
}

#[test]
fn should_restore_focus_on_close_blocks_hover_outside_press_and_focus_out() {
    assert!(!should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::TriggerHover
    ));
    assert!(!should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::OutsidePress
    ));
    assert!(!should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::FocusOut
    ));

    assert!(should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::EscapeKey
    ));
    assert!(should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::TriggerPress
    ));
    assert!(should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::LinkPress
    ));
    assert!(should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::ImperativeAction
    ));
    assert!(should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::ListNavigation
    ));
    assert!(should_restore_focus_on_close(
        NavigationMenuOpenChangeReason::None
    ));

    // Verify all 9 reason string projections.
    assert_eq!(
        NavigationMenuOpenChangeReason::TriggerPress.as_str(),
        "trigger-press"
    );
    assert_eq!(
        NavigationMenuOpenChangeReason::TriggerHover.as_str(),
        "trigger-hover"
    );
    assert_eq!(
        NavigationMenuOpenChangeReason::OutsidePress.as_str(),
        "outside-press"
    );
    assert_eq!(
        NavigationMenuOpenChangeReason::ListNavigation.as_str(),
        "list-navigation"
    );
    assert_eq!(
        NavigationMenuOpenChangeReason::FocusOut.as_str(),
        "focus-out"
    );
    assert_eq!(
        NavigationMenuOpenChangeReason::EscapeKey.as_str(),
        "escape-key"
    );
    assert_eq!(
        NavigationMenuOpenChangeReason::LinkPress.as_str(),
        "link-press"
    );
    assert_eq!(
        NavigationMenuOpenChangeReason::ImperativeAction.as_str(),
        "imperative-action"
    );
    assert_eq!(NavigationMenuOpenChangeReason::None.as_str(), "none");
}

#[test]
fn patient_click_guard_sticks_open_under_500ms_and_closes_at_or_above_500ms() {
    assert!(should_stick_open_on_trigger_click(0));
    assert!(should_stick_open_on_trigger_click(120));
    assert!(should_stick_open_on_trigger_click(499));
    assert!(!should_stick_open_on_trigger_click(500));
    assert!(!should_stick_open_on_trigger_click(550));

    let mut guard = NavigationMenuPatientClickGuard::new();
    guard.on_hover_open(1_000);
    assert!(guard.is_sticking_open());

    // Clicks within 0..500ms keep the active menu open.
    assert!(!guard.should_close_on_trigger_click(true, 1_000));
    assert!(!guard.should_close_on_trigger_click(true, 1_120));
    assert!(!guard.should_close_on_trigger_click(true, 1_499));

    // Clicks at >= 500ms close the active menu.
    assert!(guard.should_close_on_trigger_click(true, 1_500));
    assert!(guard.should_close_on_trigger_click(true, 1_550));

    // Inactive trigger never closes via patient-click guard.
    assert!(!guard.should_close_on_trigger_click(false, 1_550));

    // Explicit timer expiry clears stick_if_open.
    guard.on_threshold_elapsed();
    assert!(!guard.is_sticking_open());
    assert!(guard.should_close_on_trigger_click(true, 1_010));

    guard.on_close();
    assert!(!guard.is_sticking_open());
}

#[test]
fn popup_sizing_state_handles_two_frame_transitions_freeze_and_reentry() {
    let mut sizing = NavigationMenuPopupSizingState::new();
    assert_eq!(sizing.popup_size(), NavigationMenuPopupSizeMode::Auto);
    assert_eq!(sizing.positioner_size(), None);
    assert!(!sizing.reopened_from_exit());

    // Open item A (no prior size -> starts at measured size).
    let size_a = NavigationMenuPopupSize::new(320.0, 200.0);
    let gen1 = sizing.begin_open_or_switch(None, size_a, false);
    assert_eq!(
        sizing.popup_size(),
        NavigationMenuPopupSizeMode::Fixed(size_a)
    );
    assert_eq!(sizing.positioner_size(), Some(size_a));
    assert!(!sizing.reopened_from_exit());

    // Commit Frame 2 and finish to auto.
    assert!(sizing.commit_target_size(size_a, gen1));
    assert!(sizing.finish_size_transition_to_auto(gen1));
    assert_eq!(sizing.popup_size(), NavigationMenuPopupSizeMode::Auto);
    assert_eq!(sizing.positioner_size(), Some(size_a));
    assert_eq!(
        sizing.popup_css_variables(),
        vec![
            ("--popup-width", "auto".to_string()),
            ("--popup-height", "auto".to_string()),
        ]
    );
    assert_eq!(
        sizing.positioner_css_variables(),
        vec![
            ("--positioner-width", "320px".to_string()),
            ("--positioner-height", "200px".to_string()),
        ]
    );

    // Switch to item B: Frame 1 locks popup to size_a, positioner to size_b.
    let size_b = NavigationMenuPopupSize::new(480.0, 260.0);
    let gen2 = sizing.begin_open_or_switch(Some(size_a), size_b, false);
    assert!(gen2 > gen1);
    assert_eq!(
        sizing.popup_size(),
        NavigationMenuPopupSizeMode::Fixed(size_a)
    );
    assert_eq!(sizing.positioner_size(), Some(size_b));

    // Stale gen1 auto-size reset is ignored.
    assert!(!sizing.finish_size_transition_to_auto(gen1));
    assert_eq!(
        sizing.popup_size(),
        NavigationMenuPopupSizeMode::Fixed(size_a)
    );

    // Frame 2 commits size_b.
    assert!(sizing.commit_target_size(size_b, gen2));
    assert_eq!(
        sizing.popup_size(),
        NavigationMenuPopupSizeMode::Fixed(size_b)
    );
    assert!(sizing.finish_size_transition_to_auto(gen2));
    assert_eq!(sizing.popup_size(), NavigationMenuPopupSizeMode::Auto);

    // Controlled close freezes both popup and positioner to last known positioner size.
    let frozen = sizing.freeze_for_controlled_close();
    assert_eq!(frozen, Some(size_b));
    assert_eq!(
        sizing.popup_size(),
        NavigationMenuPopupSizeMode::Fixed(size_b)
    );
    assert_eq!(sizing.positioner_size(), Some(size_b));

    // Mid-exit re-entry sets reopened_from_exit = true.
    let _gen3 = sizing.begin_open_or_switch(Some(size_b), size_a, true);
    assert!(sizing.reopened_from_exit());

    sizing.clear_reopened_from_exit();
    assert!(!sizing.reopened_from_exit());

    // Unmount resets everything.
    sizing.on_unmount();
    assert_eq!(sizing.last_measured_size(), None);
    assert_eq!(sizing.popup_size(), NavigationMenuPopupSizeMode::Auto);
    assert_eq!(sizing.positioner_size(), None);
    assert!(!sizing.reopened_from_exit());
}

#[test]
fn popup_sizing_state_unmount_clears_last_measured_size_for_fresh_reopen() {
    let mut sizing = NavigationMenuPopupSizingState::new();
    let size_a = NavigationMenuPopupSize::new(590.0, 266.0);
    let size_b = NavigationMenuPopupSize::new(200.0, 120.0);

    // Open item A (590x266) and commit target size.
    let gen1 = sizing.begin_open_or_switch(None, size_a, false);
    assert!(sizing.commit_target_size(size_a, gen1));
    assert_eq!(sizing.last_measured_size(), Some(size_a));
    assert_eq!(sizing.positioner_size(), Some(size_a));

    // Controlled close freezes at A, then full unmount clears all sizing memory.
    assert_eq!(sizing.freeze_for_controlled_close(), Some(size_a));
    sizing.on_unmount();
    assert_eq!(sizing.last_measured_size(), None);
    assert_eq!(sizing.popup_size(), NavigationMenuPopupSizeMode::Auto);
    assert_eq!(sizing.positioner_size(), None);
    assert!(!sizing.reopened_from_exit());

    // Fresh reopen of item B (200x120) must NOT animate from A's stale size.
    let _gen2 = sizing.begin_open_or_switch(None, size_b, false);
    assert_eq!(
        sizing.popup_size(),
        NavigationMenuPopupSizeMode::Fixed(size_b)
    );
    assert_eq!(sizing.positioner_size(), Some(size_b));
    assert_eq!(sizing.last_measured_size(), Some(size_b));
}

#[test]
fn is_origin_side_and_corner_anchoring_respect_ltr_and_rtl() {
    assert!(is_origin_side(PlacementSide::Top, Direction::Ltr));
    assert!(is_origin_side(PlacementSide::Top, Direction::Rtl));
    assert!(is_origin_side(PlacementSide::Left, Direction::Ltr));
    assert!(is_origin_side(PlacementSide::Left, Direction::Rtl));
    assert!(!is_origin_side(PlacementSide::Bottom, Direction::Ltr));
    assert!(!is_origin_side(PlacementSide::Right, Direction::Ltr));

    // Logical inline sides resolve physically.
    assert!(is_origin_side(PlacementSide::InlineStart, Direction::Ltr));
    assert!(!is_origin_side(PlacementSide::InlineStart, Direction::Rtl));
    assert!(!is_origin_side(PlacementSide::InlineEnd, Direction::Ltr));
    assert!(is_origin_side(PlacementSide::InlineEnd, Direction::Rtl));

    assert_eq!(
        popup_origin_side_style(PlacementSide::Top, Direction::Ltr),
        Some("position: absolute; bottom: 0; left: 0;")
    );
    assert_eq!(
        popup_origin_side_style(PlacementSide::Left, Direction::Ltr),
        Some("position: absolute; top: 0; right: 0;")
    );
    assert_eq!(
        popup_origin_side_style(PlacementSide::Bottom, Direction::Ltr),
        None
    );
}

#[test]
fn boolean_data_attributes_serialize_strictly_as_presence_only() {
    let scope = ScopeHandle::root("navigation-menu").child("presence");
    let def = NavigationMenuDef::new(scope).with_value("docs");

    // Trigger: open vs closed, pressed vs unpressed, disabled vs enabled.
    let open_trigger = def.trigger_attributes_with_pressed("docs", false, true, None, None);
    assert_eq!(open_trigger.data_popup_open(), Some(""));
    assert_eq!(open_trigger.data_pressed(), Some(""));
    assert_eq!(open_trigger.data_disabled(), None);
    assert_eq!(open_trigger.data_navigation_menu_trigger(), "");

    let closed_trigger = def.trigger_attributes_with_pressed("guides", true, false, None, None);
    assert_eq!(closed_trigger.data_popup_open(), None);
    assert_eq!(closed_trigger.data_pressed(), None);
    assert_eq!(closed_trigger.data_disabled(), Some(""));

    // Icon: active vs inactive.
    let open_icon = def.icon_attributes("docs", None);
    assert_eq!(open_icon.aria_hidden(), "true");
    assert_eq!(open_icon.data_popup_open(), Some(""));
    let closed_icon = def.icon_attributes("guides", None);
    assert_eq!(closed_icon.data_popup_open(), None);

    // Content: open/closed, starting/ending style, activation direction, exiting inert.
    let open_content = def.content_attributes_with_transition(
        "docs",
        true,
        true,
        false,
        NavigationMenuTransitionStatus::Starting,
        Some(NavigationMenuActivationDirection::Right),
        None,
        false,
        None,
        None,
        None,
    );
    assert_eq!(open_content.data_open(), Some(""));
    assert_eq!(open_content.data_closed(), None);
    assert_eq!(open_content.data_starting_style(), Some(""));
    assert_eq!(open_content.data_ending_style(), None);
    assert_eq!(open_content.data_activation_direction(), Some("right"));
    assert!(!open_content.is_inert());
    assert!(!open_content.style().contains("pointer-events: none;"));

    let exiting_content = def.content_attributes_with_transition(
        "guides",
        false,
        true,
        false,
        NavigationMenuTransitionStatus::Ending,
        Some(NavigationMenuActivationDirection::Left),
        None,
        false,
        None,
        None,
        None,
    );
    assert_eq!(exiting_content.data_open(), None);
    assert_eq!(exiting_content.data_closed(), Some(""));
    assert_eq!(exiting_content.data_starting_style(), None);
    assert_eq!(exiting_content.data_ending_style(), Some(""));
    assert!(exiting_content.is_inert());
    assert!(
        exiting_content
            .style()
            .contains("position: absolute; top: 0; left: 0; pointer-events: none;")
    );

    // Positioner: data-open/data-closed, data-anchor-hidden, data-instant.
    let pos_open = def.positioner_attributes(
        true,
        true,
        PlacementSide::Bottom,
        PlacementAlign::Start,
        true,
        true,
        None,
        None,
    );
    assert_eq!(pos_open.data_open(), Some(""));
    assert_eq!(pos_open.data_closed(), None);
    assert_eq!(pos_open.data_anchor_hidden(), Some(""));
    assert_eq!(pos_open.data_instant(), Some(""));
    assert_eq!(pos_open.data_side(), "bottom");
    assert_eq!(pos_open.data_align(), "start");
    assert!(!pos_open.is_hidden());
    assert!(!pos_open.is_inert());

    let pos_closed = def.positioner_attributes(
        false,
        false,
        PlacementSide::Bottom,
        PlacementAlign::Center,
        false,
        false,
        None,
        None,
    );
    assert_eq!(pos_closed.data_open(), None);
    assert_eq!(pos_closed.data_closed(), Some(""));
    assert_eq!(pos_closed.data_anchor_hidden(), None);
    assert_eq!(pos_closed.data_instant(), None);
    assert!(pos_closed.is_hidden());
    assert!(pos_closed.is_inert());

    // Popup: reopened_from_exit suppresses data-starting-style; origin side adds corner anchoring.
    let popup_normal = def.popup_attributes(
        true,
        NavigationMenuTransitionStatus::Starting,
        false,
        PlacementSide::Top,
        PlacementAlign::Center,
        false,
        None,
        None,
    );
    assert_eq!(popup_normal.tabindex(), -1);
    assert_eq!(popup_normal.data_open(), Some(""));
    assert_eq!(popup_normal.data_closed(), None);
    assert_eq!(popup_normal.data_starting_style(), Some(""));
    assert_eq!(popup_normal.data_ending_style(), None);
    assert_eq!(popup_normal.data_anchor_hidden(), None);
    assert!(popup_normal.style().contains("position: absolute; bottom: 0; left: 0;"));

    let popup_reopened = def.popup_attributes(
        true,
        NavigationMenuTransitionStatus::Starting,
        true,
        PlacementSide::Bottom,
        PlacementAlign::Center,
        true,
        None,
        None,
    );
    assert_eq!(popup_reopened.data_starting_style(), None);
    assert_eq!(popup_reopened.data_anchor_hidden(), Some(""));

    // Arrow: data-open/data-closed, data-uncentered.
    let arrow_uncentered = def.arrow_attributes(
        true,
        PlacementSide::Bottom,
        PlacementAlign::Center,
        true,
        None,
        None,
    );
    assert_eq!(arrow_uncentered.aria_hidden(), "true");
    assert_eq!(arrow_uncentered.data_open(), Some(""));
    assert_eq!(arrow_uncentered.data_closed(), None);
    assert_eq!(arrow_uncentered.data_uncentered(), Some(""));

    let arrow_centered = def.arrow_attributes(
        false,
        PlacementSide::Bottom,
        PlacementAlign::Center,
        false,
        None,
        None,
    );
    assert_eq!(arrow_centered.data_open(), None);
    assert_eq!(arrow_centered.data_closed(), Some(""));
    assert_eq!(arrow_centered.data_uncentered(), None);

    // Backdrop: role="presentation", hidden, user-select, presence-only data-*.
    let backdrop = def.backdrop_attributes(
        false,
        true,
        NavigationMenuTransitionStatus::Ending,
        None,
        None,
    );
    assert_eq!(backdrop.role(), "presentation");
    assert!(!backdrop.is_hidden());
    assert_eq!(backdrop.data_open(), None);
    assert_eq!(backdrop.data_closed(), Some(""));
    assert_eq!(backdrop.data_starting_style(), None);
    assert_eq!(backdrop.data_ending_style(), Some(""));
    assert!(backdrop.style().contains("user-select: none;"));
}

#[test]
fn exiting_positioned_content_disables_pointer_events_while_active_does_not() {
    let scope = ScopeHandle::root("navigation-menu").child("pointer-events");
    let def = NavigationMenuDef::new(scope).with_value("docs");

    let active = def.content_attributes_with_transition(
        "docs",
        true,
        true,
        false,
        NavigationMenuTransitionStatus::Idle,
        None,
        None,
        false,
        None,
        None,
        Some("z-index: 2;"),
    );
    assert_eq!(active.style(), "z-index: 2;");
    assert!(!active.style().contains("pointer-events: none;"));

    let exiting = def.content_attributes_with_transition(
        "guides",
        false,
        true,
        false,
        NavigationMenuTransitionStatus::Ending,
        Some(NavigationMenuActivationDirection::Right),
        None,
        false,
        None,
        None,
        Some("z-index: 1;"),
    );
    assert!(
        exiting
            .style()
            .contains("position: absolute; top: 0; left: 0; pointer-events: none;")
    );
    assert!(exiting.style().contains("z-index: 1;"));
}

#[test]
fn exiting_inline_content_omits_absolute_positioning_while_positioned_exiting_keeps_it() {
    let scope = ScopeHandle::root("navigation-menu").child("inline-exit");
    let def = NavigationMenuDef::new(scope).with_value("docs");

    let inline_exiting = def.content_attributes_with_transition(
        "guides",
        false,
        true,
        false,
        NavigationMenuTransitionStatus::Ending,
        Some(NavigationMenuActivationDirection::Right),
        None,
        true,
        None,
        None,
        Some("z-index: 1;"),
    );
    assert!(inline_exiting.style().contains("pointer-events: none;"));
    assert!(inline_exiting.style().contains("z-index: 1;"));
    assert!(!inline_exiting.style().contains("position: absolute;"));
    assert!(!inline_exiting.style().contains("top: 0;"));
    assert!(!inline_exiting.style().contains("left: 0;"));

    let positioned_exiting = def.content_attributes_with_transition(
        "guides",
        false,
        true,
        false,
        NavigationMenuTransitionStatus::Ending,
        Some(NavigationMenuActivationDirection::Right),
        None,
        false,
        None,
        None,
        Some("z-index: 1;"),
    );
    assert!(
        positioned_exiting
            .style()
            .contains("position: absolute; top: 0; left: 0; pointer-events: none;")
    );
    assert!(positioned_exiting.style().contains("z-index: 1;"));
}
