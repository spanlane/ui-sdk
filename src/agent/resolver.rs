//! Deterministic target resolution over visible registered components.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::types::{AgentRef, ComponentEntry, ComponentId};

/// Query describing how to locate a registered UI component.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TargetQuery {
    /// Exact agent reference handle (e.g. `"c1"`).
    Ref(AgentRef),
    /// Section-scoped path followed by a target label/row (e.g. `"Billing > Auto renew"`).
    SectionPath {
        sections: Vec<String>,
        target: String,
    },
    /// Whole-word case-folded match against `label` or `row`.
    Label(String),
    /// Match against a visible non-secret component's `snapshot.items`.
    Item(String),
    /// Case-folded match against `meta.kind`.
    Kind(String),
    /// Free-form query resolved via deterministic cascade:
    /// exact ref -> section path (`>` separated) -> exact label/row ->
    /// whole-word label/row -> item label -> kind.
    Text(String),
}

impl TargetQuery {
    #[inline]
    pub fn by_ref(ref_id: impl Into<AgentRef>) -> Self {
        Self::Ref(ref_id.into())
    }

    #[inline]
    pub fn section_path(sections: Vec<String>, target: impl Into<String>) -> Self {
        Self::SectionPath {
            sections,
            target: target.into(),
        }
    }

    #[inline]
    pub fn label(label: impl Into<String>) -> Self {
        Self::Label(label.into())
    }

    #[inline]
    pub fn item(item: impl Into<String>) -> Self {
        Self::Item(item.into())
    }

    #[inline]
    pub fn kind(kind: impl Into<String>) -> Self {
        Self::Kind(kind.into())
    }

    #[inline]
    pub fn parse(raw: impl Into<String>) -> Self {
        Self::Text(raw.into())
    }

    fn display_query(&self) -> String {
        match self {
            Self::Ref(r) => r.0.clone(),
            Self::SectionPath { sections, target } => {
                let mut out = String::new();
                for section in sections {
                    if !out.is_empty() {
                        out.push_str(" > ");
                    }
                    out.push_str(section);
                }
                if !out.is_empty() {
                    out.push_str(" > ");
                }
                out.push_str(target);
                out
            }
            Self::Label(s) | Self::Item(s) | Self::Kind(s) | Self::Text(s) => s.clone(),
        }
    }
}

impl From<&str> for TargetQuery {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(String::from(value))
    }
}

impl From<String> for TargetQuery {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<AgentRef> for TargetQuery {
    #[inline]
    fn from(value: AgentRef) -> Self {
        Self::Ref(value)
    }
}

/// Failure modes returned by [`TargetResolver::resolve`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ResolveError {
    /// No visible component matched the query.
    NotFound,
    /// Multiple visible components matched the query; resolution refuses to guess.
    AmbiguousTarget {
        query: String,
        candidates: Vec<AgentRef>,
    },
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("target component not found"),
            Self::AmbiguousTarget { query, candidates } => {
                write!(
                    f,
                    "ambiguous target query '{query}' matched {} candidates",
                    candidates.len()
                )
            }
        }
    }
}

impl core::error::Error for ResolveError {}

/// Stateless deterministic resolver over registered component entries.
#[derive(Clone, Copy, Debug, Default)]
pub struct TargetResolver;

impl TargetResolver {
    /// Resolves `query` against visible (non-hidden) entries in `entries`.
    ///
    /// Strictly skips `hidden` entries and returns [`ResolveError::AmbiguousTarget`]
    /// whenever more than one candidate matches at the winning specificity tier.
    pub fn resolve(
        entries: &BTreeMap<ComponentId, ComponentEntry>,
        query: &TargetQuery,
    ) -> Result<ComponentId, ResolveError> {
        let query_label = query.display_query();
        match query {
            TargetQuery::Ref(ref_id) => Self::resolve_exact_ref(entries, ref_id.as_str()),
            TargetQuery::SectionPath { sections, target } => {
                Self::resolve_section_path(entries, sections, target, &query_label)
            }
            TargetQuery::Label(text) => Self::resolve_label_or_row(entries, text, &query_label),
            TargetQuery::Item(text) => Self::resolve_item(entries, text, &query_label),
            TargetQuery::Kind(kind) => Self::resolve_kind(entries, kind, &query_label),
            TargetQuery::Text(raw) => Self::resolve_text(entries, raw),
        }
    }

