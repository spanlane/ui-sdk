use alloc::{format, string::ToString, vec, vec::Vec};

use crate::{
    foundation::{
        overlay::{DismissBehavior, PlacementAlign, PlacementSide},
        shared::ScopeHandle,
    },
    kernel::SelectionMode,
};

use super::{
    attrs::{
        ComboboxContentAttrs, ComboboxEmptyAttrs, ComboboxGroupAttrs, ComboboxGroupHeadingAttrs,
        ComboboxInputAttrs, ComboboxItemAttrs, ComboboxScrollButtonAttrs, ComboboxTriggerAttrs,
        ComboboxViewportAttrs,
    },
    registry::ComboboxOptionRegistry,
    relationships::ComboboxRelationships,
    state::{
        ComboboxKeyOutcome, ComboboxQueryFreeze, ComboboxState, apply_multiple_toggle,
        apply_single_toggle, compute_viewport_scroll_target, resolve_filter_highlight,
        resolve_input_keydown, resolve_input_keydown_in_items, should_bypass_filtering,
    },
    types::{
        COMBOBOX_PARTS, ComboboxAutoHighlight, ComboboxDismissPolicy, ComboboxFilterMode,
        ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxPart, ComboboxRegisteredItem,
        ComboboxScrollAlignment, matches_item_query, matches_query,
    },
};

fn sample_registry(count: usize) -> ComboboxOptionRegistry {
    let mut reg = ComboboxOptionRegistry::new();
    for i in 0..count {
        reg.register(
            format!("opt-{i}"),
            format!("Option {i}"),
            format!("cbx-item-opt-{i}"),
            i == 2,
        );
    }
    reg
}

#[test]
fn parts_and_relationships_are_deterministic() {
    assert_eq!(COMBOBOX_PARTS.len(), 15);
    assert_eq!(ComboboxPart::Input.as_str(), "input");
    assert_eq!(ComboboxPart::Empty.as_str(), "empty");
    assert_eq!(ComboboxPart::GroupHeading.as_str(), "group-heading");
    assert_eq!(ComboboxPart::ScrollUpButton.as_str(), "scroll-up-button");
    assert_eq!(ComboboxPart::ScrollDownButton.as_str(), "scroll-down-button");
    assert_eq!(ComboboxPart::HiddenInput.as_str(), "hidden-input");

    let scope = ScopeHandle::root("combobox").child("fruits");
    let rels = ComboboxRelationships::new(scope.clone());
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(rels.input_id(), scope.qualify("input"));
    assert_eq!(rels.trigger_id(), scope.qualify("trigger"));
    assert_eq!(rels.content_id(), scope.qualify("content"));
    assert_eq!(rels.viewport_id(), scope.qualify("viewport"));
    assert_eq!(rels.empty_id(), scope.qualify("empty"));
    assert_eq!(rels.group_id("citrus"), scope.qualify("group-citrus"));
    assert_eq!(
        rels.group_heading_id("citrus"),
        scope.qualify("group-heading-citrus")
    );
    assert_eq!(rels.item_id("orange"), scope.qualify("item-orange"));
}

