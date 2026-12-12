//! Pure host-agnostic toast queue and interaction state machine.

use alloc::{collections::BTreeMap, string::String, vec::Vec};
use core::time::Duration;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::types::{
    ToastConfig, ToastId, ToastPhase, ToastPriority, ToastTransitionStatus, ToastType,
};

/// Monotonic instant contract enabling pure host-neutral countdown calculations.
pub trait ToastClockInstant: Copy {
    /// Returns elapsed duration since `earlier`, saturating at zero if `self < earlier`.
    fn saturating_duration_since(&self, earlier: Self) -> Duration;
}

impl ToastClockInstant for u64 {
    #[inline]
    fn saturating_duration_since(&self, earlier: Self) -> Duration {
        Duration::from_millis(self.saturating_sub(earlier))
    }
}

/// Composite interaction tracking determining pause and expand state precedence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastInteractionState {
    pub page_hidden: bool,
    pub window_focused: bool,
    pub hovered: bool,
    pub focused: bool,
    pub swiping: bool,
    pub touch_active: bool,
}

impl Default for ToastInteractionState {
    fn default() -> Self {
        Self {
            page_hidden: false,
            window_focused: true,
            hovered: false,
            focused: false,
            swiping: false,
            touch_active: false,
        }
    }
}

impl ToastInteractionState {
    #[inline]
    pub const fn should_pause(&self) -> bool {
        self.page_hidden
            || !self.window_focused
            || self.hovered
            || self.focused
            || self.swiping
    }

    #[inline]
    pub const fn should_expand(&self) -> bool {
        self.hovered || self.focused || self.swiping
    }
}

/// Pure queued toast record parameterized over host-specific metadata and monotonic clock instant.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastQueueItem<TMeta, TInstant> {
    pub id: ToastId,
    pub generation: u64,
    pub content_generation: u64,
    pub update_key: u64,
    pub toast_type: ToastType,
    pub priority: ToastPriority,
    pub title: String,
    pub description: Option<String>,
    pub phase: ToastPhase,
    pub transition_status: ToastTransitionStatus,
    pub limited: bool,
    pub skip_on_remove: bool,
    pub height: f64,
    pub duration: Duration,
    pub remaining_duration: Duration,
    pub created_at: TInstant,
    pub last_started_at: TInstant,
    pub paused_at: Option<TInstant>,
    pub meta: TMeta,
    timeout_explicitly_set: bool,
}

impl<TMeta, TInstant: Copy> ToastQueueItem<TMeta, TInstant> {
    pub fn new(
        id: ToastId,
        toast_type: ToastType,
        title: impl Into<String>,
        description: Option<String>,
        duration: Duration,
        now: TInstant,
        meta: TMeta,
    ) -> Self {
        Self {
            id,
            generation: 0,
            content_generation: 0,
            update_key: 0,
            toast_type,
            priority: ToastPriority::Low,
            title: title.into(),
            description,
            phase: ToastPhase::Active,
            transition_status: ToastTransitionStatus::Starting,
            limited: false,
            skip_on_remove: false,
            height: 0.0,
            duration,
            remaining_duration: duration,
            created_at: now,
            last_started_at: now,
            paused_at: None,
            meta,
            timeout_explicitly_set: false,
        }
    }

    pub fn with_priority(mut self, priority: ToastPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_transition_status(mut self, status: ToastTransitionStatus) -> Self {
        self.transition_status = status;
        self
    }

    /// Returns whether this toast should have an active auto-dismiss timer.
    ///
    /// `Duration::ZERO` disables auto-dismiss completely, as does `ToastType::Loading`
    /// or any non-active phase.
    #[inline]
    pub fn has_timer(&self) -> bool {
        self.phase == ToastPhase::Active
            && self.transition_status != ToastTransitionStatus::Ending
            && self.toast_type != ToastType::Loading
            && !self.duration.is_zero()
    }

    /// Explicitly sets `duration` during an `update_with` callback so passing the same
    /// numeric timeout still resets the countdown timer.
    #[inline]
    pub fn set_explicit_timeout(&mut self, duration: Duration) {
        self.duration = duration;
        self.timeout_explicitly_set = true;
    }

    #[inline]
    pub(crate) fn is_ending(&self) -> bool {
        self.phase != ToastPhase::Active || self.transition_status == ToastTransitionStatus::Ending
    }
}

/// Layout and index metrics computed for a single toast in DOM order.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastItemMetrics {
    pub id: ToastId,
    pub dom_index: usize,
    pub visible_index: Option<usize>,
    pub offset_y: f64,
    pub height: f64,
}

impl ToastItemMetrics {
    /// Returns `visible_index` as `isize` (`-1` when `Dismissing` / `Ending`).
    #[inline]
    pub const fn visible_index_isize(&self) -> isize {
        match self.visible_index {
            Some(idx) => idx as isize,
            None => -1,
        }
    }

