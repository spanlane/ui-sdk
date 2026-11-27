//! Borrow-safe 3-phase `Propose -> Veto -> Commit` transition protocol,
//! transition metadata (`ChangeSource`, `ChangeReason`, `ChangeContext`), and
//! cancelable event wrapper (`PreventableEvent`).

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::Cell;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Input modality or programmatic origin that initiated a state transition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChangeSource {
    Mouse,
    Touch,
    Pen,
    Keyboard,
    Virtual,
    #[default]
    Programmatic,
    Agent,
}

/// Semantic reason describing why a transition or dismissal was requested.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChangeReason {
    Activation,
    EscapeKey,
    OutsidePress,
    FocusOut,
    WindowBlur,
    Back,
    Swipe,
    Navigation,
    Selection,
    Input,
    Drag,
    Scrub,
    Reset,
    #[default]
    Programmatic,
    Toggle,
    Open,
    Close,
    Expand,
    Collapse,
    TabChange,
    ValueChange,
    Commit,
    Hover,
    Focus,
    Blur,
}

impl ChangeReason {
    /// Returns `true` when this reason represents an overlay dismissal trigger.
    #[inline]
    pub const fn is_dismissal(self) -> bool {
        matches!(
            self,
            Self::EscapeKey
                | Self::OutsidePress
                | Self::FocusOut
                | Self::WindowBlur
                | Self::Back
                | Self::Swipe
        )
    }
}

/// Explicit per-transition context passed through the `Propose -> Veto -> Commit`
/// pipeline without ambient mutable globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ChangeContext {
    pub reason: ChangeReason,
    pub source: ChangeSource,
    canceled: bool,
    propagation_allowed: bool,
}

impl ChangeContext {
    #[inline]
    pub const fn new(reason: ChangeReason, source: ChangeSource) -> Self {
        Self {
            reason,
            source,
            canceled: false,
            propagation_allowed: false,
        }
    }

    #[inline]
    pub const fn programmatic(reason: ChangeReason) -> Self {
        Self::new(reason, ChangeSource::Programmatic)
    }

    #[inline]
    pub const fn agent(reason: ChangeReason) -> Self {
        Self::new(reason, ChangeSource::Agent)
    }

    /// Cancels the proposed transition during the Veto phase.
    #[inline]
    pub fn cancel(&mut self) {
        self.canceled = true;
    }

    /// Returns `true` if a listener canceled this transition.
    #[inline]
    pub const fn is_canceled(&self) -> bool {
        self.canceled
    }

    /// Marks that the originating input event should continue propagating to
    /// ancestor layers (for example, Escape on an empty combobox).
    #[inline]
    pub fn allow_propagation(&mut self) {
        self.propagation_allowed = true;
    }

    /// Returns `true` if event propagation to parent layers was explicitly allowed.
    #[inline]
    pub const fn is_propagation_allowed(&self) -> bool {
        self.propagation_allowed
    }

    /// Returns `true` if this transition is a dismissal.
    #[inline]
    pub const fn is_dismissal(&self) -> bool {
        self.reason.is_dismissal()
    }
}

/// Cancelable event wrapper with shared interior cancellation flag across clones.
#[derive(Clone, Debug)]
pub struct PreventableEvent<T = ()> {
    payload: T,
    default_prevented: Rc<Cell<bool>>,
}

impl<T> PreventableEvent<T> {
    #[inline]
    pub fn new(payload: T) -> Self {
        Self {
            payload,
            default_prevented: Rc::new(Cell::new(false)),
        }
    }

    #[inline]
    pub fn payload(&self) -> &T {
        &self.payload
    }

    #[inline]
    pub fn into_payload(self) -> T {
        self.payload
    }

    /// Alias for [`Self::payload`] preserving `foundation::shared` ergonomics.
    #[inline]
    pub fn detail(&self) -> &T {
        &self.payload
    }

    /// Alias for [`Self::into_payload`] preserving `foundation::shared` ergonomics.
    #[inline]
    pub fn into_detail(self) -> T {
        self.payload
    }

    #[inline]
    pub fn prevent_default(&self) {
        self.default_prevented.set(true);
    }

    #[inline]
    pub fn is_default_prevented(&self) -> bool {
        self.default_prevented.get()
    }
}

impl PreventableEvent<()> {
    /// Creates an empty non-prevented event with unit payload `()`.
    #[inline]
    pub fn empty() -> Self {
        Self::new(())
    }
}

