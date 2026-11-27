use crate::foundation::{
    overlay::{FloatingLayer, PlacementSide, Rect, Size},
    shared::{Direction, Orientation, ScopeHandle},
    state::DataState,
};
use crate::menu::MenuKey;

use super::*;

fn sample_menubar() -> MenubarState {
    let rel = MenubarRelationships::new(ScopeHandle::root("menubar").child("mb-1"));
    let mut state = MenubarState::new(rel);
    state.register_menu(MenubarMenuEntry::new("file", "t-file", "c-file", false, 0));
    state.register_menu(MenubarMenuEntry::new("edit", "t-edit", "c-edit", true, 1));
    state.register_menu(MenubarMenuEntry::new("view", "t-view", "c-view", false, 2));
    state.register_menu(MenubarMenuEntry::new("help", "t-help", "c-help", false, 3));
    state
}

#[test]
fn menubar_root_and_trigger_attributes_follow_apg_contract() {
    let mut state = sample_menubar();
    assert_eq!(state.orientation(), Orientation::Horizontal);
    assert!(!state.is_modal());
    assert!(!state.is_disabled());
    assert!(!state.has_submenu_open());
    assert_eq!(state.data_has_submenu_open(), None);
    assert_eq!(state.data_modal(), None);

    let root = state.root_attrs();
    assert_eq!(root.role, "menubar");
    assert_eq!(root.aria_orientation, "horizontal");
    assert_eq!(root.data_orientation, "horizontal");
    assert_eq!(root.data_modal, None);
    assert_eq!(root.data_has_submenu_open, None);
    assert_eq!(root.part_attr, "data-ui-menubar-root");

    let t_file = state.trigger_attrs("file", "t-file".into(), "c-file", false);
    assert_eq!(t_file.role, "menuitem");
    assert_eq!(t_file.tabindex, 0);
    assert!(!t_file.aria_expanded);
    assert_eq!(t_file.aria_controls, None);
    assert_eq!(t_file.part_attr, "data-ui-menubar-trigger");

    let t_view = state.trigger_attrs("view", "t-view".into(), "c-view", false);
    assert_eq!(t_view.tabindex, -1);

    let (prev, skip_exit) = state.open_menu("view");
    assert_eq!(prev, None);
    assert!(!skip_exit);
    assert!(state.has_submenu_open());
    assert_eq!(state.data_has_submenu_open(), Some(""));
    assert_eq!(state.root_attrs().data_has_submenu_open, Some(""));

    let t_view_open = state.trigger_attrs("view", "t-view".into(), "c-view", false);
    assert!(t_view_open.aria_expanded);
    assert_eq!(t_view_open.aria_controls.as_deref(), Some("c-view"));
    assert_eq!(t_view_open.data_state, DataState::Open);
    assert_eq!(t_view_open.data_highlighted, Some(""));
}

#[test]
fn menubar_hover_swap_fast_animation_skip_and_trigger_arrows() {
    let mut state = sample_menubar();

    assert!(state.on_trigger_pointer_enter("view").is_none());

    assert_eq!(
        state.on_trigger_key("file", MenuKey::ArrowRight),
        MenubarNavigationStep::FocusTrigger {
            value: "view".into(),
            trigger_id: "t-view".into()
        }
    );

    state.open_menu("file");
    let hovered = state.on_trigger_pointer_enter("view").unwrap();
    assert_eq!(hovered.value, "view");
    let (prev, skip_exit) = state.open_menu("view");
    assert_eq!(prev.as_deref(), Some("file"));
    assert!(skip_exit);

    assert_eq!(
        state.on_trigger_key("file", MenuKey::ArrowLeft),
        MenubarNavigationStep::FocusAndOpenMenu {
            value: "help".into(),
            trigger_id: "t-help".into()
        }
    );
}