#[test]
fn single_toggle_respects_allow_deselect_and_clear_on_deselect() {
    // Select new item
    let selected = apply_single_toggle(None, "apple", "Apple", true, false);
    assert_eq!(selected.next_value.as_deref(), Some("apple"));
    assert_eq!(selected.next_input_value.as_deref(), Some("Apple"));
    assert!(selected.should_close);
    assert!(selected.changed);

    // Deselect with allow_deselect = true, clear_on_deselect = false (stays open)
    let deselected_keep = apply_single_toggle(Some("apple"), "apple", "Apple", true, false);
    assert_eq!(deselected_keep.next_value, None);
    assert_eq!(deselected_keep.next_input_value, None);
    assert!(!deselected_keep.should_close);
    assert!(deselected_keep.changed);

    // Deselect with allow_deselect = true, clear_on_deselect = true (stays open)
    let deselected_clear = apply_single_toggle(Some("apple"), "apple", "Apple", true, true);
    assert_eq!(deselected_clear.next_value, None);
    assert_eq!(deselected_clear.next_input_value.as_deref(), Some(""));
    assert!(!deselected_clear.should_close);
    assert!(deselected_clear.changed);

    // Empty-string "" is a valid option value distinct from None
    let select_empty = apply_single_toggle(None, "", "None Option", true, true);
    assert_eq!(select_empty.next_value.as_deref(), Some(""));
    assert_eq!(select_empty.next_input_value.as_deref(), Some("None Option"));
    assert!(select_empty.should_close);
    assert!(select_empty.changed);

    let deselect_empty = apply_single_toggle(Some(""), "", "None Option", true, true);
    assert_eq!(deselect_empty.next_value, None);
    assert_eq!(deselect_empty.next_input_value.as_deref(), Some(""));
    assert!(!deselect_empty.should_close);
    assert!(deselect_empty.changed);

    // Toggle selected item with allow_deselect = false closes without deselecting
    // and restores the full item label so partial queries do not linger.
    let locked = apply_single_toggle(Some("apple"), "apple", "Apple", false, true);
    assert_eq!(locked.next_value.as_deref(), Some("apple"));
    assert_eq!(locked.next_input_value.as_deref(), Some("Apple"));
    assert!(locked.should_close);
    assert!(!locked.changed);
}

#[test]
fn reselecting_current_item_with_partial_query_restores_label_and_bypasses_filtering() {
    // User already has "dioxus" ("Dioxus") selected, types partial query "Dio",
    // then clicks the already-selected item with allow_deselect = false.
    let outcome = apply_single_toggle(Some("dioxus"), "dioxus", "Dioxus", false, false);
    assert_eq!(outcome.next_value.as_deref(), Some("dioxus"));
    assert_eq!(outcome.next_input_value.as_deref(), Some("Dioxus"));
    assert!(outcome.should_close);
    assert!(!outcome.changed);

    // Because input_value is restored to the full label "Dioxus", reopening the popup
    // without editing the query bypasses filtering so all options remain visible.
    let restored_input = outcome.next_input_value.as_deref().unwrap_or_default();
    assert!(should_bypass_filtering(
        ComboboxMode::Single,
        false,
        restored_input,
        Some("Dioxus"),
    ));
}

#[test]
fn multiple_toggle_updates_membership_and_clears_only_when_empty() {
    let first = apply_multiple_toggle(&[], "a", "Alpha", true);
    assert_eq!(first.next_values, vec!["a"]);
    assert_eq!(first.next_input_value.as_deref(), Some("Alpha"));

    let second = apply_multiple_toggle(&first.next_values, "b", "Beta", true);
    assert_eq!(second.next_values, vec!["a", "b"]);
    assert_eq!(second.next_input_value.as_deref(), Some("Beta"));

    // Removing one while another remains does not clear input
    let remove_one = apply_multiple_toggle(&second.next_values, "a", "Alpha", true);
    assert_eq!(remove_one.next_values, vec!["b"]);
    assert_eq!(remove_one.next_input_value, None);

    // Removing last item clears input when clear_on_deselect = true
    let remove_last = apply_multiple_toggle(&remove_one.next_values, "b", "Beta", true);
    assert!(remove_last.next_values.is_empty());
    assert_eq!(remove_last.next_input_value.as_deref(), Some(""));

    // Removing last item keeps input when clear_on_deselect = false
    let remove_last_keep = apply_multiple_toggle(&remove_one.next_values, "b", "Beta", false);
    assert!(remove_last_keep.next_values.is_empty());
    assert_eq!(remove_last_keep.next_input_value, None);
}

