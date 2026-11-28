//! Borrow-safe 3-phase `Propose -> Veto -> Commit` transition protocol,
//! transition metadata (`ChangeSource`, `ChangeReason`, `ChangeContext`),
//! controlled synchronization outcomes (`ControlledSync`), and cancelable
//! event wrappers (`PreventableEvent`, `ChangeEvent`).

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

    /// Returns `true` when this reason represents an explicit user dismiss
    /// gesture (`EscapeKey`, `OutsidePress`, `Back`, or `Swipe`), excluding
    /// passive focus/window blur transitions.
    #[inline]
    pub const fn is_dismiss_attempt(self) -> bool {
        matches!(
            self,
            Self::EscapeKey | Self::OutsidePress | Self::Back | Self::Swipe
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

    /// Derives a cascaded transition context with a new `reason` while
    /// preserving `self.source` (so `ChangeSource::Agent` propagates across
    /// dependent transitions) and resetting `canceled` and
    /// `propagation_allowed` to `false`.
    #[inline]
    pub const fn cascade(self, reason: ChangeReason) -> Self {
        Self {
            reason,
            source: self.source,
            canceled: false,
            propagation_allowed: false,
        }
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

/// Owned, clone-shared transition event wrapper for host callbacks that take
/// owned event payloads instead of `&mut ChangeContext`.
///
/// Mirrors [`PreventableEvent`] by backing `canceled` and `propagation_allowed`
/// with `Rc<Cell<bool>>` so mutations on cloned handles remain visible to the
/// caller, while [`ChangeContext`] stays `Copy + Send + Sync`.
#[derive(Clone, Debug)]
pub struct ChangeEvent<T> {
    value: T,
    reason: ChangeReason,
    source: ChangeSource,
    canceled: Rc<Cell<bool>>,
    propagation_allowed: Rc<Cell<bool>>,
}

impl<T> ChangeEvent<T> {
    /// Creates a new [`ChangeEvent`] carrying `value` and initialized from `ctx`.
    #[inline]
    pub fn new(value: T, ctx: ChangeContext) -> Self {
        Self {
            value,
            reason: ctx.reason,
            source: ctx.source,
            canceled: Rc::new(Cell::new(ctx.is_canceled())),
            propagation_allowed: Rc::new(Cell::new(ctx.is_propagation_allowed())),
        }
    }

    /// Returns a reference to the proposed value carried by this event.
    #[inline]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Consumes the event and returns the owned proposed value.
    #[inline]
    pub fn into_value(self) -> T {
        self.value
    }

    /// Returns the semantic [`ChangeReason`] for this transition.
    #[inline]
    pub const fn reason(&self) -> ChangeReason {
        self.reason
    }

    /// Returns the originating [`ChangeSource`] for this transition.
    #[inline]
    pub const fn source(&self) -> ChangeSource {
        self.source
    }

    /// Cancels the proposed transition across all clones of this event.
    #[inline]
    pub fn cancel(&self) {
        self.canceled.set(true);
    }

    /// Returns `true` if any clone of this event called [`Self::cancel`].
    #[inline]
    pub fn is_canceled(&self) -> bool {
        self.canceled.get()
    }

    /// Marks that the originating input event should continue propagating to
    /// ancestor layers across all clones of this event.
    #[inline]
    pub fn allow_propagation(&self) {
        self.propagation_allowed.set(true);
    }

    /// Returns `true` if any clone of this event called
    /// [`Self::allow_propagation`].
    #[inline]
    pub fn is_propagation_allowed(&self) -> bool {
        self.propagation_allowed.get()
    }

    /// Returns `true` when this event's reason is an explicit dismiss attempt
    /// (delegates to [`ChangeReason::is_dismiss_attempt`]).
    #[inline]
    pub const fn is_dismissal(&self) -> bool {
        self.reason.is_dismiss_attempt()
    }

    /// Materializes the current `canceled` and `propagation_allowed` state into
    /// a `Copy + Send + Sync` [`ChangeContext`].
    #[inline]
    pub fn to_context(&self) -> ChangeContext {
        ChangeContext {
            reason: self.reason,
            source: self.source,
            canceled: self.canceled.get(),
            propagation_allowed: self.propagation_allowed.get(),
        }
    }
}

impl<T: PartialEq> PartialEq for ChangeEvent<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.reason == other.reason
            && self.source == other.source
            && self.canceled.get() == other.canceled.get()
            && self.propagation_allowed.get() == other.propagation_allowed.get()
    }
}

impl<T: Eq> Eq for ChangeEvent<T> {}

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

/// Outcome of synchronizing an external controlled value into a
/// [`TransitionGate`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ControlledSync<T> {
    /// External value matched `TransitionGate::value()`; no state changed and
    /// any active [`PendingControlled`] record was preserved.
    Unchanged,
    /// External value changed and matched either the active
    /// [`PendingControlled`] record or the top in-flight proposal, preserving
    /// its originating [`ChangeSource`] and [`ChangeReason`].
    Attributed(PendingControlled<T>),
    /// External value changed to a value not matching the pending or top
    /// in-flight proposal.
    ExternalUpdate,
}

