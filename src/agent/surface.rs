//! Pure-data boundary scope inheritance, author hints, and primitive surface
//! metadata resolution.

use alloc::string::String;
use alloc::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::types::{ActionDescriptor, AgentMetadata, ComponentSnapshot};

/// Inheritable boundary scope propagated across component subtrees to supply
/// section paths and monotonic security policy defaults.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AgentBoundaryScope {
    pub sections: Vec<String>,
    pub hidden: bool,
    pub secret: bool,
    pub inert: bool,
    pub confirm: Option<String>,
}

impl AgentBoundaryScope {
    /// Creates an empty [`AgentBoundaryScope`] with no sections and all flags false.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a single section segment to this boundary scope.
    pub fn with_section(mut self, section: impl Into<String>) -> Self {
        self.sections.push(section.into());
        self
    }

    /// Replaces the section list for this boundary scope.
    pub fn with_sections(mut self, sections: Vec<String>) -> Self {
        self.sections = sections;
        self
    }

    /// Marks whether components inside this scope are hidden from agents.
    pub fn with_hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Marks whether components inside this scope are treated as secret.
    pub fn with_secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self
    }

    /// Marks whether components inside this scope are inert to agent actions.
    pub fn with_inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    /// Sets a confirmation prompt default for components inside this scope.
    pub fn with_confirm(mut self, prompt: impl Into<String>) -> Self {
        self.confirm = Some(prompt.into());
        self
    }

    /// Merges a nested `child` scope onto `self` with monotonic security propagation.
    ///
    /// - `sections` concatenates `self.sections` followed by `child.sections`.
    /// - `hidden`, `secret`, and `inert` are OR-propagated (`self || child`).
    /// - `confirm` uses `child.confirm` when `Some`, otherwise preserves `self.confirm`.
    pub fn merge_child(&self, child: &Self) -> Self {
        let mut sections = Vec::with_capacity(self.sections.len() + child.sections.len());
        sections.extend(self.sections.iter().cloned());
        sections.extend(child.sections.iter().cloned());

        Self {
            sections,
            hidden: self.hidden || child.hidden,
            secret: self.secret || child.secret,
            inert: self.inert || child.inert,
            confirm: child.confirm.clone().or_else(|| self.confirm.clone()),
        }
    }
}

/// Per-component author hints layered onto an [`AgentSurface`] and optional
/// ancestor [`AgentBoundaryScope`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AgentHints {
    pub label: Option<String>,
    pub row: Option<String>,
    pub section: Option<String>,
    pub hidden: bool,
    pub secret: bool,
    pub inert: bool,
    pub confirm: Option<String>,
    pub reveals: Vec<String>,
}

impl AgentHints {
    /// Creates empty [`AgentHints`] with no overrides and all flags false.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_row(mut self, row: impl Into<String>) -> Self {
        self.row = Some(row.into());
        self
    }

    pub fn with_section(mut self, section: impl Into<String>) -> Self {
        self.section = Some(section.into());
        self
    }

    pub fn with_hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    pub fn with_secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self
    }

    pub fn with_inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    pub fn with_confirm(mut self, prompt: impl Into<String>) -> Self {
        self.confirm = Some(prompt.into());
        self
    }

    pub fn with_reveals(mut self, reveals: Vec<String>) -> Self {
        self.reveals = reveals;
        self
    }

    pub fn with_reveal(mut self, reveal: impl Into<String>) -> Self {
        self.reveals.push(reveal.into());
        self
    }
}

/// Pure-data primitive surface description resolved into [`AgentMetadata`] before
/// registration with an [`super::registry::AgentRegistry`].
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AgentSurface {
    pub kind: String,
    pub default_label: String,
    pub disabled: bool,
    pub snapshot: ComponentSnapshot,
    pub actions: Vec<ActionDescriptor>,
}

impl AgentSurface {
    /// Creates an [`AgentSurface`] with the given `kind` and fallback `default_label`.
    pub fn new(kind: impl Into<String>, default_label: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            default_label: default_label.into(),
            disabled: false,
            snapshot: ComponentSnapshot::new(),
            actions: Vec::new(),
        }
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_snapshot(mut self, snapshot: ComponentSnapshot) -> Self {
        self.snapshot = snapshot;
        self
    }

    pub fn with_actions(mut self, actions: Vec<ActionDescriptor>) -> Self {
        self.actions = actions;
        self
    }

    pub fn with_action(mut self, action: ActionDescriptor) -> Self {
        self.actions.push(action);
        self
    }

    /// Resolves final [`AgentMetadata`] from this surface, an optional ancestor
    /// [`AgentBoundaryScope`], and optional per-instance [`AgentHints`].
    ///
    /// Security flags (`hidden`, `secret`, `inert`) are monotonically OR-propagated
    /// across `scope` and `hints`. `sections` starts from `scope.sections` and appends
    /// `hints.section` if provided. `label` uses `hints.label` or falls back to
    /// `self.default_label`. `confirm` prefers `hints.confirm` over `scope.confirm`.
    pub fn resolve_metadata(
        &self,
        scope: Option<&AgentBoundaryScope>,
        hints: Option<&AgentHints>,
    ) -> AgentMetadata {
        let mut sections = scope.map(|s| s.sections.clone()).unwrap_or_default();
        if let Some(section) = hints.and_then(|h| h.section.as_ref()) {
            sections.push(section.clone());
        }

        let label = hints
            .and_then(|h| h.label.clone())
            .unwrap_or_else(|| self.default_label.clone());
        let row = hints.and_then(|h| h.row.clone());
        let hidden = scope.is_some_and(|s| s.hidden) || hints.is_some_and(|h| h.hidden);
        let secret = scope.is_some_and(|s| s.secret) || hints.is_some_and(|h| h.secret);
        let inert = scope.is_some_and(|s| s.inert) || hints.is_some_and(|h| h.inert);
        let confirm = hints
            .and_then(|h| h.confirm.clone())
            .or_else(|| scope.and_then(|s| s.confirm.clone()));
        let reveals = hints.map(|h| h.reveals.clone()).unwrap_or_default();

        AgentMetadata {
            kind: self.kind.clone(),
            label,
            row,
            sections,
            hidden,
            secret,
            confirm,
            inert,
            disabled: self.disabled,
            reveals,
            meta_epoch: 0,
        }
    }
}