impl<T: Default> Default for PreventableEvent<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: PartialEq> PartialEq for PreventableEvent<T> {
    fn eq(&self, other: &Self) -> bool {
        self.payload == other.payload
            && self.default_prevented.get() == other.default_prevented.get()
    }
}

impl<T: Eq> Eq for PreventableEvent<T> {}

/// Pure output of Phase 1 (`Propose`): proposed next state payload, deferred
/// side effects to execute after commit, and transition metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionPlan<P, E> {
    pub proposed: P,
    pub effects: Vec<E>,
    pub context: ChangeContext,
}

impl<P, E> TransitionPlan<P, E> {
    #[inline]
    pub fn new(proposed: P, context: ChangeContext) -> Self {
        Self {
            proposed,
            effects: Vec::new(),
            context,
        }
    }

    #[inline]
    pub fn with_effects(proposed: P, effects: Vec<E>, context: ChangeContext) -> Self {
        Self {
            proposed,
            effects,
            context,
        }
    }
}

/// Records the originating `ChangeSource` and `ChangeReason` of a controlled
/// update request so the subsequent parent prop round-trip preserves attribution.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PendingControlled<T> {
    pub value: T,
    pub reason: ChangeReason,
    pub source: ChangeSource,
}

/// Monotonic token returned by [`TransitionGate::begin_ask`] to detect
/// re-entrant superseding writes during the borrow-free Veto callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AskToken {
    ask_epoch: u64,
}

impl AskToken {
    #[inline]
    pub const fn epoch(self) -> u64 {
        self.ask_epoch
    }
}

/// Resolution produced by [`TransitionGate::finish_ask`] in Phase 3 (`Commit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommitDecision<T> {
    /// Uncontrolled transition committed into `TransitionGate::owned`.
    Commit {
        value: T,
        reason: ChangeReason,
        source: ChangeSource,
    },
    /// Controlled transition accepted by listener; parent owns the value and
    /// `pending` retains originating source attribution for the round-trip sync.
    ControlledPending { pending: PendingControlled<T> },
    /// Listener called `ctx.cancel()`; state remained untouched.
    Canceled,
    /// A re-entrant mutation bumped `ask_epoch` while the outer callback ran;
    /// outer transition was dropped to prevent clobbering the inner mutation.
    Superseded,
}

/// Borrow-safe controlled/uncontrolled transition coordinator.
///
/// Hosts execute transitions in 3 phases with zero reactive-signal borrows held
/// across user callbacks:
///
/// 1. **Propose**: Short-lived borrow calls `begin_ask(proposed, &ctx)` and drops
///    the borrow guard immediately.
/// 2. **Veto / Notify**: With no borrows held, host invokes `on_change(&proposed, &mut ctx)`.
/// 3. **Commit**: Short-lived borrow calls `finish_ask(token, proposed, &ctx)` and
///    drops the borrow guard before running side effects.
///
/// ```
/// use core::cell::RefCell;
/// use ui_sdk::kernel::{
///     ChangeContext, ChangeReason, ChangeSource, CommitDecision, TransitionGate,
/// };
///
/// let gate = RefCell::new(TransitionGate::new_uncontrolled(false));
/// let mut ctx = ChangeContext::new(ChangeReason::Toggle, ChangeSource::Keyboard);
///
/// // Phase 1: Propose (short-lived borrow, dropped before callback)
/// let token = gate.borrow_mut().begin_ask(true, &ctx).expect("change proposed");
///
/// // Phase 2: Veto / Notify (callback can safely inspect gate without RefCell panic)
/// assert_eq!(*gate.borrow().value(), false);
///
/// // Phase 3: Commit
/// let decision = gate.borrow_mut().finish_ask(token, true, &ctx);
/// assert!(matches!(decision, CommitDecision::Commit { value: true, .. }));
/// assert_eq!(*gate.borrow().value(), true);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionGate<T> {
    is_controlled: bool,
    owned: T,
    ask_epoch: u64,
    in_flight: Option<T>,
    pending_controlled: Option<PendingControlled<T>>,
}

impl<T: Clone + PartialEq> TransitionGate<T> {
    #[inline]
    pub const fn new_uncontrolled(initial: T) -> Self {
        Self {
            is_controlled: false,
            owned: initial,
            ask_epoch: 0,
            in_flight: None,
            pending_controlled: None,
        }
    }