impl<T> ControlledSync<T> {
    /// Returns `true` when the gate's owned value changed (`Attributed` or
    /// `ExternalUpdate`).
    #[inline]
    pub const fn changed(&self) -> bool {
        !matches!(self, Self::Unchanged)
    }

    /// Returns a reference to the attributed [`PendingControlled`] record if
    /// this outcome is [`Self::Attributed`].
    #[inline]
    pub const fn attributed(&self) -> Option<&PendingControlled<T>> {
        match self {
            Self::Attributed(pending) => Some(pending),
            Self::Unchanged | Self::ExternalUpdate => None,
        }
    }

    /// Consumes this outcome and returns the attributed [`PendingControlled`]
    /// record if this outcome is [`Self::Attributed`].
    #[inline]
    pub fn into_attributed(self) -> Option<PendingControlled<T>> {
        match self {
            Self::Attributed(pending) => Some(pending),
            Self::Unchanged | Self::ExternalUpdate => None,
        }
    }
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

#[derive(Clone, Debug, PartialEq, Eq)]
struct InFlightFrame<T> {
    ask_epoch: u64,
    value: T,
    reason: ChangeReason,
    source: ChangeSource,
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
    in_flight: Vec<InFlightFrame<T>>,
    pending_controlled: Option<PendingControlled<T>>,
    pending_controlled_epoch: Option<u64>,
}

impl<T> TransitionGate<T> {
    #[inline]
    pub const fn new_uncontrolled(initial: T) -> Self {
        Self {
            is_controlled: false,
            owned: initial,
            ask_epoch: 0,
            in_flight: Vec::new(),
            pending_controlled: None,
            pending_controlled_epoch: None,
        }
    }

    #[inline]
    pub const fn new_controlled(initial: T) -> Self {
        Self {
            is_controlled: true,
            owned: initial,
            ask_epoch: 0,
            in_flight: Vec::new(),
            pending_controlled: None,
            pending_controlled_epoch: None,
        }
    }

