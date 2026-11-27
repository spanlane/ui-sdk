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
}

impl<T: Clone + PartialEq> SelectionModel<T> {
    #[inline]
    pub const fn new(mode: SelectionMode, allow_deselect: bool) -> Self {
        Self {
            mode,
            allow_deselect,
            selected: Vec::new(),
            anchor: None,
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
                true
            }
            SelectionMode::Multiple => {
                if self.is_selected(&item) {
                    return false;
                }
                self.selected.push(item.clone());
                self.anchor = Some(item);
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
    /// `target` in `ordered_enabled` (multi-select Shift+click / Shift+Arrow).
    pub fn select_range(&mut self, ordered_enabled: &[T], target: &T) -> bool {
        if self.mode == SelectionMode::Single {
            return self.select(target.clone());
        }
        let Some(target_idx) = ordered_enabled.iter().position(|item| item == target) else {
            return false;
        };
        let anchor_idx = self
            .anchor
            .as_ref()
            .and_then(|a| ordered_enabled.iter().position(|item| item == a))
            .unwrap_or(target_idx);
        let (start, end) = if anchor_idx <= target_idx {
            (anchor_idx, target_idx)
        } else {
            (target_idx, anchor_idx)
        };
        let next: Vec<T> = ordered_enabled[start..=end].to_vec();
        if self.selected == next {
            return false;
        }
        if self.anchor.is_none() {
            self.anchor = Some(ordered_enabled[anchor_idx].clone());
        }
        self.selected = next;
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
                return changed;
            }
            if self.selected.is_empty() {
                return false;
            }
            self.selected.clear();
            self.anchor = None;
            true
        } else {
            let next: Vec<T> = ordered_enabled.to_vec();
            if self.selected == next {
                return false;
            }
            self.anchor = next.last().cloned();
            self.selected = next;
            true
        }
    }

    /// Prunes selections absent from `valid_items`, deduplicates, and enforces
    /// single-selection cardinality. Returns `true` if modified.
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
        if let Some(anchor) = &self.anchor {
            if !valid_items.iter().any(|valid| valid == anchor) {
                self.anchor = self.selected.last().cloned();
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
}
