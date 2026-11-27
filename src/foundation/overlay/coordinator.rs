//! Centralized pure-Rust overlay stack, `FloatingTree`, and press-gesture coordinator.
//!
//! Solves remount order-stealing (`ensure_open` vs `open_or_promote`), synchronous Escape
//! dismissal ordering without frame timers, tree-aware branch containment, and outside-press
//! pointer/click race conditions (`PressGestureState`).

use alloc::{
    borrow::ToOwned,
    string::String,
    vec::Vec,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::kernel::ChangeSource;

use super::dismiss::DismissBehavior;

/// Monotonic session identifier assigned whenever an overlay layer opens or is explicitly promoted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct OpenSessionId(u64);

impl OpenSessionId {
    #[inline]
    pub const fn get(self) -> u64 {
        self.0
    }

    #[inline]
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

/// Outside-press dismissal timing policy for an overlay layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum OutsidePressPolicy {
    /// Dismiss immediately on `pointerdown` outside the layer (default).
    #[default]
    Sloppy,
    /// Defer dismissal until the matching outside `click` completes, preventing accidental
    /// dismissal during drags or cancelled taps.
    Intentional,
}

/// Per-layer pointer/click gesture tracking preventing pre-open trailing clicks and
/// inside-started drag releases from erroneously dismissing the overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PressGestureState {
    /// `true` once a `pointerdown` has been observed during the layer's current [`OpenSessionId`].
    pub saw_press_while_open: bool,
    /// `true` when the most recent `pointerdown` started inside this layer or its branches/children.
    pub press_started_inside: bool,
    /// `true` when the single next trailing outside pointer `click` must be absorbed because
    /// the press originated inside the layer (e.g. text-selection drag ending outside).
    pub suppress_next_outside_click: bool,
    /// `true` when the most recent outside `pointerdown` already evaluated a `Sloppy`
    /// dismissal for this layer, preventing double-fire on the trailing `click` if the
    /// consumer called `prevent_default()` during `pointerdown`.
    pub handled_pointer_down_outside: bool,
}

/// Declarative specification for an overlay layer managed by [`OverlayCoordinator`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct OverlayLayerSpec {
    pub id: String,
    pub parent_id: Option<String>,
    pub modal: bool,
    pub dismiss_on_escape: bool,
    pub dismiss_on_outside_press: bool,
    pub outside_press_policy: OutsidePressPolicy,
    pub bubbles_escape: bool,
    pub bubbles_outside_press: bool,
    pub disable_pointer_dismissal: bool,
}

impl OverlayLayerSpec {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            parent_id: None,
            modal: false,
            dismiss_on_escape: true,
            dismiss_on_outside_press: true,
            outside_press_policy: OutsidePressPolicy::Sloppy,
            bubbles_escape: false,
            bubbles_outside_press: false,
            disable_pointer_dismissal: false,
        }
    }

    /// Canonical `AlertDialog` layer preset locking `modal = true` and
    /// `disable_pointer_dismissal = true`.
    pub fn alert_dialog(id: impl Into<String>) -> Self {
        Self::new(id)
            .with_modal(true)
            .with_disable_pointer_dismissal(true)
            .with_dismiss_on_outside_press(false)
    }

    pub fn with_parent(mut self, parent_id: Option<impl Into<String>>) -> Self {
        self.parent_id = parent_id.map(Into::into);
        self
    }

    pub fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn with_dismiss_on_escape(mut self, enabled: bool) -> Self {
        self.dismiss_on_escape = enabled;
        self
    }

    pub fn with_dismiss_on_outside_press(mut self, enabled: bool) -> Self {
        self.dismiss_on_outside_press = enabled;
        self
    }

    pub fn with_outside_press_policy(mut self, policy: OutsidePressPolicy) -> Self {
        self.outside_press_policy = policy;
        self
    }

    pub fn with_bubbles_escape(mut self, bubbles: bool) -> Self {
        self.bubbles_escape = bubbles;
        self
    }

    pub fn with_bubbles_outside_press(mut self, bubbles: bool) -> Self {
        self.bubbles_outside_press = bubbles;
        self
    }

    pub fn with_disable_pointer_dismissal(mut self, disabled: bool) -> Self {
        self.disable_pointer_dismissal = disabled;
        self
    }

    pub fn with_escape_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.dismiss_on_escape = behavior.dismisses();
        self.bubbles_escape = behavior.bubbles();
        self
    }

    #[inline]
    pub const fn escape_behavior(&self) -> DismissBehavior {
        DismissBehavior::from_flags(self.dismiss_on_escape, self.bubbles_escape)
    }

    pub fn with_outside_press_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.dismiss_on_outside_press = behavior.dismisses();
        self.bubbles_outside_press = behavior.bubbles();
        self
    }

    #[inline]
    pub const fn outside_press_behavior(&self) -> DismissBehavior {
        if self.disable_pointer_dismissal {
            DismissBehavior::Ignore
        } else {
            DismissBehavior::from_flags(self.dismiss_on_outside_press, self.bubbles_outside_press)
        }
    }
}

