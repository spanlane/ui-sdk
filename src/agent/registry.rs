//! Pure-data, `Send + Sync` [`AgentRegistry`] coordinating component lifecycle,
//! retired reference reuse, off-page snapshot history, policy gating, and
//! non-blocking turn/approval execution.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::kernel::ChangeContext;

use super::batch::{BatchStep, SnapshotDiff};
use super::policy::{
    AgentError, ApprovalDecision, ApprovalFingerprint, ApprovalRequest, MAX_APPROVAL_ATTEMPTS,
    PolicyGate, StepOutcome, TurnState, action_change_reason,
};
use super::resolver::{ResolveError, TargetQuery, TargetResolver};
use super::types::{
    ActionCall, ActionDescriptor, ActionDispatch, AgentMetadata, AgentRef, ComponentEntry,
    ComponentId, ComponentSnapshot, OffPageEntry, SnapshotValue,
};

/// Maximum number of retired agent references retained for remount reuse.
pub const MAX_RETIRED_REFS: usize = 500;

/// Maximum number of recently unregistered visible component snapshots retained.
pub const MAX_OFF_PAGE_ENTRIES: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
struct RetiredRefEntry {
    identity_key: String,
    ref_id: AgentRef,
}

#[derive(Clone, Debug, PartialEq)]
struct PendingApprovalAction {
    target_id: ComponentId,
    call: ActionCall,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ActiveDispatch {
    target_id: ComponentId,
    secret: bool,
}

/// Pure-data, `Send + Sync` registry for agent-operable UI components.
///
/// Hosts publish component metadata, snapshots, and action descriptors into the
/// registry and execute emitted [`ActionDispatch`] values on their own UI thread.
///
/// ```
/// use ui_sdk::agent::{
///     ActionCall, ActionDescriptor, AgentMetadata, AgentRegistry, ApprovalDecision,
///     ComponentSnapshot, SnapshotValue, StepOutcome, TargetQuery, TurnState,
/// };
/// use ui_sdk::kernel::ChangeSource;
///
/// let mut registry = AgentRegistry::new();
/// let meta = AgentMetadata::new("switch", "Auto renew")
///     .with_section("Billing")
///     .with_confirm("Enable automatic renewal?");
/// let pre = ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(false));
/// let actions = vec![ActionDescriptor::new("toggle", "Toggle switch", false)];
/// let _id = registry.register(meta, pre.clone(), actions);
///
/// // Plan action via section-scoped query; confirmation pauses non-blockingly.
/// let outcome = registry
///     .plan_action(&TargetQuery::parse("Billing > Auto renew"), ActionCall::new("toggle"))
///     .expect("planned");
/// let approval_id = match outcome {
///     StepOutcome::NeedsApproval { approval_id, .. } => approval_id,
///     other => panic!("unexpected outcome: {other:?}"),
/// };
/// assert!(matches!(registry.turn_state(), TurnState::AwaitingApproval { attempts: 1, .. }));
///
/// // Human approves; registry re-verifies fingerprint and emits an owned dispatch.
/// let (turn_id, dispatch) = match registry
///     .resume_approval(approval_id, ApprovalDecision::Allow)
///     .expect("resumed")
/// {
///     StepOutcome::Dispatch { turn_id, dispatch } => (turn_id, dispatch),
///     other => panic!("unexpected outcome: {other:?}"),
/// };
/// assert_eq!(dispatch.ctx.source, ChangeSource::Agent);
/// assert_eq!(dispatch.action, "toggle");
///
/// // Host executes dispatch on UI thread and settles with post-state snapshot.
/// let post = ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(true));
/// let settled = registry
///     .complete_dispatch(
///         turn_id,
///         &pre,
///         &post,
///         Some((String::from("checked"), SnapshotValue::Bool(true))),
///     )
///     .expect("settled");
/// assert!(matches!(settled, StepOutcome::Applied { .. }));
/// assert_eq!(*registry.turn_state(), TurnState::Idle);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct AgentRegistry {
    next_component_id: u64,
    next_ref_seq: u64,
    next_turn_id: u64,
    next_approval_id: u64,
    entries: BTreeMap<ComponentId, ComponentEntry>,
    ref_index: BTreeMap<AgentRef, ComponentId>,
    retired_refs: VecDeque<RetiredRefEntry>,
    off_page: VecDeque<OffPageEntry>,
    turn_state: TurnState,
    pending_approval: Option<PendingApprovalAction>,
    active_dispatch: Option<ActiveDispatch>,
}