    /// Returns the CSS `--toast-index` value (`dom_index` while ending, otherwise `visible_index`).
    #[inline]
    pub const fn css_toast_index(&self, is_ending: bool) -> usize {
        if is_ending {
            self.dom_index
        } else {
            match self.visible_index {
                Some(idx) => idx,
                None => self.dom_index,
            }
        }
    }
}

/// Outcome of applying an in-place update to a queued toast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastUpdateOutcome {
    /// Whether a matching active toast was found and updated.
    pub updated: bool,
    /// Current generation of the toast after applying the update.
    pub generation: u64,
    /// Current update counter of the toast after applying the update.
    pub update_key: u64,
    /// Whether the host runtime must arm a fresh auto-dismiss countdown timer.
    pub should_arm_timer: bool,
}

/// Detailed outcome of adding or upserting a toast into [`ToastQueue`].
#[derive(Clone, Debug, PartialEq)]
pub struct ToastAddOutcome<TMeta, TInstant> {
    pub id: ToastId,
    pub timers_dirty: bool,
    pub evicted: Option<ToastQueueItem<TMeta, TInstant>>,
    pub skip_on_remove: bool,
    pub generation: u64,
}

/// Pure host-agnostic toast queue managing ordering, limited-flag accounting, height jitter
/// damping, viewport pointer press sequencing, pause/resume countdown accounting, and expand
/// precedence.
#[derive(Clone, Debug)]
pub struct ToastQueue<TMeta, TInstant> {
    pub toaster_id: Option<String>,
    pub toasts: Vec<ToastQueueItem<TMeta, TInstant>>,
    pub toast_heights: BTreeMap<ToastId, f64>,
    pub config: ToastConfig,
    pub paused: bool,
    pub expanded: bool,
    pub interaction_state: ToastInteractionState,
    pub next_id: u64,
    pub last_focused_element_id: Option<String>,
    pub pointer_down_in_viewport: bool,
    pub pointer_down_seq: u64,
    deferred_hover_leave: bool,
}

impl<TMeta, TInstant> Default for ToastQueue<TMeta, TInstant> {
    fn default() -> Self {
        Self::new()
    }
}

impl<TMeta, TInstant> ToastQueue<TMeta, TInstant> {
    pub fn new() -> Self {
        Self::with_config(ToastConfig::default())
    }

    pub fn with_toaster_id(toaster_id: impl Into<String>) -> Self {
        let normalized = toaster_id.into();
        let toaster_id = (!normalized.is_empty()).then_some(normalized);
        Self::with_config_and_toaster_id(ToastConfig::default(), toaster_id)
    }

    pub fn with_config(config: ToastConfig) -> Self {
        Self::with_config_and_toaster_id(config, None)
    }

    pub fn with_config_and_toaster_id(config: ToastConfig, toaster_id: Option<String>) -> Self {
        let expanded = config.expand;
        let toaster_id = toaster_id.filter(|id| !id.is_empty());
        Self {
            toaster_id,
            toasts: Vec::new(),
            toast_heights: BTreeMap::new(),
            config,
            paused: false,
            expanded,
            interaction_state: ToastInteractionState::default(),
            next_id: 0,
            last_focused_element_id: None,
            pointer_down_in_viewport: false,
            pointer_down_seq: 0,
            deferred_hover_leave: false,
        }
    }

    /// Returns the optional isolation identifier bound to this toast queue.
    #[inline]
    pub fn toaster_id(&self) -> Option<&str> {
        self.toaster_id.as_deref()
    }

    pub fn begin_viewport_pointer_press(&mut self) -> u64 {
        self.pointer_down_seq = self.pointer_down_seq.wrapping_add(1);
        self.pointer_down_in_viewport = true;
        self.pointer_down_seq
    }

    pub fn end_viewport_pointer_press(&mut self, seq: u64) {
        if self.pointer_down_seq == seq {
            self.pointer_down_in_viewport = false;
        }
    }

    pub fn clear_viewport_pointer_press(&mut self) {
        self.pointer_down_seq = self.pointer_down_seq.wrapping_add(1);
        self.pointer_down_in_viewport = false;
    }

    /// Returns whether at least one queued toast is currently in [`ToastPhase::Active`].
    pub fn has_active_toasts(&self) -> bool {
        self.toasts
            .iter()
            .any(|t| t.phase == ToastPhase::Active && t.transition_status != ToastTransitionStatus::Ending)
    }

    /// Returns whether at least one queued toast is currently dismissing / ending.
    pub fn has_dismissing_toasts(&self) -> bool {
        self.toasts.iter().any(|t| {
            t.phase == ToastPhase::Dismissing || t.transition_status == ToastTransitionStatus::Ending
        })
    }