    #[inline]
    pub fn set_controlled(&mut self, controlled: bool) {
        self.is_controlled = controlled;
        if !controlled {
            self.pending_controlled = None;
            self.pending_controlled_epoch = None;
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

    /// Returns the active [`PendingControlled`] record iff it belongs to
    /// `token` and no subsequent ask, sync, cancel, or overwrite has bumped
    /// `ask_epoch`.
    #[inline]
    pub const fn pending_controlled_for(&self, token: AskToken) -> Option<&PendingControlled<T>> {
        match self.pending_controlled_epoch {
            Some(epoch) if epoch == token.ask_epoch && self.ask_epoch == token.ask_epoch => {
                self.pending_controlled.as_ref()
            }
            _ => None,
        }
    }

    /// Clears and returns any active [`PendingControlled`] attribution record.
    #[inline]
    pub fn clear_pending_controlled(&mut self) -> Option<PendingControlled<T>> {
        self.pending_controlled_epoch = None;
        self.pending_controlled.take()
    }

    /// Returns `true` while one or more `begin_ask` frames are awaiting
    /// `finish_ask`.
    #[inline]
    pub fn is_in_flight(&self) -> bool {
        !self.in_flight.is_empty()
    }

    /// Phase 1 (`Propose`) using a custom equality comparator `eq`.
    ///
    /// Deduplicates an echo against the active top in-flight frame first
    /// (without bumping `ask_epoch`), then checks against `self.owned`
    /// (bumping `ask_epoch` when a nested ask clamps back to `self.owned` so
    /// outer in-flight asks are superseded).
    pub fn begin_ask_by(
        &mut self,
        proposed: T,
        ctx: &ChangeContext,
        mut eq: impl FnMut(&T, &T) -> bool,
    ) -> Option<AskToken> {
        if let Some(frame) = self.in_flight.last() {
            if eq(&frame.value, &proposed) {
                return None;
            }
        }
        if eq(&self.owned, &proposed) {
            if !self.in_flight.is_empty() {
                self.ask_epoch = self.ask_epoch.wrapping_add(1);
            }
            return None;
        }
        self.ask_epoch = self.ask_epoch.wrapping_add(1);
        let ask_epoch = self.ask_epoch;
        self.in_flight.push(InFlightFrame {
            ask_epoch,
            value: proposed,
            reason: ctx.reason,
            source: ctx.source,
        });
        Some(AskToken { ask_epoch })
    }

    /// Synchronizes an external controlled prop value into the gate using a
    /// custom equality comparator `eq`, returning a [`ControlledSync`] outcome
    /// that distinguishes unchanged re-renders, attributed round-trips, and
    /// external overrides.
    ///
    /// When `eq(&self.owned, &external)` is `true`, any existing
    /// `pending_controlled` record and epoch are preserved untouched so
    /// unrelated re-renders do not wipe source attribution or refusal timers.
    pub fn sync_controlled_outcome_by(
        &mut self,
        external: T,
        mut eq: impl FnMut(&T, &T) -> bool,
    ) -> ControlledSync<T> {
        if eq(&self.owned, &external) {
            return ControlledSync::Unchanged;
        }
        let sync_pending = if self
            .in_flight
            .last()
            .is_some_and(|frame| eq(&frame.value, &external))
        {
            self.in_flight.pop().map(|frame| PendingControlled {
                value: frame.value,
                reason: frame.reason,
                source: frame.source,
            })
        } else {
            None
        };
        self.owned = external;
        self.ask_epoch = self.ask_epoch.wrapping_add(1);
        self.in_flight.clear();
        self.pending_controlled_epoch = None;
        match self.pending_controlled.take() {
            Some(pending) if eq(&pending.value, &self.owned) => {
                ControlledSync::Attributed(pending)
            }
            _ => match sync_pending {
                Some(pending) => ControlledSync::Attributed(pending),
                None => ControlledSync::ExternalUpdate,
            },
        }
    }

    /// Synchronizes an external controlled prop value into the gate using a
    /// custom equality comparator `eq`, returning the attributed
    /// [`PendingControlled`] record if matched.
    #[inline]
    pub fn sync_controlled_by(
        &mut self,
        external: T,
        eq: impl FnMut(&T, &T) -> bool,
    ) -> Option<PendingControlled<T>> {
        self.sync_controlled_outcome_by(external, eq)
            .into_attributed()
    }

    /// Direct programmatic overwrite (e.g. reset) that invalidates any
    /// in-flight outer ask epoch and clears pending controlled attribution.
    pub fn force_set(&mut self, value: T) {
        self.owned = value;
        self.ask_epoch = self.ask_epoch.wrapping_add(1);
        self.in_flight.clear();
        self.pending_controlled = None;
        self.pending_controlled_epoch = None;
    }
}

impl<T: Clone> TransitionGate<T> {
    /// Phase 3 (`Commit`): finalizes an earlier `begin_ask` token after the
    /// borrow-free Veto callback returns.
    pub fn finish_ask(
        &mut self,
        token: AskToken,
        proposed: T,
        ctx: &ChangeContext,
    ) -> CommitDecision<T> {
        let Some(pos) = self
            .in_flight
            .iter()
            .rposition(|frame| frame.ask_epoch == token.ask_epoch)
        else {
            return CommitDecision::Superseded;
        };
        self.in_flight.truncate(pos);
        if token.ask_epoch != self.ask_epoch {
            return CommitDecision::Superseded;
        }
        if ctx.is_canceled() {
            self.pending_controlled = None;
            self.pending_controlled_epoch = None;
            return CommitDecision::Canceled;
        }
        if self.is_controlled {
            let pending = PendingControlled {
                value: proposed,
                reason: ctx.reason,
                source: ctx.source,
            };
            self.pending_controlled = Some(pending.clone());
            self.pending_controlled_epoch = Some(token.ask_epoch);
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
}

impl<T: PartialEq> TransitionGate<T> {
    /// Phase 1 (`Propose`): deduplicates against the current value and any
    /// identical top in-flight proposal, bumps `ask_epoch`, and returns an
    /// `AskToken`.
    #[inline]
    pub fn begin_ask(&mut self, proposed: T, ctx: &ChangeContext) -> Option<AskToken> {
        self.begin_ask_by(proposed, ctx, PartialEq::eq)
    }

    /// Synchronizes an external controlled prop value into the gate.
    ///
    /// If `external` matches the in-flight `PendingControlled` value or active
    /// top in-flight proposal, returns that attribution record so observers see
    /// the originating `ChangeSource` and `ChangeReason`. Unchanged re-renders
    /// preserve pending attribution; mismatched external overrides clear stale
    /// pending attribution and bump `ask_epoch`.
    #[inline]
    pub fn sync_controlled(&mut self, external: T) -> Option<PendingControlled<T>> {
        self.sync_controlled_by(external, PartialEq::eq)
    }

    /// Synchronizes an external controlled prop value into the gate using
    /// `PartialEq::eq`, returning a [`ControlledSync`] outcome.
    #[inline]
    pub fn sync_controlled_outcome(&mut self, external: T) -> ControlledSync<T> {
        self.sync_controlled_outcome_by(external, PartialEq::eq)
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

        let plan =
            TransitionPlan::with_effects(true, vec!["focus-content"], ChangeContext::default());
        assert!(plan.proposed);
        assert_eq!(plan.effects, vec!["focus-content"]);
    }

    #[test]
    fn reentrant_clamp_back_supersedes_outer_and_clears_in_flight() {
        let mut gate = TransitionGate::new_uncontrolled(10i32);
        let ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse);

        // Idle no-op does not bump ask_epoch.
        let initial_epoch = gate.ask_epoch();
        assert!(gate.begin_ask(10, &ctx).is_none());
        assert_eq!(gate.ask_epoch(), initial_epoch);
        assert!(!gate.is_in_flight());

        // Outer proposes 50 (10 -> 50).
        let outer_token = gate.begin_ask(50, &ctx).expect("outer proposal");
        assert!(gate.is_in_flight());
        let outer_epoch = gate.ask_epoch();

        // Re-entrant listener clamps back to owned value 10 (50 -> 10).
        let inner_ctx = ChangeContext::programmatic(ChangeReason::ValueChange);
        assert!(gate.begin_ask(10, &inner_ctx).is_none());
        assert_ne!(gate.ask_epoch(), outer_epoch);

        // Outer finish_ask MUST be superseded AND unwind in_flight completely.
        let decision = gate.finish_ask(outer_token, 50, &ctx);
        assert_eq!(decision, CommitDecision::Superseded);
        assert_eq!(*gate.value(), 10);
        assert!(!gate.is_in_flight());

        // Subsequent proposal for 50 must NOT be permanently locked out.
        let next_token = gate
            .begin_ask(50, &ctx)
            .expect("subsequent proposal succeeds");
        assert_eq!(
            gate.finish_ask(next_token, 50, &ctx),
            CommitDecision::Commit {
                value: 50,
                reason: ChangeReason::ValueChange,
                source: ChangeSource::Mouse,
            }
        );
        assert_eq!(*gate.value(), 50);
        assert!(!gate.is_in_flight());
    }

    #[test]
    fn nested_inner_cancel_supersedes_outer_while_preserving_outer_echo_guard() {
        let mut gate = TransitionGate::new_uncontrolled(10i32);
        let outer_ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse);
        let outer_token = gate.begin_ask(50, &outer_ctx).expect("outer 50");

        let mut inner_ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Keyboard);
        let inner_token = gate.begin_ask(20, &inner_ctx).expect("inner 20");
        let inner_epoch = gate.ask_epoch();

        // Inner listener cancels 20; outer frame (50) remains active on the stack.
        inner_ctx.cancel();
        assert_eq!(
            gate.finish_ask(inner_token, 20, &inner_ctx),
            CommitDecision::Canceled
        );
        assert!(gate.is_in_flight());

        // Echoing outer value 50 while outer is still running must be suppressed
        // without bumping ask_epoch.
        assert!(gate.begin_ask(50, &outer_ctx).is_none());
        assert_eq!(gate.ask_epoch(), inner_epoch);

        // Outer finish_ask is superseded by the inner ask epoch and unwinds cleanly.
        assert_eq!(
            gate.finish_ask(outer_token, 50, &outer_ctx),
            CommitDecision::Superseded
        );
        assert_eq!(*gate.value(), 10);
        assert!(!gate.is_in_flight());
    }

    #[test]
    fn duplicate_finish_ask_with_copied_token_returns_superseded_idempotently() {
        // Uncontrolled commit followed by duplicate finish_ask on copied token.
        let mut uncontrolled = TransitionGate::new_uncontrolled(false);
        let ctx = ChangeContext::new(ChangeReason::Toggle, ChangeSource::Keyboard);
        let token = uncontrolled.begin_ask(true, &ctx).unwrap();
        let copied = token;
        assert!(matches!(
            uncontrolled.finish_ask(token, true, &ctx),
            CommitDecision::Commit { value: true, .. }
        ));
        assert_eq!(
            uncontrolled.finish_ask(copied, true, &ctx),
            CommitDecision::Superseded
        );
        assert_eq!(*uncontrolled.value(), true);

        // Controlled pending followed by duplicate finish_ask preserves pending_controlled_for.
        let mut controlled = TransitionGate::new_controlled(false);
        let c_token = controlled.begin_ask(true, &ctx).unwrap();
        let c_copied = c_token;
        assert!(matches!(
            controlled.finish_ask(c_token, true, &ctx),
            CommitDecision::ControlledPending { .. }
        ));
        assert_eq!(
            controlled.finish_ask(c_copied, true, &ctx),
            CommitDecision::Superseded
        );
        assert!(controlled.pending_controlled_for(c_token).is_some());

        // Canceled ask followed by duplicate finish_ask returns Superseded.
        let mut canceled_ctx = ctx;
        canceled_ctx.cancel();
        let mut cancel_gate = TransitionGate::new_uncontrolled(0u8);
        let k_token = cancel_gate.begin_ask(1, &canceled_ctx).unwrap();
        let k_copied = k_token;
        assert_eq!(
            cancel_gate.finish_ask(k_token, 1, &canceled_ctx),
            CommitDecision::Canceled
        );
        assert_eq!(
            cancel_gate.finish_ask(k_copied, 1, &canceled_ctx),
            CommitDecision::Superseded
        );
    }

    #[test]
    fn controlled_unchanged_rerender_preserves_pending_and_cancel_or_override_clears_it() {
        let mut gate = TransitionGate::new_controlled(1u32);
        let ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Agent);
        let tok1 = gate.begin_ask(2, &ctx).unwrap();
        assert!(matches!(
            gate.finish_ask(tok1, 2, &ctx),
            CommitDecision::ControlledPending { .. }
        ));

        // Unrelated re-renders with unchanged external value preserve pending attribution.
        let unchanged = gate.sync_controlled_outcome(1);
        assert_eq!(unchanged, ControlledSync::Unchanged);
        assert!(!unchanged.changed());
        assert!(unchanged.attributed().is_none());
        assert!(unchanged.into_attributed().is_none());
        assert_eq!(
            gate.pending_controlled_for(tok1).map(|p| (p.value, p.source)),
            Some((2, ChangeSource::Agent))
        );

        // Canceling a subsequent ask clears stale pending_controlled.
        let mut cancel_ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Keyboard);
        let tok2 = gate.begin_ask(3, &cancel_ctx).unwrap();
        cancel_ctx.cancel();
        assert_eq!(
            gate.finish_ask(tok2, 3, &cancel_ctx),
            CommitDecision::Canceled
        );
        assert!(gate.pending_controlled().is_none());
        assert!(gate.pending_controlled_for(tok1).is_none());