#[test]
fn registry_skips_disabled_items_and_caches_labels_after_unmount() {
    let mut reg = sample_registry(5);
    reg.seed_items(&[ComboboxItemData::new("seeded", "Seeded Label", false)]);
    assert_eq!(reg.label_for("seeded"), Some("Seeded Label"));
    assert_eq!(reg.label_for("opt-1"), Some("Option 1"));

    // Unmount opt-1; label cache must retain its label for closed-state hydration
    assert!(reg.unregister_by_dom_id("cbx-item-opt-1"));
    assert_eq!(reg.label_for("opt-1"), Some("Option 1"));
    assert!(!reg.contains_enabled("opt-1"));

    // Disabled opt-2 is skipped during navigation
    assert_eq!(
        reg.next_enabled(Some("opt-0"), false)
            .map(|i| i.value.as_str()),
        Some("opt-3")
    );
    assert_eq!(
        reg.prev_enabled(Some("opt-3"), false)
            .map(|i| i.value.as_str()),
        Some("opt-0")
    );
    // Loop wraps around
    assert_eq!(
        reg.next_enabled(Some("opt-4"), true)
            .map(|i| i.value.as_str()),
        Some("opt-0")
    );
    assert_eq!(
        reg.prev_enabled(Some("opt-0"), true)
            .map(|i| i.value.as_str()),
        Some("opt-4")
    );
    // Clamps when loop_focus = false
    assert_eq!(
        reg.next_enabled(Some("opt-4"), false)
            .map(|i| i.value.as_str()),
        Some("opt-4")
    );
}