    #[inline]
    pub const fn new_controlled(initial: T) -> Self {
        Self {
            is_controlled: true,
            owned: initial,
            ask_epoch: 0,
            in_flight: None,
            pending_controlled: None,
        }
    }

    #[inline]
    pub fn set_controlled(&mut self, controlled: bool) {
        self.is_controlled = controlled;
        if !controlled {
            self.pending_controlled = None;
        }
    }

    #[inline]
    pub const fn is_controlled(&self) -> bool {
        self.is_controlled
    }

    #[inline]
    pub const fn value(&self) -> &T {
        &self.owned
    }

    #[inline]
    pub const fn ask_epoch(&self) -> u64 {
        self.ask_epoch
    }

    #[inline]
    pub const fn pending_controlled(&self) -> Option<&PendingControlled<T>> {
        self.pending_controlled.as_ref()
    }

    /// Synchronizes an external controlled prop value into the gate.
    ///
    /// If `external` matches the in-flight `PendingControlled` value, returns
    /// that attribution record so observers see the originating `ChangeSource`
    /// and `ChangeReason`. Any mismatched external override clears stale pending
    /// attribution and bumps `ask_epoch`.
    pub fn sync_controlled(&mut self, external: T) -> Option<PendingControlled<T>> {
        let changed = self.owned != external;
        if changed {
            self.owned = external.clone();
            self.ask_epoch = self.ask_epoch.wrapping_add(1);
            self.in_flight = None;
        }
        match self.pending_controlled.take() {
            Some(pending) if pending.value == external => Some(pending),
            _ => None,
        }
    }

    /// Phase 1 (`Propose`): deduplicates against the current value and any
    /// identical in-flight proposal, bumps `ask_epoch`, and returns an `AskToken`.
    pub fn begin_ask(&mut self, proposed: T, _ctx: &ChangeContext) -> Option<AskToken> {
        if self.owned == proposed {
            return None;
        }
        if self.in_flight.as_ref() == Some(&proposed) {
            return None;
        }
        self.ask_epoch = self.ask_epoch.wrapping_add(1);
        self.in_flight = Some(proposed);
        Some(AskToken {
            ask_epoch: self.ask_epoch,
        })
    }

    /// Phase 3 (`Commit`): finalizes an earlier `begin_ask` token after the
    /// borrow-free Veto callback returns.
    pub fn finish_ask(
        &mut self,
        token: AskToken,
        proposed: T,
        ctx: &ChangeContext,
    ) -> CommitDecision<T> {
        if token.ask_epoch != self.ask_epoch {
            return CommitDecision::Superseded;
        }
        self.in_flight = None;
        if ctx.is_canceled() {
            return CommitDecision::Canceled;
        }
        if self.is_controlled {
            let pending = PendingControlled {
                value: proposed,
                reason: ctx.reason,
                source: ctx.source,
            };
            self.pending_controlled = Some(pending.clone());
            CommitDecision::ControlledPending { pending }
        } else {
            self.owned = proposed.clone();
            CommitDecision::Commit {
                value: proposed,
                reason: ctx.reason,
                source: ctx.source,
            }
        }
    }

    /// Direct programmatic overwrite (e.g. reset) that invalidates any
    /// in-flight outer ask epoch.
    pub fn force_set(&mut self, value: T) {
        self.owned = value;
        self.ask_epoch = self.ask_epoch.wrapping_add(1);
        self.in_flight = None;
        self.pending_controlled = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec;
    use core::cell::RefCell;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct MultiFieldState {
        value: Option<String>,
        open: bool,
        highlighted: Option<String>,
    }

    #[test]
    fn uncontrolled_cancel_leaves_multi_field_state_completely_untouched() {
        let initial = MultiFieldState {
            value: Some(String::from("a")),
            open: true,
            highlighted: Some(String::from("b")),
        };
        let state = RefCell::new(TransitionGate::new_uncontrolled(initial.clone()));
        let proposed = MultiFieldState {
            value: Some(String::from("b")),
            open: false,
            highlighted: None,
        };
        let mut ctx = ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard);

        let token = state
            .borrow_mut()
            .begin_ask(proposed.clone(), &ctx)
            .expect("proposal accepted");

        // Listener reads live state (verifying zero borrows held) and vetoes.
        assert_eq!(state.borrow().value(), &initial);
        ctx.cancel();

        let decision = state.borrow_mut().finish_ask(token, proposed, &ctx);
        assert_eq!(decision, CommitDecision::Canceled);
        assert_eq!(state.borrow().value(), &initial);
    }