#[test]
fn menubar_cross_menu_arrow_rules_and_rtl_support() {
    let mut state = sample_menubar();
    state.open_menu("file");

    assert_eq!(
        state.resolve_cross_menu_arrow("file", MenuKey::ArrowRight, false, false),
        MenubarCrossMenuResult::SwitchToMenu {
            value: "view".into(),
            trigger_id: "t-view".into()
        }
    );

    assert_eq!(
        state.resolve_cross_menu_arrow("file", MenuKey::ArrowRight, true, false),
        MenubarCrossMenuResult::None
    );

    assert_eq!(
        state.resolve_cross_menu_arrow("file", MenuKey::ArrowRight, false, true),
        MenubarCrossMenuResult::SwitchToMenu {
            value: "view".into(),
            trigger_id: "t-view".into()
        }
    );

    assert_eq!(
        state.resolve_cross_menu_arrow("file", MenuKey::ArrowLeft, false, true),
        MenubarCrossMenuResult::None
    );

    assert_eq!(
        state.resolve_cross_menu_arrow("file", MenuKey::ArrowLeft, false, false),
        MenubarCrossMenuResult::SwitchToMenu {
            value: "help".into(),
            trigger_id: "t-help".into()
        }
    );

    let rtl_state = state.with_direction(Direction::Rtl);
    assert_eq!(
        rtl_state.resolve_cross_menu_arrow("file", MenuKey::ArrowLeft, false, false),
        MenubarCrossMenuResult::SwitchToMenu {
            value: "view".into(),
            trigger_id: "t-view".into()
        }
    );
}

#[test]
fn menubar_vertical_orientation_modal_disabled_and_css_vars() {
    let vertical = sample_menubar()
        .with_orientation(Orientation::Vertical)
        .with_modal(true);
    assert_eq!(vertical.orientation(), Orientation::Vertical);
    assert!(vertical.is_modal());
    assert_eq!(vertical.data_modal(), Some(""));
    assert_eq!(vertical.data_orientation(), "vertical");

    let root = vertical.root_attrs();
    assert_eq!(root.aria_orientation, "vertical");
    assert_eq!(root.data_orientation, "vertical");
    assert_eq!(root.data_modal, Some(""));

    // Vertical menubar roves across triggers with ArrowDown/ArrowUp and opens with ArrowRight.
    assert_eq!(
        vertical.on_trigger_key("file", MenuKey::ArrowDown),
        MenubarNavigationStep::FocusTrigger {
            value: "view".into(),
            trigger_id: "t-view".into()
        }
    );
    assert_eq!(
        vertical.on_trigger_key("file", MenuKey::ArrowRight),
        MenubarNavigationStep::OpenCurrentAndFocusFirst {
            value: "file".into()
        }
    );
    assert_eq!(
        vertical.on_trigger_key("file", MenuKey::ArrowLeft),
        MenubarNavigationStep::OpenCurrentAndFocusLast {
            value: "file".into()
        }
    );
    assert_eq!(
        vertical.resolve_cross_menu_arrow("file", MenuKey::ArrowRight, false, false),
        MenubarCrossMenuResult::None
    );

    // Disabled menubar blocks keyboard navigation, hover swaps, and disables triggers.
    let mut disabled = sample_menubar().with_disabled(true);
    disabled.open_menu("file");
    assert_eq!(disabled.data_disabled(), Some(""));
    assert_eq!(disabled.root_attrs().data_disabled, Some(""));
    assert!(disabled.on_trigger_pointer_enter("view").is_none());
    assert_eq!(
        disabled.on_trigger_key("file", MenuKey::ArrowRight),
        MenubarNavigationStep::None
    );
    assert_eq!(
        disabled.resolve_cross_menu_arrow("file", MenuKey::ArrowRight, false, false),
        MenubarCrossMenuResult::None
    );
    let t_file = disabled.trigger_attrs("file", "t-file".into(), "c-file", false);
    assert!(t_file.disabled);
    assert_eq!(t_file.data_disabled, Some(""));
    assert_eq!(t_file.tabindex, -1);

    let layer = FloatingLayer::new(PlacementSide::Bottom).with_namespace("menubar");
    let geometry = layer.geometry_vars(Rect::new(0.0, 0.0, 80.0, 28.0), Size::new(140.0, 120.0));
    let vars = MenubarState::css_vars(&geometry);
    assert!(
        vars.iter()
            .any(|(k, _)| k == "--ui-menubar-content-transform-origin")
    );
    let custom = MenubarState::css_vars_with_prefix(&geometry, "custom");
    assert!(
        custom
            .iter()
            .any(|(k, _)| k == "--custom-menubar-content-transform-origin")
    );
}