#[test]
fn keyboard_reducer_covers_arrows_page_alt_tab_escape_enter_home_end() {
    let reg = sample_registry(15);

    // Home/End pass through to native <input> caret
    assert_eq!(
        resolve_input_keydown(
            &reg,
            true,
            Some("opt-1"),
            None,
            ComboboxNavKey::Home,
            false,
            false,
            false,
            true
        ),
        ComboboxKeyOutcome::default()
    );
    assert_eq!(
        resolve_input_keydown(
            &reg,
            true,
            Some("opt-1"),
            None,
            ComboboxNavKey::End,
            false,
            false,
            false,
            true
        ),
        ComboboxKeyOutcome::default()
    );

    // ArrowDown when closed opens & highlights first enabled
    let open_down = resolve_input_keydown(
        &reg,
        false,
        None,
        None,
        ComboboxNavKey::ArrowDown,
        false,
        false,
        false,
        false,
    );
    assert!(open_down.prevent_default);
    assert_eq!(open_down.next_open, Some(true));
    assert_eq!(open_down.next_highlighted, Some(Some("opt-0".to_string())));

    // ArrowUp when closed opens & highlights last enabled
    let open_up = resolve_input_keydown(
        &reg,
        false,
        None,
        None,
        ComboboxNavKey::ArrowUp,
        false,
        false,
        false,
        false,
    );
    assert!(open_up.prevent_default);
    assert_eq!(open_up.next_open, Some(true));
    assert_eq!(open_up.next_highlighted, Some(Some("opt-14".to_string())));

    // PageDown moves +10 enabled items (skipping disabled opt-2)
    let paged_down = resolve_input_keydown(
        &reg,
        true,
        Some("opt-0"),
        None,
        ComboboxNavKey::PageDown,
        false,
        false,
        false,
        false,
    );
    assert!(paged_down.prevent_default);
    assert_eq!(
        paged_down.next_highlighted,
        Some(Some("opt-11".to_string()))
    );

    // PageDown at last item wraps when loop_focus = true, clamps when false
    let paged_down_clamp = resolve_input_keydown(
        &reg,
        true,
        Some("opt-14"),
        None,
        ComboboxNavKey::PageDown,
        false,
        false,
        false,
        false,
    );
    assert_eq!(
        paged_down_clamp.next_highlighted,
        Some(Some("opt-14".to_string()))
    );
    let paged_down_wrap = resolve_input_keydown(
        &reg,
        true,
        Some("opt-14"),
        None,
        ComboboxNavKey::PageDown,
        false,
        true,
        false,
        false,
    );
    assert_eq!(
        paged_down_wrap.next_highlighted,
        Some(Some("opt-0".to_string()))
    );

    // PageUp moves -10 enabled items back to opt-0, wraps from opt-0 when loop_focus = true
    let paged_up = resolve_input_keydown(
        &reg,
        true,
        Some("opt-11"),
        None,
        ComboboxNavKey::PageUp,
        false,
        false,
        false,
        false,
    );
    assert!(paged_up.prevent_default);
    assert_eq!(paged_up.next_highlighted, Some(Some("opt-0".to_string())));
    let paged_up_wrap = resolve_input_keydown(
        &reg,
        true,
        Some("opt-0"),
        None,
        ComboboxNavKey::PageUp,
        false,
        true,
        false,
        false,
    );
    assert_eq!(
        paged_up_wrap.next_highlighted,
        Some(Some("opt-14".to_string()))
    );

    // Alt+ArrowUp closes with prevent_default
    let alt_up = resolve_input_keydown(
        &reg,
        true,
        Some("opt-0"),
        None,
        ComboboxNavKey::AltArrowUp,
        false,
        false,
        false,
        false,
    );
    assert!(alt_up.prevent_default);
    assert_eq!(alt_up.next_open, Some(false));

    // Tab closes without prevent_default
    let tab = resolve_input_keydown(
        &reg,
        true,
        Some("opt-0"),
        None,
        ComboboxNavKey::Tab,
        false,
        false,
        false,
        false,
    );
    assert!(!tab.prevent_default);
    assert_eq!(tab.next_open, Some(false));

    // Escape closes with prevent_default (preserving input focus on native hosts)
    let esc = resolve_input_keydown(
        &reg,
        true,
        Some("opt-0"),
        None,
        ComboboxNavKey::Escape,
        false,
        false,
        false,
        false,
    );
    assert!(esc.prevent_default);
    assert_eq!(esc.next_open, Some(false));

    // Enter selects only when not composing
    let enter_composing = resolve_input_keydown(
        &reg,
        true,
        Some("opt-0"),
        None,
        ComboboxNavKey::Enter,
        true,
        false,
        false,
        false,
    );
    assert!(!enter_composing.prevent_default);
    assert!(!enter_composing.trigger_select);

    let enter_ready = resolve_input_keydown(
        &reg,
        true,
        Some("opt-0"),
        None,
        ComboboxNavKey::Enter,
        false,
        false,
        false,
        false,
    );
    assert!(enter_ready.prevent_default);
    assert!(enter_ready.trigger_select);

    // Backspace when closed opens menu iff input_non_empty == true
    let bs_empty = resolve_input_keydown(
        &reg,
        false,
        None,
        None,
        ComboboxNavKey::Backspace,
        false,
        false,
        false,
        false,
    );
    assert_eq!(bs_empty, ComboboxKeyOutcome::default());
    let bs_non_empty = resolve_input_keydown(
        &reg,
        false,
        None,
        None,
        ComboboxNavKey::Backspace,
        false,
        false,
        false,
        true,
    );
    assert!(!bs_non_empty.prevent_default);
    assert_eq!(bs_non_empty.next_open, Some(true));

    // Printable when closed opens menu without prevent_default
    let printable = resolve_input_keydown(
        &reg,
        false,
        None,
        None,
        ComboboxNavKey::Printable,
        false,
        false,
        false,
        false,
    );
    assert!(!printable.prevent_default);
    assert_eq!(printable.next_open, Some(true));

    // Printable when open with no highlight highlights first enabled candidate
    let printable_open = resolve_input_keydown(
        &reg,
        true,
        None,
        None,
        ComboboxNavKey::Printable,
        false,
        false,
        false,
        false,
    );
    assert!(!printable_open.prevent_default);
    assert_eq!(
        printable_open.next_highlighted,
        Some(Some("opt-0".to_string()))
    );
}