    /// Recomputes `limited` flags for all non-ending toasts against `config.visible_toasts`.
    pub fn apply_limited(&mut self) {
        let limit = self.config.visible_toasts;
        let mut active_index = 0usize;
        for item in &mut self.toasts {
            if item.phase != ToastPhase::Active
                || item.transition_status == ToastTransitionStatus::Ending
            {
                continue;
            }
            item.limited = active_index >= limit;
            active_index += 1;
        }
    }

    /// Synchronizes provider `timeout` and `limit` props, recomputing `limited` flags when `limit` changes.
    pub fn sync_provider_props(&mut self, timeout: Duration, limit: usize) -> bool {
        let timeout_changed = self.config.duration != timeout;
        let limit_changed = self.config.visible_toasts != limit;
        if !timeout_changed && !limit_changed {
            return false;
        }
        self.config.duration = timeout;
        self.config.visible_toasts = limit;
        if limit_changed {
            self.apply_limited();
        }
        true
    }

    /// Transitions a non-ending toast's `transition_status` (for example `Starting -> Active`).
    pub fn set_transition_status(&mut self, id: ToastId, status: ToastTransitionStatus) -> bool {
        let Some(item) = self
            .toasts
            .iter_mut()
            .find(|t| t.id == id && t.phase == ToastPhase::Active)
        else {
            return false;
        };
        if item.transition_status == status {
            return false;
        }
        item.transition_status = status;
        true
    }

    /// Records the measured unscaled border-box height for an active toast card.
    ///
    /// Ignores non-positive heights, missing or dismissing IDs, and sub-half-pixel jitter (`<= 0.5px`).
    pub fn set_toast_height(&mut self, id: ToastId, height: f64) -> bool {
        if !height.is_finite() || height <= 0.0 {
            return false;
        }
        let Some(item) = self
            .toasts
            .iter_mut()
            .find(|t| t.id == id && t.phase == ToastPhase::Active)
        else {
            return false;
        };
        if let Some(&existing_h) = self.toast_heights.get(&id) {
            if (existing_h - height).abs() <= 0.5 {
                return false;
            }
        }
        item.height = height;
        self.toast_heights.insert(id, height);
        true
    }

    /// Returns the measured unscaled border-box height for a toast card if recorded.
    pub fn toast_height(&self, id: ToastId) -> Option<f64> {
        self.toast_heights.get(&id).copied()
    }

    /// Returns the measured height of the frontmost toast card if positive and finite.
    pub fn frontmost_height(&self) -> Option<f64> {
        self.toasts
            .first()
            .map(|t| t.height)
            .filter(|h| h.is_finite() && *h > 0.0)
    }

    /// Computes DOM index, visible index (`None` / `-1` when ending), and raw zero-gap `offset_y`
    /// for every toast in DOM order.
    pub fn compute_metrics(&self) -> Vec<ToastItemMetrics> {
        let mut out = Vec::with_capacity(self.toasts.len());
        let mut visible_index = 0usize;
        let mut offset_y = 0.0_f64;

        for (dom_index, item) in self.toasts.iter().enumerate() {
            let is_ending = item.phase != ToastPhase::Active
                || item.transition_status == ToastTransitionStatus::Ending;
            let height = if is_ending || !item.height.is_finite() || item.height < 0.0 {
                0.0
            } else {
                item.height
            };
            out.push(ToastItemMetrics {
                id: item.id,
                dom_index,
                visible_index: if is_ending { None } else { Some(visible_index) },
                offset_y,
                height,
            });
            offset_y += height;
            if !is_ending {
                visible_index += 1;
            }
        }
        out
    }

    /// Returns computed metrics for a specific toast ID.
    pub fn item_metrics(&self, id: ToastId) -> Option<ToastItemMetrics> {
        self.compute_metrics().into_iter().find(|m| m.id == id)
    }

    /// Returns the DOM index of a toast if present.
    pub fn dom_index(&self, id: ToastId) -> Option<usize> {
        self.toasts.iter().position(|t| t.id == id)
    }

    /// Returns the active visible index of a toast (`None` when missing or dismissing).
    pub fn visible_index(&self, id: ToastId) -> Option<usize> {
        self.item_metrics(id).and_then(|m| m.visible_index)
    }

    /// Returns the active visible index of a toast as `isize` (`-1` when missing or dismissing).
    pub fn visible_index_isize(&self, id: ToastId) -> isize {
        self.item_metrics(id)
            .map(|m| m.visible_index_isize())
            .unwrap_or(-1)
    }

    /// Returns the raw zero-gap vertical offset (`offset_y`) for a toast in pixels.
    pub fn offset_y(&self, id: ToastId) -> f64 {
        self.item_metrics(id).map(|m| m.offset_y).unwrap_or(0.0)
    }

    /// Updates fields on an existing active toast in place. Ignores missing or dismissing toasts.
    pub fn update_toast<F: FnOnce(&mut ToastQueueItem<TMeta, TInstant>)>(
        &mut self,
        id: ToastId,
        updater: F,
    ) -> bool {
        if let Some(item) = self.toasts.iter_mut().find(|t| {
            t.id == id
                && t.phase == ToastPhase::Active
                && t.transition_status != ToastTransitionStatus::Ending
        }) {
            updater(item);
            item.content_generation = item.content_generation.wrapping_add(1);
            item.update_key = item.update_key.wrapping_add(1);
            true
        } else {
            false
        }
    }

