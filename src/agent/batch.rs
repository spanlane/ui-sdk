//! Batch action plans, post-settle snapshot diffing, and refusal detection.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::policy::{AgentError, ApprovalDecision, StepOutcome};
use super::registry::AgentRegistry;
use super::resolver::TargetQuery;
use super::types::{ActionCall, ComponentSnapshot, SnapshotValue};

/// Before/after pair for a single changed snapshot field.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FieldDiff {
    pub before: Option<SnapshotValue>,
    pub after: Option<SnapshotValue>,
}

/// Structured diff between pre-dispatch and post-settle component snapshots.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SnapshotDiff {
    pub changed_fields: BTreeMap<String, FieldDiff>,
    pub items_changed: bool,
    pub text_changed: bool,
    pub error_changed: bool,
    pub pending_changed: bool,
}

impl SnapshotDiff {
    /// Computes the diff between `pre` and `post`, redacting all values when `secret` is `true`.
    pub fn compute(pre: &ComponentSnapshot, post: &ComponentSnapshot, secret: bool) -> Self {
        let mut changed_fields = BTreeMap::new();

        for (key, before_val) in &pre.fields {
            match post.fields.get(key) {
                Some(after_val) if after_val == before_val => {}
                Some(after_val) => {
                    changed_fields.insert(
                        key.clone(),
                        FieldDiff {
                            before: Some(if secret {
                                SnapshotValue::redacted()
                            } else {
                                before_val.clone()
                            }),
                            after: Some(if secret {
                                SnapshotValue::redacted()
                            } else {
                                after_val.clone()
                            }),
                        },
                    );
                }
                None => {
                    changed_fields.insert(
                        key.clone(),
                        FieldDiff {
                            before: Some(if secret {
                                SnapshotValue::redacted()
                            } else {
                                before_val.clone()
                            }),
                            after: None,
                        },
                    );
                }
            }
        }

        for (key, after_val) in &post.fields {
            if !pre.fields.contains_key(key) {
                changed_fields.insert(
                    key.clone(),
                    FieldDiff {
                        before: None,
                        after: Some(if secret {
                            SnapshotValue::redacted()
                        } else {
                            after_val.clone()
                        }),
                    },
                );
            }
        }

        Self {
            changed_fields,
            items_changed: pre.items != post.items,
            text_changed: pre.text != post.text,
            error_changed: pre.error != post.error,
            pending_changed: pre.pending != post.pending,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.changed_fields.is_empty()
            && !self.items_changed
            && !self.text_changed
            && !self.error_changed
            && !self.pending_changed
    }
}

/// Single step in a multi-step agent [`BatchPlan`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BatchStep {
    /// Plan and dispatch an action, optionally asserting a post-settle field value.
    Act {
        target: TargetQuery,
        call: ActionCall,
        expected_field: Option<(String, SnapshotValue)>,
    },
    /// Read-only assertion on a visible, non-secret component field.
    Expect {
        target: TargetQuery,
        field: String,
        expected: SnapshotValue,
    },
}

/// Ordered sequence of actions and assertions executed step-by-step against [`AgentRegistry`].
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BatchPlan {
    pub steps: Vec<BatchStep>,
}

impl BatchPlan {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_steps(steps: Vec<BatchStep>) -> Self {
        Self { steps }
    }

    pub fn push(mut self, step: BatchStep) -> Self {
        self.steps.push(step);
        self
    }

    pub fn act(
        mut self,
        target: impl Into<TargetQuery>,
        call: ActionCall,
        expected_field: Option<(String, SnapshotValue)>,
    ) -> Self {
        self.steps.push(BatchStep::Act {
            target: target.into(),
            call,
            expected_field,
        });
        self
    }

    pub fn expect(
        mut self,
        target: impl Into<TargetQuery>,
        field: impl Into<String>,
        expected: SnapshotValue,
    ) -> Self {
        self.steps.push(BatchStep::Expect {
            target: target.into(),
            field: field.into(),
            expected,
        });
        self
    }
}