#[test]
fn attrs_enforce_aria_disabled_and_boolean_data_omission() {
    let input_closed = ComboboxInputAttrs::new("in", None, false, Some("it-1".into()), false);
    assert_eq!(input_closed.role(), "combobox");
    assert_eq!(input_closed.aria_autocomplete(), "list");
    assert_eq!(input_closed.aria_expanded(), "false");
    assert_eq!(input_closed.aria_controls(), None);
    assert_eq!(input_closed.aria_activedescendant(), None);
    assert_eq!(input_closed.data_state_str(), "closed");
    assert_eq!(input_closed.data_disabled(), None);

    let input_open = ComboboxInputAttrs::new("in", Some("ct".into()), true, Some("it-1".into()), true);
    assert_eq!(input_open.aria_expanded(), "true");
    assert_eq!(input_open.aria_controls(), Some("ct"));
    assert_eq!(input_open.aria_activedescendant(), Some("it-1"));
    assert_eq!(input_open.data_state_str(), "open");
    assert_eq!(input_open.data_disabled(), Some(""));

    let trigger = ComboboxTriggerAttrs::new("tr", Some("ct".into()), true, false);
    assert_eq!(trigger.aria_haspopup(), "listbox");
    assert_eq!(trigger.aria_expanded(), "true");
    assert_eq!(trigger.aria_controls(), Some("ct"));
    assert_eq!(trigger.data_disabled(), None);

    let content_single = ComboboxContentAttrs::new(
        "ct",
        ComboboxMode::Single,
        true,
        PlacementSide::Bottom,
        PlacementAlign::Start,
    );
    assert_eq!(content_single.role(), "listbox");
    assert_eq!(content_single.tabindex(), -1);
    assert_eq!(content_single.aria_multiselectable(), None);

    let content_multi = ComboboxContentAttrs::new(
        "ct",
        ComboboxMode::Multiple,
        true,
        PlacementSide::Bottom,
        PlacementAlign::Start,
    );
    assert_eq!(content_multi.aria_multiselectable(), Some("true"));

    // Enabled unselected unhighlighted item omits all boolean data-* and aria-disabled
    let item_idle = ComboboxItemAttrs::new("it-1", "a", "Alpha", false, false, false);
    assert_eq!(item_idle.role(), "option");
    assert_eq!(item_idle.aria_selected(), "false");
    assert_eq!(item_idle.aria_disabled(), None);
    assert_eq!(item_idle.data_disabled(), None);
    assert_eq!(item_idle.data_highlighted(), None);
    assert_eq!(item_idle.data_selected(), None);

    // Disabled item emits aria-disabled="true" and suppresses data-highlighted
    let item_disabled = ComboboxItemAttrs::new("it-2", "b", "Beta", true, true, true);
    assert_eq!(item_disabled.aria_disabled(), Some("true"));
    assert_eq!(item_disabled.data_disabled(), Some(""));
    assert_eq!(item_disabled.data_highlighted(), None);
    assert_eq!(item_disabled.data_selected(), Some(""));

    let vp = ComboboxViewportAttrs::new("vp");
    assert_eq!(vp.role(), "presentation");

    let grp = ComboboxGroupAttrs::new("g1", Some("gh1".into()));
    assert_eq!(grp.role(), "group");
    assert_eq!(grp.aria_labelledby(), Some("gh1"));
    assert_eq!(ComboboxGroupHeadingAttrs::new("gh1").id(), "gh1");
    assert_eq!(ComboboxScrollButtonAttrs::new().aria_hidden(), "true");
}

#[test]
fn viewport_scroll_alignment_nearest_and_center_math() {
    // Item below visible viewport -> Nearest scrolls down
    assert_eq!(
        compute_viewport_scroll_target(
            100.0,
            200.0,
            100.0,
            0.0,
            210.0,
            240.0,
            30.0,
            ComboboxScrollAlignment::Nearest
        ),
        Some(41.0)
    );
    // Item above visible viewport -> Nearest scrolls up
    assert_eq!(
        compute_viewport_scroll_target(
            100.0,
            200.0,
            100.0,
            50.0,
            80.0,
            110.0,
            30.0,
            ComboboxScrollAlignment::Nearest
        ),
        Some(30.0)
    );
    // Item already visible -> Nearest returns None
    assert_eq!(
        compute_viewport_scroll_target(
            100.0,
            200.0,
            100.0,
            20.0,
            120.0,
            150.0,
            30.0,
            ComboboxScrollAlignment::Nearest
        ),
        None
    );
    // Center aligns item midpoint to container midpoint
    assert_eq!(
        compute_viewport_scroll_target(
            100.0,
            200.0,
            100.0,
            0.0,
            180.0,
            210.0,
            30.0,
            ComboboxScrollAlignment::Center
        ),
        Some(45.0)
    );
}