    /// Evaluates visibility for all queued toasts without dropping any items.
    pub fn visible_items(&self) -> Vec<(&ToastQueueItem<TMeta, TInstant>, bool)> {
        self.toasts
            .iter()
            .enumerate()
            .map(|(idx, item)| (item, idx < self.config.visible_toasts))
            .collect()
    }

    /// Evaluates visibility for queued toasts matching `predicate` without dropping any items.
    ///
    /// Visibility (`idx < self.config.visible_toasts`) is computed strictly within the filtered slice.
    pub fn visible_items_filtered<F>(
        &self,
        mut predicate: F,
    ) -> Vec<(&ToastQueueItem<TMeta, TInstant>, bool)>
    where
        F: FnMut(&ToastQueueItem<TMeta, TInstant>) -> bool,
    {
        self.toasts
            .iter()
            .filter(|item| predicate(item))
            .enumerate()
            .map(|(idx, item)| (item, idx < self.config.visible_toasts))
            .collect()
    }
}

impl<TMeta, TInstant: ToastClockInstant> ToastQueue<TMeta, TInstant> {
    /// Returns whether at least one queued toast currently has an active auto-dismiss timer.
    pub fn has_active_timed_toasts(&self) -> bool {
        self.toasts.iter().any(|t| t.has_timer())
    }

    fn reset_paused_if_no_timed_toasts(&mut self) {
        if !self.has_active_timed_toasts() {
            self.paused = false;
        }
    }

    /// Applies an in-place update to an existing active toast.
    ///
    /// Strictly ignores missing, `Dismissing`, or `Removed` toasts (never invokes `updater`
    /// and returns `None`). Increments `content_generation` and `update_key`, and reconciles
    /// timer countdown metadata when transitioning out of `ToastType::Loading`, into
    /// `ToastType::Loading`, changing `duration`, or explicitly setting `timeout` via
    /// [`ToastQueueItem::set_explicit_timeout`].
    pub fn update_with<F: FnOnce(&mut ToastQueueItem<TMeta, TInstant>)>(
        &mut self,
        id: ToastId,
        now: TInstant,
        updater: F,
    ) -> Option<ToastUpdateOutcome> {
        let idx = self.toasts.iter().position(|t| t.id == id && !t.is_ending())?;

        let prev_type = self.toasts[idx].toast_type;
        let prev_duration = self.toasts[idx].duration;
        self.toasts[idx].timeout_explicitly_set = false;

        updater(&mut self.toasts[idx]);

        let item = &mut self.toasts[idx];
        item.content_generation = item.content_generation.wrapping_add(1);
        item.update_key = item.update_key.wrapping_add(1);
        let explicit_timeout = core::mem::take(&mut item.timeout_explicitly_set);

        let should_have_timer = item.has_timer();
        let exited_loading =
            prev_type == ToastType::Loading && item.toast_type != ToastType::Loading;
        let entered_loading =
            prev_type != ToastType::Loading && item.toast_type == ToastType::Loading;
        let duration_changed = item.duration != prev_duration;
        let became_timed_from_persistent = prev_duration.is_zero() && !item.duration.is_zero();

        let should_arm_timer = if !should_have_timer {
            if entered_loading || duration_changed || explicit_timeout {
                item.generation = item.generation.wrapping_add(1);
                item.remaining_duration = item.duration;
                item.paused_at = None;
            }
            false
        } else if exited_loading
            || duration_changed
            || explicit_timeout
            || became_timed_from_persistent
        {
            item.generation = item.generation.wrapping_add(1);
            item.remaining_duration = item.duration;
            item.last_started_at = now;
            if self.interaction_state.should_pause() {
                self.paused = true;
                item.paused_at = Some(now);
            } else {
                item.paused_at = None;
            }
            true
        } else {
            false
        };

        let outcome = ToastUpdateOutcome {
            updated: true,
            generation: self.toasts[idx].generation,
            update_key: self.toasts[idx].update_key,
            should_arm_timer,
        };

        self.reset_paused_if_no_timed_toasts();
        Some(outcome)
    }

    /// Clears transient hover, focus, and swipe interaction state when no active toasts remain.
    /// Returns `timers_dirty`.
    pub fn clear_interaction_if_queue_empty(&mut self, now: TInstant) -> bool {
        if !self.has_active_toasts() {
            self.interaction_state.hovered = false;
            self.interaction_state.focused = false;
            self.interaction_state.swiping = false;
            self.interaction_state.touch_active = false;
            self.deferred_hover_leave = false;
            self.clear_viewport_pointer_press();
            let dirty = self.sync_interaction_state(now);
            self.reset_paused_if_no_timed_toasts();
            dirty
        } else {
            false
        }
    }

