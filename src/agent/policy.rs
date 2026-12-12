//! Policy gate, approval fingerprinting, and non-blocking turn/approval state machine.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::kernel::ChangeReason;

use super::batch::SnapshotDiff;
use super::resolver::ResolveError;
use super::types::{
    ActionCall, ActionDispatch, AgentRef, ComponentEntry, ComponentId, ComponentSnapshot,
    SnapshotValue,
};

/// Maximum approval attempts before a mutating confirmation target is aborted.
///
/// Attempt 1 is the initial prompt, attempt 2 is a single re-verification after
/// a fingerprint change, and reaching attempt 3 aborts with
/// [`AgentError::ApprovalMutationLimitExceeded`].
pub const MAX_APPROVAL_ATTEMPTS: u8 = 3;

/// Deterministic snapshot of all security-relevant target metadata and canonical
/// arguments captured when an approval prompt is issued.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ApprovalFingerprint {
    pub target_id: ComponentId,
    pub action: String,
    pub canonical_args: String,
    pub confirm_prompt: Option<String>,
    pub hidden: bool,
    pub inert: bool,
    pub disabled: bool,
    pub meta_epoch: u64,
}

impl ApprovalFingerprint {
    /// Computes the live approval fingerprint for `entry` and `call`.
    pub fn compute(entry: &ComponentEntry, call: &ActionCall) -> Self {
        Self {
            target_id: entry.id,
            action: call.name.clone(),
            canonical_args: canonicalize_args(&call.args),
            confirm_prompt: entry.meta.confirm.clone(),
            hidden: entry.meta.hidden,
            inert: entry.meta.inert,
            disabled: entry.meta.disabled,
            meta_epoch: entry.meta.meta_epoch,
        }
    }
}

/// Canonical string encoding for an action argument map.
pub fn canonicalize_args(args: &BTreeMap<String, SnapshotValue>) -> String {
    SnapshotValue::Map(args.clone()).canonical_encode()
}

/// Human-facing confirmation prompt metadata returned with [`StepOutcome::NeedsApproval`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ApprovalRequest {
    pub target_id: ComponentId,
    pub target_ref: AgentRef,
    pub target_label: String,
    pub action: String,
    pub prompt: String,
    pub attempt: u8,
}

/// Human decision submitted back to `AgentRegistry::resume_approval`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ApprovalDecision {
    Allow,
    Deny,
}

/// Explicit non-blocking turn lifecycle state for serialized agent operations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[allow(clippy::large_enum_variant)]
pub enum TurnState {
    #[default]
    Idle,
    Executing {
        turn_id: u64,
    },
    AwaitingApproval {
        turn_id: u64,
        approval_id: u64,
        request: ApprovalRequest,
        fingerprint: ApprovalFingerprint,
        attempts: u8,
    },
}

/// Result returned when an active agent turn is aborted and restored to [`TurnState::Idle`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AbortResult {
    pub turn_id: u64,
    pub approval_id: Option<u64>,
    pub target_id: Option<ComponentId>,
    pub reason: String,
}

/// Structured settlement report supplied by a host after executing an [`ActionDispatch`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DispatchCompletion {
    pub pre_snapshot: ComponentSnapshot,
    pub post_snapshot: ComponentSnapshot,
    pub expected_field: Option<(String, SnapshotValue)>,
    pub canceled: bool,
    pub host_error: Option<String>,
}

impl DispatchCompletion {
    /// Creates a settlement report from pre- and post-dispatch component snapshots.
    pub fn new(pre_snapshot: ComponentSnapshot, post_snapshot: ComponentSnapshot) -> Self {
        Self {
            pre_snapshot,
            post_snapshot,
            expected_field: None,
            canceled: false,
            host_error: None,
        }
    }

    /// Asserts that `key` equals `value` in `post_snapshot` for the step to count as applied.
    pub fn with_expected(mut self, key: impl Into<String>, value: SnapshotValue) -> Self {
        self.expected_field = Some((key.into(), value));
        self
    }

    /// Marks whether the host or transition gate explicitly canceled the dispatch.
    pub fn with_canceled(mut self, canceled: bool) -> Self {
        self.canceled = canceled;
        self
    }

    /// Records a host-side execution error encountered while applying the dispatch.
    pub fn with_host_error(mut self, message: impl Into<String>) -> Self {
        self.host_error = Some(message.into());
        self
    }
}

/// Result produced by planning, resuming, expecting, or settling a protocol step.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum StepOutcome {
    /// Policy gate cleared the action; host should execute `dispatch` on its UI thread
    /// and report post-settle state via `complete_dispatch`.
    Dispatch {
        turn_id: u64,
        dispatch: ActionDispatch,
    },
    /// Component requires explicit human confirmation before execution.
    NeedsApproval {
        approval_id: u64,
        request: ApprovalRequest,
        fingerprint: ApprovalFingerprint,
    },
    /// Human denied the approval request; turn returned to `Idle`.
    Denied {
        approval_id: u64,
        target_id: ComponentId,
        action: String,
    },
    /// Dispatched action settled and passed post-settle verification.
    Applied {
        turn_id: u64,
        diff: SnapshotDiff,
    },
    /// Dispatched action did not achieve the expected field state (for example,
    /// host canceled via `ChangeContext::cancel()` or controlled rejection).
    Refused {
        turn_id: u64,
        expected_field: String,
        expected_value: SnapshotValue,
        actual_value: Option<SnapshotValue>,
        diff: SnapshotDiff,
    },
    /// Dispatched action was explicitly canceled by the host or transition gate.
    Canceled {
        turn_id: u64,
        diff: SnapshotDiff,
    },
    /// Host encountered an execution error while applying the dispatched action.
    HostError {
        turn_id: u64,
        message: String,
        diff: SnapshotDiff,
    },
    /// Read-only `Expect` step matched the component's visible snapshot field.
    ExpectMatched {
        target_id: ComponentId,
        target_ref: AgentRef,
        field: String,
    },
    /// Read-only `Expect` step observed a different visible value than expected.
    ExpectMismatch {
        target_id: ComponentId,
        target_ref: AgentRef,
        field: String,
        expected: SnapshotValue,
        actual: Option<SnapshotValue>,
    },
}