#[test]
fn combobox_state_builders_preserve_defaults_and_overrides() {
    let dismiss = ComboboxDismissPolicy::new()
        .with_escape_key_down(DismissBehavior::DeferOtherwiseClose)
        .with_pointer_down_outside(DismissBehavior::Ignore)
        .with_focus_outside(DismissBehavior::DeferOtherwiseIgnore);

    let state = ComboboxState::new()
        .with_mode(ComboboxMode::Multiple)
        .with_disabled(true)
        .with_read_only(true)
        .with_required(true)
        .with_loop_focus(true)
        .with_scroll_alignment(ComboboxScrollAlignment::Center)
        .with_allow_deselect(false)
        .with_clear_on_deselect(true)
        .with_auto_highlight(ComboboxAutoHighlight::Always)
        .with_filter_mode(ComboboxFilterMode::StartsWith)
        .with_highlight_item_on_hover(false)
        .with_dismiss_policy(dismiss)
        .with_name(Some("tags".into()))
        .with_form(Some("my-form".into()));

    assert!(state.mode().is_multiple());
    assert_eq!(SelectionMode::from(state.mode()), SelectionMode::Multiple);
    assert_eq!(
        SelectionMode::from(ComboboxMode::Single),
        SelectionMode::Single
    );
    assert!(state.is_disabled());
    assert!(state.is_read_only());
    assert!(state.is_required());
    assert!(state.loop_focus());
    assert_eq!(state.scroll_alignment(), ComboboxScrollAlignment::Center);
    assert!(!state.allow_deselect());
    assert!(state.clear_on_deselect());
    assert_eq!(state.auto_highlight(), ComboboxAutoHighlight::Always);
    assert_eq!(state.filter_mode(), ComboboxFilterMode::StartsWith);
    assert!(!state.highlight_item_on_hover());
    assert_eq!(
        state.dismiss_policy().escape_key_down(),
        DismissBehavior::DeferOtherwiseClose
    );
    assert_eq!(
        state.dismiss_policy().pointer_down_outside(),
        DismissBehavior::Ignore
    );
    assert_eq!(
        state.dismiss_policy().focus_outside(),
        DismissBehavior::DeferOtherwiseIgnore
    );
    assert_eq!(state.name(), Some("tags"));
    assert_eq!(state.form(), Some("my-form"));
}