    /// Adds a new toast, updates an existing active toast, or replaces a `Dismissing` toast
    /// with the same ID (evicting the ending entry with `skip_on_remove = true`, incrementing
    /// `generation`, and inserting a fresh `Starting` toast).
    pub fn add_toast_detailed(
        &mut self,
        mut item: ToastQueueItem<TMeta, TInstant>,
        explicit_id: Option<ToastId>,
        now: TInstant,
    ) -> ToastAddOutcome<TMeta, TInstant> {
        let lookup_id = explicit_id.unwrap_or(item.id);
        let mut evicted: Option<ToastQueueItem<TMeta, TInstant>> = None;
        let mut next_generation = item.generation;

        if lookup_id.0 != 0 {
            if let Some(existing_idx) = self.toasts.iter().position(|t| t.id == lookup_id) {
                if self.toasts[existing_idx].is_ending() {
                    let mut old = self.toasts.remove(existing_idx);
                    old.skip_on_remove = true;
                    next_generation = old.generation.wrapping_add(1);
                    self.toast_heights.remove(&lookup_id);
                    evicted = Some(old);
                } else {
                    let existing = &mut self.toasts[existing_idx];
                    existing.generation = existing.generation.wrapping_add(1);
                    existing.content_generation = existing.content_generation.wrapping_add(1);
                    existing.update_key = existing.update_key.wrapping_add(1);
                    existing.title = item.title;
                    existing.description = item.description;
                    existing.toast_type = item.toast_type;
                    existing.priority = item.priority;
                    existing.phase = ToastPhase::Active;
                    existing.duration = item.duration;
                    existing.remaining_duration = item.duration;
                    existing.created_at = now;
                    existing.last_started_at = now;
                    existing.paused_at =
                        if existing.has_timer() && self.interaction_state.should_pause() {
                            self.paused = true;
                            Some(now)
                        } else {
                            None
                        };
                    existing.meta = item.meta;
                    let id = existing.id;
                    let generation = existing.generation;
                    let timers_dirty = existing.has_timer();
                    self.reset_paused_if_no_timed_toasts();
                    return ToastAddOutcome {
                        id,
                        timers_dirty,
                        evicted: None,
                        skip_on_remove: false,
                        generation,
                    };
                }
            }
        }

        if let Some(explicit) = explicit_id {
            item.id = explicit;
        }
        if item.id.0 == 0 {
            self.next_id += 1;
            item.id = ToastId(self.next_id);
        } else if item.id.0 > self.next_id {
            self.next_id = item.id.0;
        }

        item.generation = next_generation;
        item.update_key = 0;
        item.phase = ToastPhase::Active;
        item.transition_status = ToastTransitionStatus::Starting;
        item.skip_on_remove = false;
        item.height = 0.0;
        item.remaining_duration = item.duration;
        item.created_at = now;
        item.last_started_at = now;
        if item.has_timer() && self.interaction_state.should_pause() {
            self.paused = true;
            item.paused_at = Some(now);
        } else {
            item.paused_at = None;
        }

        let assigned_id = item.id;
        let has_timer = item.has_timer();
        let generation = item.generation;
        let skip_on_remove = evicted.is_some();

        self.toast_heights.remove(&assigned_id);
        self.toasts.insert(0, item);
        self.apply_limited();

        ToastAddOutcome {
            id: assigned_id,
            timers_dirty: has_timer || skip_on_remove,
            evicted,
            skip_on_remove,
            generation,
        }
    }

    /// Adds a new toast or updates/replaces an existing toast matching `explicit_id.unwrap_or(item.id)`.
    ///
    /// Always prepends new items to index 0 (newest-first). Returns `(assigned_id, timers_dirty)`.
    pub fn add_toast(
        &mut self,
        item: ToastQueueItem<TMeta, TInstant>,
        explicit_id: Option<ToastId>,
        now: TInstant,
    ) -> (ToastId, bool) {
        let outcome = self.add_toast_detailed(item, explicit_id, now);
        (outcome.id, outcome.timers_dirty)
    }

    /// Marks an active toast as dismissing (`ToastPhase::Dismissing`, `ToastTransitionStatus::Ending`),
    /// zeroes its height (`0.0`), recomputes `apply_limited()`, invokes `on_dismiss` strictly once
    /// when newly dismissed, and clears interaction/paused state if no active toasts remain.
    /// Returns `true` when the toast was newly dismissed.
    pub fn dismiss_toast_with<F: FnMut(&TMeta)>(
        &mut self,
        id: ToastId,
        now: TInstant,
        mut on_dismiss: F,
    ) -> bool {
        let mut dismissed = false;
        if let Some(item) = self.toasts.iter_mut().find(|t| t.id == id && !t.is_ending()) {
            item.phase = ToastPhase::Dismissing;
            item.transition_status = ToastTransitionStatus::Ending;
            item.height = 0.0;
            self.toast_heights.insert(id, 0.0);
            on_dismiss(&item.meta);
            dismissed = true;
        }
        if dismissed {
            self.apply_limited();
            if !self.has_active_toasts() {
                self.clear_interaction_if_queue_empty(now);
            } else {
                self.reset_paused_if_no_timed_toasts();
            }
        }
        dismissed
    }