    fn resolve_text(
        entries: &BTreeMap<ComponentId, ComponentEntry>,
        raw: &str,
    ) -> Result<ComponentId, ResolveError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ResolveError::NotFound);
        }

        // 1. Exact ref_id match
        if let Ok(id) = Self::resolve_exact_ref(entries, trimmed) {
            return Ok(id);
        }

        // 2. Section-scoped path when query contains '>'
        if trimmed.contains('>') {
            let parts: Vec<String> = trimmed
                .split('>')
                .map(|part| String::from(part.trim()))
                .filter(|part| !part.is_empty())
                .collect();
            if parts.len() >= 2 {
                let (sections, last) = parts.split_at(parts.len() - 1);
                return Self::resolve_section_path(entries, sections, &last[0], trimmed);
            }
        }

        // 3 & 4. Exact then whole-word label / row match
        match Self::resolve_label_or_row(entries, trimmed, trimmed) {
            Ok(id) => return Ok(id),
            Err(err @ ResolveError::AmbiguousTarget { .. }) => return Err(err),
            Err(ResolveError::NotFound) => {}
        }

        // 5. Item label match (non-secret components only)
        match Self::resolve_item(entries, trimmed, trimmed) {
            Ok(id) => return Ok(id),
            Err(err @ ResolveError::AmbiguousTarget { .. }) => return Err(err),
            Err(ResolveError::NotFound) => {}
        }

        // 6. Kind match
        Self::resolve_kind(entries, trimmed, trimmed)
    }

    fn resolve_exact_ref(
        entries: &BTreeMap<ComponentId, ComponentEntry>,
        ref_str: &str,
    ) -> Result<ComponentId, ResolveError> {
        let target = ref_str.trim();
        if target.is_empty() {
            return Err(ResolveError::NotFound);
        }
        for entry in entries.values() {
            if entry.meta.hidden {
                continue;
            }
            if entry.ref_id.as_str() == target {
                return Ok(entry.id);
            }
        }
        Err(ResolveError::NotFound)
    }

    fn resolve_section_path(
        entries: &BTreeMap<ComponentId, ComponentEntry>,
        sections: &[String],
        target: &str,
        query_label: &str,
    ) -> Result<ComponentId, ResolveError> {
        let section_tokens: Vec<Vec<String>> =
            sections.iter().map(|s| tokenize_words(s)).collect();
        if section_tokens.is_empty() || section_tokens.iter().any(|t| t.is_empty()) {
            return Err(ResolveError::NotFound);
        }
        let target_tokens = tokenize_words(target);
        if target_tokens.is_empty() {
            return Err(ResolveError::NotFound);
        }

        let scoped: Vec<&ComponentEntry> = entries
            .values()
            .filter(|entry| !entry.meta.hidden && matches_section_scope(entry, &section_tokens))
            .collect();

        if scoped.is_empty() {
            return Err(ResolveError::NotFound);
        }

        // Exact label or row match inside section scope
        let exact: Vec<(ComponentId, AgentRef)> = scoped
            .iter()
            .filter(|entry| entry_exact_label_or_row(entry, &target_tokens))
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        if !exact.is_empty() {
            return finalize_matches(query_label, exact);
        }

        // Whole-word label or row match inside section scope
        let whole_word: Vec<(ComponentId, AgentRef)> = scoped
            .iter()
            .filter(|entry| entry_whole_word_label_or_row(entry, &target_tokens))
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        if !whole_word.is_empty() {
            return finalize_matches(query_label, whole_word);
        }

        // Item label match inside section scope (skip secret entries)
        let item_matches: Vec<(ComponentId, AgentRef)> = scoped
            .iter()
            .filter(|entry| !entry.meta.secret && entry_matches_item(entry, &target_tokens, false))
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        if !item_matches.is_empty() {
            return finalize_matches(query_label, item_matches);
        }

        Err(ResolveError::NotFound)
    }

    fn resolve_label_or_row(
        entries: &BTreeMap<ComponentId, ComponentEntry>,
        text: &str,
        query_label: &str,
    ) -> Result<ComponentId, ResolveError> {
        let needle = tokenize_words(text);
        if needle.is_empty() {
            return Err(ResolveError::NotFound);
        }

        let exact: Vec<(ComponentId, AgentRef)> = entries
            .values()
            .filter(|entry| !entry.meta.hidden && entry_exact_label_or_row(entry, &needle))
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        if !exact.is_empty() {
            return finalize_matches(query_label, exact);
        }

        let whole_word: Vec<(ComponentId, AgentRef)> = entries
            .values()
            .filter(|entry| !entry.meta.hidden && entry_whole_word_label_or_row(entry, &needle))
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        finalize_matches(query_label, whole_word)
    }

    fn resolve_item(
        entries: &BTreeMap<ComponentId, ComponentEntry>,
        text: &str,
        query_label: &str,
    ) -> Result<ComponentId, ResolveError> {
        let needle = tokenize_words(text);
        if needle.is_empty() {
            return Err(ResolveError::NotFound);
        }

        let exact: Vec<(ComponentId, AgentRef)> = entries
            .values()
            .filter(|entry| {
                !entry.meta.hidden
                    && !entry.meta.secret
                    && entry_matches_item(entry, &needle, true)
            })
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        if !exact.is_empty() {
            return finalize_matches(query_label, exact);
        }

        let whole_word: Vec<(ComponentId, AgentRef)> = entries
            .values()
            .filter(|entry| {
                !entry.meta.hidden
                    && !entry.meta.secret
                    && entry_matches_item(entry, &needle, false)
            })
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        finalize_matches(query_label, whole_word)
    }

    fn resolve_kind(
        entries: &BTreeMap<ComponentId, ComponentEntry>,
        kind: &str,
        query_label: &str,
    ) -> Result<ComponentId, ResolveError> {
        let needle = tokenize_words(kind);
        if needle.is_empty() {
            return Err(ResolveError::NotFound);
        }
        let matches: Vec<(ComponentId, AgentRef)> = entries
            .values()
            .filter(|entry| !entry.meta.hidden && tokenize_words(&entry.meta.kind) == needle)
            .map(|entry| (entry.id, entry.ref_id.clone()))
            .collect();
        finalize_matches(query_label, matches)
    }
}

