use alloc::{string::ToString, vec, vec::Vec};

use crate::foundation::{
    roving_focus::{Direction, Orientation},
    shared::ScopeHandle,
    state::DataState,
};

use super::*;

#[test]
fn tabs_parts_and_relationships_are_deterministic() {
    assert_eq!(
        Tabs::parts()
            .iter()
            .map(TabsPart::as_str)
            .collect::<Vec<_>>(),
        ["root", "list", "trigger", "content"]
    );

    let scope = ScopeHandle::root("tabs").child("settings");
    let rel = TabsRelationships::new(scope.clone());
    assert_eq!(rel.root_id(), scope.token());
    assert_eq!(rel.list_id(), scope.qualify("list"));
    assert_eq!(rel.trigger_id("profile"), scope.qualify("trigger-profile"));
    assert_eq!(rel.content_id("profile"), scope.qualify("content-profile"));
}

#[test]
fn tabs_roving_config_and_disabled_attributes() {
    let scope = ScopeHandle::root("tabs").child("demo");
    let tabs = Tabs::new(scope, "a")
        .with_orientation(TabsOrientation::Vertical)
        .with_direction(TabsDirection::Rtl)
        .with_disabled(true);

    let cfg = tabs.roving_config();
    assert_eq!(cfg.orientation, Orientation::Vertical);
    assert_eq!(cfg.dir, Direction::Rtl);
    assert!(Tabs::is_navigation_key("ArrowDown"));
    assert!(Tabs::is_navigation_key_for_orientation(
        TabsOrientation::Vertical,
        "ArrowDown"
    ));
    assert!(!Tabs::is_navigation_key_for_orientation(
        TabsOrientation::Vertical,
        "ArrowRight"
    ));
    assert!(tabs.root().is_disabled());
    assert_eq!(tabs.root().data_disabled(), Some(""));
    assert!(tabs.content("a").is_disabled());
    assert_eq!(tabs.content("a").data_disabled(), Some(""));

    let enabled_tabs = Tabs::new(ScopeHandle::root("tabs").child("enabled"), "a");
    assert!(!enabled_tabs.root().is_disabled());
    assert_eq!(enabled_tabs.root().data_disabled(), None);
    assert!(!enabled_tabs.content("a").is_disabled());
    assert_eq!(enabled_tabs.content("a").data_disabled(), None);
}

#[test]
fn tabs_resolve_key_navigation_skips_disabled_triggers() {
    let scope = ScopeHandle::root("tabs").child("nav");
    let tabs = Tabs::new(scope, "a");
    let triggers = vec![
        TriggerRegistration {
            value: "a".to_string(),
            disabled: false,
        },
        TriggerRegistration {
            value: "b".to_string(),
            disabled: true,
        },
        TriggerRegistration {
            value: "c".to_string(),
            disabled: false,
        },
    ];

    assert_eq!(
        tabs.resolve_key_navigation(&triggers, "a", "ArrowRight"),
        Some("c".to_string())
    );
}

#[test]
fn tabs_selection_tab_stop_and_aria_projections_stay_aligned() {
    let scope = ScopeHandle::root("tabs").child("panel");
    let mut tabs = Tabs::new(scope, "one")
        .with_activation_mode(TabsActivationMode::Manual)
        .with_loop_focus(false);

    assert!(tabs.activation_mode().is_manual());
    assert!(!tabs.loop_focus());
    assert_eq!(tabs.trigger("one", false).aria_selected(), "true");
    assert_eq!(
        tabs.trigger("one", false).aria_controls(),
        Some(tabs.relationships().content_id("one").as_str())
    );
    assert_eq!(tabs.trigger("one", false).tabindex(), 0);
    assert_eq!(tabs.trigger("two", false).aria_selected(), "false");
    assert_eq!(tabs.trigger("two", false).aria_controls(), None);
    assert_eq!(tabs.trigger("two", false).tabindex(), -1);
    assert!(!tabs.content("one").is_hidden());
    assert!(tabs.content("two").is_hidden());

    tabs.set_tab_stop("two");
    assert_eq!(tabs.current_tab_stop(), "two");
    assert_eq!(tabs.trigger("two", false).tabindex(), 0);
    assert_eq!(tabs.trigger("one", false).tabindex(), -1);

    assert!(tabs.select_tab("two"));
    assert!(!tabs.select_tab("two"));
    assert_eq!(tabs.active_value(), "two");
    assert_eq!(tabs.trigger("two", false).data_state(), DataState::Active);
    assert_eq!(tabs.trigger("two", false).data_state_str(), "active");
    assert_eq!(tabs.content("two").data_state(), DataState::Active);
    assert!(!tabs.content("two").is_hidden());
    assert!(tabs.content("one").is_hidden());
}