    /// Marks a toast as dismissing without invoking an external callback. Returns whether newly dismissed.
    pub fn dismiss_toast(&mut self, id: ToastId, now: TInstant) -> bool {
        self.dismiss_toast_with(id, now, |_| {})
    }

    /// Evicts a toast completely from the active store. Returns `(removed, timers_dirty)`.
    pub fn remove_toast(
        &mut self,
        id: ToastId,
        now: TInstant,
    ) -> (Option<ToastQueueItem<TMeta, TInstant>>, bool) {
        self.toast_heights.remove(&id);
        let removed = self
            .toasts
            .iter()
            .position(|t| t.id == id)
            .map(|idx| self.toasts.remove(idx));
        if removed.is_some() {
            self.apply_limited();
        }
        let empty_dirty = self.clear_interaction_if_queue_empty(now);
        let leave_dirty = self.flush_deferred_hover_leave(now);
        self.reset_paused_if_no_timed_toasts();
        let timers_dirty = removed.is_some() || empty_dirty || leave_dirty;
        (removed, timers_dirty)
    }

    /// Evicts a toast only if it is currently in `ToastPhase::Dismissing`.
    /// Returns `(removed, timers_dirty)`.
    pub fn remove_toast_if_dismissing(
        &mut self,
        id: ToastId,
        now: TInstant,
    ) -> (Option<ToastQueueItem<TMeta, TInstant>>, bool) {
        let removed = if let Some(idx) = self
            .toasts
            .iter()
            .position(|t| t.id == id && t.phase == ToastPhase::Dismissing)
        {
            self.toast_heights.remove(&id);
            Some(self.toasts.remove(idx))
        } else {
            None
        };
        if removed.is_some() {
            self.apply_limited();
        }
        let empty_dirty = self.clear_interaction_if_queue_empty(now);
        let leave_dirty = self.flush_deferred_hover_leave(now);
        self.reset_paused_if_no_timed_toasts();
        let timers_dirty = removed.is_some() || empty_dirty || leave_dirty;
        (removed, timers_dirty)
    }

    /// Evicts a toast only if it is in `ToastPhase::Dismissing` and matches `generation`.
    /// Returns `(removed, timers_dirty)`.
    pub fn remove_toast_if_dismissing_generation(
        &mut self,
        id: ToastId,
        generation: u64,
        now: TInstant,
    ) -> (Option<ToastQueueItem<TMeta, TInstant>>, bool) {
        let removed = if let Some(idx) = self.toasts.iter().position(|t| {
            t.id == id && t.phase == ToastPhase::Dismissing && t.generation == generation
        }) {
            self.toast_heights.remove(&id);
            Some(self.toasts.remove(idx))
        } else {
            None
        };
        if removed.is_some() {
            self.apply_limited();
        }
        let empty_dirty = self.clear_interaction_if_queue_empty(now);
        let leave_dirty = self.flush_deferred_hover_leave(now);
        self.reset_paused_if_no_timed_toasts();
        let timers_dirty = removed.is_some() || empty_dirty || leave_dirty;
        (removed, timers_dirty)
    }

    /// Transitions all active toasts to dismissing, invoking `on_dismiss` for each.
    /// Returns `timers_dirty`.
    pub fn dismiss_all_with<F: FnMut(&TMeta)>(
        &mut self,
        now: TInstant,
        mut on_dismiss: F,
    ) -> bool {
        let mut any_dismissed = false;
        for item in &mut self.toasts {
            if !item.is_ending() {
                item.phase = ToastPhase::Dismissing;
                item.transition_status = ToastTransitionStatus::Ending;
                item.height = 0.0;
                self.toast_heights.insert(item.id, 0.0);
                on_dismiss(&item.meta);
                any_dismissed = true;
            }
        }
        if any_dismissed {
            self.apply_limited();
        }
        let empty_dirty = self.clear_interaction_if_queue_empty(now);
        self.reset_paused_if_no_timed_toasts();
        any_dismissed || empty_dirty
    }

    /// Transitions all active toasts to dismissing. Returns `timers_dirty`.
    pub fn dismiss_all(&mut self, now: TInstant) -> bool {
        self.dismiss_all_with(now, |_| {})
    }

