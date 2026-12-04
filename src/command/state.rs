use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::{String, ToString},
    vec::Vec,
};
use core::cmp::Ordering;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::score::{PreparedCommandQuery, ScoreScratch};
use super::types::{
    CommandFilteredState, CommandGroupEntry, CommandItemEntry, CommandNavKey, CommandNavModifiers,
    CommandStateSnapshot,
};

#[inline]
pub fn should_render_item(
    item_force_mount: bool,
    group_force_mount: bool,
    should_filter: bool,
    search: &str,
    score: Option<f64>,
) -> bool {
    if item_force_mount || group_force_mount || !should_filter || search.is_empty() {
        return true;
    }
    score.is_some_and(|s| s > 0.0)
}

#[inline]
pub fn should_render_group(
    group_force_mount: bool,
    should_filter: bool,
    search: &str,
    is_visible_group: bool,
) -> bool {
    if group_force_mount || !should_filter || search.is_empty() {
        return true;
    }
    is_visible_group
}

#[inline]
pub fn should_render_empty(filtered_count: usize, settled: bool, force_mount: bool) -> bool {
    force_mount || (filtered_count == 0 && settled)
}

#[inline]
pub fn should_render_separator(search: &str, force_mount: bool) -> bool {
    force_mount || search.is_empty()
}

#[derive(Clone, Debug)]
struct CommandRankCache {
    search: String,
    should_filter: bool,
    ranked_indices: Vec<usize>,
    item_visual_order: BTreeMap<String, usize>,
    group_visual_order: BTreeMap<String, usize>,
    first_in_group_items: BTreeSet<String>,
}

#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CommandRegistry {
    items: Vec<CommandItemEntry>,
    groups: Vec<CommandGroupEntry>,
    filtered: CommandFilteredState,
    next_order: usize,
    #[cfg_attr(feature = "serde", serde(skip))]
    item_index: BTreeMap<String, usize>,
    #[cfg_attr(feature = "serde", serde(skip))]
    group_index: BTreeMap<String, usize>,
    #[cfg_attr(feature = "serde", serde(skip))]
    rank_cache: Option<CommandRankCache>,
}