/// Non-blocking stepper for driving a [`BatchPlan`] across host UI settles and
/// human approval cycles without holding locks or references.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BatchRunner {
    plan: BatchPlan,
    cursor: usize,
    halted: bool,
    pending_expected: Option<(String, SnapshotValue)>,
    results: Vec<StepOutcome>,
}

impl BatchRunner {
    pub fn new(plan: BatchPlan) -> Self {
        Self {
            plan,
            cursor: 0,
            halted: false,
            pending_expected: None,
            results: Vec::new(),
        }
    }

    #[inline]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    #[inline]
    pub fn is_finished(&self) -> bool {
        self.halted || (self.cursor >= self.plan.steps.len() && self.pending_expected.is_none())
    }

    #[inline]
    pub fn results(&self) -> &[StepOutcome] {
        &self.results
    }

    /// Plans the next step in the batch.
    ///
    /// - Returns `Ok(None)` when all steps are complete or the batch halted.
    /// - For [`BatchStep::Expect`], evaluates immediately and advances cursor;
    ///   halts the batch on [`StepOutcome::ExpectMismatch`].
    /// - For [`BatchStep::Act`], returns [`StepOutcome::Dispatch`] or
    ///   [`StepOutcome::NeedsApproval`]; host later calls [`Self::resume_approval`]
    ///   and/or [`Self::settle_dispatch`].
    pub fn next_step(
        &mut self,
        registry: &mut AgentRegistry,
    ) -> Result<Option<StepOutcome>, AgentError> {
        if self.halted || self.cursor >= self.plan.steps.len() {
            return Ok(None);
        }

        let step = self.plan.steps[self.cursor].clone();
        match step {
            BatchStep::Expect {
                target,
                field,
                expected,
            } => {
                let outcome = registry.evaluate_expect(&target, &field, &expected)?;
                let mismatched = matches!(outcome, StepOutcome::ExpectMismatch { .. });
                self.results.push(outcome.clone());
                self.cursor += 1;
                if mismatched {
                    self.halted = true;
                }
                Ok(Some(outcome))
            }
            BatchStep::Act {
                target,
                call,
                expected_field,
            } => {
                let outcome = registry.plan_action(&target, call)?;
                self.pending_expected = expected_field;
                Ok(Some(outcome))
            }
        }
    }

    /// Forwards a human approval decision for a paused `Act` step.
    pub fn resume_approval(
        &mut self,
        registry: &mut AgentRegistry,
        approval_id: u64,
        decision: ApprovalDecision,
    ) -> Result<StepOutcome, AgentError> {
        match registry.resume_approval(approval_id, decision) {
            Ok(outcome) => {
                if matches!(outcome, StepOutcome::Denied { .. }) {
                    self.pending_expected = None;
                    self.results.push(outcome.clone());
                    self.cursor += 1;
                    self.halted = true;
                }
                Ok(outcome)
            }
            Err(err) => {
                if matches!(
                    err,
                    AgentError::ApprovalMutationLimitExceeded
                        | AgentError::NotFound
                        | AgentError::BlockedInert
                        | AgentError::BlockedDisabled
                        | AgentError::UnknownAction
                ) {
                    self.pending_expected = None;
                    self.halted = true;
                }
                Err(err)
            }
        }
    }

    /// Settles an active `Act` dispatch using pre/post snapshots and advances the batch.
    pub fn settle_dispatch(
        &mut self,
        registry: &mut AgentRegistry,
        turn_id: u64,
        pre_snapshot: &ComponentSnapshot,
        post_snapshot: &ComponentSnapshot,
    ) -> Result<StepOutcome, AgentError> {
        let expected = self.pending_expected.take();
        let outcome = registry.complete_dispatch(turn_id, pre_snapshot, post_snapshot, expected)?;
        let refused = matches!(outcome, StepOutcome::Refused { .. });
        self.results.push(outcome.clone());
        self.cursor += 1;
        if refused {
            self.halted = true;
        }
        Ok(outcome)
    }
}