#[test]
fn filter_modes_bypass_auto_highlight_and_query_freeze_invariants() {
    // Filter mode matching
    assert!(matches_query("Pineapple", "apple", ComboboxFilterMode::Contains));
    assert!(!matches_query(
        "Pineapple",
        "apple",
        ComboboxFilterMode::StartsWith
    ));
    assert!(matches_query(
        "Pineapple",
        "pine",
        ComboboxFilterMode::StartsWith
    ));
    assert!(matches_query(
        "Pineapple",
        "APPLE",
        ComboboxFilterMode::EndsWith
    ));
    assert!(matches_query("Anything", "   ", ComboboxFilterMode::StartsWith));

    let mut reg = ComboboxOptionRegistry::new();
    reg.register("apricot", "Apricot", "i-1", true);
    reg.register("apple", "Apple", "i-2", false);
    reg.register("pineapple", "Pineapple", "i-3", false);
    reg.register("banana", "Banana", "i-4", false);

    let starts: Vec<&str> = reg
        .filtered_items("ap", ComboboxFilterMode::StartsWith)
        .into_iter()
        .map(|it| it.value.as_str())
        .collect();
    assert_eq!(starts, vec!["apricot", "apple"]);

    let contains: Vec<&str> = reg
        .filtered_items("apple", ComboboxFilterMode::Contains)
        .into_iter()
        .map(|it| it.value.as_str())
        .collect();
    assert_eq!(contains, vec!["apple", "pineapple"]);

    let custom: Vec<&str> = reg
        .filter_with("na", |item, q| item.label.ends_with(q))
        .into_iter()
        .map(|it| it.value.as_str())
        .collect();
    assert_eq!(custom, vec!["banana"]);

    // Bypass filtering: single mode on open when query matches selected label verbatim
    assert!(should_bypass_filtering(
        ComboboxMode::Single,
        false,
        " Apple ",
        Some("apple")
    ));
    assert!(!should_bypass_filtering(
        ComboboxMode::Single,
        true,
        "Apple",
        Some("Apple")
    ));
    assert!(!should_bypass_filtering(
        ComboboxMode::Multiple,
        false,
        "Apple",
        Some("Apple")
    ));
    assert!(!should_bypass_filtering(
        ComboboxMode::Single,
        false,
        "App",
        Some("Apple")
    ));

    // Auto-highlight skips disabled "apricot" and selects "apple"
    let filtered_ap = reg.filtered_items("ap", ComboboxFilterMode::StartsWith);
    assert_eq!(
        resolve_filter_highlight(&filtered_ap, None, "ap", true, ComboboxAutoHighlight::Off),
        None
    );
    assert_eq!(
        resolve_filter_highlight(
            &filtered_ap,
            Some("banana"),
            "ap",
            true,
            ComboboxAutoHighlight::Off
        ),
        None
    );
    assert_eq!(
        resolve_filter_highlight(
            &filtered_ap,
            None,
            "ap",
            true,
            ComboboxAutoHighlight::InputChange
        )
        .as_deref(),
        Some("apple")
    );
    assert_eq!(
        resolve_filter_highlight(
            &filtered_ap,
            None,
            "",
            true,
            ComboboxAutoHighlight::InputChange
        ),
        None
    );
    assert_eq!(
        resolve_filter_highlight(
            &filtered_ap,
            None,
            "",
            false,
            ComboboxAutoHighlight::Always
        )
        .as_deref(),
        Some("apple")
    );
    assert_eq!(
        resolve_filter_highlight(
            &filtered_ap,
            Some("apple"),
            "",
            false,
            ComboboxAutoHighlight::Always
        )
        .as_deref(),
        Some("apple")
    );

    // Query freeze preserves edited query across close exit animation until release/reopen
    let mut freeze = ComboboxQueryFreeze::new();
    assert!(!freeze.is_frozen());
    assert_eq!(freeze.effective_query(true, "  app "), "app");

    freeze.record_input_change();
    assert!(freeze.query_changed_after_open());
    freeze.freeze_on_close("  app ");
    assert!(freeze.is_frozen());
    assert_eq!(freeze.frozen_query(), Some("app"));
    // While closed and frozen, clearing the live input still yields frozen "app"
    assert_eq!(freeze.effective_query(false, ""), "app");
    // While open, live input takes precedence
    assert_eq!(freeze.effective_query(true, "ban"), "ban");

    freeze.release();
    assert!(!freeze.is_frozen());
    assert!(!freeze.query_changed_after_open());
    assert_eq!(freeze.effective_query(false, ""), "");
}

