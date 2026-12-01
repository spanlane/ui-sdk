use alloc::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Default upper bound for [`FocusHistory`] (most-recent focus entries retained for restoration).
pub const FOCUS_HISTORY_CAPACITY: usize = 20;

/// Bounded focus-history stack retaining the most recently focused elements up to
/// [`FOCUS_HISTORY_CAPACITY`] (20 entries by default) with predicate-based skip for
/// hidden, inert, or disconnected targets.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FocusHistory<T> {
    entries: Vec<T>,
    max_len: usize,
}

impl<T> Default for FocusHistory<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> FocusHistory<T> {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            max_len: FOCUS_HISTORY_CAPACITY,
        }
    }

    pub fn with_capacity_limit(max_len: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_len: max_len.max(1),
        }
    }

    #[inline]
    pub const fn max_len(&self) -> usize {
        self.max_len
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[inline]
    pub fn entries(&self) -> &[T] {
        &self.entries
    }

    #[inline]
    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Walks the stack from most-recently-focused to oldest, returning the first entry that
    /// satisfies `is_eligible` (skipping hidden, inert, or disconnected targets).
    pub fn resolve_focusable(&self, is_eligible: impl Fn(&T) -> bool) -> Option<&T> {
        self.entries.iter().rev().find(|entry| is_eligible(entry))
    }

    /// Pops entries from the top until an entry satisfying `is_eligible` is found,
    /// discarding ineligible/disconnected entries encountered above it.
    pub fn pop_focusable(&mut self, is_eligible: impl Fn(&T) -> bool) -> Option<T> {
        while let Some(candidate) = self.entries.pop() {
            if is_eligible(&candidate) {
                return Some(candidate);
            }
        }
        None
    }
}

impl<T: PartialEq> FocusHistory<T> {
    /// Pushes `node` as the most recent focus entry, deduplicating any prior occurrence
    /// and evicting the oldest entry if capacity exceeds `max_len`.
    pub fn push(&mut self, node: T) {
        if let Some(pos) = self.entries.iter().position(|existing| existing == &node) {
            self.entries.remove(pos);
        }
        self.entries.push(node);
        if self.entries.len() > self.max_len {
            let overflow = self.entries.len() - self.max_len;
            self.entries.drain(0..overflow);
        }
    }

    /// Removes `node` from the history stack if present.
    pub fn remove(&mut self, node: &T) -> bool {
        let Some(pos) = self.entries.iter().position(|existing| existing == node) else {
            return false;
        };
        self.entries.remove(pos);
        true
    }
}

/// Classification of where focus resides when an overlay closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CloseFocusLocation {
    /// Focus is still inside the closing overlay's focus tree.
    Inside,
    /// Focus was lost to the document body/root (e.g., due to unmount or blur).
    LostToBody,
    /// Focus has already intentionally moved to an element outside the overlay tree.
    Outside,
}

impl CloseFocusLocation {
    /// Returns `true` when ambient focus restoration is permitted (`Inside` or `LostToBody`).
    #[inline]
    pub const fn allows_restore(self) -> bool {
        !matches!(self, Self::Outside)
    }
}

/// Policy governing if and when focus should be restored upon overlay dismissal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FocusReturnMode {
    /// Restore focus immediately as part of the close transition.
    #[default]
    Immediate,
    /// Defer focus restoration until the pointer/interaction sequence settles.
    Later,
    /// Restore focus only if focus has not moved elsewhere in the meantime.
    UnlessMoved,
    /// Suppress focus restoration entirely (even if an explicit return target is set).
    Never,
}

impl FocusReturnMode {
    /// Derives the focus-return mode for an outside-press dismissal.
    ///
    /// When the press was not consumed and landed on a focusable outside target, focus
    /// belongs to that target (`Never`). Otherwise, pointer-down dismissals defer restoration
    /// (`Later`) while non-pointer-down dismissals restore immediately (`Immediate`).
    #[inline]
    pub const fn from_outside_press(
        is_pointer_down: bool,
        target_focusable: bool,
        consumed: bool,
    ) -> Self {
        if !consumed && target_focusable {
            Self::Never
        } else if is_pointer_down {
            Self::Later
        } else {
            Self::Immediate
        }
    }
}

