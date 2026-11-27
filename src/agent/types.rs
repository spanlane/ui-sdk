//! Core pure-data types for `ui_sdk::agent`.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::kernel::ChangeContext;

/// Replacement text emitted in place of secret values across snapshots, diffs,
/// and off-page history.
pub const REDACTED_PLACEHOLDER: &str = "[redacted]";

/// Monotonic identifier assigned to each live component registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComponentId(pub u64);

impl ComponentId {
    #[inline]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for ComponentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Stable short reference handle exposed to agents (e.g. `"c1"`, `"c2"`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AgentRef(pub String);

impl AgentRef {
    #[inline]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    #[inline]
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl AsRef<str> for AgentRef {
    #[inline]
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl From<&str> for AgentRef {
    #[inline]
    fn from(value: &str) -> Self {
        Self(String::from(value))
    }
}

impl From<String> for AgentRef {
    #[inline]
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for AgentRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.as_str())
    }
}

/// Declarative identity, policy, and visibility metadata for a registered UI component.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AgentMetadata {
    pub kind: String,
    pub label: String,
    pub row: Option<String>,
    pub sections: Vec<String>,
    pub hidden: bool,
    pub secret: bool,
    pub confirm: Option<String>,
    pub inert: bool,
    pub disabled: bool,
    pub reveals: Vec<String>,
    pub meta_epoch: u64,
}

impl AgentMetadata {
    /// Creates metadata with the given `kind` and `label`, and default policy flags.
    pub fn new(kind: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            label: label.into(),
            row: None,
            sections: Vec::new(),
            hidden: false,
            secret: false,
            confirm: None,
            inert: false,
            disabled: false,
            reveals: Vec::new(),
            meta_epoch: 0,
        }
    }

    pub fn with_row(mut self, row: impl Into<String>) -> Self {
        self.row = Some(row.into());
        self
    }

    pub fn with_sections(mut self, sections: Vec<String>) -> Self {
        self.sections = sections;
        self
    }

    pub fn with_section(mut self, section: impl Into<String>) -> Self {
        self.sections.push(section.into());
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

    pub fn with_confirm(mut self, prompt: impl Into<String>) -> Self {
        self.confirm = Some(prompt.into());
        self
    }

    pub fn with_inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_reveals(mut self, reveals: Vec<String>) -> Self {
        self.reveals = reveals;
        self
    }

    /// Computes a collision-free identity key derived from `kind|label|row|sections`
    /// for matching retired references on remount.
    pub fn identity_key(&self) -> String {
        let mut out = String::new();
        push_escaped_segment(&mut out, &self.kind);
        out.push('|');
        push_escaped_segment(&mut out, &self.label);
        out.push('|');
        match &self.row {
            Some(row) => {
                out.push('1');
                out.push(':');
                push_escaped_segment(&mut out, row);
            }
            None => out.push('0'),
        }
        out.push('|');
        out.push_str(&format!("{}:", self.sections.len()));
        for (idx, section) in self.sections.iter().enumerate() {
            if idx > 0 {
                out.push('>');
            }
            push_escaped_segment(&mut out, section);
        }
        out
    }
}

fn push_escaped_segment(out: &mut String, input: &str) {
    for ch in input.chars() {
        match ch {
            '\\' | '|' | '>' | ':' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
}

/// Host-neutral structured data value used in snapshots and action arguments.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SnapshotValue {
    #[default]
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    List(Vec<SnapshotValue>),
    Map(BTreeMap<String, SnapshotValue>),
}

impl SnapshotValue {
    #[inline]
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    #[inline]
    pub fn redacted() -> Self {
        Self::Text(String::from(REDACTED_PLACEHOLDER))
    }

    /// Deterministic canonical encoding used for approval fingerprinting.
    pub fn canonical_encode(&self) -> String {
        let mut out = String::new();
        self.write_canonical(&mut out);
        out
    }

    fn write_canonical(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Int(n) => out.push_str(&format!("i:{n}")),
            Self::Float(v) => {
                if v.is_nan() {
                    out.push_str("f:NaN");
                } else if *v == 0.0 {
                    out.push_str("f:0000000000000000");
                } else {
                    out.push_str(&format!("f:{:016x}", v.to_bits()));
                }
            }
            Self::Text(s) => {
                out.push('"');
                for ch in s.chars() {
                    match ch {
                        '\\' => out.push_str("\\\\"),
                        '"' => out.push_str("\\\""),
                        '\n' => out.push_str("\\n"),
                        '\r' => out.push_str("\\r"),
                        '\t' => out.push_str("\\t"),
                        _ => out.push(ch),
                    }
                }
                out.push('"');
            }
            Self::List(items) => {
                out.push('[');
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 {
                        out.push(',');
                    }
                    item.write_canonical(out);
                }
                out.push(']');
            }
            Self::Map(entries) => {
                out.push('{');
                for (idx, (k, v)) in entries.iter().enumerate() {
                    if idx > 0 {
                        out.push(',');
                    }
                    Self::Text(k.clone()).write_canonical(out);
                    out.push(':');
                    v.write_canonical(out);
                }
                out.push('}');
            }
        }
    }
}