impl PartialEq for CommandRegistry {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
            && self.groups == other.groups
            && self.filtered == other.filtered
            && self.next_order == other.next_order
    }
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> &[CommandItemEntry] {
        &self.items
    }

    pub fn groups(&self) -> &[CommandGroupEntry] {
        &self.groups
    }

    pub fn filtered(&self) -> &CommandFilteredState {
        &self.filtered
    }

    fn ensure_item_index(&mut self) {
        if self.item_index.len() != self.items.len() {
            self.item_index.clear();
            for (idx, item) in self.items.iter().enumerate() {
                self.item_index.insert(item.value.clone(), idx);
            }
        }
    }

    fn ensure_group_index(&mut self) {
        if self.group_index.len() != self.groups.len() {
            self.group_index.clear();
            for (idx, group) in self.groups.iter().enumerate() {
                self.group_index.insert(group.value.clone(), idx);
            }
        }
    }

    fn cache_for(&self, search: &str, should_filter: bool) -> Option<&CommandRankCache> {
        self.rank_cache
            .as_ref()
            .filter(|c| c.should_filter == should_filter && c.search == search)
    }

    pub fn item_by_value(&self, value: &str) -> Option<&CommandItemEntry> {
        let normalized = value.trim();
        if self.item_index.len() == self.items.len() {
            self.item_index
                .get(normalized)
                .and_then(|&idx| self.items.get(idx))
        } else {
            self.items.iter().find(|item| item.value == normalized)
        }
    }

    pub fn group_by_value(&self, value: &str) -> Option<&CommandGroupEntry> {
        let normalized = value.trim();
        if self.group_index.len() == self.groups.len() {
            self.group_index
                .get(normalized)
                .and_then(|&idx| self.groups.get(idx))
        } else {
            self.groups.iter().find(|g| g.value == normalized)
        }
    }

    /// Registers or updates an item by its normalized trimmed `value` key.
    /// Returns `true` if a new entry was inserted, `false` if an existing entry was updated.
    pub fn register_item(
        &mut self,
        value: String,
        dom_id: String,
        group_value: Option<String>,
        disabled: bool,
        force_mount: bool,
        keywords: Vec<String>,
    ) -> bool {
        let normalized = value.trim().to_string();
        if normalized.is_empty() {
            return false;
        }
        self.ensure_item_index();
        let cleaned_keywords: Vec<String> = keywords
            .into_iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect();

        self.rank_cache = None;
        if let Some(&idx) = self.item_index.get(&normalized) {
            if let Some(existing) = self.items.get_mut(idx) {
                existing.dom_id = dom_id;
                existing.group_value = group_value;
                existing.disabled = disabled;
                existing.force_mount = force_mount;
                existing.keywords = cleaned_keywords;
                return false;
            }
        }

        let order = self.next_order;
        self.next_order += 1;
        let idx = self.items.len();
        self.item_index.insert(normalized.clone(), idx);
        self.items.push(CommandItemEntry {
            value: normalized,
            dom_id,
            group_value,
            disabled,
            force_mount,
            keywords: cleaned_keywords,
            order,
        });
        true
    }

    pub fn unregister_item(&mut self, value: &str) -> bool {
        let normalized = value.trim();
        self.ensure_item_index();
        let Some(idx) = self.item_index.remove(normalized) else {
            return false;
        };
        self.items.swap_remove(idx);
        if let Some(moved) = self.items.get(idx) {
            self.item_index.insert(moved.value.clone(), idx);
        }
        self.filtered.item_scores.remove(normalized);
        self.rank_cache = None;
        true
    }

    /// Registers or updates a group by its `value` key.
    pub fn register_group(
        &mut self,
        value: String,
        dom_id: String,
        heading_id: Option<String>,
        force_mount: bool,
    ) -> bool {
        let normalized = value.trim().to_string();
        if normalized.is_empty() {
            return false;
        }
        self.ensure_group_index();
        self.rank_cache = None;
        if let Some(&idx) = self.group_index.get(&normalized) {
            if let Some(existing) = self.groups.get_mut(idx) {
                existing.dom_id = dom_id;
                if heading_id.is_some() {
                    existing.heading_id = heading_id;
                }
                existing.force_mount = force_mount;
                return false;
            }
        }

        let order = self.next_order;
        self.next_order += 1;
        let idx = self.groups.len();
        self.group_index.insert(normalized.clone(), idx);
        self.groups.push(CommandGroupEntry {
            value: normalized,
            dom_id,
            heading_id,
            force_mount,
            order,
        });
        true
    }

    pub fn set_group_heading(&mut self, group_value: &str, heading_id: Option<String>) {
        let normalized = group_value.trim();
        self.ensure_group_index();
        if let Some(&idx) = self.group_index.get(normalized) {
            if let Some(group) = self.groups.get_mut(idx) {
                group.heading_id = heading_id;
            }
        }
    }

    pub fn unregister_group(&mut self, value: &str) -> bool {
        let normalized = value.trim();
        self.ensure_group_index();
        let Some(idx) = self.group_index.remove(normalized) else {
            return false;
        };
        self.groups.swap_remove(idx);
        if let Some(moved) = self.groups.get(idx) {
            self.group_index.insert(moved.value.clone(), idx);
        }
        self.filtered.visible_groups.remove(normalized);
        self.rank_cache = None;
        true
    }

    pub fn group_force_mount(&self, group_value: Option<&str>) -> bool {
        let Some(gv) = group_value else {
            return false;
        };
        self.group_by_value(gv).is_some_and(|g| g.force_mount)
    }

    pub fn item_score(&self, value: &str) -> Option<f64> {
        self.filtered.item_scores.get(value.trim()).copied()
    }

    pub fn is_group_visible(&self, group_value: &str) -> bool {
        self.filtered.visible_groups.contains(group_value.trim())
    }

    pub fn item_dom_id(&self, value: &str) -> Option<&str> {
        self.item_by_value(value).map(|item| item.dom_id.as_str())
    }

    fn build_rank_cache(&self, search: &str, should_filter: bool) -> CommandRankCache {
        if !should_filter || search.is_empty() {
            let mut ranked_indices: Vec<usize> = self
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    let group_fm = self.group_force_mount(item.group_value.as_deref());
                    let score = self.filtered.item_scores.get(&item.value).copied();
                    should_render_item(item.force_mount, group_fm, should_filter, search, score)
                })
                .map(|(idx, _)| idx)
                .collect();
            ranked_indices.sort_by_key(|&idx| self.items[idx].order);

            let mut item_visual_order = BTreeMap::new();
            let mut first_in_group_items = BTreeSet::new();
            let mut ungrouped_count = 0usize;
            let mut group_item_counts: BTreeMap<&str, usize> = BTreeMap::new();

            for &idx in &ranked_indices {
                let item = &self.items[idx];
                match item.group_value.as_deref() {
                    None => {
                        item_visual_order.insert(item.value.clone(), ungrouped_count);
                        ungrouped_count += 1;
                    }
                    Some(gv) => {
                        let count = group_item_counts.entry(gv).or_insert(0);
                        if *count == 0 {
                            first_in_group_items.insert(item.value.clone());
                        }
                        item_visual_order.insert(item.value.clone(), *count);
                        *count += 1;
                    }
                }
            }

            let mut visible_groups: Vec<(usize, &str)> = self
                .groups
                .iter()
                .filter(|g| {
                    should_render_group(
                        g.force_mount,
                        should_filter,
                        search,
                        self.is_group_visible(&g.value),
                    )
                })
                .map(|g| (g.order, g.value.as_str()))
                .collect();
            visible_groups.sort_by_key(|&(order, _)| order);

            let mut group_visual_order = BTreeMap::new();
            for (idx, (_, gv)) in visible_groups.into_iter().enumerate() {
                group_visual_order.insert(gv.to_string(), ungrouped_count + idx);
            }

            return CommandRankCache {
                search: search.to_string(),
                should_filter,
                ranked_indices,
                item_visual_order,
                group_visual_order,
                first_in_group_items,
            };
        }

        let score_of = |idx: usize| -> f64 {
            self.filtered
                .item_scores
                .get(&self.items[idx].value)
                .copied()
                .unwrap_or(0.0)
        };

        let mut ungrouped: Vec<usize> = Vec::new();
        let mut by_group: BTreeMap<&str, Vec<usize>> = BTreeMap::new();

        for (idx, item) in self.items.iter().enumerate() {
            let group_fm = self.group_force_mount(item.group_value.as_deref());
            let score = self.filtered.item_scores.get(&item.value).copied();
            if should_render_item(item.force_mount, group_fm, should_filter, search, score) {
                match item.group_value.as_deref() {
                    None => ungrouped.push(idx),
                    Some(gv) => by_group.entry(gv).or_default().push(idx),
                }
            }
        }

        ungrouped.sort_by(|&a, &b| {
            score_of(b)
                .partial_cmp(&score_of(a))
                .unwrap_or(Ordering::Equal)
                .then_with(|| self.items[a].order.cmp(&self.items[b].order))
        });

        let mut group_max_scores: BTreeMap<&str, f64> = BTreeMap::new();
        let mut group_buckets: Vec<(f64, usize, Vec<usize>)> = by_group
            .into_iter()
            .map(|(gv, mut indices)| {
                indices.sort_by(|&a, &b| {
                    score_of(b)
                        .partial_cmp(&score_of(a))
                        .unwrap_or(Ordering::Equal)
                        .then_with(|| self.items[a].order.cmp(&self.items[b].order))
                });
                let max_score = indices.first().map(|&idx| score_of(idx)).unwrap_or(0.0);
                group_max_scores.insert(gv, max_score);
                let group_order = self
                    .group_by_value(gv)
                    .map(|g| g.order)
                    .unwrap_or(usize::MAX);
                (max_score, group_order, indices)
            })
            .collect();

        group_buckets.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
        });

        let ungrouped_count = ungrouped.len();
        let mut item_visual_order = BTreeMap::new();
        let mut first_in_group_items = BTreeSet::new();

        for (pos, &idx) in ungrouped.iter().enumerate() {
            item_visual_order.insert(self.items[idx].value.clone(), pos);
        }

        let mut ranked_indices = ungrouped;
        for (_, _, mut indices) in group_buckets {
            if let Some(&first_idx) = indices.first() {
                first_in_group_items.insert(self.items[first_idx].value.clone());
            }
            for (pos, &idx) in indices.iter().enumerate() {
                item_visual_order.insert(self.items[idx].value.clone(), pos);
            }
            ranked_indices.append(&mut indices);
        }

        let mut visible_groups: Vec<(f64, usize, &str)> = self
            .groups
            .iter()
            .filter(|g| {
                should_render_group(
                    g.force_mount,
                    should_filter,
                    search,
                    self.is_group_visible(&g.value),
                )
            })
            .map(|g| {
                let max_score = group_max_scores
                    .get(g.value.as_str())
                    .copied()
                    .unwrap_or(0.0);
                (max_score, g.order, g.value.as_str())
            })
            .collect();

        visible_groups.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
        });

        let mut group_visual_order = BTreeMap::new();
        for (idx, (_, _, gv)) in visible_groups.into_iter().enumerate() {
            group_visual_order.insert(gv.to_string(), ungrouped_count + idx);
        }

        CommandRankCache {
            search: search.to_string(),
            should_filter,
            ranked_indices,
            item_visual_order,
            group_visual_order,
            first_in_group_items,
        }
    }

    /// Recomputes `filtered` counts, item scores, and visible groups, and refreshes
    /// the single-pass ranking cache for `(search, should_filter)`.
    pub fn recompute_filtered<F>(&mut self, search: &str, should_filter: bool, mut scorer: F)
    where
        F: FnMut(&str, &str, &[String]) -> f64,
    {
        self.ensure_item_index();
        self.ensure_group_index();

        let mut item_scores = BTreeMap::new();
        let mut visible_groups = BTreeSet::new();
        let mut count = 0usize;

        if !should_filter || search.is_empty() {
            for item in &self.items {
                item_scores.insert(item.value.clone(), 1.0);
                if !item.force_mount {
                    count += 1;
                }
            }
            for group in &self.groups {
                visible_groups.insert(group.value.clone());
            }
        } else {
            for group in &self.groups {
                if group.force_mount {
                    visible_groups.insert(group.value.clone());
                }
            }
            for item in &self.items {
                let score = scorer(&item.value, search, &item.keywords);
                let score = if score.is_nan() { 0.0 } else { score };
                item_scores.insert(item.value.clone(), score);
                let group_fm = self.group_force_mount(item.group_value.as_deref());
                if score > 0.0 {
                    if !item.force_mount {
                        count += 1;
                    }
                    if let Some(ref gv) = item.group_value {
                        visible_groups.insert(gv.clone());
                    }
                } else if item.force_mount || group_fm {
                    if let Some(ref gv) = item.group_value {
                        visible_groups.insert(gv.clone());
                    }
                }
            }
        }

        self.filtered = CommandFilteredState {
            count,
            item_scores,
            visible_groups,
        };
        self.rank_cache = Some(self.build_rank_cache(search, should_filter));
    }

    pub fn recompute_filtered_default(&mut self, search: &str, should_filter: bool) {
        if !should_filter || search.is_empty() {
            self.recompute_filtered(search, should_filter, |_, _, _| 1.0);
        } else {
            let query = PreparedCommandQuery::new(search);
            let mut scratch = ScoreScratch::default();
            self.recompute_filtered(search, should_filter, |value, _, keywords| {
                scratch.score(value, keywords, &query)
            });
        }
    }

    /// Returns visible items in deterministic ranked order without DOM reparenting.
    ///
    /// - When `!should_filter || search.is_empty()`: preserves original registration order.
    /// - When filtering: ungrouped items first (sorted by descending score, then registration order),
    ///   followed by groups sorted by descending max item score (then group registration order),
    ///   with items within each group sorted by descending score (then item registration order).
    pub fn ranked_visible_items(&self, search: &str, should_filter: bool) -> Vec<&CommandItemEntry> {
        if let Some(cache) = self.cache_for(search, should_filter) {
            return cache
                .ranked_indices
                .iter()
                .filter_map(|&idx| self.items.get(idx))
                .collect();
        }

        let mut visible: Vec<&CommandItemEntry> = self
            .items
            .iter()
            .filter(|item| {
                let group_fm = self.group_force_mount(item.group_value.as_deref());
                let score = self.filtered.item_scores.get(&item.value).copied();
                should_render_item(item.force_mount, group_fm, should_filter, search, score)
            })
            .collect();

        if !should_filter || search.is_empty() {
            visible.sort_by_key(|item| item.order);
            return visible;
        }

        let score_of = |item: &CommandItemEntry| -> f64 {
            self.filtered
                .item_scores
                .get(&item.value)
                .copied()
                .unwrap_or(0.0)
        };

        let mut ungrouped: Vec<&CommandItemEntry> = Vec::new();
        let mut by_group: BTreeMap<&str, Vec<&CommandItemEntry>> = BTreeMap::new();

        for item in visible {
            match item.group_value.as_deref() {
                None => ungrouped.push(item),
                Some(gv) => by_group.entry(gv).or_default().push(item),
            }
        }

        ungrouped.sort_by(|a, b| {
            score_of(b)
                .partial_cmp(&score_of(a))
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.order.cmp(&b.order))
        });

        let mut group_buckets: Vec<(f64, usize, Vec<&CommandItemEntry>)> = by_group
            .into_iter()
            .map(|(gv, mut items)| {
                items.sort_by(|a, b| {
                    score_of(b)
                        .partial_cmp(&score_of(a))
                        .unwrap_or(Ordering::Equal)
                        .then_with(|| a.order.cmp(&b.order))
                });
                let max_score = items.first().map(|it| score_of(it)).unwrap_or(0.0);
                let group_order = self
                    .group_by_value(gv)
                    .map(|g| g.order)
                    .unwrap_or(usize::MAX);
                (max_score, group_order, items)
            })
            .collect();

        group_buckets.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
        });

        let mut ranked = ungrouped;
        for (_, _, mut items) in group_buckets {
            ranked.append(&mut items);
        }
        ranked
    }

    /// Returns all visible, non-disabled items in ranked navigation order.
    pub fn valid_items(&self, search: &str, should_filter: bool) -> Vec<&CommandItemEntry> {
        self.ranked_visible_items(search, should_filter)
            .into_iter()
            .filter(|item| !item.disabled)
            .collect()
    }

    /// Returns the first visible, non-disabled item in ranked navigation order.
    pub fn first_valid_item(
        &self,
        search: &str,
        should_filter: bool,
    ) -> Option<&CommandItemEntry> {
        if let Some(cache) = self.cache_for(search, should_filter) {
            return cache
                .ranked_indices
                .iter()
                .filter_map(|&idx| self.items.get(idx))
                .find(|item| !item.disabled);
        }
        self.ranked_visible_items(search, should_filter)
            .into_iter()
            .find(|item| !item.disabled)
    }

    /// Returns the DOM ID for `value` if it is registered and currently visible.
    pub fn visible_item_dom_id(
        &self,
        value: &str,
        search: &str,
        should_filter: bool,
    ) -> Option<&str> {
        let normalized = value.trim();
        if normalized.is_empty() {
            return None;
        }
        if let Some(cache) = self.cache_for(search, should_filter) {
            if !cache.item_visual_order.contains_key(normalized) {
                return None;
            }
            return self
                .item_by_value(normalized)
                .map(|item| item.dom_id.as_str());
        }
        let item = self.item_by_value(normalized)?;
        let group_fm = self.group_force_mount(item.group_value.as_deref());
        let score = self.filtered.item_scores.get(&item.value).copied();
        if should_render_item(item.force_mount, group_fm, should_filter, search, score) {
            Some(item.dom_id.as_str())
        } else {
            None
        }
    }

    /// Returns the DOM ID for `value` if it is registered, currently visible, and not disabled.
    pub fn valid_item_dom_id(
        &self,
        value: &str,
        search: &str,
        should_filter: bool,
    ) -> Option<&str> {
        let normalized = value.trim();
        if normalized.is_empty() {
            return None;
        }
        if let Some(cache) = self.cache_for(search, should_filter) {
            if !cache.item_visual_order.contains_key(normalized) {
                return None;
            }
            return self
                .item_by_value(normalized)
                .filter(|item| !item.disabled)
                .map(|item| item.dom_id.as_str());
        }
        let item = self.item_by_value(normalized)?;
        if item.disabled {
            return None;
        }
        let group_fm = self.group_force_mount(item.group_value.as_deref());
        let score = self.filtered.item_scores.get(&item.value).copied();
        if should_render_item(item.force_mount, group_fm, should_filter, search, score) {
            Some(item.dom_id.as_str())
        } else {
            None
        }
    }

    /// Returns the deterministic 0-based visual CSS `order` index for a visible item
    /// within its container (`CommandGroupItems` for grouped items, or `CommandViewport`
    /// for ungrouped items ahead of groups), matching `ranked_visible_items`.
    ///
    /// Returns `None` if the item is not currently visible or not registered.
    pub fn item_visual_order(
        &self,
        value: &str,
        search: &str,
        should_filter: bool,
    ) -> Option<usize> {
        let normalized = value.trim();
        if let Some(cache) = self.cache_for(search, should_filter) {
            return cache.item_visual_order.get(normalized).copied();
        }
        let ranked = self.ranked_visible_items(search, should_filter);
        let target = ranked.iter().find(|it| it.value == normalized)?;
        let target_group = target.group_value.as_deref();
        ranked
            .iter()
            .filter(|it| it.group_value.as_deref() == target_group)
            .position(|it| it.value == normalized)
    }

    /// Returns the deterministic visual CSS `order` index for a visible `CommandGroup`
    /// inside `CommandViewport` (offset after any visible ungrouped items so ungrouped
    /// items render first, matching `ranked_visible_items`).
    ///
    /// Returns `None` if the group is not currently visible or not registered.
    pub fn group_visual_order(
        &self,
        group_value: &str,
        search: &str,
        should_filter: bool,
    ) -> Option<usize> {
        let normalized = group_value.trim();
        if let Some(cache) = self.cache_for(search, should_filter) {
            return cache.group_visual_order.get(normalized).copied();
        }
        let group = self.group_by_value(normalized)?;
        let is_visible = should_render_group(
            group.force_mount,
            should_filter,
            search,
            self.is_group_visible(normalized),
        );
        if !is_visible {
            return None;
        }

        let ranked = self.ranked_visible_items(search, should_filter);
        let ungrouped_count = ranked.iter().filter(|it| it.group_value.is_none()).count();

        if !should_filter || search.is_empty() {
            let mut visible_groups: Vec<&CommandGroupEntry> = self
                .groups
                .iter()
                .filter(|g| {
                    should_render_group(
                        g.force_mount,
                        should_filter,
                        search,
                        self.is_group_visible(&g.value),
                    )
                })
                .collect();
            visible_groups.sort_by_key(|g| g.order);
            return visible_groups
                .iter()
                .position(|g| g.value == normalized)
                .map(|idx| ungrouped_count + idx);
        }

        let score_of = |item: &CommandItemEntry| -> f64 {
            self.filtered
                .item_scores
                .get(&item.value)
                .copied()
                .unwrap_or(0.0)
        };

        let mut group_max_scores: BTreeMap<&str, f64> = BTreeMap::new();
        for item in &ranked {
            if let Some(gv) = item.group_value.as_deref() {
                let s = score_of(item);
                let entry = group_max_scores.entry(gv).or_insert(f64::NEG_INFINITY);
                if s > *entry {
                    *entry = s;
                }
            }
        }

        let mut visible_groups: Vec<(f64, usize, &str)> = self
            .groups
            .iter()
            .filter(|g| {
                should_render_group(
                    g.force_mount,
                    should_filter,
                    search,
                    self.is_group_visible(&g.value),
                )
            })
            .map(|g| {
                let max_score = group_max_scores
                    .get(g.value.as_str())
                    .copied()
                    .unwrap_or(0.0);
                (max_score, g.order, g.value.as_str())
            })
            .collect();

        visible_groups.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
        });

        visible_groups
            .iter()
            .position(|(_, _, gv)| *gv == normalized)
            .map(|idx| ungrouped_count + idx)
    }

    /// If `value` is the first visible item in its group, returns that group's heading DOM ID.
    pub fn first_in_group_heading_id(
        &self,
        value: &str,
        search: &str,
        should_filter: bool,
    ) -> Option<&str> {
        let normalized = value.trim();
        if let Some(cache) = self.cache_for(search, should_filter) {
            if !cache.first_in_group_items.contains(normalized) {
                return None;
            }
            let gv = self.item_by_value(normalized)?.group_value.as_deref()?;
            return self.group_by_value(gv)?.heading_id.as_deref();
        }
        let ranked = self.ranked_visible_items(search, should_filter);
        let item = ranked.iter().find(|it| it.value == normalized)?;
        let gv = item.group_value.as_deref()?;
        let first_in_group = ranked
            .iter()
            .find(|it| it.group_value.as_deref() == Some(gv))?;
        if first_in_group.value != normalized {
            return None;
        }
        self.group_by_value(gv)
            .and_then(|g| g.heading_id.as_deref())
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CommandState {
    pub search: String,
    pub value: String,
    pub should_filter: bool,
    pub loop_focus: bool,
    pub vim_bindings: bool,
    pub columns: Option<usize>,
    pub registry: CommandRegistry,
}

impl Default for CommandState {
    fn default() -> Self {
        Self {
            search: String::new(),
            value: String::new(),
            should_filter: true,
            loop_focus: false,
            vim_bindings: true,
            columns: None,
            registry: CommandRegistry::new(),
        }
    }
}

impl CommandState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_should_filter(mut self, should_filter: bool) -> Self {
        self.should_filter = should_filter;
        self
    }

    pub fn with_loop_focus(mut self, loop_focus: bool) -> Self {
        self.loop_focus = loop_focus;
        self
    }

    pub fn with_vim_bindings(mut self, vim_bindings: bool) -> Self {
        self.vim_bindings = vim_bindings;
        self
    }

    pub fn with_columns(mut self, columns: Option<usize>) -> Self {
        self.columns = columns.filter(|&c| c > 0);
        self
    }

    pub fn snapshot(&self) -> CommandStateSnapshot {
        CommandStateSnapshot {
            search: self.search.clone(),
            value: self.value.clone(),
            filtered: self.registry.filtered().clone(),
        }
    }

    pub fn recompute(&mut self) {
        self.registry
            .recompute_filtered_default(&self.search, self.should_filter);
    }

    /// Reconciles `self.value` against the current filtered valid items.
    ///
    /// Preserves `self.value` if it is non-empty and still present among visible,
    /// non-disabled items; otherwise falls back to the first valid ranked item
    /// (or `""` if none remain). Returns `true` when `self.value` changed.
    pub fn reconcile_value_after_filter(&mut self) -> bool {
        if !self.value.is_empty()
            && self.value.trim() == self.value
            && self
                .registry
                .valid_item_dom_id(&self.value, &self.search, self.should_filter)
                .is_some()
        {
            return false;
        }
        let next = self
            .registry
            .first_valid_item(&self.search, self.should_filter)
            .map(|item| item.value.clone())
            .unwrap_or_default();
        if self.value == next {
            return false;
        }
        self.value = next;
        true
    }

    pub fn navigate(&mut self, key: CommandNavKey, mods: CommandNavModifiers) -> Option<String> {
        let next = resolve_command_navigation(
            &self.registry,
            &self.search,
            self.should_filter,
            &self.value,
            key,
            mods,
            self.columns,
            self.loop_focus,
            self.vim_bindings,
        )?;
        self.value = next.clone();
        Some(next)
    }
}