/// Ordered candidate set for resolving the focus-restoration target when an overlay closes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FocusReturnCandidates<T> {
    pub explicit: Option<T>,
    pub before: Option<T>,
    pub upstream: Option<T>,
    pub return_trigger: Option<T>,
    pub neighbour: Option<T>,
    pub trigger: Option<T>,
    pub opened_without_trigger: bool,
}

impl<T> Default for FocusReturnCandidates<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> FocusReturnCandidates<T> {
    pub const fn new() -> Self {
        Self {
            explicit: None,
            before: None,
            upstream: None,
            return_trigger: None,
            neighbour: None,
            trigger: None,
            opened_without_trigger: false,
        }
    }

    pub fn with_explicit(mut self, target: Option<T>) -> Self {
        self.explicit = target;
        self
    }

    pub fn with_before(mut self, target: Option<T>) -> Self {
        self.before = target;
        self
    }

    pub fn with_upstream(mut self, target: Option<T>) -> Self {
        self.upstream = target;
        self
    }

    pub fn with_return_trigger(mut self, target: Option<T>) -> Self {
        self.return_trigger = target;
        self
    }

    pub fn with_neighbour(mut self, target: Option<T>) -> Self {
        self.neighbour = target;
        self
    }

    pub fn with_trigger(mut self, target: Option<T>) -> Self {
        self.trigger = target;
        self
    }

    pub const fn with_opened_without_trigger(mut self, value: bool) -> Self {
        self.opened_without_trigger = value;
        self
    }