    /// Pauses all active timed auto-dismiss countdown timers, recording elapsed time.
    /// Returns `true` when timers transitioned to paused (`timers_dirty`).
    pub fn pause_all(&mut self, now: TInstant) -> bool {
        if self.paused || !self.has_active_timed_toasts() {
            return false;
        }
        self.paused = true;
        for item in &mut self.toasts {
            if item.has_timer() && item.paused_at.is_none() {
                let elapsed = now.saturating_duration_since(item.last_started_at);
                item.remaining_duration = item.remaining_duration.saturating_sub(elapsed);
                item.paused_at = Some(now);
            }
        }
        true
    }

    /// Resumes all active timed auto-dismiss countdown timers with their remaining durations.
    /// If background-tab throttling drove `remaining_duration` to zero, resumes from full `item.duration`.
    /// Returns `true` when timers transitioned to active (`timers_dirty`).
    pub fn resume_all(&mut self, now: TInstant) -> bool {
        if !self.paused {
            return false;
        }
        self.paused = false;
        for item in &mut self.toasts {
            if item.has_timer() {
                if item.remaining_duration.is_zero() {
                    item.remaining_duration = item.duration;
                }
                item.last_started_at = now;
                item.paused_at = None;
            }
        }
        true
    }

    /// Synchronizes paused and expanded state against active interaction flags.
    /// Returns `timers_dirty`.
    pub fn sync_interaction_state(&mut self, now: TInstant) -> bool {
        let should_pause = self.interaction_state.should_pause();
        let should_expand = self.config.expand || self.interaction_state.should_expand();
        self.expanded = should_expand;
        if should_pause {
            self.pause_all(now)
        } else {
            self.resume_all(now)
        }
    }

    pub fn set_page_hidden(&mut self, hidden: bool, now: TInstant) -> bool {
        self.interaction_state.page_hidden = hidden;
        self.sync_interaction_state(now)
    }

    pub fn set_window_focused(&mut self, focused: bool, now: TInstant) -> bool {
        self.interaction_state.window_focused = focused;
        self.sync_interaction_state(now)
    }

    pub fn set_hovered(&mut self, hovered: bool, now: TInstant) -> bool {
        if hovered {
            self.deferred_hover_leave = false;
        }
        self.interaction_state.hovered = hovered;
        self.sync_interaction_state(now)
    }

    pub fn set_touch_active(&mut self, active: bool, now: TInstant) -> bool {
        self.interaction_state.touch_active = active;
        if !active {
            let flushed = self.flush_deferred_hover_leave(now);
            if flushed {
                return true;
            }
        }
        self.sync_interaction_state(now)
    }

    /// Handles pointer leaving the viewport while deferring collapse during dismissing toasts,
    /// active touch interaction, or active swipe.
    pub fn handle_viewport_mouse_leave(&mut self, now: TInstant) -> bool {
        if self.has_dismissing_toasts()
            || self.interaction_state.touch_active
            || self.interaction_state.swiping
        {
            self.deferred_hover_leave = true;
            false
        } else {
            self.deferred_hover_leave = false;
            self.set_hovered(false, now)
        }
    }

    /// Applies any deferred `mouseleave` once dismissing toasts, touch, and swipe have all ended.
    pub fn flush_deferred_hover_leave(&mut self, now: TInstant) -> bool {
        if self.deferred_hover_leave
            && !self.has_dismissing_toasts()
            && !self.interaction_state.touch_active
            && !self.interaction_state.swiping
        {
            self.deferred_hover_leave = false;
            self.interaction_state.hovered = false;
            self.sync_interaction_state(now)
        } else {
            false
        }
    }

    /// Explicit touch outside the viewport collapses hover/focus and resumes timers.
    pub fn handle_touch_outside(&mut self, now: TInstant) -> bool {
        self.interaction_state.hovered = false;
        self.interaction_state.focused = false;
        self.interaction_state.touch_active = false;
        self.deferred_hover_leave = false;
        self.sync_interaction_state(now)
    }

    pub fn set_focused(&mut self, focused: bool, now: TInstant) -> bool {
        self.interaction_state.focused = focused;
        self.sync_interaction_state(now)
    }

    pub fn set_swiping(&mut self, swiping: bool, now: TInstant) -> bool {
        self.interaction_state.swiping = swiping;
        if !swiping {
            let flushed = self.flush_deferred_hover_leave(now);
            if flushed {
                return true;
            }
        }
        self.sync_interaction_state(now)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    fn make_item(id: u64, title: &str, now_ms: u64) -> ToastQueueItem<&'static str, u64> {
        ToastQueueItem::new(
            ToastId(id),
            ToastType::Default,
            title,
            None,
            Duration::from_millis(5000),
            now_ms,
            "meta",
        )
    }