        // External override clears pending_controlled and reports ExternalUpdate.
        let tok3 = gate.begin_ask(4, &ctx).unwrap();
        let _ = gate.finish_ask(tok3, 4, &ctx);
        assert!(gate.pending_controlled_for(tok3).is_some());
        let override_outcome = gate.sync_controlled_outcome(99);
        assert_eq!(override_outcome, ControlledSync::ExternalUpdate);
        assert!(override_outcome.changed());
        assert!(override_outcome.attributed().is_none());
        assert!(gate.pending_controlled().is_none());
        assert!(gate.pending_controlled_for(tok3).is_none());
        assert_eq!(*gate.value(), 99);

        // clear_pending_controlled, set_controlled(false), and force_set clear pending/in_flight.
        let tok4 = gate.begin_ask(100, &ctx).unwrap();
        let _ = gate.finish_ask(tok4, 100, &ctx);
        let cleared = gate.clear_pending_controlled().expect("cleared pending");
        assert_eq!(cleared.value, 100);
        assert!(gate.pending_controlled_for(tok4).is_none());

        let tok5 = gate.begin_ask(101, &ctx).unwrap();
        let _ = gate.finish_ask(tok5, 101, &ctx);
        gate.set_controlled(false);
        assert!(!gate.is_controlled());
        assert!(gate.pending_controlled().is_none());
        assert!(gate.pending_controlled_for(tok5).is_none());