pub fn select_first_valid_item(
    registry: &CommandRegistry,
    search: &str,
    should_filter: bool,
) -> Option<String> {
    registry
        .first_valid_item(search, should_filter)
        .map(|item| item.value.clone())
}

pub fn select_last_valid_item(
    registry: &CommandRegistry,
    search: &str,
    should_filter: bool,
) -> Option<String> {
    registry
        .valid_items(search, should_filter)
        .last()
        .map(|item| item.value.clone())
}

pub fn select_by_index(
    registry: &CommandRegistry,
    search: &str,
    should_filter: bool,
    index: usize,
) -> Option<String> {
    registry
        .valid_items(search, should_filter)
        .get(index)
        .map(|item| item.value.clone())
}

pub fn select_by_item(
    registry: &CommandRegistry,
    search: &str,
    should_filter: bool,
    current_value: &str,
    delta: isize,
    loop_focus: bool,
) -> Option<String> {
    let items = registry.valid_items(search, should_filter);
    if items.is_empty() {
        return None;
    }

    let current_idx = items.iter().position(|it| it.value == current_value);
    let len = items.len() as isize;

    let target_idx = match current_idx {
        Some(idx) => {
            let raw = idx as isize + delta;
            if raw < 0 {
                if loop_focus {
                    len - 1
                } else {
                    return None;
                }
            } else if raw >= len {
                if loop_focus {
                    0
                } else {
                    return None;
                }
            } else {
                raw
            }
        }
        None => {
            if delta >= 0 {
                0
            } else {
                len - 1
            }
        }
    };

    items
        .get(target_idx as usize)
        .map(|item| item.value.clone())
}

