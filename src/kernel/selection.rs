//! Shared single/multiple selection model with optional range anchor.

use alloc::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Cardinality policy for a [`SelectionModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SelectionMode {
    #[default]
    Single,
    Multiple,
}

/// Host-neutral selection state unifying `accordion`, `toggle_group`, `select`,
/// `combobox`, and `checkbox` group selection transitions.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SelectionModel<T> {
    mode: SelectionMode,
    allow_deselect: bool,
    selected: Vec<T>,
    anchor: Option<T>,
    #[cfg_attr(feature = "serde", serde(default = "Vec::new"))]
    anchor_base: Vec<T>,
}

impl<T: Clone + PartialEq> SelectionModel<T> {
    #[inline]
    pub const fn new(mode: SelectionMode, allow_deselect: bool) -> Self {
        Self {
            mode,
            allow_deselect,
            selected: Vec::new(),
            anchor: None,
            anchor_base: Vec::new(),
        }
    }

    #[inline]
    pub const fn mode(&self) -> SelectionMode {
        self.mode
    }

    #[inline]
    pub const fn allow_deselect(&self) -> bool {
        self.allow_deselect
    }

    #[inline]
    pub fn selected(&self) -> &[T] {
        &self.selected
    }

    #[inline]
    pub fn first_selected(&self) -> Option<&T> {
        self.selected.first()
    }

    #[inline]
    pub fn anchor(&self) -> Option<&T> {
        self.anchor.as_ref()
    }

    /// Returns the selection snapshot captured when the current range anchor
    /// was established. Used by additive range extensions so expanding and
    /// shrinking a `Shift+Click` range preserves prior selections.
    #[inline]
    pub fn anchor_base(&self) -> &[T] {
        &self.anchor_base
    }

    /// Pins the range anchor to `item` and snapshots the current selection as
    /// `anchor_base` without modifying [`Self::selected`].
    pub fn set_anchor(&mut self, item: T) {
        self.anchor = Some(item);
        self.anchor_base = self.selected.clone();
    }

    /// Clears the current range anchor and its `anchor_base` snapshot without
    /// modifying [`Self::selected`].
    pub fn clear_anchor(&mut self) {
        self.anchor = None;
        self.anchor_base.clear();
    }

    #[inline]
    pub fn is_selected(&self, item: &T) -> bool {
        self.selected.iter().any(|existing| existing == item)
    }

    /// Selects `item` according to [`SelectionMode`]. Returns `true` if changed.
    pub fn select(&mut self, item: T) -> bool {
        match self.mode {
            SelectionMode::Single => {
                if self.selected.len() == 1 && self.selected[0] == item {
                    return false;
                }
                self.selected.clear();
                self.selected.push(item.clone());
                self.anchor = Some(item);
                self.anchor_base = self.selected.clone();
                true
            }
            SelectionMode::Multiple => {
                if self.is_selected(&item) {
                    return false;
                }
                self.selected.push(item.clone());
                self.anchor = Some(item);
                self.anchor_base = self.selected.clone();
                true
            }
        }
    }

    /// Deselects `item` if allowed by `allow_deselect` (or if multiple items
    /// remain selected). Returns `true` if changed.
    pub fn deselect(&mut self, item: &T) -> bool {
        let Some(pos) = self.selected.iter().position(|existing| existing == item) else {
            return false;
        };
        if !self.allow_deselect && self.selected.len() == 1 {
            return false;
        }
        self.selected.remove(pos);
        if self.anchor.as_ref() == Some(item) {
            self.anchor = self.selected.last().cloned();
        }
        self.anchor_base = self.selected.clone();
        true
    }

    /// Toggles `item`. Returns `true` if the selection changed.
    pub fn toggle(&mut self, item: T) -> bool {
        if self.is_selected(&item) {
            self.deselect(&item)
        } else {
            self.select(item)
        }
    }

    /// Selects a contiguous inclusive range between the current anchor and
    /// `target` in `ordered_enabled`, replacing prior selections outside that
    /// range. Re-anchors to `target` if the current anchor is unset or absent
    /// from `ordered_enabled`.
    pub fn select_range(&mut self, ordered_enabled: &[T], target: &T) -> bool {
        self.extend_range(ordered_enabled, target, None, false)
    }

    /// Extends selection across the contiguous inclusive range between the
    /// current anchor and `target` in `ordered_enabled` while preserving the
    /// prior `anchor_base` selections across range expansion and shrinkage.
    pub fn select_range_additive(&mut self, ordered_enabled: &[T], target: &T) -> bool {
        self.extend_range(ordered_enabled, target, None, true)
    }

    /// Computes a contiguous inclusive range between the current anchor and
    /// `target` in `ordered_enabled`.
    ///
    /// - In [`SelectionMode::Single`], delegates to [`Self::select`].
    /// - In [`SelectionMode::Multiple`], returns `false` if `target` is absent
    ///   from `ordered_enabled`. If `self.anchor` is `None` or absent from
    ///   `ordered_enabled`, initializes the anchor to `from` (when present in
    ///   `ordered_enabled`) or `target`, and snapshots `self.selected` into
    ///   `anchor_base`.
    /// - When `additive` is `true`, computes `[...anchor_base, ...range]`
    ///   without duplicates; when `false`, replaces selection with `range`.
    /// - Leaves `anchor` and `anchor_base` pinned for subsequent range moves.
    pub fn extend_range(
        &mut self,
        ordered_enabled: &[T],
        target: &T,
        from: Option<&T>,
        additive: bool,
    ) -> bool {
        if self.mode == SelectionMode::Single {
            return self.select(target.clone());
        }
        let Some(target_idx) = ordered_enabled.iter().position(|item| item == target) else {
            return false;
        };
        let anchor_idx = match self
            .anchor
            .as_ref()
            .and_then(|a| ordered_enabled.iter().position(|item| item == a))
        {
            Some(idx) => idx,
            None => {
                let resolved_idx = from
                    .and_then(|f| ordered_enabled.iter().position(|item| item == f))
                    .unwrap_or(target_idx);
                self.anchor = Some(ordered_enabled[resolved_idx].clone());
                self.anchor_base = self.selected.clone();
                resolved_idx
            }
        };
        let (start, end) = if anchor_idx <= target_idx {
            (anchor_idx, target_idx)
        } else {
            (target_idx, anchor_idx)
        };
        let next: Vec<T> = if additive {
            let mut merged = self.anchor_base.clone();
            for item in &ordered_enabled[start..=end] {
                if !merged.iter().any(|existing| existing == item) {
                    merged.push(item.clone());
                }
            }
            merged
        } else {
            let mut range = Vec::with_capacity(end - start + 1);
            for item in &ordered_enabled[start..=end] {
                if !range.iter().any(|existing| existing == item) {
                    range.push(item.clone());
                }
            }
            range
        };
        if self.selected == next {
            return false;
        }
        self.selected = next;
        true
    }

    /// Selects all items in `ordered_enabled` in multiple mode, appending
    /// missing enabled items without duplicates. Returns `false` in single mode
    /// or when every enabled item is already selected.
    pub fn select_all(&mut self, ordered_enabled: &[T]) -> bool {
        if self.mode == SelectionMode::Single {
            return false;
        }
        let mut changed = false;
        for item in ordered_enabled {
            if !self.is_selected(item) {
                self.selected.push(item.clone());
                changed = true;
            }
        }
        if !changed {
            return false;
        }
        self.anchor = self.selected.last().cloned();
        self.anchor_base = self.selected.clone();
        true
    }

    /// Toggles all items in `ordered_enabled` in multiple mode.
    pub fn toggle_all(&mut self, ordered_enabled: &[T]) -> bool {
        if self.mode == SelectionMode::Single {
            return false;
        }
        let all_selected = !ordered_enabled.is_empty()
            && ordered_enabled.iter().all(|item| self.is_selected(item));
        if all_selected {
            if !self.allow_deselect && !ordered_enabled.is_empty() {
                let first = ordered_enabled[0].clone();
                let changed = self.selected.len() != 1 || self.selected[0] != first;
                self.selected.clear();
                self.selected.push(first.clone());
                self.anchor = Some(first);
                self.anchor_base = self.selected.clone();
                return changed;
            }
            if self.selected.is_empty() {
                return false;
            }
            self.selected.clear();
            self.anchor = None;
            self.anchor_base.clear();
            true
        } else {
            let mut next: Vec<T> = Vec::with_capacity(ordered_enabled.len());
            for item in ordered_enabled {
                if !next.iter().any(|existing| existing == item) {
                    next.push(item.clone());
                }
            }
            if self.selected == next {
                return false;
            }
            self.anchor = next.last().cloned();
            self.selected = next;
            self.anchor_base = self.selected.clone();
            true
        }
    }

    /// Prunes selections absent from `valid_items`, deduplicates, and enforces
    /// single-selection cardinality. Also prunes `anchor_base` and stale
    /// `anchor`. Returns `true` if [`Self::selected`] was modified.
    pub fn normalize(&mut self, valid_items: &[T]) -> bool {
        let mut next: Vec<T> = Vec::new();
        for item in &self.selected {
            if valid_items.iter().any(|valid| valid == item)
                && !next.iter().any(|seen| seen == item)
            {
                next.push(item.clone());
                if self.mode == SelectionMode::Single {
                    break;
                }
            }
        }
        let changed = self.selected != next;
        self.selected = next;
        match &self.anchor {
            Some(anchor) if valid_items.iter().any(|valid| valid == anchor) => {
                let mut next_base: Vec<T> = Vec::new();
                for item in &self.anchor_base {
                    if valid_items.iter().any(|valid| valid == item)
                        && !next_base.iter().any(|seen| seen == item)
                    {
                        next_base.push(item.clone());
                        if self.mode == SelectionMode::Single {
                            break;
                        }
                    }
                }
                self.anchor_base = next_base;
            }
            Some(_) => {
                self.anchor = self.selected.last().cloned();
                self.anchor_base = self.selected.clone();
            }
            None => {
                self.anchor_base.clear();
            }
        }
        changed
    }

    /// Clears all selections when `allow_deselect` is true.
    pub fn clear(&mut self) -> bool {
        if !self.allow_deselect || self.selected.is_empty() {
            return false;
        }
        self.selected.clear();
        self.anchor = None;
        self.anchor_base.clear();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_mode_respects_allow_deselect_and_normalization() {
        let mut model = SelectionModel::new(SelectionMode::Single, false);
        assert!(model.toggle("a"));
        assert!(!model.toggle("a")); // cannot deselect last item when allow_deselect == false
        assert!(model.toggle("b"));
        assert_eq!(model.selected(), &["b"]);

        assert!(model.normalize(&["a", "c"]));
        assert!(model.selected().is_empty());
    }

    #[test]
    fn multiple_mode_range_selection_and_toggle_all() {
        let items = ["a", "b", "c", "d"];
        let mut model = SelectionModel::new(SelectionMode::Multiple, true);
        assert!(model.select("b"));
        assert!(model.select_range(&items, &"d"));
        assert_eq!(model.selected(), &["b", "c", "d"]);
        // Anchor stays at "b", so shifting range up to "a" selects ["a", "b"].
        assert!(model.select_range(&items, &"a"));
        assert_eq!(model.selected(), &["a", "b"]);

        assert!(model.toggle_all(&items));
        assert_eq!(model.selected(), &items);
        assert!(model.toggle_all(&items));
        assert!(model.selected().is_empty());
    }

    #[test]
    fn additive_shift_click_expands_and_shrinks_preserving_anchor_base() {
        let items = ["a", "b", "c", "d", "e"];
        let mut model = SelectionModel::new(SelectionMode::Multiple, true);

        // Select "a", then Ctrl+Click "c" -> base is ["a", "c"], anchor is "c".
        assert!(model.select("a"));
        assert!(model.select("c"));
        assert_eq!(model.anchor(), Some(&"c"));
        assert_eq!(model.anchor_base(), &["a", "c"]);

        // Additive Shift+Click on "e" expands range [c..=e] while keeping "a".
        assert!(model.select_range_additive(&items, &"e"));
        assert_eq!(model.selected(), &["a", "c", "d", "e"]);
        assert_eq!(model.anchor(), Some(&"c"));
        assert_eq!(model.anchor_base(), &["a", "c"]);

        // Shrinking Shift+Click to "d" drops "e" without losing "a".
        assert!(model.select_range_additive(&items, &"d"));
        assert_eq!(model.selected(), &["a", "c", "d"]);

        // Reversing direction to "b" selects [b..=c] merged with base ["a", "c"].
        assert!(model.select_range_additive(&items, &"b"));
        assert_eq!(model.selected(), &["a", "c", "b"]);
        assert_eq!(model.anchor(), Some(&"c"));
        assert_eq!(model.anchor_base(), &["a", "c"]);
    }

    #[test]
    fn set_anchor_and_clear_anchor_do_not_mutate_selection() {
        let items = ["a", "b", "c", "d", "e"];
        let mut model = SelectionModel::new(SelectionMode::Multiple, true);
        assert!(model.select("a"));

        // Pin anchor to "c" without selecting "c".
        model.set_anchor("c");
        assert_eq!(model.selected(), &["a"]);
        assert_eq!(model.anchor(), Some(&"c"));
        assert_eq!(model.anchor_base(), &["a"]);

        // Additive range from pinned anchor "c" to "e" preserves "a".
        assert!(model.select_range_additive(&items, &"e"));
        assert_eq!(model.selected(), &["a", "c", "d", "e"]);

        // Clearing anchor leaves selection intact and clears anchor_base.
        model.clear_anchor();
        assert_eq!(model.selected(), &["a", "c", "d", "e"]);
        assert_eq!(model.anchor(), None);
        assert!(model.anchor_base().is_empty());
    }

    #[test]
    fn stale_anchor_reanchors_using_from_or_target() {
        let items = ["a", "b", "c", "d"];
        let mut model = SelectionModel::new(SelectionMode::Multiple, true);
        assert!(model.select("a"));
        model.set_anchor("removed");

        // Stale anchor ("removed" absent from `items`) re-anchors to `from` ("b").
        assert!(model.extend_range(&items, &"d", Some(&"b"), true));
        assert_eq!(model.anchor(), Some(&"b"));
        assert_eq!(model.anchor_base(), &["a"]);
        assert_eq!(model.selected(), &["a", "b", "c", "d"]);

        // When `from` is also absent (or None), replacing select_range re-anchors to target.
        model.set_anchor("removed");
        assert!(model.select_range(&items, &"c"));
        assert_eq!(model.anchor(), Some(&"c"));
        assert_eq!(model.selected(), &["c"]);

        // Unknown target returns false without mutating selection.
        assert!(!model.extend_range(&items, &"missing", Some(&"a"), false));
        assert_eq!(model.selected(), &["c"]);
    }

    #[test]
    fn select_all_handles_single_and_multiple_modes() {
        let items = ["a", "b", "c", "b"];

        let mut single = SelectionModel::new(SelectionMode::Single, true);
        assert!(!single.select_all(&items));
        assert!(single.selected().is_empty());

        let mut multi = SelectionModel::new(SelectionMode::Multiple, true);
        assert!(multi.select("x"));
        assert!(multi.select_all(&items));
        assert_eq!(multi.selected(), &["x", "a", "b", "c"]);
        assert_eq!(multi.anchor(), Some(&"c"));
        assert_eq!(multi.anchor_base(), &["x", "a", "b", "c"]);
        // Calling again when all enabled items are already selected is a no-op.
        assert!(!multi.select_all(&items));
    }

    #[test]
    fn normalize_prunes_anchor_base_and_stale_anchor() {
        let items = ["a", "b", "c", "d"];
        let mut model = SelectionModel::new(SelectionMode::Multiple, true);
        assert!(model.select("a"));
        assert!(model.select("b"));
        assert!(model.select_range_additive(&items, &"d"));
        assert_eq!(model.selected(), &["a", "b", "c", "d"]);
        assert_eq!(model.anchor(), Some(&"b"));
        assert_eq!(model.anchor_base(), &["a", "b"]);

        // Removing "a" keeps valid anchor "b" and prunes "a" from anchor_base.
        assert!(model.normalize(&["b", "c", "d"]));
        assert_eq!(model.selected(), &["b", "c", "d"]);
        assert_eq!(model.anchor(), Some(&"b"));
        assert_eq!(model.anchor_base(), &["b"]);

        // Removing the anchor "b" itself re-anchors to the last surviving item
        // and syncs anchor_base to surviving selections.
        assert!(model.normalize(&["c", "d"]));
        assert_eq!(model.selected(), &["c", "d"]);
        assert_eq!(model.anchor(), Some(&"d"));
        assert_eq!(model.anchor_base(), &["c", "d"]);

        // Removing all items empties selected, anchor, and anchor_base.
        assert!(model.normalize(&["z"]));
        assert_eq!(model, SelectionModel::new(SelectionMode::Multiple, true));
    }

    #[test]
    fn clear_resets_anchor_base_and_matches_fresh_model() {
        let items = ["a", "b", "c"];
        let mut model = SelectionModel::new(SelectionMode::Multiple, true);
        assert!(model.select("a"));
        assert!(model.select_range_additive(&items, &"c"));
        assert!(!model.anchor_base().is_empty());

        assert!(model.clear());
        assert!(model.selected().is_empty());
        assert_eq!(model.anchor(), None);
        assert!(model.anchor_base().is_empty());
        assert_eq!(model, SelectionModel::new(SelectionMode::Multiple, true));
    }
}