    #[test]
    fn reentrant_inner_mutation_supersedes_outer_commit_without_borrow_panic() {
        let gate = RefCell::new(TransitionGate::new_uncontrolled(0i32));
        let outer_ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse);
        let outer_token = gate.borrow_mut().begin_ask(10, &outer_ctx).unwrap();

        // Simulate an on_change listener that re-entrantly mutates the same gate
        // to clamped value 5 while outer_token is in flight.
        let inner_ctx = ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic);
        let inner_token = gate.borrow_mut().begin_ask(5, &inner_ctx).unwrap();
        let inner_decision = gate.borrow_mut().finish_ask(inner_token, 5, &inner_ctx);
        assert_eq!(
            inner_decision,
            CommitDecision::Commit {
                value: 5,
                reason: ChangeReason::Programmatic,
                source: ChangeSource::Programmatic,
            }
        );
        assert_eq!(*gate.borrow().value(), 5);

        // Outer frame resumes and MUST NOT clobber 5 with 10.
        let outer_decision = gate.borrow_mut().finish_ask(outer_token, 10, &outer_ctx);
        assert_eq!(outer_decision, CommitDecision::Superseded);
        assert_eq!(*gate.borrow().value(), 5);
    }

    #[test]
    fn controlled_round_trip_preserves_originating_change_source() {
        let mut gate = TransitionGate::new_controlled(false);
        let ctx = ChangeContext::agent(ChangeReason::Open);

        let token = gate.begin_ask(true, &ctx).unwrap();
        let decision = gate.finish_ask(token, true, &ctx);
        assert_eq!(
            decision,
            CommitDecision::ControlledPending {
                pending: PendingControlled {
                    value: true,
                    reason: ChangeReason::Open,
                    source: ChangeSource::Agent,
                }
            }
        );
        // Controlled mode does NOT mutate owned value prematurely.
        assert_eq!(*gate.value(), false);

        // Parent echoes `true` back on next render; attribution recovers Agent source.
        let attributed = gate.sync_controlled(true).expect("attributed round-trip");
        assert_eq!(attributed.source, ChangeSource::Agent);
        assert_eq!(attributed.reason, ChangeReason::Open);
        assert_eq!(*gate.value(), true);
        assert!(gate.pending_controlled().is_none());
    }

    #[test]
    fn controlled_rejection_clears_stale_pending_when_parent_overrides() {
        let mut gate = TransitionGate::new_controlled(1u32);
        let ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Keyboard);
        let token = gate.begin_ask(2, &ctx).unwrap();
        let _ = gate.finish_ask(token, 2, &ctx);

        // Parent overrides with 99 instead of accepting 2.
        assert!(gate.sync_controlled(99).is_none());
        assert_eq!(*gate.value(), 99);
        assert!(gate.pending_controlled().is_none());
    }

    #[test]
    fn duplicate_in_flight_proposal_is_deduplicated() {
        let mut gate = TransitionGate::new_uncontrolled(false);
        let ctx = ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse);
        let first = gate.begin_ask(true, &ctx);
        assert!(first.is_some());
        // Same value while still in flight is suppressed.
        assert!(gate.begin_ask(true, &ctx).is_none());
    }

    #[test]
    fn dismissal_reason_and_preventable_event_semantics() {
        assert!(ChangeReason::EscapeKey.is_dismissal());
        assert!(ChangeReason::OutsidePress.is_dismissal());
        assert!(ChangeReason::FocusOut.is_dismissal());
        assert!(ChangeReason::WindowBlur.is_dismissal());
        assert!(ChangeReason::Back.is_dismissal());
        assert!(ChangeReason::Swipe.is_dismissal());
        assert!(!ChangeReason::Activation.is_dismissal());
        assert!(!ChangeReason::Selection.is_dismissal());

        let event = PreventableEvent::new("item-1");
        let cloned = event.clone();
        assert!(!event.is_default_prevented());
        cloned.prevent_default();
        assert!(event.is_default_prevented());
        assert_eq!(event.payload(), &"item-1");

        let plan = TransitionPlan::with_effects(true, vec!["focus-content"], ChangeContext::default());
        assert!(plan.proposed);
        assert_eq!(plan.effects, vec!["focus-content"]);
    }
}