pub fn select_by_group(
    registry: &CommandRegistry,
    search: &str,
    should_filter: bool,
    current_value: &str,
    delta: isize,
    loop_focus: bool,
) -> Option<String> {
    let valid = registry.valid_items(search, should_filter);
    if valid.is_empty() {
        return None;
    }

    // Collect ordered distinct group keys that have at least one valid item.
    let mut ordered_groups: Vec<&str> = Vec::new();
    for item in &valid {
        if let Some(gv) = item.group_value.as_deref() {
            if !ordered_groups.contains(&gv) {
                ordered_groups.push(gv);
            }
        }
    }

    let current_group = valid
        .iter()
        .find(|it| it.value == current_value)
        .and_then(|it| it.group_value.as_deref());

    if let Some(cur_gv) = current_group {
        if let Some(g_idx) = ordered_groups.iter().position(|&g| g == cur_gv) {
            let raw = g_idx as isize + delta;
            let target_group = if raw < 0 || raw >= ordered_groups.len() as isize {
                if loop_focus && !ordered_groups.is_empty() {
                    let wrapped = raw.rem_euclid(ordered_groups.len() as isize) as usize;
                    Some(ordered_groups[wrapped])
                } else {
                    None
                }
            } else {
                Some(ordered_groups[raw as usize])
            };

            if let Some(tg) = target_group {
                if let Some(first) = valid
                    .iter()
                    .find(|it| it.group_value.as_deref() == Some(tg))
                {
                    return Some(first.value.clone());
                }
            }
        }
    }

    select_by_item(
        registry,
        search,
        should_filter,
        current_value,
        delta,
        loop_focus,
    )
}

