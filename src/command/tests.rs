use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use crate::foundation::{
    compose::{Slottable, project_attrs_as_child},
    shared::ScopeHandle,
};

use super::*;

#[test]
fn score_exact_and_incomplete_and_non_match() {
    assert_eq!(compute_command_score("Calculator", "Calculator", &[]), 1.0);
    assert_eq!(scorer::compute_command_score("html", "html", &[]), 1.0);
    assert_eq!(
        compute_command_score("html5", "html", &[]),
        PENALTY_NOT_COMPLETE
    );
    assert_eq!(compute_command_score("Calculator", "xyz", &[]), 0.0);
    assert_eq!(
        compute_command_score("Calculator", "", &[]),
        PENALTY_NOT_COMPLETE
    );
    assert_eq!(compute_command_score("", "", &[]), 1.0);
}

#[test]
fn score_case_mismatch_and_word_jumps_and_keywords() {
    let exact_case = compute_command_score("HTML", "HM", &[]);
    let lower_case = compute_command_score("haml", "HM", &[]);
    assert!(exact_case > lower_case);

    // Space word jump scores higher than non-space gap jump, which scores higher than char jump
    let space_jump = compute_command_score("new file", "nf", &[]);
    let gap_jump = compute_command_score("new/file", "nf", &[]);
    let char_jump = compute_command_score("newfile", "nf", &[]);
    assert!(space_jump > gap_jump);
    assert!(gap_jump > char_jump);

    // Multi-word skipped breaks apply powi_f64 penalty deterministically
    let closer_word = compute_command_score("alpha beta gamma", "ag", &[]);
    let farther_word = compute_command_score("alpha beta delta gamma", "ag", &[]);
    assert!(closer_word > farther_word);

    // Transposition
    let transposed = compute_command_score("ouch", "uc", &[]);
    assert!(transposed > 0.0);

    // Keywords concatenation
    let without_kw = compute_command_score("Calculator", "math", &[]);
    let with_kw = compute_command_score(
        "Calculator",
        "math",
        &["math".to_string(), "add".to_string()],
    );
    assert_eq!(without_kw, 0.0);
    assert!(with_kw > 0.0);
}