        gate.set_controlled(true);
        let tok6 = gate.begin_ask(102, &ctx).unwrap();
        assert!(gate.is_in_flight());
        gate.force_set(200);
        assert!(!gate.is_in_flight());
        assert_eq!(*gate.value(), 200);
        assert_eq!(gate.finish_ask(tok6, 102, &ctx), CommitDecision::Superseded);
    }

    #[test]
    fn synchronous_controlled_sync_inside_on_change_recovers_attribution_and_supersedes_outer() {
        let mut gate = TransitionGate::new_controlled(false);
        let ctx = ChangeContext::agent(ChangeReason::Open);

        let token = gate.begin_ask(true, &ctx).unwrap();
        assert!(gate.is_in_flight());

        // Parent synchronously updates prop inside on_change before finish_ask runs.
        let outcome = gate.sync_controlled_outcome(true);
        assert!(outcome.changed());
        assert_eq!(
            outcome.attributed(),
            Some(&PendingControlled {
                value: true,
                reason: ChangeReason::Open,
                source: ChangeSource::Agent,
            })
        );
        assert_eq!(
            outcome,
            ControlledSync::Attributed(PendingControlled {
                value: true,
                reason: ChangeReason::Open,
                source: ChangeSource::Agent,
            })
        );
        assert_eq!(*gate.value(), true);
        assert!(!gate.is_in_flight());

        // Outer finish_ask observes the bumped epoch and returns Superseded without
        // storing a stale PendingControlled.
        assert_eq!(gate.finish_ask(token, true, &ctx), CommitDecision::Superseded);
        assert!(gate.pending_controlled().is_none());
        assert!(gate.pending_controlled_for(token).is_none());
    }

