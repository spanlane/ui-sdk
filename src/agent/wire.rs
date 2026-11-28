//! Host-neutral protocol wire envelopes and static tool descriptors.

use alloc::string::String;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::policy::{AbortResult, AgentError, ApprovalDecision, StepOutcome};
use super::registry::RegistrySnapshot;
use super::resolver::{SearchFilter, SearchPage, TargetQuery};
use super::types::{ActionCall, ComponentEntry, SnapshotValue};

/// Host-neutral request envelope handled by [`super::registry::AgentRegistry::handle_request`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AgentRequest {
    Snapshot {
        include_off_page: bool,
    },
    Search(SearchFilter),
    Query {
        target: TargetQuery,
    },
    Expect {
        target: TargetQuery,
        field: String,
        expected: SnapshotValue,
    },
    Act {
        target: TargetQuery,
        call: ActionCall,
    },
    ResumeApproval {
        approval_id: u64,
        decision: ApprovalDecision,
    },
    AbortTurn {
        turn_id: u64,
        reason: Option<String>,
    },
}

/// Host-neutral reply envelope produced by [`super::registry::AgentRegistry::handle_request`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AgentReply {
    Snapshot(RegistrySnapshot),
    Search(SearchPage),
    Component(ComponentEntry),
    Step(StepOutcome),
    Aborted(AbortResult),
    Error(AgentError),
}

/// Static descriptor for a host-exposed agent tool entry point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct AgentToolDescriptor {
    pub name: &'static str,
    pub description: &'static str,
    pub mutates_ui: bool,
}

/// Canonical static tool descriptors exposed by host adapters.
pub const AGENT_TOOL_DESCRIPTORS: [AgentToolDescriptor; 4] = [
    AgentToolDescriptor {
        name: "snapshot",
        description: "Capture a redacted snapshot of visible UI components, off-page history, and turn state.",
        mutates_ui: false,
    },
    AgentToolDescriptor {
        name: "query",
        description: "Resolve or search visible UI components and evaluate read-only field expectations.",
        mutates_ui: false,
    },
    AgentToolDescriptor {
        name: "act",
        description: "Plan and dispatch an allowlisted action against a resolved UI component.",
        mutates_ui: true,
    },
    AgentToolDescriptor {
        name: "resume_approval",
        description: "Submit a human allow or deny decision to resume an approval-gated turn.",
        mutates_ui: true,
    },
];

/// Returns the static slice of canonical agent tool descriptors.
#[inline]
pub const fn agent_tool_descriptors() -> &'static [AgentToolDescriptor] {
    &AGENT_TOOL_DESCRIPTORS
}