#[test]
fn registry_filtering_ranking_group_hiding_and_force_mount() {
    let mut reg = CommandRegistry::new();
    reg.register_group(
        "suggestions".into(),
        "g-sugg".into(),
        Some("h-sugg".into()),
        false,
    );
    reg.register_group(
        "settings".into(),
        "g-sett".into(),
        Some("h-sett".into()),
        false,
    );

    reg.register_item(
        "Calendar".into(),
        "i-cal".into(),
        Some("suggestions".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "Calculator".into(),
        "i-calc".into(),
        Some("suggestions".into()),
        false,
        false,
        vec!["math".into()],
    );
    reg.register_item(
        "Profile".into(),
        "i-prof".into(),
        Some("settings".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "Pinned".into(),
        "i-pin".into(),
        Some("settings".into()),
        false,
        true,
        vec![],
    );

    // Empty search: all items visible, force_mount excluded from filtered.count
    reg.recompute_filtered_default("", true);
    assert_eq!(reg.filtered().count, 3);
    assert!(reg.is_group_visible("suggestions"));
    assert!(reg.is_group_visible("settings"));

    // Search "calc": Calculator matches
    reg.recompute_filtered_default("calc", true);
    assert_eq!(reg.filtered().count, 1);
    assert!(reg.is_group_visible("suggestions"));
    // Settings has a force_mount item so it remains visible for its pinned item
    assert!(reg.is_group_visible("settings"));

    let ranked = reg.ranked_visible_items("calc", true);
    assert_eq!(ranked[0].value, "Calculator");
    assert!(ranked.iter().any(|it| it.value == "Pinned"));

    // Unregister Pinned -> settings group hides when searching "calc"
    assert!(reg.unregister_item("Pinned"));
    reg.recompute_filtered_default("calc", true);
    assert!(!reg.is_group_visible("settings"));
    assert!(!should_render_group(
        false,
        true,
        "calc",
        reg.is_group_visible("settings")
    ));
    assert!(should_render_group(true, true, "calc", false));

    // Empty & separator visibility
    assert!(!should_render_empty(0, false, false));
    assert!(should_render_empty(0, true, false));
    assert!(!should_render_empty(1, true, false));
    assert!(should_render_empty(1, false, true));

    assert!(should_render_separator("", false));
    assert!(!should_render_separator("a", false));
    assert!(should_render_separator("a", true));
}

#[test]
fn navigation_1d_list_vim_group_jump_loop_and_disabled_skip() {
    let mut reg = CommandRegistry::new();
    reg.register_group("g1".into(), "g1".into(), Some("h1".into()), false);
    reg.register_group("g2".into(), "g2".into(), Some("h2".into()), false);

    reg.register_item(
        "a".into(),
        "ia".into(),
        Some("g1".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "b".into(),
        "ib".into(),
        Some("g1".into()),
        true,
        false,
        vec![],
    );
    reg.register_item(
        "c".into(),
        "ic".into(),
        Some("g1".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "d".into(),
        "id".into(),
        Some("g2".into()),
        false,
        false,
        vec![],
    );
    reg.recompute_filtered_default("", true);

    let none_mods = CommandNavModifiers::default();

    // Skips disabled "b"
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "a",
            CommandNavKey::ArrowDown,
            none_mods,
            None,
            false,
            true
        )
        .as_deref(),
        Some("c")
    );
    // Home / End
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "c",
            CommandNavKey::Home,
            none_mods,
            None,
            false,
            true
        )
        .as_deref(),
        Some("a")
    );
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "a",
            CommandNavKey::End,
            none_mods,
            None,
            false,
            true
        )
        .as_deref(),
        Some("d")
    );
    // No loop at end
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "d",
            CommandNavKey::ArrowDown,
            none_mods,
            None,
            false,
            true
        ),
        None
    );
    // Loop at end
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "d",
            CommandNavKey::ArrowDown,
            none_mods,
            None,
            true,
            true
        )
        .as_deref(),
        Some("a")
    );
    // Vim bindings (requires ctrl + vim_bindings=true)
    let ctrl = CommandNavModifiers::new(false, false, true);
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "a",
            CommandNavKey::VimNext,
            ctrl,
            None,
            false,
            true
        )
        .as_deref(),
        Some("c")
    );
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "a",
            CommandNavKey::VimNext,
            ctrl,
            None,
            false,
            false
        ),
        None
    );
    // Alt + ArrowDown jumps to next group ("g2" -> "d")
    let alt = CommandNavModifiers::new(false, true, false);
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "a",
            CommandNavKey::ArrowDown,
            alt,
            None,
            false,
            true
        )
        .as_deref(),
        Some("d")
    );
    // Meta + ArrowDown jumps to last item
    let meta = CommandNavModifiers::new(true, false, false);
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "a",
            CommandNavKey::ArrowDown,
            meta,
            None,
            false,
            true
        )
        .as_deref(),
        Some("d")
    );
    // Left/Right ignored in 1D mode
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "a",
            CommandNavKey::ArrowRight,
            none_mods,
            None,
            false,
            true
        ),
        None
    );
}

#[test]
fn navigation_2d_grid_columns() {
    let mut reg = CommandRegistry::new();
    for i in 1..=5 {
        reg.register_item(
            format!("i{i}"),
            format!("id-{i}"),
            None,
            false,
            false,
            vec![],
        );
    }
    reg.recompute_filtered_default("", true);
    let none_mods = CommandNavModifiers::default();

    // Grid with 2 columns:
    // Row 0: i1, i2
    // Row 1: i3, i4
    // Row 2: i5
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "i1",
            CommandNavKey::ArrowRight,
            none_mods,
            Some(2),
            false,
            true
        )
        .as_deref(),
        Some("i2")
    );
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "i1",
            CommandNavKey::ArrowDown,
            none_mods,
            Some(2),
            false,
            true
        )
        .as_deref(),
        Some("i3")
    );
    // Down from i4 (col 1) into shorter row 2 -> clamps to i5
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "i4",
            CommandNavKey::ArrowDown,
            none_mods,
            Some(2),
            false,
            true
        )
        .as_deref(),
        Some("i5")
    );
    // Up from i3 -> i1
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "i3",
            CommandNavKey::ArrowUp,
            none_mods,
            Some(2),
            false,
            true
        )
        .as_deref(),
        Some("i1")
    );
    // Loop from last row down -> row 0
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "i5",
            CommandNavKey::ArrowDown,
            none_mods,
            Some(2),
            true,
            true
        )
        .as_deref(),
        Some("i1")
    );
}