    #[test]
    fn add_replace_dismiss_and_generation_guarded_removal() {
        let mut queue = ToastQueue::<&'static str, u64>::new();
        let (id1, dirty) = queue.add_toast(make_item(0, "First", 100), None, 100);
        assert!(dirty);
        assert_eq!(id1, ToastId(1));

        let (id2, _) = queue.add_toast(make_item(0, "Second", 200), None, 200);
        assert_eq!(id2, ToastId(2));
        assert_eq!(queue.toasts[0].id, id2);
        assert_eq!(queue.toasts[1].id, id1);

        let mut dismissed_meta = Vec::new();
        assert!(queue.dismiss_toast_with(id1, 300, |m| dismissed_meta.push(*m)));
        assert_eq!(dismissed_meta, vec!["meta"]);
        // Second dismiss on already-dismissing toast is a no-op (one-shot on_close).
        assert!(!queue.dismiss_toast_with(id1, 310, |m| dismissed_meta.push(*m)));
        assert_eq!(dismissed_meta, vec!["meta"]);

        let gen_before = queue.toasts[1].generation;
        // Re-adding the same dismissing ID evicts the ending entry with skip_on_remove=true
        // and inserts a fresh Starting toast at index 0 with incremented generation.
        let outcome = queue.add_toast_detailed(make_item(0, "First Updated", 400), Some(id1), 400);
        assert_eq!(outcome.id, id1);
        assert!(outcome.skip_on_remove);
        assert_eq!(outcome.generation, gen_before + 1);
        assert!(outcome.evicted.as_ref().is_some_and(|e| e.skip_on_remove));
        assert_eq!(queue.toasts.len(), 2);
        assert_eq!(queue.toasts[0].id, id1);
        assert_eq!(queue.toasts[0].phase, ToastPhase::Active);
        assert_eq!(
            queue.toasts[0].transition_status,
            ToastTransitionStatus::Starting
        );
        assert_eq!(queue.toasts[0].generation, gen_before + 1);

        // Stale eviction is ignored because toast is active and generation advanced.
        let (removed, dirty) = queue.remove_toast_if_dismissing_generation(id1, gen_before, 450);
        assert!(removed.is_none());
        assert!(!dirty);

        // Dismiss again and evict with matching generation.
        assert!(queue.dismiss_toast(id1, 500));
        let (removed, dirty) =
            queue.remove_toast_if_dismissing_generation(id1, gen_before + 1, 550);
        assert!(removed.is_some());
        assert!(dirty);
    }

    #[test]
    fn pause_resume_accounts_elapsed_time_and_deferred_hover_leave_during_swipe() {
        let mut queue = ToastQueue::<&'static str, u64>::new();
        let (id, _) = queue.add_toast(make_item(0, "Timer", 1000), None, 1000);

        // Hover at 2500ms -> pauses with 3500ms remaining (5000 - 1500).
        assert!(queue.set_hovered(true, 2500));
        assert!(queue.paused);
        assert!(queue.expanded);
        assert_eq!(
            queue.toasts[0].remaining_duration,
            Duration::from_millis(3500)
        );

        // Swipe starts, then mouse leaves viewport: hover remains locked until swipe ends.
        assert!(!queue.set_swiping(true, 2600));
        assert!(!queue.handle_viewport_mouse_leave(2700));
        assert!(queue.interaction_state.hovered);
        assert!(queue.paused);

        // Ending swipe flushes deferred hover leave and resumes timers.
        assert!(queue.set_swiping(false, 3000));
        assert!(!queue.interaction_state.hovered);
        assert!(!queue.paused);
        assert!(!queue.expanded);
        assert_eq!(queue.toasts[0].last_started_at, 3000);

        // Height jitter <= 0.5px ignored; > 0.5px recorded.
        assert!(queue.set_toast_height(id, 64.0));
        assert!(!queue.set_toast_height(id, 64.4));
        assert!(queue.set_toast_height(id, 65.0));
        assert_eq!(queue.toast_height(id), Some(65.0));
    }

    #[test]
    fn viewport_pointer_press_sequence_guards_stale_release_and_clears_on_empty() {
        let mut queue = ToastQueue::<(), u64>::new();
        assert!(!queue.pointer_down_in_viewport);
        assert_eq!(queue.pointer_down_seq, 0);

        let seq1 = queue.begin_viewport_pointer_press();
        assert_eq!(seq1, 1);
        assert!(queue.pointer_down_in_viewport);

        let seq2 = queue.begin_viewport_pointer_press();
        assert_eq!(seq2, 2);
        queue.end_viewport_pointer_press(seq1);
        assert!(queue.pointer_down_in_viewport);

        queue.end_viewport_pointer_press(seq2);
        assert!(!queue.pointer_down_in_viewport);

        let seq3 = queue.begin_viewport_pointer_press();
        assert_eq!(seq3, 3);
        queue.clear_viewport_pointer_press();
        assert!(!queue.pointer_down_in_viewport);
        assert_eq!(queue.pointer_down_seq, 4);

        let seq5 = queue.begin_viewport_pointer_press();
        assert_eq!(seq5, 5);
        let _ = queue.clear_interaction_if_queue_empty(0);
        assert!(!queue.pointer_down_in_viewport);
        assert_eq!(queue.pointer_down_seq, 6);
    }
}