fn build_items_grid<'a>(
    ranked_visible: &[&'a CommandItemEntry],
    columns: usize,
) -> Vec<Vec<&'a CommandItemEntry>> {
    let cols = columns.max(1);
    let mut grid: Vec<Vec<&'a CommandItemEntry>> = Vec::new();
    let mut current_group: Option<Option<&str>> = None;

    for &item in ranked_visible {
        let item_group = item.group_value.as_deref();
        let group_changed = current_group.is_some_and(|g| g != item_group);
        let needs_new_row =
            grid.is_empty() || group_changed || grid.last().is_some_and(|row| row.len() >= cols);
        if needs_new_row {
            grid.push(Vec::with_capacity(cols));
        }
        grid.last_mut().unwrap().push(item);
        current_group = Some(item_group);
    }

    grid
}

fn find_grid_position(
    grid: &[Vec<&CommandItemEntry>],
    current_value: &str,
) -> Option<(usize, usize)> {
    for (r, row) in grid.iter().enumerate() {
        for (c, item) in row.iter().enumerate() {
            if item.value == current_value {
                return Some((r, c));
            }
        }
    }
    None
}

fn find_non_disabled_in_row<'a>(
    row: &[&'a CommandItemEntry],
    expected_col: usize,
) -> Option<&'a CommandItemEntry> {
    if let Some(&item) = row.get(expected_col) {
        if !item.disabled {
            return Some(item);
        }
        return None;
    }
    // Row is shorter than expected_col: fall back to highest non-disabled item in row.
    row.iter().rev().find(|item| !item.disabled).copied()
}