#[test]
fn attrs_and_relationships_contract() {
    let scope = ScopeHandle::root("command").child("test");
    let rels = CommandRelationships::new(scope);
    assert!(rels.input_id().contains("input"));
    assert!(rels.viewport_id().contains("viewport"));

    let list_default = CommandListAttrs::new("list-1", None);
    assert_eq!(list_default.aria_label, "Suggestions...");
    let list_custom = CommandListAttrs::new("list-2", Some("Commands"));
    assert_eq!(list_custom.aria_label, "Commands");

    assert_eq!(
        CommandListAttrs::format_height_style(Some(240.0), None),
        "--ui-command-list-height: 240px;"
    );
    assert_eq!(
        CommandListAttrs::format_height_style(Some(240.0), Some("overflow: auto;")),
        "--ui-command-list-height: 240px; overflow: auto;"
    );
    assert_eq!(
        CommandListAttrs::format_height_style(None, Some("max-height: 300px;")),
        "max-height: 300px;"
    );
    assert_eq!(
        CommandListAttrs::format_height_style_with_prefix("acme", Some(180.0), None),
        "--acme-command-list-height: 180px;"
    );
    assert_eq!(
        CommandListAttrs::format_height_style_with_prefix("--app-", Some(180.0), Some("gap: 4px;")),
        "--app-command-list-height: 180px; gap: 4px;"
    );
    assert_eq!(
        CommandListAttrs::format_height_style_with_prefix("", Some(180.0), None),
        "--command-list-height: 180px;"
    );

    let unselected = CommandItemAttrs::new("id-1", "Calendar", Some("g1".into()), false, false);
    assert_eq!(unselected.role, "option");
    assert_eq!(unselected.aria_disabled, "false");
    assert_eq!(unselected.aria_selected, "false");
    assert_eq!(unselected.data_disabled, None);
    assert_eq!(unselected.data_selected, None);

    let selected_disabled = CommandItemAttrs::new("id-2", "Billing", None, true, true);
    assert_eq!(selected_disabled.aria_disabled, "true");
    assert_eq!(selected_disabled.aria_selected, "true");
    assert_eq!(selected_disabled.data_disabled, Some(""));
    assert_eq!(selected_disabled.data_selected, Some(""));

    let loading = CommandLoadingAttrs::new("l1", 150.0, None);
    assert_eq!(loading.aria_valuenow, 100.0);
    assert_eq!(loading.aria_label, "Loading...");

    let group_hidden = CommandGroupAttrs::new("g1", "Settings", false);
    assert!(group_hidden.hidden);

    let (_, proj, _) = project_attrs_as_child(&unselected, "el", Slottable::new("body"));
    assert_eq!(proj, unselected);
}