/// Protocol and policy errors returned by `AgentRegistry` operations.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AgentError {
    /// Another agent turn is currently executing or awaiting human approval.
    TurnInProgress,
    /// Target component does not exist or is marked `hidden`.
    NotFound,
    /// Multiple visible components matched the target query.
    AmbiguousTarget {
        query: String,
        candidates: Vec<AgentRef>,
    },
    /// Target component is marked `inert`.
    BlockedInert,
    /// Target component is marked `disabled`.
    BlockedDisabled,
    /// Target component does not expose the requested action.
    UnknownAction,
    /// Target mutated across approval attempts and reached the re-verification limit.
    ApprovalMutationLimitExceeded,
    /// Approval resume was attempted when no approval is pending.
    NotAwaitingApproval,
    /// Supplied `approval_id` does not match the active pending approval.
    InvalidApprovalId,
    /// `complete_dispatch` was called when no turn is executing.
    NotExecuting,
    /// Supplied `turn_id` does not match the active executing turn.
    InvalidTurnId,
    /// `Expect` assertions are prohibited on `secret` components to prevent oracle leaks.
    SecretExpectBlocked,
}

impl From<ResolveError> for AgentError {
    fn from(value: ResolveError) -> Self {
        match value {
            ResolveError::NotFound => Self::NotFound,
            ResolveError::AmbiguousTarget { query, candidates } => {
                Self::AmbiguousTarget { query, candidates }
            }
        }
    }
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TurnInProgress => f.write_str("another agent turn is already in progress"),
            Self::NotFound => f.write_str("target component not found"),
            Self::AmbiguousTarget { query, candidates } => write!(
                f,
                "ambiguous target '{query}' matched {} components",
                candidates.len()
            ),
            Self::BlockedInert => f.write_str("target component is inert"),
            Self::BlockedDisabled => f.write_str("target component is disabled"),
            Self::UnknownAction => f.write_str("target component does not support this action"),
            Self::ApprovalMutationLimitExceeded => {
                f.write_str("target mutated repeatedly during approval re-verification")
            }
            Self::NotAwaitingApproval => f.write_str("registry is not awaiting approval"),
            Self::InvalidApprovalId => f.write_str("approval identifier does not match"),
            Self::NotExecuting => f.write_str("registry is not currently executing a dispatch"),
            Self::InvalidTurnId => f.write_str("turn identifier does not match active turn"),
            Self::SecretExpectBlocked => {
                f.write_str("expect assertions are blocked on secret components")
            }
        }
    }
}

impl core::error::Error for AgentError {}

/// Stateless policy enforcement helpers for target visibility, interactivity,
/// and action allowlisting.
#[derive(Clone, Copy, Debug, Default)]
pub struct PolicyGate;

impl PolicyGate {
    /// Validates that `entry` is visible, interactive, and exposes `action_name`.
    pub fn validate_action(entry: &ComponentEntry, action_name: &str) -> Result<(), AgentError> {
        if entry.meta.hidden {
            return Err(AgentError::NotFound);
        }
        if entry.meta.inert {
            return Err(AgentError::BlockedInert);
        }
        if entry.meta.disabled {
            return Err(AgentError::BlockedDisabled);
        }
        if !entry
            .actions
            .iter()
            .any(|descriptor| descriptor.name == action_name)
        {
            return Err(AgentError::UnknownAction);
        }
        Ok(())
    }

    /// Validates that `entry` is visible and not `secret` for `Expect` assertions.
    pub fn validate_expect(entry: &ComponentEntry) -> Result<(), AgentError> {
        if entry.meta.hidden {
            return Err(AgentError::NotFound);
        }
        if entry.meta.secret {
            return Err(AgentError::SecretExpectBlocked);
        }
        Ok(())
    }
}

/// Maps an agent action name onto the closest semantic [`ChangeReason`].
pub fn action_change_reason(action_name: &str) -> ChangeReason {
    match action_name {
        "toggle" => ChangeReason::Toggle,
        "open" => ChangeReason::Open,
        "close" | "dismiss" => ChangeReason::Close,
        "expand" => ChangeReason::Expand,
        "collapse" => ChangeReason::Collapse,
        "select" | "choose" => ChangeReason::Selection,
        "activate" | "click" | "press" => ChangeReason::Activation,
        "set" | "set_value" | "change" => ChangeReason::ValueChange,
        "input" | "type" => ChangeReason::Input,
        "commit" | "submit" => ChangeReason::Commit,
        "reset" | "clear" => ChangeReason::Reset,
        "focus" => ChangeReason::Focus,
        "blur" => ChangeReason::Blur,
        _ => ChangeReason::Programmatic,
    }
}