#[allow(clippy::too_many_arguments)]
fn select_grid_vertical(
    registry: &CommandRegistry,
    search: &str,
    should_filter: bool,
    current_value: &str,
    columns: usize,
    down: bool,
    skip_row: bool,
    loop_focus: bool,
) -> Option<String> {
    let ranked = registry.ranked_visible_items(search, should_filter);
    let grid = build_items_grid(&ranked, columns);
    if grid.is_empty() {
        return None;
    }

    let Some((row_idx, col_idx)) = find_grid_position(&grid, current_value) else {
        return if down {
            select_first_valid_item(registry, search, should_filter)
        } else {
            select_last_valid_item(registry, search, should_filter)
        };
    };

    let skip = if skip_row { 1usize } else { 0usize };
    let num_rows = grid.len();

    let found = if down {
        if skip_row && num_rows >= 2 && row_idx == num_rows - 2 && !loop_focus {
            find_non_disabled_in_row(&grid[num_rows - 1], col_idx)
        } else if row_idx == num_rows - 1 {
            if !loop_focus {
                return None;
            }
            (skip..row_idx).find_map(|r| find_non_disabled_in_row(&grid[r], col_idx))
        } else {
            let primary = ((row_idx + 1 + skip)..num_rows)
                .find_map(|r| find_non_disabled_in_row(&grid[r], col_idx));
            if primary.is_some() {
                primary
            } else if loop_focus {
                (0..row_idx).find_map(|r| find_non_disabled_in_row(&grid[r], col_idx))
            } else {
                None
            }
        }
    } else if skip_row && row_idx == 1 && !loop_focus {
        find_non_disabled_in_row(&grid[0], col_idx)
    } else if row_idx == 0 {
        if !loop_focus {
            return None;
        }
        let start = num_rows.saturating_sub(1 + skip);
        ((row_idx + 1)..=start)
            .rev()
            .find_map(|r| find_non_disabled_in_row(&grid[r], col_idx))
    } else {
        let primary = if row_idx > skip {
            (0..=(row_idx - 1 - skip))
                .rev()
                .find_map(|r| find_non_disabled_in_row(&grid[r], col_idx))
        } else {
            None
        };
        if primary.is_some() {
            primary
        } else if loop_focus {
            ((row_idx + 1)..num_rows)
                .rev()
                .find_map(|r| find_non_disabled_in_row(&grid[r], col_idx))
        } else {
            None
        }
    };

    found.map(|item| item.value.clone())
}