impl Default for AgentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentRegistry {
    /// Creates an empty [`AgentRegistry`] in [`TurnState::Idle`].
    pub const fn new() -> Self {
        Self {
            next_component_id: 1,
            next_ref_seq: 1,
            next_turn_id: 1,
            next_approval_id: 1,
            entries: BTreeMap::new(),
            ref_index: BTreeMap::new(),
            retired_refs: VecDeque::new(),
            off_page: VecDeque::new(),
            turn_state: TurnState::Idle,
            pending_approval: None,
            active_dispatch: None,
        }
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
    pub fn turn_state(&self) -> &TurnState {
        &self.turn_state
    }

    #[inline]
    pub fn is_turn_active(&self) -> bool {
        !matches!(self.turn_state, TurnState::Idle)
    }

    /// Returns the raw registered entry for host inspection.
    #[inline]
    pub fn entry(&self, id: ComponentId) -> Option<&ComponentEntry> {
        self.entries.get(&id)
    }

    /// Returns the assigned [`AgentRef`] for `id`, if registered.
    #[inline]
    pub fn ref_of(&self, id: ComponentId) -> Option<&AgentRef> {
        self.entries.get(&id).map(|entry| &entry.ref_id)
    }

    /// Looks up a live [`ComponentId`] by its [`AgentRef`].
    #[inline]
    pub fn id_of_ref(&self, ref_id: &AgentRef) -> Option<ComponentId> {
        self.ref_index.get(ref_id).copied()
    }

    /// Returns the bounded history of recently unregistered non-hidden components.
    #[inline]
    pub fn off_page_entries(&self) -> &VecDeque<OffPageEntry> {
        &self.off_page
    }

    /// Returns the number of retired refs currently retained for remount reuse.
    #[inline]
    pub fn retired_ref_count(&self) -> usize {
        self.retired_refs.len()
    }

    /// Registers a component, reclaiming a retired [`AgentRef`] if an entry with
    /// an identical `kind|label|row|sections` key exists in the 500-entry queue,
    /// otherwise allocating the next monotonic `"c{n}"` ref.
    pub fn register(
        &mut self,
        meta: AgentMetadata,
        snapshot: ComponentSnapshot,
        actions: Vec<ActionDescriptor>,
    ) -> ComponentId {
        let id = ComponentId(self.next_component_id);
        self.next_component_id = self.next_component_id.wrapping_add(1);

        let identity_key = meta.identity_key();
        let ref_id = self
            .reclaim_retired_ref(&identity_key)
            .unwrap_or_else(|| self.allocate_ref());

        let entry = ComponentEntry {
            id,
            ref_id: ref_id.clone(),
            meta,
            snapshot,
            actions,
        };
        self.ref_index.insert(ref_id, id);
        self.entries.insert(id, entry);
        id
    }

    /// Unregisters a component, retiring its [`AgentRef`] into the 500-entry queue
    /// and recording a redacted snapshot in the 50-entry `off_page` history unless
    /// the component is marked `hidden`.
    pub fn unregister(&mut self, id: ComponentId) -> Option<ComponentEntry> {
        let entry = self.entries.remove(&id)?;
        self.ref_index.remove(&entry.ref_id);

        let identity_key = entry.meta.identity_key();
        self.retired_refs.push_back(RetiredRefEntry {
            identity_key,
            ref_id: entry.ref_id.clone(),
        });
        while self.retired_refs.len() > MAX_RETIRED_REFS {
            self.retired_refs.pop_front();
        }

        if !entry.meta.hidden {
            let snapshot = if entry.meta.secret {
                entry.snapshot.redacted()
            } else {
                entry.snapshot.clone()
            };
            self.off_page.push_back(OffPageEntry {
                ref_id: entry.ref_id.clone(),
                kind: entry.meta.kind.clone(),
                label: entry.meta.label.clone(),
                snapshot,
            });
            while self.off_page.len() > MAX_OFF_PAGE_ENTRIES {
                self.off_page.pop_front();
            }
        }

        Some(entry)
    }

    /// Replaces a registered component's snapshot (allowed during active turns so
    /// human UI events and host state updates proceed without blocking).
    pub fn update_snapshot(&mut self, id: ComponentId, snapshot: ComponentSnapshot) -> bool {
        if let Some(entry) = self.entries.get_mut(&id) {
            entry.snapshot = snapshot;
            true
        } else {
            false
        }
    }

    /// Replaces a registered component's metadata and monotonically bumps `meta_epoch`.
    pub fn update_metadata(&mut self, id: ComponentId, mut meta: AgentMetadata) -> bool {
        if let Some(entry) = self.entries.get_mut(&id) {
            meta.meta_epoch = entry.meta.meta_epoch.wrapping_add(1);
            entry.meta = meta;
            true
        } else {
            false
        }
    }

    /// Mutates a registered component's metadata in place and bumps `meta_epoch`.
    pub fn mutate_metadata(
        &mut self,
        id: ComponentId,
        mutate: impl FnOnce(&mut AgentMetadata),
    ) -> bool {
        if let Some(entry) = self.entries.get_mut(&id) {
            mutate(&mut entry.meta);
            entry.meta.meta_epoch = entry.meta.meta_epoch.wrapping_add(1);
            true
        } else {
            false
        }
    }

    /// Replaces the action descriptors exposed by a registered component.
    pub fn update_actions(&mut self, id: ComponentId, actions: Vec<ActionDescriptor>) -> bool {
        if let Some(entry) = self.entries.get_mut(&id) {
            entry.actions = actions;
            true
        } else {
            false
        }
    }

    /// Returns a redacted snapshot of all visible (non-hidden) entries.
    ///
    /// Entries with `hidden == true` are excluded; entries with `secret == true`
    /// have all field values, text, and items replaced with `"[redacted]"`.
    pub fn snapshot(&self) -> Vec<ComponentEntry> {
        self.entries
            .values()
            .filter(|entry| !entry.meta.hidden)
            .map(ComponentEntry::for_agent)
            .collect()
    }

    /// Resolves `query` against visible entries without modifying turn state.
    pub fn resolve_target(&self, query: &TargetQuery) -> Result<ComponentId, ResolveError> {
        TargetResolver::resolve(&self.entries, query)
    }

    /// Agent-facing target query serialized with active turns.
    ///
    /// Returns [`AgentError::TurnInProgress`] while another turn is executing or
    /// awaiting human approval, excludes `hidden` entries, and redacts `secret`
    /// entries.
    pub fn query(&self, target: &TargetQuery) -> Result<ComponentEntry, AgentError> {
        self.ensure_turn_idle()?;
        let id = TargetResolver::resolve(&self.entries, target)?;
        let entry = self.entries.get(&id).ok_or(AgentError::NotFound)?;
        if entry.meta.hidden {
            return Err(AgentError::NotFound);
        }
        Ok(entry.for_agent())
    }

    /// Evaluates a read-only `Expect` assertion against a visible, non-secret target.
    ///
    /// Fails with [`AgentError::SecretExpectBlocked`] on `secret` components to
    /// prevent boolean oracle leakage.
    pub fn evaluate_expect(
        &self,
        target: &TargetQuery,
        field: &str,
        expected: &SnapshotValue,
    ) -> Result<StepOutcome, AgentError> {
        self.ensure_turn_idle()?;
        let id = TargetResolver::resolve(&self.entries, target)?;
        let entry = self.entries.get(&id).ok_or(AgentError::NotFound)?;
        PolicyGate::validate_expect(entry)?;

        let actual = entry.snapshot.fields.get(field).cloned();
        if actual.as_ref() == Some(expected) {
            Ok(StepOutcome::ExpectMatched {
                target_id: id,
                target_ref: entry.ref_id.clone(),
                field: String::from(field),
            })
        } else {
            Ok(StepOutcome::ExpectMismatch {
                target_id: id,
                target_ref: entry.ref_id.clone(),
                field: String::from(field),
                expected: expected.clone(),
                actual,
            })
        }
    }

    /// Plans a single [`BatchStep`] (`Act` or `Expect`) against the registry.
    pub fn plan_step(&mut self, step: &BatchStep) -> Result<StepOutcome, AgentError> {
        match step {
            BatchStep::Act { target, call, .. } => self.plan_action(target, call.clone()),
            BatchStep::Expect {
                target,
                field,
                expected,
            } => self.evaluate_expect(target, field, expected),
        }
    }

    /// Plans an agent action through target resolution and the policy gate.
    ///
    /// - Rejects concurrent agent turns with [`AgentError::TurnInProgress`].
    /// - Rejects `hidden` (`NotFound`), `inert` (`BlockedInert`), `disabled`
    ///   (`BlockedDisabled`), and unsupported actions (`UnknownAction`).
    /// - When `confirm.is_some()`, transitions to [`TurnState::AwaitingApproval`]
    ///   with `attempts: 1` and returns [`StepOutcome::NeedsApproval`].
    /// - Otherwise transitions to [`TurnState::Executing`] and returns
    ///   [`StepOutcome::Dispatch`] tagged with [`crate::kernel::ChangeSource::Agent`].
    pub fn plan_action(
        &mut self,
        target: &TargetQuery,
        call: ActionCall,
    ) -> Result<StepOutcome, AgentError> {
        self.ensure_turn_idle()?;

        let target_id = TargetResolver::resolve(&self.entries, target)?;
        let (target_ref, target_label, confirm_prompt, secret, fingerprint) = {
            let entry = self.entries.get(&target_id).ok_or(AgentError::NotFound)?;
            PolicyGate::validate_action(entry, &call.name)?;
            (
                entry.ref_id.clone(),
                entry.meta.label.clone(),
                entry.meta.confirm.clone(),
                entry.meta.secret,
                ApprovalFingerprint::compute(entry, &call),
            )
        };

        let turn_id = self.alloc_turn_id();

        if let Some(prompt) = confirm_prompt {
            let approval_id = self.alloc_approval_id();
            let request = ApprovalRequest {
                target_id,
                target_ref,
                target_label,
                action: call.name.clone(),
                prompt,
                attempt: 1,
            };
            self.turn_state = TurnState::AwaitingApproval {
                turn_id,
                approval_id,
                request: request.clone(),
                fingerprint: fingerprint.clone(),
                attempts: 1,
            };
            self.pending_approval = Some(PendingApprovalAction { target_id, call });
            return Ok(StepOutcome::NeedsApproval {
                approval_id,
                request,
                fingerprint,
            });
        }

        let ctx = ChangeContext::agent(action_change_reason(&call.name));
        let dispatch = ActionDispatch {
            target_id,
            target_ref,
            action: call.name,
            args: call.args,
            ctx,
        };
        self.turn_state = TurnState::Executing { turn_id };
        self.active_dispatch = Some(ActiveDispatch { target_id, secret });
        Ok(StepOutcome::Dispatch { turn_id, dispatch })
    }

    /// Resumes a paused [`TurnState::AwaitingApproval`] turn with a human decision.
    ///
    /// On [`ApprovalDecision::Allow`]:
    /// - Re-reads the live [`ComponentEntry`] and immediately rejects if the target
    ///   was unregistered or became `hidden`, `inert`, `disabled`, or dropped the action.
    /// - Recomputes [`ApprovalFingerprint`]. If unchanged, emits [`StepOutcome::Dispatch`].
    /// - If mutated, increments `attempts` and returns [`StepOutcome::NeedsApproval`]
    ///   for attempt 2, or aborts with [`AgentError::ApprovalMutationLimitExceeded`]
    ///   (returning to [`TurnState::Idle`]) when reaching attempt 3.
    pub fn resume_approval(
        &mut self,
        approval_id: u64,
        decision: ApprovalDecision,
    ) -> Result<StepOutcome, AgentError> {
        let (turn_id, prev_request, prev_fingerprint, prev_attempts) = match &self.turn_state {
            TurnState::AwaitingApproval {
                turn_id,
                approval_id: active_approval_id,
                request,
                fingerprint,
                attempts,
            } => {
                if *active_approval_id != approval_id {
                    return Err(AgentError::InvalidApprovalId);
                }
                (*turn_id, request.clone(), fingerprint.clone(), *attempts)
            }
            _ => return Err(AgentError::NotAwaitingApproval),
        };

        if decision == ApprovalDecision::Deny {
            self.turn_state = TurnState::Idle;
            self.pending_approval = None;
            return Ok(StepOutcome::Denied {
                approval_id,
                target_id: prev_request.target_id,
                action: prev_request.action,
            });
        }

        let Some(pending) = self.pending_approval.clone() else {
            self.turn_state = TurnState::Idle;
            return Err(AgentError::NotAwaitingApproval);
        };

        let live_check = match self.entries.get(&pending.target_id) {
            None => Err(AgentError::NotFound),
            Some(entry) => PolicyGate::validate_action(entry, &pending.call.name).map(|()| {
                (
                    entry.ref_id.clone(),
                    entry.meta.label.clone(),
                    entry.meta.confirm.clone(),
                    entry.meta.secret,
                    ApprovalFingerprint::compute(entry, &pending.call),
                )
            }),
        };

        let (target_ref, target_label, live_confirm, secret, live_fingerprint) = match live_check {
            Ok(data) => data,
            Err(err) => {
                self.turn_state = TurnState::Idle;
                self.pending_approval = None;
                return Err(err);
            }
        };

        if live_fingerprint != prev_fingerprint {
            let next_attempts = prev_attempts.saturating_add(1);
            if next_attempts >= MAX_APPROVAL_ATTEMPTS {
                self.turn_state = TurnState::Idle;
                self.pending_approval = None;
                return Err(AgentError::ApprovalMutationLimitExceeded);
            }

            let next_approval_id = self.alloc_approval_id();
            let prompt = live_confirm.unwrap_or(prev_request.prompt);
            let request = ApprovalRequest {
                target_id: pending.target_id,
                target_ref,
                target_label,
                action: pending.call.name.clone(),
                prompt,
                attempt: next_attempts,
            };
            self.turn_state = TurnState::AwaitingApproval {
                turn_id,
                approval_id: next_approval_id,
                request: request.clone(),
                fingerprint: live_fingerprint.clone(),
                attempts: next_attempts,
            };
            return Ok(StepOutcome::NeedsApproval {
                approval_id: next_approval_id,
                request,
                fingerprint: live_fingerprint,
            });
        }

        let ctx = ChangeContext::agent(action_change_reason(&pending.call.name));
        let dispatch = ActionDispatch {
            target_id: pending.target_id,
            target_ref,
            action: pending.call.name,
            args: pending.call.args,
            ctx,
        };
        self.pending_approval = None;
        self.turn_state = TurnState::Executing { turn_id };
        self.active_dispatch = Some(ActiveDispatch {
            target_id: pending.target_id,
            secret,
        });
        Ok(StepOutcome::Dispatch { turn_id, dispatch })
    }

    /// Completes an executing dispatch after the host UI settles.
    ///
    /// Computes a redacted [`SnapshotDiff`], synchronizes the live entry snapshot if
    /// still registered, transitions [`TurnState`] back to [`TurnState::Idle`], and
    /// returns [`StepOutcome::Refused`] when `expected_field` did not take effect.
    pub fn complete_dispatch(
        &mut self,
        turn_id: u64,
        pre_snapshot: &ComponentSnapshot,
        post_snapshot: &ComponentSnapshot,
        expected_field: Option<(String, SnapshotValue)>,
    ) -> Result<StepOutcome, AgentError> {
        match self.turn_state {
            TurnState::Executing {
                turn_id: active_turn_id,
            } => {
                if active_turn_id != turn_id {
                    return Err(AgentError::InvalidTurnId);
                }
            }
            _ => return Err(AgentError::NotExecuting),
        }

        let active = self.active_dispatch.take();
        let is_secret = match active.as_ref() {
            Some(info) => {
                if let Some(entry) = self.entries.get_mut(&info.target_id) {
                    entry.snapshot = post_snapshot.clone();
                    entry.meta.secret || info.secret
                } else {
                    info.secret
                }
            }
            None => false,
        };

        let diff = SnapshotDiff::compute(pre_snapshot, post_snapshot, is_secret);
        self.turn_state = TurnState::Idle;

        if let Some((expected_key, expected_value)) = expected_field {
            if is_secret {
                return Err(AgentError::SecretExpectBlocked);
            }
            let actual_value = post_snapshot.fields.get(&expected_key).cloned();
            if actual_value.as_ref() == Some(&expected_value) {
                Ok(StepOutcome::Applied { turn_id, diff })
            } else {
                Ok(StepOutcome::Refused {
                    turn_id,
                    expected_field: expected_key,
                    expected_value,
                    actual_value,
                    diff,
                })
            }
        } else {
            Ok(StepOutcome::Applied { turn_id, diff })
        }
    }

    fn ensure_turn_idle(&self) -> Result<(), AgentError> {
        match self.turn_state {
            TurnState::Idle => Ok(()),
            TurnState::Executing { .. } | TurnState::AwaitingApproval { .. } => {
                Err(AgentError::TurnInProgress)
            }
        }
    }

    fn reclaim_retired_ref(&mut self, identity_key: &str) -> Option<AgentRef> {
        let pos = self
            .retired_refs
            .iter()
            .rposition(|item| item.identity_key == identity_key)?;
        let reclaimed = self.retired_refs.remove(pos)?;
        if self.ref_index.contains_key(&reclaimed.ref_id) {
            return None;
        }
        Some(reclaimed.ref_id)
    }

    fn allocate_ref(&mut self) -> AgentRef {
        loop {
            let seq = self.next_ref_seq;
            self.next_ref_seq = self.next_ref_seq.wrapping_add(1);
            let candidate = AgentRef(format!("c{seq}"));
            if !self.ref_index.contains_key(&candidate) {
                return candidate;
            }
        }
    }

    fn alloc_turn_id(&mut self) -> u64 {
        let id = self.next_turn_id;
        self.next_turn_id = self.next_turn_id.wrapping_add(1);
        id
    }

    fn alloc_approval_id(&mut self) -> u64 {
        let id = self.next_approval_id;
        self.next_approval_id = self.next_approval_id.wrapping_add(1);
        id
    }
}

// Static compile-time thread-safety guarantee (DIV-03, Ledger Section 6.3).
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<AgentRegistry>();
    assert_send_sync::<ComponentEntry>();
    assert_send_sync::<ActionDispatch>();
    assert_send_sync::<ApprovalFingerprint>();
    assert_send_sync::<TurnState>();
    assert_send_sync::<super::batch::BatchRunner>();
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::batch::{BatchPlan, BatchRunner};
    use crate::agent::types::REDACTED_PLACEHOLDER;
    use crate::kernel::{ChangeSource, CommitDecision, TransitionGate};
    use alloc::vec;