/// Pure-data state snapshot published by a host component.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComponentSnapshot {
    pub fields: BTreeMap<String, SnapshotValue>,
    pub items: Vec<String>,
    pub text: Option<String>,
    pub error: Option<String>,
    pub pending: bool,
}

impl ComponentSnapshot {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_field(mut self, key: impl Into<String>, value: SnapshotValue) -> Self {
        self.fields.insert(key.into(), value);
        self
    }

    pub fn with_items(mut self, items: Vec<String>) -> Self {
        self.items = items;
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn with_pending(mut self, pending: bool) -> Self {
        self.pending = pending;
        self
    }

    /// Returns a copy of this snapshot with all field values, text, and items
    /// replaced by [`REDACTED_PLACEHOLDER`].
    pub fn redacted(&self) -> Self {
        let fields = self
            .fields
            .keys()
            .map(|k| (k.clone(), SnapshotValue::redacted()))
            .collect();
        let items = self
            .items
            .iter()
            .map(|_| String::from(REDACTED_PLACEHOLDER))
            .collect();
        let text = self
            .text
            .as_ref()
            .map(|_| String::from(REDACTED_PLACEHOLDER));
        Self {
            fields,
            items,
            text,
            error: self.error.clone(),
            pending: self.pending,
        }
    }
}

/// Metadata describing an action a component accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ActionDescriptor {
    pub name: String,
    pub description: String,
    pub takes_args: bool,
}

impl ActionDescriptor {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        takes_args: bool,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            takes_args,
        }
    }
}

/// Agent-requested action invocation against a resolved component.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ActionCall {
    pub name: String,
    pub args: BTreeMap<String, SnapshotValue>,
}

impl ActionCall {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            args: BTreeMap::new(),
        }
    }

    pub fn with_args(name: impl Into<String>, args: BTreeMap<String, SnapshotValue>) -> Self {
        Self {
            name: name.into(),
            args,
        }
    }

    pub fn with_arg(mut self, key: impl Into<String>, value: SnapshotValue) -> Self {
        self.args.insert(key.into(), value);
        self
    }
}

/// Owned, thread-safe dispatch instruction emitted by the policy gate for host execution.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ActionDispatch {
    pub target_id: ComponentId,
    pub target_ref: AgentRef,
    pub action: String,
    pub args: BTreeMap<String, SnapshotValue>,
    pub ctx: ChangeContext,
}

/// Complete pure-data record for a registered UI component.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComponentEntry {
    pub id: ComponentId,
    pub ref_id: AgentRef,
    pub meta: AgentMetadata,
    pub snapshot: ComponentSnapshot,
    pub actions: Vec<ActionDescriptor>,
}

impl ComponentEntry {
    /// Returns a copy suitable for agent consumption, redacting secret fields when marked.
    pub fn for_agent(&self) -> Self {
        if self.meta.secret {
            Self {
                id: self.id,
                ref_id: self.ref_id.clone(),
                meta: self.meta.clone(),
                snapshot: self.snapshot.redacted(),
                actions: self.actions.clone(),
            }
        } else {
            self.clone()
        }
    }
}

/// Bounded historical snapshot saved when a non-hidden component unregisters.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct OffPageEntry {
    pub ref_id: AgentRef,
    pub kind: String,
    pub label: String,
    pub snapshot: ComponentSnapshot,
}