/// Result of evaluating an Escape, `pointerdown`, or outside `click` event against
/// [`OverlayCoordinator`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct OverlayDismissOutcome {
    /// Layer IDs that should be dismissed, ordered topmost-first.
    pub dismissed_layers: Vec<String>,
    /// `true` when the input event was consumed by the overlay stack.
    pub consumed: bool,
    /// `true` when a trailing outside pointer click was absorbed due to a pre-open press
    /// or inside-started drag.
    pub suppressed: bool,
}

impl OverlayDismissOutcome {
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.dismissed_layers.is_empty()
    }

    #[inline]
    pub fn should_dismiss(&self, layer_id: &str) -> bool {
        self.dismissed_layers.iter().any(|id| id == layer_id)
    }

    #[inline]
    pub fn dismissed_layers(&self) -> &[String] {
        &self.dismissed_layers
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
struct ManagedOverlayLayer {
    spec: OverlayLayerSpec,
    open_order: u64,
    session_id: OpenSessionId,
    branches: Vec<String>,
    press_gesture: PressGestureState,
}

/// Pure-Rust coordinator tracking open overlay layers by monotonic `open_order`,
/// parent-child `FloatingTree` topology, branches, and per-layer press gestures.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct OverlayCoordinator {
    next_open_order: u64,
    next_session_id: u64,
    escape_epoch: u64,
    consumed_escape_epoch: Option<u64>,
    layers: Vec<ManagedOverlayLayer>,
}

impl Default for OverlayCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayCoordinator {
    pub const fn new() -> Self {
        Self {
            next_open_order: 1,
            next_session_id: 1,
            escape_epoch: 1,
            consumed_escape_epoch: None,
            layers: Vec::new(),
        }
    }

    /// Advances the synchronous Escape event epoch and clears any prior epoch's consumption flag.
    pub fn begin_escape_event(&mut self) -> u64 {
        self.escape_epoch = self.escape_epoch.wrapping_add(1).max(1);
        self.consumed_escape_epoch = None;
        self.escape_epoch
    }

    #[inline]
    pub const fn current_escape_epoch(&self) -> u64 {
        self.escape_epoch
    }

    /// Marks the current Escape event epoch as consumed, returning that epoch.
    pub fn mark_escape_consumed(&mut self) -> u64 {
        self.consumed_escape_epoch = Some(self.escape_epoch);
        self.escape_epoch
    }

    /// Returns `true` when the current Escape event epoch has already been consumed.
    #[inline]
    pub const fn is_escape_consumed(&self) -> bool {
        match self.consumed_escape_epoch {
            Some(epoch) => epoch == self.escape_epoch,
            None => false,
        }
    }

    /// Unconditionally clears Escape consumption for the current epoch.
    pub fn reset_escape_consumed(&mut self) {
        self.consumed_escape_epoch = None;
    }