    fn toggle_actions() -> Vec<ActionDescriptor> {
        vec![ActionDescriptor::new("toggle", "Toggle value", false)]
    }

    fn press_actions() -> Vec<ActionDescriptor> {
        vec![ActionDescriptor::new("press", "Activate button", false)]
    }

    #[test]
    fn concurrent_agent_act_and_query_blocked_while_awaiting_approval_but_human_updates_proceed() {
        let mut reg = AgentRegistry::new();
        let meta = AgentMetadata::new("button", "Delete workspace")
            .with_confirm("Permanently delete workspace?");
        let id = reg.register(
            meta,
            ComponentSnapshot::new().with_field("status", SnapshotValue::text("active")),
            press_actions(),
        );
        let other_id = reg.register(
            AgentMetadata::new("switch", "Dark mode"),
            ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(false)),
            toggle_actions(),
        );

        // Start approval-gated turn.
        let outcome = reg
            .plan_action(&TargetQuery::parse("Delete workspace"), ActionCall::new("press"))
            .expect("needs approval");
        let approval_id = match outcome {
            StepOutcome::NeedsApproval { approval_id, .. } => approval_id,
            other => panic!("expected NeedsApproval, got {other:?}"),
        };
        assert!(matches!(
            reg.turn_state(),
            TurnState::AwaitingApproval { attempts: 1, .. }
        ));