#[test]
fn empty_attrs_filter_mode_none_group_ids_and_filtered_keydown_contracts() {
    // Empty attrs & data_empty on Content/Viewport/Group
    let content_non_empty = ComboboxContentAttrs::new(
        "ct",
        ComboboxMode::Single,
        true,
        PlacementSide::Bottom,
        PlacementAlign::Start,
    );
    assert!(!content_non_empty.is_empty());
    assert_eq!(content_non_empty.data_empty(), None);

    let content_empty = content_non_empty.with_empty(true);
    assert!(content_empty.is_empty());
    assert_eq!(content_empty.data_empty(), Some(""));

    let vp_empty = ComboboxViewportAttrs::new("vp").with_empty(true);
    assert!(vp_empty.is_empty());
    assert_eq!(vp_empty.data_empty(), Some(""));

    let empty_attrs = ComboboxEmptyAttrs::new("emp");
    assert_eq!(empty_attrs.id(), "emp");
    assert_eq!(empty_attrs.role(), "presentation");
    assert!(empty_attrs.is_empty());
    assert_eq!(empty_attrs.data_empty(), Some(""));
    assert_eq!(empty_attrs.with_empty(false).data_empty(), None);

    let group_empty = ComboboxGroupAttrs::new("grp", None).with_empty(true);
    assert!(group_empty.is_empty());
    assert_eq!(group_empty.data_empty(), Some(""));

    // FilterMode::None and should_filter = false disable built-in filtering
    assert_eq!(ComboboxFilterMode::None.as_str(), "none");
    assert!(ComboboxFilterMode::None.is_none());
    assert!(matches_query("Apple", "zzz", ComboboxFilterMode::None));
    assert!(matches_item_query(
        "apple",
        "Apple",
        "zzz",
        false,
        ComboboxFilterMode::Contains
    ));
    assert!(matches_item_query(
        "apple",
        "Apple",
        "zzz",
        true,
        ComboboxFilterMode::None
    ));
    assert!(!matches_item_query(
        "apple",
        "Apple",
        "zzz",
        true,
        ComboboxFilterMode::Contains
    ));

    let state = ComboboxState::new().with_should_filter(false);
    assert!(!state.should_filter());

    // Group registration and visibility tracking
    let mut reg = ComboboxOptionRegistry::new();
    reg.register_with_group("apple", "Apple", "i-1", false, Some("fruits".into()));
    reg.register_with_group("banana", "Banana", "i-2", true, Some("fruits".into()));
    reg.register_with_group("carrot", "Carrot", "i-3", false, Some("veggies".into()));
    assert_eq!(
        ComboboxRegisteredItem::new("x", "X", "i-x", false, 0)
            .with_group_id(Some("g".into()))
            .group_id
            .as_deref(),
        Some("g")
    );
    assert!(reg.has_items_in_group("fruits"));
    assert!(!reg.has_items_in_group("unknown"));
    assert!(reg.has_visible_items_in_group("fruits", "app", true, ComboboxFilterMode::Contains));
    assert!(!reg.has_visible_items_in_group("veggies", "app", true, ComboboxFilterMode::Contains));
    assert_eq!(
        reg.visible_count_for("zzz", true, ComboboxFilterMode::Contains),
        0
    );
    assert_eq!(
        reg.visible_count_for("zzz", false, ComboboxFilterMode::Contains),
        3
    );
    assert_eq!(
        reg.visible_count_for("zzz", true, ComboboxFilterMode::None),
        3
    );

    // Filtered-slice keyboard navigation never highlights or selects hidden items
    let empty_slice = reg.filtered_items_for("zzz", true, ComboboxFilterMode::Contains);
    assert!(empty_slice.is_empty());

    let down_empty = resolve_input_keydown_in_items(
        &empty_slice,
        true,
        Some("apple"),
        None,
        ComboboxNavKey::ArrowDown,
        false,
        false,
        false,
        true,
    );
    assert!(down_empty.prevent_default);
    assert_eq!(down_empty.next_highlighted, Some(None));

    let enter_hidden = resolve_input_keydown_in_items(
        &empty_slice,
        true,
        Some("apple"),
        None,
        ComboboxNavKey::Enter,
        false,
        false,
        false,
        true,
    );
    assert!(!enter_hidden.trigger_select);

    // Filtered-slice navigation navigates strictly within visible enabled matches
    let only_carrot = reg.filtered_items_for("car", true, ComboboxFilterMode::Contains);
    assert_eq!(only_carrot.len(), 1);
    let down_filtered = resolve_input_keydown_in_items(
        &only_carrot,
        true,
        None,
        None,
        ComboboxNavKey::ArrowDown,
        false,
        false,
        false,
        true,
    );
    assert_eq!(
        down_filtered.next_highlighted,
        Some(Some("carrot".to_string()))
    );
    let enter_visible = resolve_input_keydown_in_items(
        &only_carrot,
        true,
        Some("carrot"),
        None,
        ComboboxNavKey::Enter,
        false,
        false,
        false,
        true,
    );
    assert!(enter_visible.trigger_select);
}

#[test]
fn combobox_state_open_on_input_click_default_and_builder() {
    let default_state = ComboboxState::new();
    assert!(default_state.open_on_input_click());
    assert!(ComboboxState::default().open_on_input_click());
    assert!(default_state.should_filter());
    assert!(default_state.allow_deselect());
    assert!(default_state.highlight_item_on_hover());

    let disabled_click_open = default_state.with_open_on_input_click(false);
    assert!(!disabled_click_open.open_on_input_click());
    assert!(disabled_click_open.should_filter());
    assert!(disabled_click_open.allow_deselect());
    assert!(disabled_click_open.highlight_item_on_hover());
}