    /// Clears Escape consumption only if the active consumed epoch still matches `epoch`.
    pub fn reset_escape_consumed_if_epoch(&mut self, epoch: u64) -> bool {
        if self.consumed_escape_epoch == Some(epoch) {
            self.consumed_escape_epoch = None;
            true
        } else {
            false
        }
    }

    fn alloc_order(&mut self) -> u64 {
        let order = self.next_open_order;
        self.next_open_order = self.next_open_order.saturating_add(1);
        order
    }

    fn alloc_session(&mut self) -> OpenSessionId {
        let id = OpenSessionId(self.next_session_id);
        self.next_session_id = self.next_session_id.saturating_add(1);
        id
    }

    /// Opens a layer or explicitly promotes an existing layer to the top of the stack
    /// with a fresh `open_order` and [`OpenSessionId`].
    ///
    /// Preserves registered branches while resetting [`PressGestureState`] for the new session.
    pub fn open_or_promote(&mut self, spec: OverlayLayerSpec) -> OpenSessionId {
        if spec.id.is_empty() {
            return OpenSessionId(0);
        }

        let open_order = self.alloc_order();
        let session_id = self.alloc_session();

        let preserved_branches = if let Some(pos) = self.layers.iter().position(|l| l.spec.id == spec.id) {
            self.layers.remove(pos).branches
        } else {
            Vec::new()
        };

        self.layers.push(ManagedOverlayLayer {
            spec,
            open_order,
            session_id,
            branches: preserved_branches,
            press_gesture: PressGestureState::default(),
        });

        session_id
    }

    /// Ensures a layer is open without promoting its `open_order` if it is already registered.
    ///
    /// Prevents a re-rendering or remounting parent layer (e.g. a `Dialog`) from stealing
    /// topmost order away from a newer child overlay (e.g. a `Popover` or `Select`).
    pub fn ensure_open(&mut self, spec: OverlayLayerSpec) -> OpenSessionId {
        if spec.id.is_empty() {
            return OpenSessionId(0);
        }

        if let Some(existing) = self.layers.iter_mut().find(|l| l.spec.id == spec.id) {
            existing.spec = spec;
            return existing.session_id;
        }

        let open_order = self.alloc_order();
        let session_id = self.alloc_session();

        self.layers.push(ManagedOverlayLayer {
            spec,
            open_order,
            session_id,
            branches: Vec::new(),
            press_gesture: PressGestureState::default(),
        });

        session_id
    }

    /// Ensures `layer_id` is registered without disturbing `open_order` or overwriting an
    /// existing layer's [`OverlayLayerSpec`].
    pub fn ensure_registered(&mut self, layer_id: &str) -> OpenSessionId {
        if layer_id.is_empty() {
            return OpenSessionId(0);
        }

        if let Some(existing) = self.layers.iter().find(|l| l.spec.id == layer_id) {
            return existing.session_id;
        }

        let open_order = self.alloc_order();
        let session_id = self.alloc_session();
        self.layers.push(ManagedOverlayLayer {
            spec: OverlayLayerSpec::new(layer_id),
            open_order,
            session_id,
            branches: Vec::new(),
            press_gesture: PressGestureState::default(),
        });

        session_id
    }

    /// Promotes an existing layer to the top of the stack while preserving its existing
    /// [`OverlayLayerSpec`] and registered branches, or opens a default spec if absent.
    pub fn promote_or_open(&mut self, layer_id: &str) -> OpenSessionId {
        if layer_id.is_empty() {
            return OpenSessionId(0);
        }

        if let Some(pos) = self.layers.iter().position(|l| l.spec.id == layer_id) {
            let existing = self.layers.remove(pos);
            let open_order = self.alloc_order();
            let session_id = self.alloc_session();
            self.layers.push(ManagedOverlayLayer {
                spec: existing.spec,
                open_order,
                session_id,
                branches: existing.branches,
                press_gesture: PressGestureState::default(),
            });
            return session_id;
        }

        self.open_or_promote(OverlayLayerSpec::new(layer_id))
    }