/// Resolves keyboard navigation across 1D list and 2D `columns` grid modes,
/// honoring `vim_bindings`, `Meta`/`Alt` modifiers, `Home`/`End`, and `loop_focus`.
#[allow(clippy::too_many_arguments)]
pub fn resolve_command_navigation(
    registry: &CommandRegistry,
    search: &str,
    should_filter: bool,
    current_value: &str,
    key: CommandNavKey,
    mods: CommandNavModifiers,
    columns: Option<usize>,
    loop_focus: bool,
    vim_bindings: bool,
) -> Option<String> {
    let grid_cols = columns.filter(|&c| c > 0);
    let is_grid = grid_cols.is_some();

    let next_item = || -> Option<String> {
        if mods.meta {
            select_last_valid_item(registry, search, should_filter)
        } else if mods.alt {
            select_by_group(
                registry,
                search,
                should_filter,
                current_value,
                1,
                loop_focus,
            )
        } else {
            select_by_item(
                registry,
                search,
                should_filter,
                current_value,
                1,
                loop_focus,
            )
        }
    };

    let prev_item = || -> Option<String> {
        if mods.meta {
            select_first_valid_item(registry, search, should_filter)
        } else if mods.alt {
            select_by_group(
                registry,
                search,
                should_filter,
                current_value,
                -1,
                loop_focus,
            )
        } else {
            select_by_item(
                registry,
                search,
                should_filter,
                current_value,
                -1,
                loop_focus,
            )
        }
    };

    let grid_down = |cols: usize| -> Option<String> {
        if mods.meta {
            select_by_group(
                registry,
                search,
                should_filter,
                current_value,
                1,
                loop_focus,
            )
        } else {
            select_grid_vertical(
                registry,
                search,
                should_filter,
                current_value,
                cols,
                true,
                mods.alt,
                loop_focus,
            )
        }
    };

    let grid_up = |cols: usize| -> Option<String> {
        if mods.meta {
            select_by_group(
                registry,
                search,
                should_filter,
                current_value,
                -1,
                loop_focus,
            )
        } else {
            select_grid_vertical(
                registry,
                search,
                should_filter,
                current_value,
                cols,
                false,
                mods.alt,
                loop_focus,
            )
        }
    };

    match key {
        CommandNavKey::ArrowDown => match grid_cols {
            Some(cols) => grid_down(cols),
            None => next_item(),
        },
        CommandNavKey::ArrowUp => match grid_cols {
            Some(cols) => grid_up(cols),
            None => prev_item(),
        },
        CommandNavKey::ArrowRight => {
            if is_grid {
                next_item()
            } else {
                None
            }
        }
        CommandNavKey::ArrowLeft => {
            if is_grid {
                prev_item()
            } else {
                None
            }
        }
        CommandNavKey::VimNext => {
            if !vim_bindings || !mods.ctrl {
                return None;
            }
            match grid_cols {
                Some(cols) => grid_down(cols),
                None => next_item(),
            }
        }
        CommandNavKey::VimPrev => {
            if !vim_bindings || !mods.ctrl {
                return None;
            }
            match grid_cols {
                Some(cols) => grid_up(cols),
                None => prev_item(),
            }
        }
        CommandNavKey::VimRight => {
            if vim_bindings && mods.ctrl && is_grid {
                next_item()
            } else {
                None
            }
        }
        CommandNavKey::VimLeft => {
            if vim_bindings && mods.ctrl && is_grid {
                prev_item()
            } else {
                None
            }
        }
        CommandNavKey::Home => select_first_valid_item(registry, search, should_filter),
        CommandNavKey::End => select_last_valid_item(registry, search, should_filter),
    }
}