#[test]
fn visual_order_matches_ranked_items_and_restores_on_clear() {
    let mut reg = CommandRegistry::new();
    reg.register_group("g-intro".into(), "g1".into(), Some("h1".into()), false);
    reg.register_group("g-delegate".into(), "g2".into(), Some("h2".into()), false);

    // Register an ungrouped item plus two groups where the second group has a stronger match for "d"
    reg.register_item(
        "dashboard".into(),
        "i-dash".into(),
        None,
        false,
        false,
        vec![],
    );
    reg.register_item(
        "Introduction".into(),
        "i-intro".into(),
        Some("g-intro".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "Documentation".into(),
        "i-doc".into(),
        Some("g-intro".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "Delegation".into(),
        "i-del".into(),
        Some("g-delegate".into()),
        false,
        false,
        vec![],
    );

    // Search "d": ungrouped "dashboard" is order 0; inside g-intro, "Documentation" outranks "Introduction"
    reg.recompute_filtered_default("d", true);
    let ranked: Vec<&str> = reg
        .ranked_visible_items("d", true)
        .into_iter()
        .map(|it| it.value.as_str())
        .collect();
    assert_eq!(ranked[0], "dashboard");
    assert_eq!(reg.item_visual_order("dashboard", "d", true), Some(0));

    let doc_ord = reg.item_visual_order("Documentation", "d", true).unwrap();
    let intro_ord = reg.item_visual_order("Introduction", "d", true).unwrap();
    assert!(
        doc_ord < intro_ord,
        "Documentation should precede Introduction visually"
    );

    // Groups are offset after the 1 visible ungrouped item
    let g1_ord = reg.group_visual_order("g-intro", "d", true).unwrap();
    let g2_ord = reg.group_visual_order("g-delegate", "d", true).unwrap();
    assert!(g1_ord >= 1 && g2_ord >= 1);
    assert_ne!(g1_ord, g2_ord);

    // Search "del": only "Delegation" matches; "g-intro" and "dashboard" are hidden -> None
    reg.recompute_filtered_default("del", true);
    assert_eq!(reg.item_visual_order("dashboard", "del", true), None);
    assert_eq!(reg.group_visual_order("g-intro", "del", true), None);
    assert_eq!(reg.group_visual_order("g-delegate", "del", true), Some(0));
    assert_eq!(reg.item_visual_order("Delegation", "del", true), Some(0));

    // Clear search: registration order restored
    reg.recompute_filtered_default("", true);
    assert_eq!(reg.item_visual_order("Introduction", "", true), Some(0));
    assert_eq!(reg.item_visual_order("Documentation", "", true), Some(1));
    assert_eq!(reg.group_visual_order("g-intro", "", true), Some(1));
    assert_eq!(reg.group_visual_order("g-delegate", "", true), Some(2));
}

#[test]
fn style_merge_helpers_handle_grid_order_and_hidden_immunity() {
    assert_eq!(
        merge_flex_column_style(None, false).as_deref(),
        Some("display: flex; flex-direction: column;")
    );
    assert_eq!(
        merge_flex_column_style(Some("gap: 4px;"), false).as_deref(),
        Some("display: flex; flex-direction: column; gap: 4px;")
    );
    assert_eq!(
        merge_flex_column_style(
            Some("display: grid; grid-template-columns: repeat(3, 1fr);"),
            true
        )
        .as_deref(),
        Some("display: grid; grid-template-columns: repeat(3, 1fr);")
    );
    assert_eq!(
        merge_ranked_item_style(false, Some(0), Some("display: flex;")).as_deref(),
        Some("display: none;")
    );
    assert_eq!(
        merge_ranked_item_style(true, Some(2), Some("color: red")).as_deref(),
        Some("color: red; order: 2;")
    );
    assert_eq!(
        merge_ranked_item_style(true, None, Some("color: red")).as_deref(),
        Some("color: red")
    );
}

#[test]
fn command_state_reconcile_value_after_filter_handles_keep_fallback_and_empty() {
    let mut state = CommandState::new();
    state
        .registry
        .register_item("Disabled".into(), "i-dis".into(), None, true, false, vec![]);
    state
        .registry
        .register_item("Calendar".into(), "i-cal".into(), None, false, false, vec![]);
    state.registry.register_item(
        "Calculator".into(),
        "i-calc".into(),
        None,
        false,
        false,
        vec![],
    );
    state
        .registry
        .register_item("Profile".into(), "i-prof".into(), None, false, false, vec![]);

    state.recompute();

    // Empty initial value reconciles to first enabled item ("Calendar"), skipping "Disabled".
    assert!(state.reconcile_value_after_filter());
    assert_eq!(state.value, "Calendar");

    // Reconciling again when still valid is a no-op.
    assert!(!state.reconcile_value_after_filter());
    assert_eq!(state.value, "Calendar");

    // Filtering to "calc" invalidates "Calendar" and falls back to "Calculator".
    state.search = "calc".to_string();
    state.recompute();
    assert!(state.reconcile_value_after_filter());
    assert_eq!(state.value, "Calculator");

    // Filtering to non-matching query clears value to "".
    state.search = "zzzz".to_string();
    state.recompute();
    assert!(state.reconcile_value_after_filter());
    assert_eq!(state.value, "");

    // Reconciling empty with empty valid list is a no-op.
    assert!(!state.reconcile_value_after_filter());
    assert_eq!(state.value, "");
}

#[test]
fn large_registry_400_items_26_groups_score_and_visual_order_equivalence() {
    let mut reg = CommandRegistry::new();
    let group_names: Vec<String> = (0..26)
        .map(|g| format!("group-{}", (b'a' + g as u8) as char))
        .collect();

    for (g_idx, g_name) in group_names.iter().enumerate() {
        assert!(reg.register_group(
            g_name.clone(),
            format!("dom-g-{g_idx}"),
            Some(format!("head-g-{g_idx}")),
            false,
        ));
    }

    // 400 items: 10 ungrouped + 390 distributed across 26 groups (15 per group),
    // with some disabled items and keywords.
    for i in 0..400usize {
        let group = if i < 10 {
            None
        } else {
            Some(group_names[(i - 10) % 26].clone())
        };
        let value = format!("Command Item {:03} Alpha-{}", i, (b'A' + (i % 26) as u8) as char);
        let dom_id = format!("dom-item-{i}");
        let disabled = i % 17 == 0;
        let keywords = if i % 5 == 0 {
            vec![format!("kw-{}", i % 13), "palette".to_string()]
        } else {
            vec![]
        };
        assert!(reg.register_item(value, dom_id, group, disabled, false, keywords));
    }

    assert_eq!(reg.items().len(), 400);
    assert_eq!(reg.groups().len(), 26);

    for query in ["", "alpha-c", "cmd 04", "palette", "zzzz-nomatch"] {
        reg.recompute_filtered_default(query, true);

        // Verify bit-identical scores between reusable scratch scorer and compute_command_score
        if !query.is_empty() {
            for item in reg.items() {
                let expected = compute_command_score(&item.value, query, &item.keywords);
                let actual = reg.item_score(&item.value).unwrap();
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "score mismatch for item '{}' query '{}'",
                    item.value,
                    query
                );
            }
        }

        // Compare cached queries against uncached pure fallback (querying with a clone whose
        // rank_cache is invalidated via a no-op re-registration of the first item).
        let mut uncached = reg.clone();
        if let Some(first) = uncached.items().first().cloned() {
            uncached.register_item(
                first.value,
                first.dom_id,
                first.group_value,
                first.disabled,
                first.force_mount,
                first.keywords,
            );
        }

        let cached_ranked: Vec<&str> = reg
            .ranked_visible_items(query, true)
            .into_iter()
            .map(|it| it.value.as_str())
            .collect();
        let fallback_ranked: Vec<&str> = uncached
            .ranked_visible_items(query, true)
            .into_iter()
            .map(|it| it.value.as_str())
            .collect();
        assert_eq!(cached_ranked, fallback_ranked);

        assert_eq!(
            reg.first_valid_item(query, true).map(|it| it.value.as_str()),
            uncached
                .first_valid_item(query, true)
                .map(|it| it.value.as_str())
        );

        for item in reg.items() {
            assert_eq!(
                reg.item_visual_order(&item.value, query, true),
                uncached.item_visual_order(&item.value, query, true),
            );
            assert_eq!(
                reg.visible_item_dom_id(&item.value, query, true),
                uncached.visible_item_dom_id(&item.value, query, true),
            );
            assert_eq!(
                reg.valid_item_dom_id(&item.value, query, true),
                uncached.valid_item_dom_id(&item.value, query, true),
            );
            assert_eq!(
                reg.first_in_group_heading_id(&item.value, query, true),
                uncached.first_in_group_heading_id(&item.value, query, true),
            );
        }

        for g in reg.groups() {
            assert_eq!(
                reg.group_visual_order(&g.value, query, true),
                uncached.group_visual_order(&g.value, query, true),
            );
        }
    }

    // Verify set_group_heading updates first_in_group_heading_id live without recompute
    reg.recompute_filtered_default("alpha-a", true);
    let first_in_group_a = reg
        .ranked_visible_items("alpha-a", true)
        .into_iter()
        .find(|it| it.group_value.as_deref() == Some("group-a"))
        .map(|it| it.value.clone())
        .expect("group-a should have a visible item");
    assert_eq!(
        reg.first_in_group_heading_id(&first_in_group_a, "alpha-a", true),
        Some("head-g-0")
    );
    reg.set_group_heading("group-a", Some("head-g-0-live".into()));
    assert_eq!(
        reg.first_in_group_heading_id(&first_in_group_a, "alpha-a", true),
        Some("head-g-0-live")
    );
}

#[test]
fn swap_remove_unregister_preserves_index_and_monotonic_order() {
    let mut reg = CommandRegistry::new();
    reg.register_group("g1".into(), "dom-g1".into(), Some("h1".into()), false);
    reg.register_group("g2".into(), "dom-g2".into(), Some("h2".into()), false);
    reg.register_group("g3".into(), "dom-g3".into(), Some("h3".into()), false);

    for (i, name) in ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .enumerate()
    {
        reg.register_item(
            (*name).into(),
            format!("dom-{i}"),
            Some(if i < 2 { "g1" } else if i < 4 { "g2" } else { "g3" }.into()),
            false,
            false,
            vec![],
        );
    }

    // Remove first, middle, and last items to exercise swap_remove fixup paths
    assert!(reg.unregister_item("first"));
    assert!(!reg.unregister_item("first"));
    assert!(reg.unregister_item("third"));
    assert!(reg.unregister_item("fifth"));

    // Remaining items should still be addressable via index and keep monotonic registration order
    assert_eq!(reg.item_dom_id("first"), None);
    assert_eq!(reg.item_dom_id("second"), Some("dom-1"));
    assert_eq!(reg.item_dom_id("fourth"), Some("dom-3"));

    // Update moved item ("fourth" was swapped into earlier slot)
    assert!(!reg.register_item(
        "fourth".into(),
        "dom-3-updated".into(),
        Some("g2".into()),
        false,
        false,
        vec![],
    ));
    assert_eq!(reg.item_dom_id("fourth"), Some("dom-3-updated"));

    reg.recompute_filtered_default("", true);
    let ordered: Vec<&str> = reg
        .ranked_visible_items("", true)
        .into_iter()
        .map(|it| it.value.as_str())
        .collect();
    assert_eq!(ordered, vec!["second", "fourth"]);

    // Unregister first and last groups, verify middle group remains indexed
    assert!(reg.unregister_group("g1"));
    assert!(!reg.unregister_group("g1"));
    assert!(reg.unregister_group("g3"));
    assert_eq!(reg.group_by_value("g1"), None);
    assert_eq!(
        reg.group_by_value("g2").map(|g| g.dom_id.as_str()),
        Some("dom-g2")
    );
    assert_eq!(reg.group_by_value("g3"), None);
}

#[test]
fn empty_force_mount_group_receives_visual_order_when_filtering() {
    let mut reg = CommandRegistry::new();
    reg.register_group("empty-pinned".into(), "g-ep".into(), Some("h-ep".into()), true);
    reg.register_group("regular".into(), "g-reg".into(), Some("h-reg".into()), false);
    reg.register_item(
        "Calculator".into(),
        "i-calc".into(),
        Some("regular".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "UngroupedMatch".into(),
        "i-ung".into(),
        None,
        false,
        false,
        vec!["calc".into()],
    );

    reg.recompute_filtered_default("calc", true);

    // 1 visible ungrouped item -> order 0; "regular" has max_score > 0 -> order 1;
    // "empty-pinned" has max_score 0.0 -> order 2.
    assert_eq!(reg.item_visual_order("UngroupedMatch", "calc", true), Some(0));
    assert_eq!(reg.group_visual_order("regular", "calc", true), Some(1));
    assert_eq!(reg.group_visual_order("empty-pinned", "calc", true), Some(2));

    // When nothing matches at all, empty-pinned still receives visual order 0
    reg.recompute_filtered_default("zzzz", true);
    assert_eq!(reg.group_visual_order("regular", "zzzz", true), None);
    assert_eq!(reg.group_visual_order("empty-pinned", "zzzz", true), Some(0));
}

#[cfg(feature = "serde")]
#[test]
fn command_registry_serde_roundtrip_and_lazy_reindex() {
    use alloc::boxed::Box;
    use serde::{Deserialize, Serialize};

    #[derive(Debug)]
    struct TestSerdeError(String);

    impl core::fmt::Display for TestSerdeError {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl core::error::Error for TestSerdeError {}

    impl serde::ser::Error for TestSerdeError {
        fn custom<T: core::fmt::Display>(msg: T) -> Self {
            Self(format!("{msg}"))
        }
    }

    impl serde::de::Error for TestSerdeError {
        fn custom<T: core::fmt::Display>(msg: T) -> Self {
            Self(format!("{msg}"))
        }
    }

    #[derive(Debug, Clone)]
    enum TestValue {
        Bool(bool),
        U64(u64),
        F64(f64),
        Str(String),
        Option(Option<Box<TestValue>>),
        Seq(Vec<TestValue>),
        Map(Vec<(TestValue, TestValue)>),
    }

    struct TestSerializer;
    struct SeqSer(Vec<TestValue>);
    struct MapSer {
        entries: Vec<(TestValue, TestValue)>,
        pending_key: Option<TestValue>,
    }

    impl serde::ser::SerializeSeq for SeqSer {
        type Ok = TestValue;
        type Error = TestSerdeError;
        fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
            self.0.push(v.serialize(TestSerializer)?);
            Ok(())
        }
        fn end(self) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Seq(self.0))
        }
    }

    impl serde::ser::SerializeMap for MapSer {
        type Ok = TestValue;
        type Error = TestSerdeError;
        fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> Result<(), Self::Error> {
            self.pending_key = Some(k.serialize(TestSerializer)?);
            Ok(())
        }
        fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
            let k = self
                .pending_key
                .take()
                .ok_or_else(|| TestSerdeError("missing key".into()))?;
            self.entries.push((k, v.serialize(TestSerializer)?));
            Ok(())
        }
        fn end(self) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Map(self.entries))
        }
    }

    impl serde::ser::SerializeStruct for MapSer {
        type Ok = TestValue;
        type Error = TestSerdeError;
        fn serialize_field<T: ?Sized + Serialize>(
            &mut self,
            key: &'static str,
            value: &T,
        ) -> Result<(), Self::Error> {
            self.entries
                .push((TestValue::Str(key.into()), value.serialize(TestSerializer)?));
            Ok(())
        }
        fn end(self) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Map(self.entries))
        }
    }

    impl serde::Serializer for TestSerializer {
        type Ok = TestValue;
        type Error = TestSerdeError;
        type SerializeSeq = SeqSer;
        type SerializeTuple = serde::ser::Impossible<TestValue, TestSerdeError>;
        type SerializeTupleStruct = serde::ser::Impossible<TestValue, TestSerdeError>;
        type SerializeTupleVariant = serde::ser::Impossible<TestValue, TestSerdeError>;
        type SerializeMap = MapSer;
        type SerializeStruct = MapSer;
        type SerializeStructVariant = serde::ser::Impossible<TestValue, TestSerdeError>;

        fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Bool(v))
        }
        fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v as u64))
        }
        fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v as u64))
        }
        fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v as u64))
        }
        fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v as u64))
        }
        fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v as u64))
        }
        fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v as u64))
        }
        fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v as u64))
        }
        fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::U64(v))
        }
        fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::F64(v as f64))
        }
        fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::F64(v))
        }
        fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Str(format!("{v}")))
        }
        fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Str(v.into()))
        }
        fn serialize_bytes(self, _v: &[u8]) -> Result<Self::Ok, Self::Error> {
            Err(TestSerdeError("unsupported bytes".into()))
        }
        fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Option(None))
        }
        fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Option(Some(Box::new(v.serialize(self)?))))
        }
        fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
            Err(TestSerdeError("unsupported unit".into()))
        }
        fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
            Err(TestSerdeError("unsupported unit_struct".into()))
        }
        fn serialize_unit_variant(
            self,
            _name: &'static str,
            _idx: u32,
            variant: &'static str,
        ) -> Result<Self::Ok, Self::Error> {
            Ok(TestValue::Str(variant.into()))
        }
        fn serialize_newtype_struct<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            value: &T,
        ) -> Result<Self::Ok, Self::Error> {
            value.serialize(self)
        }
        fn serialize_newtype_variant<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            _idx: u32,
            _variant: &'static str,
            _value: &T,
        ) -> Result<Self::Ok, Self::Error> {
            Err(TestSerdeError("unsupported newtype_variant".into()))
        }
        fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
            Ok(SeqSer(Vec::with_capacity(len.unwrap_or(0))))
        }
        fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Self::Error> {
            Err(TestSerdeError("unsupported tuple".into()))
        }
        fn serialize_tuple_struct(
            self,
            _name: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleStruct, Self::Error> {
            Err(TestSerdeError("unsupported tuple_struct".into()))
        }
        fn serialize_tuple_variant(
            self,
            _name: &'static str,
            _idx: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleVariant, Self::Error> {
            Err(TestSerdeError("unsupported tuple_variant".into()))
        }
        fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
            Ok(MapSer {
                entries: Vec::with_capacity(len.unwrap_or(0)),
                pending_key: None,
            })
        }
        fn serialize_struct(
            self,
            _name: &'static str,
            len: usize,
        ) -> Result<Self::SerializeStruct, Self::Error> {
            Ok(MapSer {
                entries: Vec::with_capacity(len),
                pending_key: None,
            })
        }
        fn serialize_struct_variant(
            self,
            _name: &'static str,
            _idx: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeStructVariant, Self::Error> {
            Err(TestSerdeError("unsupported struct_variant".into()))
        }
    }

    struct TestSeqAccess(alloc::vec::IntoIter<TestValue>);
    impl<'de> serde::de::SeqAccess<'de> for TestSeqAccess {
        type Error = TestSerdeError;
        fn next_element_seed<T: serde::de::DeserializeSeed<'de>>(
            &mut self,
            seed: T,
        ) -> Result<Option<T::Value>, Self::Error> {
            match self.0.next() {
                Some(v) => seed.deserialize(v).map(Some),
                None => Ok(None),
            }
        }
    }

    struct TestMapAccess {
        iter: alloc::vec::IntoIter<(TestValue, TestValue)>,
        pending_val: Option<TestValue>,
    }
    impl<'de> serde::de::MapAccess<'de> for TestMapAccess {
        type Error = TestSerdeError;
        fn next_key_seed<K: serde::de::DeserializeSeed<'de>>(
            &mut self,
            seed: K,
        ) -> Result<Option<K::Value>, Self::Error> {
            match self.iter.next() {
                Some((k, v)) => {
                    self.pending_val = Some(v);
                    seed.deserialize(k).map(Some)
                }
                None => Ok(None),
            }
        }
        fn next_value_seed<V: serde::de::DeserializeSeed<'de>>(
            &mut self,
            seed: V,
        ) -> Result<V::Value, Self::Error> {
            let v = self
                .pending_val
                .take()
                .ok_or_else(|| TestSerdeError("missing map value".into()))?;
            seed.deserialize(v)
        }
    }

    impl<'de> serde::Deserializer<'de> for TestValue {
        type Error = TestSerdeError;

        fn deserialize_any<V: serde::de::Visitor<'de>>(
            self,
            visitor: V,
        ) -> Result<V::Value, Self::Error> {
            match self {
                TestValue::Bool(b) => visitor.visit_bool(b),
                TestValue::U64(n) => visitor.visit_u64(n),
                TestValue::F64(f) => visitor.visit_f64(f),
                TestValue::Str(s) => visitor.visit_string(s),
                TestValue::Option(Some(v)) => visitor.visit_some(*v),
                TestValue::Option(None) => visitor.visit_none(),
                TestValue::Seq(items) => visitor.visit_seq(TestSeqAccess(items.into_iter())),
                TestValue::Map(entries) => visitor.visit_map(TestMapAccess {
                    iter: entries.into_iter(),
                    pending_val: None,
                }),
            }
        }

        fn deserialize_option<V: serde::de::Visitor<'de>>(
            self,
            visitor: V,
        ) -> Result<V::Value, Self::Error> {
            match self {
                TestValue::Option(Some(v)) => visitor.visit_some(*v),
                TestValue::Option(None) => visitor.visit_none(),
                other => visitor.visit_some(other),
            }
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf unit unit_struct newtype_struct seq tuple
            tuple_struct map struct enum identifier ignored_any
        }
    }

    let mut reg = CommandRegistry::new();
    reg.register_group("g1".into(), "dom-g1".into(), Some("h1".into()), false);
    reg.register_item(
        "Calendar".into(),
        "dom-cal".into(),
        Some("g1".into()),
        false,
        false,
        vec!["date".into()],
    );
    reg.register_item(
        "Calculator".into(),
        "dom-calc".into(),
        Some("g1".into()),
        false,
        false,
        vec!["math".into()],
    );
    reg.recompute_filtered_default("calc", true);

    let serialized = reg.serialize(TestSerializer).expect("serialize registry");
    // Verify skipped cache/index fields are absent from wire representation
    if let TestValue::Map(ref entries) = serialized {
        let keys: Vec<&str> = entries
            .iter()
            .filter_map(|(k, _)| match k {
                TestValue::Str(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(keys, vec!["items", "groups", "filtered", "next_order"]);
    } else {
        panic!("expected struct map representation");
    }

    let mut roundtripped =
        CommandRegistry::deserialize(serialized).expect("deserialize registry");
    assert_eq!(roundtripped, reg);

    // Immediately after deserialize (before any &mut call), read queries work via fallback
    assert_eq!(roundtripped.item_dom_id("Calculator"), Some("dom-calc"));
    assert_eq!(
        roundtripped.visible_item_dom_id("Calculator", "calc", true),
        Some("dom-calc")
    );
    assert_eq!(
        roundtripped.item_visual_order("Calculator", "calc", true),
        Some(0)
    );
    assert_eq!(
        roundtripped.group_visual_order("g1", "calc", true),
        Some(0)
    );

    // Mutations lazily rebuild indices and work cleanly
    assert!(roundtripped.unregister_item("Calendar"));
    assert_eq!(roundtripped.item_dom_id("Calendar"), None);
    assert_eq!(roundtripped.item_dom_id("Calculator"), Some("dom-calc"));
    roundtripped.recompute_filtered_default("calc", true);
    assert_eq!(roundtripped.filtered().count, 1);
}