    /// Resolves the first eligible focus-restoration candidate according to `location`,
    /// `mode`, `opened_without_trigger` priority order, and optional bounded [`FocusHistory`].
    pub fn resolve<F>(
        &self,
        location: CloseFocusLocation,
        mode: FocusReturnMode,
        history: Option<&FocusHistory<T>>,
        is_eligible: F,
    ) -> Option<T>
    where
        T: Clone,
        F: Fn(&T) -> bool,
    {
        if matches!(mode, FocusReturnMode::Never) {
            return None;
        }

        if let Some(explicit) = &self.explicit
            && is_eligible(explicit)
        {
            return Some(explicit.clone());
        }

        if !location.allows_restore() {
            return None;
        }

        let chain: [&Option<T>; 5] = if self.opened_without_trigger {
            [
                &self.before,
                &self.upstream,
                &self.return_trigger,
                &self.neighbour,
                &self.trigger,
            ]
        } else {
            [
                &self.return_trigger,
                &self.before,
                &self.upstream,
                &self.neighbour,
                &self.trigger,
            ]
        };

        for candidate in chain {
            if let Some(target) = candidate
                && is_eligible(target)
            {
                return Some(target.clone());
            }
        }

        if let Some(hist) = history {
            return hist.resolve_focusable(&is_eligible).cloned();
        }

        None
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusScope<T> {
    root: T,
    branches: Vec<T>,
    restore_focus_to: Option<T>,
    explicit_return_focus: Option<T>,
    autofocus_target: Option<T>,
    autofocus_enabled: bool,
    last_focused: Option<T>,
    trap_focus: bool,
    loop_focus: bool,
    active: bool,
    parent_paused: bool,
    opened_without_trigger: bool,
    upstream_return_target: Option<T>,
}

impl<T> FocusScope<T>
where
    T: Clone + PartialEq,
{
    pub fn new(root: T) -> Self {
        Self {
            root,
            branches: Vec::new(),
            restore_focus_to: None,
            explicit_return_focus: None,
            autofocus_target: None,
            autofocus_enabled: true,
            last_focused: None,
            trap_focus: false,
            loop_focus: false,
            active: false,
            parent_paused: false,
            opened_without_trigger: false,
            upstream_return_target: None,
        }
    }

    pub fn root(&self) -> &T {
        &self.root
    }

    pub fn set_root(&mut self, root: T) {
        self.root = root;
    }

    pub fn branches(&self) -> &[T] {
        &self.branches
    }

    pub fn with_trap_focus(mut self, trap_focus: bool) -> Self {
        self.trap_focus = trap_focus;
        self
    }

    pub fn with_loop_focus(mut self, loop_focus: bool) -> Self {
        self.loop_focus = loop_focus;
        self
    }

    pub fn with_explicit_return_focus(mut self, target: Option<T>) -> Self {
        self.explicit_return_focus = target;
        self
    }

    pub fn set_trap_focus(&mut self, trap_focus: bool) {
        self.trap_focus = trap_focus;
    }

    pub fn set_loop_focus(&mut self, loop_focus: bool) {
        self.loop_focus = loop_focus;
    }

    pub fn set_explicit_return_focus(&mut self, target: Option<T>) {
        self.explicit_return_focus = target;
    }

    pub fn explicit_return_focus(&self) -> Option<&T> {
        self.explicit_return_focus.as_ref()
    }

    pub fn traps_focus(&self) -> bool {
        self.trap_focus
    }

    pub fn loops_focus(&self) -> bool {
        self.loop_focus
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn is_parent_paused(&self) -> bool {
        self.parent_paused
    }

    pub fn set_autofocus_enabled(&mut self, enabled: bool) {
        self.autofocus_enabled = enabled;
    }

    pub fn autofocus_enabled(&self) -> bool {
        self.autofocus_enabled
    }

    pub fn set_autofocus_target(&mut self, target: Option<T>) {
        self.autofocus_target = target;
    }

    pub fn autofocus_target(&self) -> Option<&T> {
        self.autofocus_target.as_ref()
    }

    pub fn capture_restore_target(&mut self, target: Option<T>) {
        self.restore_focus_to = target;
    }

    pub fn restore_target(&self) -> Option<&T> {
        self.restore_focus_to.as_ref()
    }

    pub fn restore_focus(&self) -> Option<T> {
        self.explicit_return_focus
            .clone()
            .or_else(|| self.restore_focus_to.clone())
            .or_else(|| self.last_focused.clone())
    }

    /// Returns `true` if `active_element` is currently contained inside this focus scope's tree.
    pub fn is_focus_inside_tree(&self, active_element: Option<&T>) -> bool {
        active_element.is_some_and(|node| self.contains(node))
    }

    /// Resolves the return-focus target upon overlay close, distinguishing
    /// `explicit_return_focus` from ambient `focus_still_inside_tree` restoration and
    /// falling back through `restore_focus_to`, bounded [`FocusHistory`], and `last_focused`
    /// while skipping hidden, inert, or disconnected targets via `is_eligible`.
    pub fn resolve_restore_focus(
        &self,
        focus_still_inside_tree: bool,
        history: Option<&FocusHistory<T>>,
        is_eligible: impl Fn(&T) -> bool,
    ) -> Option<T> {
        if let Some(explicit) = &self.explicit_return_focus {
            if is_eligible(explicit) {
                return Some(explicit.clone());
            }
        } else if !focus_still_inside_tree {
            return None;
        }

        if let Some(target) = &self.restore_focus_to
            && is_eligible(target)
        {
            return Some(target.clone());
        }

        if let Some(hist) = history
            && let Some(found) = hist.resolve_focusable(&is_eligible)
        {
            return Some(found.clone());
        }

        if let Some(last) = &self.last_focused
            && is_eligible(last)
        {
            return Some(last.clone());
        }

        None
    }

    pub fn set_opened_without_trigger(&mut self, value: bool) {
        self.opened_without_trigger = value;
    }

    pub fn opened_without_trigger(&self) -> bool {
        self.opened_without_trigger
    }

    pub fn set_upstream_return_target(&mut self, target: Option<T>) {
        self.upstream_return_target = target;
    }

    pub fn upstream_return_target(&self) -> Option<&T> {
        self.upstream_return_target.as_ref()
    }

    /// Resolves the return-focus target upon overlay close using [`CloseFocusLocation`]
    /// and [`FocusReturnMode`] policies via [`FocusReturnCandidates`], falling back to
    /// `last_focused` when ambient restoration is permitted and no higher-priority candidate
    /// is eligible.
    pub fn resolve_restore_focus_with_location<F>(
        &self,
        location: CloseFocusLocation,
        mode: FocusReturnMode,
        before: Option<&T>,
        neighbour: Option<&T>,
        history: Option<&FocusHistory<T>>,
        is_eligible: F,
    ) -> Option<T>
    where
        F: Fn(&T) -> bool,
    {
        if matches!(mode, FocusReturnMode::Never) {
            return None;
        }

        let candidates = FocusReturnCandidates::new()
            .with_explicit(self.explicit_return_focus.clone())
            .with_before(before.cloned())
            .with_upstream(self.upstream_return_target.clone())
            .with_return_trigger(self.restore_focus_to.clone())
            .with_neighbour(neighbour.cloned())
            .with_opened_without_trigger(self.opened_without_trigger);

        if let Some(resolved) = candidates.resolve(location, mode, history, &is_eligible) {
            return Some(resolved);
        }

        if location.allows_restore()
            && let Some(last) = &self.last_focused
            && is_eligible(last)
        {
            return Some(last.clone());
        }

        None
    }

    pub fn last_focused(&self) -> Option<&T> {
        self.last_focused.as_ref()
    }

    pub fn register_branch(&mut self, branch: T) -> bool {
        if self.root == branch || self.branches.iter().any(|candidate| candidate == &branch) {
            return false;
        }

        self.branches.push(branch);
        true
    }

    pub fn unregister_branch(&mut self, branch: &T) -> bool {
        let Some(position) = self
            .branches
            .iter()
            .position(|candidate| candidate == branch)
        else {
            return false;
        };

        self.branches.remove(position);
        true
    }

    pub fn contains(&self, node: &T) -> bool {
        &self.root == node || self.branches.iter().any(|branch| branch == node)
    }

    pub fn activate(&mut self) -> Option<T> {
        self.active = true;
        self.parent_paused = self.trap_focus;

        if !self.autofocus_enabled {
            return None;
        }

        let target = self
            .autofocus_target
            .clone()
            .filter(|node| self.contains(node))
            .or_else(|| self.last_focused.clone())
            .or_else(|| Some(self.root.clone()));

        if let Some(target) = target.clone() {
            self.last_focused = Some(target);
        }

        target
    }

    pub fn deactivate(&mut self) -> Option<T> {
        self.active = false;
        self.parent_paused = false;
        self.restore_focus()
    }

    pub fn focus(&mut self, node: T) -> bool {
        if !self.contains(&node) {
            return false;
        }

        self.last_focused = Some(node);
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FocusGuardSide {
    Before,
    After,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusGuards<T> {
    before: T,
    after: T,
    retain_count: usize,
}

impl<T> FocusGuards<T>
where
    T: PartialEq,
{
    pub const fn new(before: T, after: T) -> Self {
        Self {
            before,
            after,
            retain_count: 0,
        }
    }

    pub fn before(&self) -> &T {
        &self.before
    }

    pub fn after(&self) -> &T {
        &self.after
    }

    pub fn retain_count(&self) -> usize {
        self.retain_count
    }

    pub fn is_installed(&self) -> bool {
        self.retain_count > 0
    }

    pub fn retain(&mut self) -> usize {
        self.retain_count = self.retain_count.saturating_add(1);
        self.retain_count
    }

    pub fn release(&mut self) -> usize {
        self.retain_count = self.retain_count.saturating_sub(1);
        self.retain_count
    }

    pub fn contains(&self, node: &T) -> bool {
        &self.before == node || &self.after == node
    }

    pub fn side_of(&self, node: &T) -> Option<FocusGuardSide> {
        if &self.before == node {
            Some(FocusGuardSide::Before)
        } else if &self.after == node {
            Some(FocusGuardSide::After)
        } else {
            None
        }
    }
}