        // Concurrent agent act and query MUST return TurnInProgress without executing.
        assert_eq!(
            reg.plan_action(&TargetQuery::parse("Dark mode"), ActionCall::new("toggle")),
            Err(AgentError::TurnInProgress)
        );
        assert_eq!(
            reg.query(&TargetQuery::parse("Dark mode")),
            Err(AgentError::TurnInProgress)
        );
        assert_eq!(
            reg.evaluate_expect(
                &TargetQuery::parse("Dark mode"),
                "checked",
                &SnapshotValue::Bool(false),
            ),
            Err(AgentError::TurnInProgress)
        );

        // Human UI events outside the agent turn proceed normally.
        assert!(reg.update_snapshot(
            other_id,
            ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(true)),
        ));
        assert_eq!(
            reg.entry(other_id).unwrap().snapshot.fields.get("checked"),
            Some(&SnapshotValue::Bool(true))
        );

        // Human denies approval -> turn returns to Idle and subsequent queries work.
        let denied = reg
            .resume_approval(approval_id, ApprovalDecision::Deny)
            .expect("denied");
        assert_eq!(
            denied,
            StepOutcome::Denied {
                approval_id,
                target_id: id,
                action: String::from("press"),
            }
        );
        assert_eq!(*reg.turn_state(), TurnState::Idle);
        assert!(reg.query(&TargetQuery::parse("Dark mode")).is_ok());
    }

    #[test]
    fn approval_fingerprint_mismatch_reprompts_once_then_aborts_on_attempt_three() {
        let mut reg = AgentRegistry::new();
        let id = reg.register(
            AgentMetadata::new("button", "Charge card").with_confirm("Charge $10?"),
            ComponentSnapshot::new(),
            press_actions(),
        );

        // Attempt 1
        let (approval_1, fp_1) = match reg
            .plan_action(&TargetQuery::parse("Charge card"), ActionCall::new("press"))
            .expect("attempt 1")
        {
            StepOutcome::NeedsApproval {
                approval_id,
                fingerprint,
                request,
            } => {
                assert_eq!(request.attempt, 1);
                (approval_id, fingerprint)
            }
            other => panic!("unexpected outcome: {other:?}"),
        };

        // Target metadata mutates while waiting for human approval.
        assert!(reg.mutate_metadata(id, |m| {
            m.confirm = Some(String::from("Charge $99?"));
        }));

        // Resume attempt 1 -> fingerprint mismatch triggers attempt 2 with new approval_id.
        let (approval_2, fp_2) = match reg
            .resume_approval(approval_1, ApprovalDecision::Allow)
            .expect("re-prompt attempt 2")
        {
            StepOutcome::NeedsApproval {
                approval_id,
                fingerprint,
                request,
            } => {
                assert_ne!(approval_id, approval_1);
                assert_eq!(request.attempt, 2);
                assert_eq!(request.prompt, "Charge $99?");
                assert_ne!(fingerprint, fp_1);
                (approval_id, fingerprint)
            }
            other => panic!("unexpected outcome: {other:?}"),
        };
        assert!(matches!(
            reg.turn_state(),
            TurnState::AwaitingApproval { attempts: 2, .. }
        ));
        // Stale approval_1 is rejected.
        assert_eq!(
            reg.resume_approval(approval_1, ApprovalDecision::Allow),
            Err(AgentError::InvalidApprovalId)
        );

        // Mutate a second time -> attempt 3 aborts and resets turn to Idle.
        assert!(reg.mutate_metadata(id, |m| {
            m.confirm = Some(String::from("Charge $999?"));
        }));
        assert_ne!(fp_2.meta_epoch, reg.entry(id).unwrap().meta.meta_epoch);
        assert_eq!(
            reg.resume_approval(approval_2, ApprovalDecision::Allow),
            Err(AgentError::ApprovalMutationLimitExceeded)
        );
        assert_eq!(*reg.turn_state(), TurnState::Idle);
    }

    #[test]
    fn approval_attempt_two_succeeds_when_reverified_fingerprint_is_stable() {
        let mut reg = AgentRegistry::new();
        let id = reg.register(
            AgentMetadata::new("button", "Transfer").with_confirm("Send $5?"),
            ComponentSnapshot::new(),
            press_actions(),
        );

        let approval_1 = match reg
            .plan_action(&TargetQuery::parse("Transfer"), ActionCall::new("press"))
            .unwrap()
        {
            StepOutcome::NeedsApproval { approval_id, .. } => approval_id,
            other => panic!("unexpected: {other:?}"),
        };

        reg.mutate_metadata(id, |m| m.confirm = Some(String::from("Send $15?")));
        let approval_2 = match reg
            .resume_approval(approval_1, ApprovalDecision::Allow)
            .unwrap()
        {
            StepOutcome::NeedsApproval { approval_id, .. } => approval_id,
            other => panic!("unexpected: {other:?}"),
        };

        // No further mutation -> attempt 2 emits ActionDispatch.
        let outcome = reg
            .resume_approval(approval_2, ApprovalDecision::Allow)
            .expect("dispatched on attempt 2");
        assert!(matches!(
            outcome,
            StepOutcome::Dispatch {
                dispatch: ActionDispatch {
                    ctx: ChangeContext {
                        source: ChangeSource::Agent,
                        ..
                    },
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn transitioning_target_to_hidden_inert_or_disabled_during_approval_rejects_immediately() {
        for (mode, expected_err) in [
            ("hidden", AgentError::NotFound),
            ("inert", AgentError::BlockedInert),
            ("disabled", AgentError::BlockedDisabled),
        ] {
            let mut reg = AgentRegistry::new();
            let id = reg.register(
                AgentMetadata::new("button", "Confirm action").with_confirm("Proceed?"),
                ComponentSnapshot::new(),
                press_actions(),
            );
            let approval_id = match reg
                .plan_action(&TargetQuery::parse("Confirm action"), ActionCall::new("press"))
                .unwrap()
            {
                StepOutcome::NeedsApproval { approval_id, .. } => approval_id,
                other => panic!("unexpected: {other:?}"),
            };

            reg.mutate_metadata(id, |m| match mode {
                "hidden" => m.hidden = true,
                "inert" => m.inert = true,
                "disabled" => m.disabled = true,
                _ => unreachable!(),
            });

            assert_eq!(
                reg.resume_approval(approval_id, ApprovalDecision::Allow),
                Err(expected_err),
                "mode={mode}"
            );
            assert_eq!(*reg.turn_state(), TurnState::Idle, "mode={mode}");
        }
    }

    #[test]
    fn direct_policy_rejections_for_hidden_inert_disabled_and_unknown_action() {
        let mut reg = AgentRegistry::new();
        let hidden_id = reg.register(
            AgentMetadata::new("button", "Hidden btn").with_hidden(true),
            ComponentSnapshot::new(),
            press_actions(),
        );
        let hidden_ref = reg.ref_of(hidden_id).unwrap().clone();
        let _inert_id = reg.register(
            AgentMetadata::new("button", "Inert btn").with_inert(true),
            ComponentSnapshot::new(),
            press_actions(),
        );
        let _disabled_id = reg.register(
            AgentMetadata::new("button", "Disabled btn").with_disabled(true),
            ComponentSnapshot::new(),
            press_actions(),
        );
        let _active_id = reg.register(
            AgentMetadata::new("button", "Active btn"),
            ComponentSnapshot::new(),
            press_actions(),
        );

        assert_eq!(
            reg.plan_action(&TargetQuery::by_ref(hidden_ref), ActionCall::new("press")),
            Err(AgentError::NotFound)
        );
        assert_eq!(
            reg.plan_action(&TargetQuery::parse("Inert btn"), ActionCall::new("press")),
            Err(AgentError::BlockedInert)
        );
        assert_eq!(
            reg.plan_action(&TargetQuery::parse("Disabled btn"), ActionCall::new("press")),
            Err(AgentError::BlockedDisabled)
        );
        assert_eq!(
            reg.plan_action(&TargetQuery::parse("Active btn"), ActionCall::new("nonexistent")),
            Err(AgentError::UnknownAction)
        );
        assert_eq!(*reg.turn_state(), TurnState::Idle);
    }

    #[test]
    fn hidden_excluded_and_secret_redacted_across_snapshot_query_diff_off_page_and_expect_blocked()
    {
        let mut reg = AgentRegistry::new();
        let hidden_id = reg.register(
            AgentMetadata::new("input", "Internal token").with_hidden(true),
            ComponentSnapshot::new().with_field("value", SnapshotValue::text("top-secret-hidden")),
            vec![ActionDescriptor::new("set", "Set value", true)],
        );
        let secret_id = reg.register(
            AgentMetadata::new("input", "API Key").with_secret(true),
            ComponentSnapshot::new()
                .with_field("value", SnapshotValue::text("sk-live-9999"))
                .with_text("sk-live-9999")
                .with_items(vec![String::from("secret-option-alpha")]),
            vec![ActionDescriptor::new("set", "Set value", true)],
        );
        let visible_id = reg.register(
            AgentMetadata::new("input", "Display Name"),
            ComponentSnapshot::new().with_field("value", SnapshotValue::text("Alice")),
            vec![ActionDescriptor::new("set", "Set value", true)],
        );

        // snapshot() omits hidden and redacts secret.
        let snap = reg.snapshot();
        assert_eq!(snap.len(), 2);
        assert!(snap.iter().all(|e| e.id != hidden_id));
        let secret_entry = snap.iter().find(|e| e.id == secret_id).unwrap();
        assert_eq!(
            secret_entry.snapshot.fields.get("value"),
            Some(&SnapshotValue::text(REDACTED_PLACEHOLDER))
        );
        assert_eq!(
            secret_entry.snapshot.text.as_deref(),
            Some(REDACTED_PLACEHOLDER)
        );
        assert_eq!(secret_entry.snapshot.items, vec![String::from(REDACTED_PLACEHOLDER)]);

        // query() excludes hidden and redacts secret.
        assert_eq!(
            reg.query(&TargetQuery::parse("Internal token")),
            Err(AgentError::NotFound)
        );
        let queried_secret = reg.query(&TargetQuery::parse("API Key")).unwrap();
        assert_eq!(
            queried_secret.snapshot.fields.get("value"),
            Some(&SnapshotValue::text(REDACTED_PLACEHOLDER))
        );

        // Item resolution MUST NOT probe secret component items.
        assert_eq!(
            reg.resolve_target(&TargetQuery::item("secret-option-alpha")),
            Err(ResolveError::NotFound)
        );

        // Expect on secret component MUST fail with SecretExpectBlocked.
        assert_eq!(
            reg.evaluate_expect(
                &TargetQuery::parse("API Key"),
                "value",
                &SnapshotValue::text("sk-live-9999"),
            ),
            Err(AgentError::SecretExpectBlocked)
        );

        // Dispatch + settle diff on secret component redacts before/after values.
        let pre = reg.entry(secret_id).unwrap().snapshot.clone();
        let turn_id = match reg
            .plan_action(
                &TargetQuery::parse("API Key"),
                ActionCall::new("set").with_arg("value", SnapshotValue::text("sk-live-new")),
            )
            .unwrap()
        {
            StepOutcome::Dispatch { turn_id, .. } => turn_id,
            other => panic!("unexpected: {other:?}"),
        };
        let post = pre
            .clone()
            .with_field("value", SnapshotValue::text("sk-live-new"));
        match reg.complete_dispatch(turn_id, &pre, &post, None).unwrap() {
            StepOutcome::Applied { diff, .. } => {
                let field_diff = diff.changed_fields.get("value").unwrap();
                assert_eq!(
                    field_diff.before,
                    Some(SnapshotValue::text(REDACTED_PLACEHOLDER))
                );
                assert_eq!(
                    field_diff.after,
                    Some(SnapshotValue::text(REDACTED_PLACEHOLDER))
                );
            }
            other => panic!("unexpected: {other:?}"),
        }

        // Unregistering hidden does NOT enter off_page; unregistering secret enters redacted.
        reg.unregister(hidden_id);
        assert!(reg.off_page_entries().is_empty());
        reg.unregister(secret_id);
        assert_eq!(reg.off_page_entries().len(), 1);
        assert_eq!(
            reg.off_page_entries()[0].snapshot.fields.get("value"),
            Some(&SnapshotValue::text(REDACTED_PLACEHOLDER))
        );
        assert!(reg.entry(visible_id).is_some());
    }

    #[test]
    fn host_canceled_and_controlled_rejected_dispatches_report_refused() {
        let mut reg = AgentRegistry::new();
        let pre = ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(false));
        let _id = reg.register(
            AgentMetadata::new("switch", "Auto renew"),
            pre.clone(),
            toggle_actions(),
        );

        // Case 1: Uncontrolled listener cancels via ChangeContext::cancel().
        let (turn_id, mut dispatch) = match reg
            .plan_action(&TargetQuery::parse("Auto renew"), ActionCall::new("toggle"))
            .unwrap()
        {
            StepOutcome::Dispatch { turn_id, dispatch } => (turn_id, dispatch),
            other => panic!("unexpected: {other:?}"),
        };
        let mut gate = TransitionGate::new_uncontrolled(false);
        let token = gate.begin_ask(true, &dispatch.ctx).unwrap();
        dispatch.ctx.cancel();
        assert_eq!(
            gate.finish_ask(token, true, &dispatch.ctx),
            CommitDecision::Canceled
        );
        let post_after_cancel =
            ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(*gate.value()));
        let outcome = reg
            .complete_dispatch(
                turn_id,
                &pre,
                &post_after_cancel,
                Some((String::from("checked"), SnapshotValue::Bool(true))),
            )
            .unwrap();
        assert!(matches!(
            outcome,
            StepOutcome::Refused {
                expected_field,
                expected_value: SnapshotValue::Bool(true),
                actual_value: Some(SnapshotValue::Bool(false)),
                ..
            } if expected_field == "checked"
        ));
        assert_eq!(*reg.turn_state(), TurnState::Idle);

        // Case 2: Controlled parent rejects by keeping value false.
        let (turn_id_2, dispatch_2) = match reg
            .plan_action(&TargetQuery::parse("Auto renew"), ActionCall::new("toggle"))
            .unwrap()
        {
            StepOutcome::Dispatch { turn_id, dispatch } => (turn_id, dispatch),
            other => panic!("unexpected: {other:?}"),
        };
        let mut controlled = TransitionGate::new_controlled(false);
        let tok_2 = controlled.begin_ask(true, &dispatch_2.ctx).unwrap();
        let _ = controlled.finish_ask(tok_2, true, &dispatch_2.ctx);
        // Parent echoes `false` back (rejection).
        assert!(controlled.sync_controlled(false).is_none());
        let post_rejected = ComponentSnapshot::new()
            .with_field("checked", SnapshotValue::Bool(*controlled.value()));
        let outcome_2 = reg
            .complete_dispatch(
                turn_id_2,
                &pre,
                &post_rejected,
                Some((String::from("checked"), SnapshotValue::Bool(true))),
            )
            .unwrap();
        assert!(matches!(outcome_2, StepOutcome::Refused { .. }));
        assert_eq!(*reg.turn_state(), TurnState::Idle);
    }

    #[test]
    fn retired_ref_reuse_and_500_entry_fifo_cap() {
        let mut reg = AgentRegistry::new();

        // Direct remount reclaims c1.
        let meta = AgentMetadata::new("switch", "Notifications")
            .with_row("Email")
            .with_section("Preferences");
        let id1 = reg.register(meta.clone(), ComponentSnapshot::new(), toggle_actions());
        assert_eq!(reg.ref_of(id1).unwrap().as_str(), "c1");
        reg.unregister(id1);

        let id2 = reg.register(meta, ComponentSnapshot::new(), toggle_actions());
        assert_eq!(reg.ref_of(id2).unwrap().as_str(), "c1");
        reg.unregister(id2);

        // Push 501 distinct entries through register -> unregister.
        let mut fresh = AgentRegistry::new();
        for idx in 1..=(MAX_RETIRED_REFS + 1) {
            let m = AgentMetadata::new("button", format!("Item {idx}"));
            let cid = fresh.register(m, ComponentSnapshot::new(), press_actions());
            fresh.unregister(cid);
        }
        assert_eq!(fresh.retired_ref_count(), MAX_RETIRED_REFS);

        // Oldest entry ("Item 1", originally c1) was evicted -> gets fresh c502.
        let re_1 = fresh.register(
            AgentMetadata::new("button", "Item 1"),
            ComponentSnapshot::new(),
            press_actions(),
        );
        assert_eq!(
            fresh.ref_of(re_1).unwrap().as_str(),
            format!("c{}", MAX_RETIRED_REFS + 2)
        );

        // Second entry ("Item 2", originally c2) is still within the 500-entry queue -> reclaims c2.
        let re_2 = fresh.register(
            AgentMetadata::new("button", "Item 2"),
            ComponentSnapshot::new(),
            press_actions(),
        );
        assert_eq!(fresh.ref_of(re_2).unwrap().as_str(), "c2");
    }

    #[test]
    fn off_page_buffer_enforces_50_entry_cap() {
        let mut reg = AgentRegistry::new();
        for idx in 1..=55 {
            let cid = reg.register(
                AgentMetadata::new("button", format!("Row {idx}")),
                ComponentSnapshot::new().with_field("idx", SnapshotValue::Int(idx)),
                press_actions(),
            );
            reg.unregister(cid);
        }
        assert_eq!(reg.off_page_entries().len(), MAX_OFF_PAGE_ENTRIES);
        // Entries 1..=5 were evicted; oldest retained is Row 6, newest is Row 55.
        assert_eq!(reg.off_page_entries().front().unwrap().label, "Row 6");
        assert_eq!(reg.off_page_entries().back().unwrap().label, "Row 55");
    }

    #[test]
    fn target_resolver_rejects_ambiguity_and_supports_section_paths_items_and_kind() {
        let mut reg = AgentRegistry::new();
        let billing_id = reg.register(
            AgentMetadata::new("switch", "Auto renew").with_section("Billing"),
            ComponentSnapshot::new(),
            toggle_actions(),
        );
        let notify_id = reg.register(
            AgentMetadata::new("switch", "Auto renew").with_section("Notifications"),
            ComponentSnapshot::new(),
            toggle_actions(),
        );
        let row_a_delete = reg.register(
            AgentMetadata::new("button", "Delete")
                .with_section("Invoices")
                .with_row("Invoice 42"),
            ComponentSnapshot::new(),
            press_actions(),
        );
        let _row_b_delete = reg.register(
            AgentMetadata::new("button", "Delete")
                .with_section("Invoices")
                .with_row("Invoice 99"),
            ComponentSnapshot::new(),
            press_actions(),
        );
        let select_id = reg.register(
            AgentMetadata::new("select", "Automatic timezone"),
            ComponentSnapshot::new()
                .with_items(vec![String::from("UTC"), String::from("Asia/Seoul")]),
            vec![ActionDescriptor::new("select", "Select timezone", true)],
        );

        // Ambiguous label returns structured candidates instead of guessing.
        assert_eq!(
            reg.resolve_target(&TargetQuery::parse("Auto renew")),
            Err(ResolveError::AmbiguousTarget {
                query: String::from("Auto renew"),
                candidates: vec![AgentRef::from("c1"), AgentRef::from("c2")],
            })
        );

        // Section-scoped path disambiguates cleanly.
        assert_eq!(
            reg.resolve_target(&TargetQuery::parse("Billing > Auto renew")),
            Ok(billing_id)
        );
        assert_eq!(
            reg.resolve_target(&TargetQuery::parse("Notifications > Auto renew")),
            Ok(notify_id)
        );

        // Row-scoped path disambiguates duplicate row buttons.
        assert_eq!(
            reg.resolve_target(&TargetQuery::parse("Invoices > Invoice 42 > Delete")),
            Ok(row_a_delete)
        );
        assert_eq!(
            reg.resolve_target(&TargetQuery::parse("Invoice 42")),
            Ok(row_a_delete)
        );

        // Whole-word matching does NOT falsely match "Automatic" for "Auto".
        assert_eq!(
            reg.resolve_target(&TargetQuery::label("Auto")),
            Err(ResolveError::AmbiguousTarget {
                query: String::from("Auto"),
                candidates: vec![AgentRef::from("c1"), AgentRef::from("c2")],
            })
        );

        // Item label and unique kind resolution.
        assert_eq!(
            reg.resolve_target(&TargetQuery::parse("Asia/Seoul")),
            Ok(select_id)
        );
        assert_eq!(
            reg.resolve_target(&TargetQuery::kind("select")),
            Ok(select_id)
        );
        // Ambiguous kind returns AmbiguousTarget.
        assert_eq!(
            reg.resolve_target(&TargetQuery::kind("switch")),
            Err(ResolveError::AmbiguousTarget {
                query: String::from("switch"),
                candidates: vec![AgentRef::from("c1"), AgentRef::from("c2")],
            })
        );
    }

    #[test]
    fn batch_runner_executes_act_expect_and_secret_expect_block() {
        let mut reg = AgentRegistry::new();
        let switch_pre = ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(false));
        let _switch_id = reg.register(
            AgentMetadata::new("switch", "Sync enabled"),
            switch_pre.clone(),
            toggle_actions(),
        );
        let _secret_id = reg.register(
            AgentMetadata::new("input", "Password").with_secret(true),
            ComponentSnapshot::new().with_field("value", SnapshotValue::text("hunter2")),
            vec![ActionDescriptor::new("set", "Set password", true)],
        );

        let plan = BatchPlan::new()
            .act(
                "Sync enabled",
                ActionCall::new("toggle"),
                Some((String::from("checked"), SnapshotValue::Bool(true))),
            )
            .expect("Sync enabled", "checked", SnapshotValue::Bool(true))
            .expect("Password", "value", SnapshotValue::text("hunter2"));

        let mut runner = BatchRunner::new(plan);

        // Step 0: Act
        let turn_id = match runner.next_step(&mut reg).unwrap().unwrap() {
            StepOutcome::Dispatch { turn_id, .. } => turn_id,
            other => panic!("unexpected: {other:?}"),
        };
        let switch_post = ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(true));
        let settled = runner
            .settle_dispatch(&mut reg, turn_id, &switch_pre, &switch_post)
            .unwrap();
        assert!(matches!(settled, StepOutcome::Applied { .. }));

        // Step 1: Expect on visible switch passes.
        let expect_ok = runner.next_step(&mut reg).unwrap().unwrap();
        assert!(matches!(expect_ok, StepOutcome::ExpectMatched { .. }));

        // Step 2: Expect on secret component is strictly blocked.
        assert_eq!(
            runner.next_step(&mut reg),
            Err(AgentError::SecretExpectBlocked)
        );
    }
}