    /// Closes and removes `layer_id` from the active stack.
    pub fn close_layer(&mut self, layer_id: &str) -> bool {
        let before = self.layers.len();
        self.layers.retain(|l| l.spec.id != layer_id);
        self.layers.len() != before
    }

    /// Renames `old_id` to `new_id` in place without disturbing `open_order`, `session_id`,
    /// `branches`, or `press_gesture`, updating any children pointing to `old_id`.
    pub fn rename_layer(&mut self, old_id: &str, new_id: impl Into<String>) -> bool {
        let new_id = new_id.into();
        if new_id.is_empty() {
            return if old_id.is_empty() {
                false
            } else {
                self.close_layer(old_id)
            };
        }
        if old_id == new_id {
            return self.layers.iter().any(|l| l.spec.id == old_id);
        }

        let Some(old_pos) = self.layers.iter().position(|l| l.spec.id == old_id) else {
            return false;
        };

        if self.layers.iter().any(|l| l.spec.id == new_id) {
            let removed = self.layers.remove(old_pos);
            if let Some(target) = self.layers.iter_mut().find(|l| l.spec.id == new_id) {
                for branch in removed.branches {
                    if branch != new_id && !target.branches.iter().any(|b| b == &branch) {
                        target.branches.push(branch);
                    }
                }
            }
        } else {
            self.layers[old_pos].spec.id = new_id.clone();
        }

        for layer in &mut self.layers {
            if layer.spec.parent_id.as_deref() == Some(old_id) {
                layer.spec.parent_id = Some(new_id.clone());
            }
        }

        true
    }

    /// Registers an auxiliary DOM branch ID as logically inside `layer_id`.
    pub fn register_branch(&mut self, layer_id: &str, branch_id: impl Into<String>) -> bool {
        let branch_id = branch_id.into();
        if branch_id.is_empty() || branch_id == layer_id {
            return false;
        }
        let Some(layer) = self.layers.iter_mut().find(|l| l.spec.id == layer_id) else {
            return false;
        };
        if layer.branches.iter().any(|b| b == &branch_id) {
            return false;
        }
        layer.branches.push(branch_id);
        true
    }

    /// Unregisters an auxiliary branch ID from `layer_id`.
    pub fn unregister_branch(&mut self, layer_id: &str, branch_id: &str) -> bool {
        let Some(layer) = self.layers.iter_mut().find(|l| l.spec.id == layer_id) else {
            return false;
        };
        let Some(pos) = layer.branches.iter().position(|b| b == branch_id) else {
            return false;
        };
        layer.branches.remove(pos);
        true
    }