fn finalize_matches(
    query: &str,
    matches: Vec<(ComponentId, AgentRef)>,
) -> Result<ComponentId, ResolveError> {
    match matches.len() {
        0 => Err(ResolveError::NotFound),
        1 => Ok(matches[0].0),
        _ => Err(ResolveError::AmbiguousTarget {
            query: String::from(query),
            candidates: matches.into_iter().map(|(_, ref_id)| ref_id).collect(),
        }),
    }
}

fn tokenize_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for ch in input.chars() {
        if ch.is_alphanumeric() {
            for lowered in ch.to_lowercase() {
                current.push(lowered);
            }
        } else if !current.is_empty() {
            words.push(core::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

fn contains_whole_words(haystack: &[String], needle: &[String]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn entry_exact_label_or_row(entry: &ComponentEntry, needle: &[String]) -> bool {
    if tokenize_words(&entry.meta.label) == needle {
        return true;
    }
    if let Some(row) = &entry.meta.row {
        if tokenize_words(row) == needle {
            return true;
        }
    }
    false
}

fn entry_whole_word_label_or_row(entry: &ComponentEntry, needle: &[String]) -> bool {
    let label_words = tokenize_words(&entry.meta.label);
    if contains_whole_words(&label_words, needle) {
        return true;
    }
    if let Some(row) = &entry.meta.row {
        let row_words = tokenize_words(row);
        if contains_whole_words(&row_words, needle) {
            return true;
        }
        // Also match combined "label row" or "row label" phrasing.
        let mut combined_lr = Vec::with_capacity(label_words.len() + row_words.len());
        combined_lr.extend(label_words.iter().cloned());
        combined_lr.extend(row_words.iter().cloned());
        if contains_whole_words(&combined_lr, needle) {
            return true;
        }
        let mut combined_rl = Vec::with_capacity(row_words.len() + label_words.len());
        combined_rl.extend(row_words.into_iter());
        combined_rl.extend(label_words.into_iter());
        if contains_whole_words(&combined_rl, needle) {
            return true;
        }
    }
    false
}

fn entry_matches_item(entry: &ComponentEntry, needle: &[String], exact_only: bool) -> bool {
    entry.snapshot.items.iter().any(|item| {
        let item_words = tokenize_words(item);
        if exact_only {
            item_words == needle
        } else {
            contains_whole_words(&item_words, needle)
        }
    })
}

fn matches_section_scope(entry: &ComponentEntry, requested: &[Vec<String>]) -> bool {
    // Build the entry's scope chain: explicit sections plus optional row context.
    let mut scope_chain: Vec<Vec<String>> = entry
        .meta
        .sections
        .iter()
        .map(|s| tokenize_words(s))
        .collect();
    if let Some(row) = &entry.meta.row {
        scope_chain.push(tokenize_words(row));
    }
    if scope_chain.len() < requested.len() {
        return false;
    }

    // Match requested sections as an in-order subsequence of the scope chain.
    let mut scope_idx = 0;
    for req_seg in requested {
        let mut found = false;
        while scope_idx < scope_chain.len() {
            let matches_seg = scope_chain[scope_idx] == *req_seg
                || contains_whole_words(&scope_chain[scope_idx], req_seg);
            scope_idx += 1;
            if matches_seg {
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    true
}