    #[test]
    fn pending_controlled_for_covers_all_four_refusal_diagnostic_scenarios() {
        let ctx = ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse);

        // 1. Parent never updates prop (even across unrelated re-renders).
        let mut never_updated = TransitionGate::new_controlled(false);
        let tok1 = never_updated.begin_ask(true, &ctx).unwrap();
        let _ = never_updated.finish_ask(tok1, true, &ctx);
        assert_eq!(never_updated.sync_controlled_outcome(false), ControlledSync::Unchanged);
        assert_eq!(
            never_updated.pending_controlled_for(tok1),
            Some(&PendingControlled {
                value: true,
                reason: ChangeReason::Toggle,
                source: ChangeSource::Mouse,
            })
        );

        // 2. Parent updates prop asynchronously before refusal timer fires.
        let mut delayed = TransitionGate::new_controlled(false);
        let tok2 = delayed.begin_ask(true, &ctx).unwrap();
        let _ = delayed.finish_ask(tok2, true, &ctx);
        assert_eq!(delayed.sync_controlled_outcome(false), ControlledSync::Unchanged);
        assert!(delayed.pending_controlled_for(tok2).is_some());
        assert!(matches!(
            delayed.sync_controlled_outcome(true),
            ControlledSync::Attributed(_)
        ));
        assert!(delayed.pending_controlled_for(tok2).is_none());