    /// Returns `true` when `layer_id` is the topmost active layer, or when the stack is empty
    /// (preserving compatibility with standalone / unstacked overlay checks).
    pub fn is_topmost(&self, layer_id: &str) -> bool {
        match self.layers.last() {
            None => true,
            Some(top) => top.spec.id == layer_id,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.layers.len()
    }

    /// Returns a bottom-to-top snapshot of active overlay layer IDs ordered by `open_order`.
    pub fn active_layers_snapshot(&self) -> Vec<String> {
        self.layers.iter().map(|l| l.spec.id.clone()).collect()
    }

    pub fn session_id(&self, layer_id: &str) -> Option<OpenSessionId> {
        self.layers
            .iter()
            .find(|l| l.spec.id == layer_id)
            .map(|l| l.session_id)
    }

    pub fn open_order(&self, layer_id: &str) -> Option<u64> {
        self.layers
            .iter()
            .find(|l| l.spec.id == layer_id)
            .map(|l| l.open_order)
    }

    pub fn press_gesture(&self, layer_id: &str) -> Option<PressGestureState> {
        self.layers
            .iter()
            .find(|l| l.spec.id == layer_id)
            .map(|l| l.press_gesture)
    }

    pub fn spec(&self, layer_id: &str) -> Option<&OverlayLayerSpec> {
        self.layers
            .iter()
            .find(|l| l.spec.id == layer_id)
            .map(|l| &l.spec)
    }

    /// Returns `true` if `ancestor_id` is an ancestor of `candidate_id` via `parent_id` links.
    pub fn is_ancestor_of(&self, ancestor_id: &str, candidate_id: &str) -> bool {
        if ancestor_id == candidate_id {
            return false;
        }
        let mut cursor = self
            .layers
            .iter()
            .find(|l| l.spec.id == candidate_id)
            .and_then(|l| l.spec.parent_id.as_deref());

        let mut remaining = self.layers.len();
        while let Some(parent) = cursor {
            if parent == ancestor_id {
                return true;
            }
            if remaining == 0 {
                break;
            }
            remaining -= 1;
            cursor = self
                .layers
                .iter()
                .find(|l| l.spec.id == parent)
                .and_then(|l| l.spec.parent_id.as_deref());
        }
        false
    }

    /// Returns `true` when `layer_id` currently has at least one open descendant in the tree.
    pub fn has_blocking_child(&self, layer_id: &str) -> bool {
        self.layers
            .iter()
            .any(|candidate| self.is_ancestor_of(layer_id, &candidate.spec.id))
    }

    /// Returns `true` when `target` matches `layer_id`, one of its branches, or any active
    /// descendant layer (or branch) in its subtree.
    pub fn contains_in_tree(&self, layer_id: &str, target: &str) -> bool {
        let Some(root) = self.layers.iter().find(|l| l.spec.id == layer_id) else {
            return false;
        };
        if root.spec.id == target || root.branches.iter().any(|b| b == target) {
            return true;
        }
        self.layers.iter().any(|candidate| {
            self.is_ancestor_of(layer_id, &candidate.spec.id)
                && (candidate.spec.id == target
                    || candidate.branches.iter().any(|b| b == target))
        })
    }

    /// Returns `true` when any ID in `path_ids` matches `layer_id`, one of its branches, or
    /// any active descendant layer (or branch) in its subtree.
    pub fn contains_path_in_tree(&self, layer_id: &str, path_ids: &[String]) -> bool {
        path_ids
            .iter()
            .any(|id| self.contains_in_tree(layer_id, id.as_str()))
    }

    /// Evaluates a synchronous Escape keydown against the topmost layer (and optionally
    /// bubbling parent layers when `bubbles_escape` is enabled).
    pub fn handle_escape(&mut self) -> OverlayDismissOutcome {
        let Some(top) = self.layers.last() else {
            return OverlayDismissOutcome::default();
        };

        let mut dismissed_layers = Vec::new();
        let mut consumed = false;

        let mut current_id = Some(top.spec.id.clone());
        let mut remaining = self.layers.len();

        while let Some(id) = current_id {
            let Some(layer) = self.layers.iter().find(|l| l.spec.id == id) else {
                break;
            };

            if layer.spec.dismiss_on_escape {
                dismissed_layers.push(layer.spec.id.clone());
                consumed = true;
            } else if layer.spec.modal && !layer.spec.bubbles_escape {
                consumed = true;
                break;
            }

            if !layer.spec.bubbles_escape || remaining == 0 {
                break;
            }
            remaining -= 1;
            current_id = layer.spec.parent_id.clone();
        }

        OverlayDismissOutcome {
            dismissed_layers,
            consumed,
            suppressed: false,
        }
    }

    /// Records a `pointerdown` target across active layers and evaluates `Sloppy`
    /// outside-press dismissals for the topmost layer (and bubbling ancestors).
    pub fn handle_pointer_down(&mut self, target: Option<&str>) -> OverlayDismissOutcome {
        self.handle_pointer_down_impl(|coord, layer_id| {
            target.is_some_and(|t| coord.contains_in_tree(layer_id, t))
        })
    }

    /// Records a `pointerdown` DOM composed path (`path_ids`) across active layers and
    /// evaluates `Sloppy` outside-press dismissals for the topmost layer (and bubbling ancestors).
    pub fn handle_pointer_down_path(&mut self, path_ids: &[String]) -> OverlayDismissOutcome {
        self.handle_pointer_down_impl(|coord, layer_id| {
            coord.contains_path_in_tree(layer_id, path_ids)
        })
    }

    fn handle_pointer_down_impl(
        &mut self,
        is_inside_fn: impl Fn(&Self, &str) -> bool,
    ) -> OverlayDismissOutcome {
        if self.layers.is_empty() {
            return OverlayDismissOutcome::default();
        }

        // Compute tree containment for every active layer before mutating gesture states.
        let containment: Vec<bool> = self
            .layers
            .iter()
            .map(|layer| is_inside_fn(self, &layer.spec.id))
            .collect();

        for (layer, &is_inside) in self.layers.iter_mut().zip(containment.iter()) {
            layer.press_gesture.saw_press_while_open = true;
            layer.press_gesture.press_started_inside = is_inside;
            layer.press_gesture.suppress_next_outside_click = is_inside;
            layer.press_gesture.handled_pointer_down_outside = false;
        }

        let top_idx = self.layers.len() - 1;
        if containment[top_idx] {
            return OverlayDismissOutcome::default();
        }

        let top = &self.layers[top_idx];
        if top.spec.disable_pointer_dismissal {
            return OverlayDismissOutcome {
                dismissed_layers: Vec::new(),
                consumed: top.spec.modal,
                suppressed: false,
            };
        }

        let mut dismissed_layers = Vec::new();
        let mut consumed = false;
        let mut current_id = Some(top.spec.id.clone());
        let mut remaining = self.layers.len();

        while let Some(id) = current_id {
            let Some(layer) = self.layers.iter().find(|l| l.spec.id == id) else {
                break;
            };
            if is_inside_fn(self, &layer.spec.id) {
                break;
            }
            if layer.spec.disable_pointer_dismissal {
                if layer.spec.modal {
                    consumed = true;
                }
                break;
            }
            if layer.spec.dismiss_on_outside_press {
                if layer.spec.outside_press_policy == OutsidePressPolicy::Sloppy {
                    dismissed_layers.push(layer.spec.id.clone());
                    consumed = true;
                } else if layer.spec.modal {
                    consumed = true;
                }
            } else if layer.spec.modal && !layer.spec.bubbles_outside_press {
                consumed = true;
            }
            if !layer.spec.bubbles_outside_press || remaining == 0 {
                break;
            }
            remaining -= 1;
            current_id = layer.spec.parent_id.clone();
        }

        if !dismissed_layers.is_empty() {
            for layer in &mut self.layers {
                if dismissed_layers.iter().any(|id| id == &layer.spec.id) {
                    layer.press_gesture.handled_pointer_down_outside = true;
                }
            }
            // If topmost was a Sloppy layer or an ancestor was dismissed via DeferOtherwiseIgnore
            // on pointerdown, mark topmost so a trailing pointer click does not double-fire.
            if self.layers[top_idx].spec.outside_press_policy == OutsidePressPolicy::Sloppy
                || !self.layers[top_idx].spec.dismiss_on_outside_press
            {
                self.layers[top_idx]
                    .press_gesture
                    .handled_pointer_down_outside = true;
            }
        }

        OverlayDismissOutcome {
            consumed,
            dismissed_layers,
            suppressed: false,
        }
    }

    /// Evaluates an outside `click` event against [`PressGestureState`] and the topmost layer.
    ///
    /// - Trailing pointer clicks (`Mouse`/`Touch`/`Pen`) from a `pointerdown` before
    ///   [`OpenSessionId`] began (`saw_press_while_open == false`) are ignored (`suppressed = true`).
    /// - A single trailing outside pointer click after an inside-started press
    ///   (`press_started_inside` -> `suppress_next_outside_click`) is absorbed once and cleared.
    /// - Trailing pointer clicks after an outside `Sloppy` `pointerdown` that already handled
    ///   dismissal (`handled_pointer_down_outside == true`) are absorbed to prevent double-fire.
    /// - Press-less virtual/keyboard clicks (`ChangeSource::Keyboard` / `ChangeSource::Virtual`)
    ///   bypass the `saw_press_while_open` requirement and dismiss immediately.
    pub fn handle_outside_click(
        &mut self,
        target: Option<&str>,
        source: ChangeSource,
    ) -> OverlayDismissOutcome {
        self.handle_outside_click_impl(
            |coord, layer_id| target.is_some_and(|t| coord.contains_in_tree(layer_id, t)),
            source,
        )
    }

    /// Evaluates an outside `click` event using a DOM composed path (`path_ids`).
    pub fn handle_outside_click_path(
        &mut self,
        path_ids: &[String],
        source: ChangeSource,
    ) -> OverlayDismissOutcome {
        self.handle_outside_click_impl(
            |coord, layer_id| coord.contains_path_in_tree(layer_id, path_ids),
            source,
        )
    }

    fn handle_outside_click_impl(
        &mut self,
        is_inside_fn: impl Fn(&Self, &str) -> bool,
        source: ChangeSource,
    ) -> OverlayDismissOutcome {
        if self.layers.is_empty() {
            return OverlayDismissOutcome::default();
        }

        let top_idx = self.layers.len() - 1;
        let top_id = self.layers[top_idx].spec.id.clone();

        let is_inside_top = is_inside_fn(self, &top_id);
        if is_inside_top {
            let containment: Vec<bool> = self
                .layers
                .iter()
                .map(|layer| is_inside_fn(self, &layer.spec.id))
                .collect();
            for (layer, &inside) in self.layers.iter_mut().zip(containment.iter()) {
                if inside {
                    layer.press_gesture = PressGestureState::default();
                }
            }
            return OverlayDismissOutcome::default();
        }

        let is_pointer = matches!(
            source,
            ChangeSource::Mouse | ChangeSource::Touch | ChangeSource::Pen
        );

        let gesture = self.layers[top_idx].press_gesture;
        if is_pointer {
            if gesture.handled_pointer_down_outside || gesture.suppress_next_outside_click {
                self.layers[top_idx].press_gesture = PressGestureState::default();
                return OverlayDismissOutcome {
                    dismissed_layers: Vec::new(),
                    consumed: true,
                    suppressed: true,
                };
            }
            if !gesture.saw_press_while_open {
                return OverlayDismissOutcome {
                    dismissed_layers: Vec::new(),
                    consumed: false,
                    suppressed: true,
                };
            }
        }

        self.layers[top_idx].press_gesture = PressGestureState::default();

        let top = &self.layers[top_idx];
        if top.spec.disable_pointer_dismissal {
            return OverlayDismissOutcome {
                dismissed_layers: Vec::new(),
                consumed: top.spec.modal,
                suppressed: false,
            };
        }

        let mut dismissed_layers = Vec::new();
        let mut consumed = false;
        let mut current_id = Some(top_id);
        let mut remaining = self.layers.len();

        while let Some(id) = current_id {
            let Some(layer) = self.layers.iter().find(|l| l.spec.id == id) else {
                break;
            };
            if is_inside_fn(self, &layer.spec.id) {
                break;
            }
            if layer.spec.disable_pointer_dismissal {
                if layer.spec.modal {
                    consumed = true;
                }
                break;
            }
            if layer.spec.dismiss_on_outside_press {
                dismissed_layers.push(layer.spec.id.to_owned());
                consumed = true;
            } else if layer.spec.modal && !layer.spec.bubbles_outside_press {
                consumed = true;
            }
            if !layer.spec.bubbles_outside_press || remaining == 0 {
                break;
            }
            remaining -= 1;
            current_id = layer.spec.parent_id.clone();
        }

        OverlayDismissOutcome {
            consumed,
            dismissed_layers,
            suppressed: false,
        }
    }
}