        // 3. Parent updates prop synchronously inside on_change.
        let mut immediate = TransitionGate::new_controlled(false);
        let tok3 = immediate.begin_ask(true, &ctx).unwrap();
        assert!(matches!(
            immediate.sync_controlled_outcome(true),
            ControlledSync::Attributed(_)
        ));
        assert_eq!(immediate.finish_ask(tok3, true, &ctx), CommitDecision::Superseded);
        assert!(immediate.pending_controlled_for(tok3).is_none());

        // 4. Parent flickers false -> true -> false before refusal timer fires.
        let mut flicker = TransitionGate::new_controlled(false);
        let tok4 = flicker.begin_ask(true, &ctx).unwrap();
        let _ = flicker.finish_ask(tok4, true, &ctx);
        assert!(matches!(
            flicker.sync_controlled_outcome(true),
            ControlledSync::Attributed(_)
        ));
        assert_eq!(
            flicker.sync_controlled_outcome(false),
            ControlledSync::ExternalUpdate
        );
        assert_eq!(*flicker.value(), false);
        assert!(flicker.pending_controlled_for(tok4).is_none());
    }

    #[test]
    fn custom_comparator_supports_bitwise_floats_vec_f64_and_non_partial_eq_state() {
        let same_f64 = |a: &f64, b: &f64| a.to_bits() == b.to_bits();
        let same_vec_f64 = |a: &Vec<f64>, b: &Vec<f64>| {
            a.len() == b.len()
                && a.iter()
                    .zip(b.iter())
                    .all(|(lhs, rhs)| lhs.to_bits() == rhs.to_bits())
        };
        let ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse);

        // Bitwise f64 distinguishes -0.0 from +0.0 and deduplicates canonical NaN.
        let mut float_gate = TransitionGate::new_uncontrolled(0.0f64);
        let neg_zero_tok = float_gate
            .begin_ask_by(-0.0f64, &ctx, same_f64)
            .expect("-0.0 differs from +0.0 bitwise");
        assert!(matches!(
            float_gate.finish_ask(neg_zero_tok, -0.0f64, &ctx),
            CommitDecision::Commit { .. }
        ));
        assert!(float_gate.value().is_sign_negative());

        let nan_tok = float_gate
            .begin_ask_by(f64::NAN, &ctx, same_f64)
            .expect("NaN differs from -0.0");
        assert!(float_gate.begin_ask_by(f64::NAN, &ctx, same_f64).is_none());
        let _ = float_gate.finish_ask(nan_tok, f64::NAN, &ctx);
        assert!(float_gate.value().is_nan());
        assert!(float_gate.begin_ask_by(f64::NAN, &ctx, same_f64).is_none());

        // Vec<f64> controlled sync with bitwise comparator.
        let mut vec_gate = TransitionGate::new_controlled(vec![0.0f64, f64::NAN]);
        assert_eq!(
            vec_gate.sync_controlled_outcome_by(vec![0.0f64, f64::NAN], same_vec_f64),
            ControlledSync::Unchanged
        );
        let v_tok = vec_gate
            .begin_ask_by(vec![-0.0f64, f64::NAN], &ctx, same_vec_f64)
            .expect("sign change in Vec<f64>");
        let _ = vec_gate.finish_ask(v_tok, vec![-0.0f64, f64::NAN], &ctx);
        let synced = vec_gate.sync_controlled_outcome_by(vec![-0.0f64, f64::NAN], same_vec_f64);
        assert!(matches!(synced, ControlledSync::Attributed(_)));
        assert!(vec_gate.value()[0].is_sign_negative());

        // Non-PartialEq AND non-Clone state works with impl<T> methods (zero Clone/PartialEq bounds).
        #[derive(Debug)]
        struct OpaqueState(u32);

        let same_opaque = |a: &OpaqueState, b: &OpaqueState| a.0 == b.0;
        let mut opaque_gate = TransitionGate::new_controlled(OpaqueState(1));
        let o_tok = opaque_gate
            .begin_ask_by(OpaqueState(2), &ctx, same_opaque)
            .expect("opaque proposal");
        assert!(opaque_gate.is_in_flight());
        // Synchronous sync moves frame.value out of in_flight without Clone.
        let attr = opaque_gate
            .sync_controlled_by(OpaqueState(2), same_opaque)
            .expect("attributed opaque sync");
        assert_eq!(attr.value.0, 2);
        assert_eq!(attr.source, ChangeSource::Mouse);
        assert_eq!(opaque_gate.value().0, 2);
        assert!(!opaque_gate.is_in_flight());
        assert!(opaque_gate.pending_controlled_for(o_tok).is_none());

        // Clone-only (non-PartialEq) state works with finish_ask too.
        #[derive(Clone, Debug)]
        struct CloneOnlyState(u32);

        let same_clone_only = |a: &CloneOnlyState, b: &CloneOnlyState| a.0 == b.0;
        let mut clone_only_gate = TransitionGate::new_uncontrolled(CloneOnlyState(10));
        let co_tok = clone_only_gate
            .begin_ask_by(CloneOnlyState(20), &ctx, same_clone_only)
            .unwrap();
        assert!(matches!(
            clone_only_gate.finish_ask(co_tok, CloneOnlyState(20), &ctx),
            CommitDecision::Commit {
                value: CloneOnlyState(20),
                ..
            }
        ));
        assert_eq!(clone_only_gate.value().0, 20);
    }

    #[test]
    fn change_event_cascade_and_dismiss_attempt_semantics() {
        // ChangeReason::is_dismiss_attempt excludes FocusOut and WindowBlur.
        assert!(ChangeReason::EscapeKey.is_dismiss_attempt());
        assert!(ChangeReason::OutsidePress.is_dismiss_attempt());
        assert!(ChangeReason::Back.is_dismiss_attempt());
        assert!(ChangeReason::Swipe.is_dismiss_attempt());
        assert!(!ChangeReason::FocusOut.is_dismiss_attempt());
        assert!(!ChangeReason::WindowBlur.is_dismiss_attempt());
        assert!(!ChangeReason::Close.is_dismiss_attempt());
        assert!(!ChangeReason::Activation.is_dismiss_attempt());

        // ChangeContext::cascade preserves source and resets veto/propagation flags.
        let mut parent = ChangeContext::agent(ChangeReason::EscapeKey);
        parent.cancel();
        parent.allow_propagation();
        let child = parent.cascade(ChangeReason::Collapse);
        assert_eq!(child.source, ChangeSource::Agent);
        assert_eq!(child.reason, ChangeReason::Collapse);
        assert!(!child.is_canceled());
        assert!(!child.is_propagation_allowed());

        // ChangeEvent<T> shares veto and propagation flags across clones and materializes ChangeContext.
        let base_ctx = ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard);
        let event = ChangeEvent::new(42u32, base_ctx);
        let cloned = event.clone();
        assert_eq!(event.value(), &42);
        assert_eq!(event.reason(), ChangeReason::EscapeKey);
        assert_eq!(event.source(), ChangeSource::Keyboard);
        assert!(event.is_dismissal());
        assert!(!event.is_canceled());
        assert!(!event.is_propagation_allowed());

        cloned.cancel();
        cloned.allow_propagation();
        assert!(event.is_canceled());
        assert!(event.is_propagation_allowed());

        let materialized = event.to_context();
        assert_eq!(materialized.reason, ChangeReason::EscapeKey);
        assert_eq!(materialized.source, ChangeSource::Keyboard);
        assert!(materialized.is_canceled());
        assert!(materialized.is_propagation_allowed());
        assert_eq!(event.into_value(), 42);

        // Passive FocusOut is not a dismiss attempt on ChangeEvent::is_dismissal.
        let blur_event = ChangeEvent::new(
            false,
            ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Programmatic),
        );
        assert!(!blur_event.is_dismissal());
    }

    #[test]
    fn kernel_change_types_remain_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}

        assert_send_sync::<TransitionGate<i32>>();
        assert_send_sync::<ChangeContext>();
        assert_send_sync::<ControlledSync<i32>>();
        assert_send_sync::<PendingControlled<i32>>();
        assert_send_sync::<AskToken>();
        assert_send_sync::<CommitDecision<i32>>();
    }
}
