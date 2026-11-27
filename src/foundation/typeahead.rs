//! Unified headless typeahead buffering and prefix matching for menu and select collections.

use alloc::{
    borrow::ToOwned,
    string::{String, ToString},
    vec::Vec,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Configurable behavior for [`TypeaheadBuffer`] and [`match_next_typeahead_item`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TypeaheadConfig {
    /// Idle window in milliseconds before the buffered search query resets.
    pub timeout_ms: u64,
    /// When `true`, typing a single character or repeating the same character cycles through
    /// matching items starting after the currently highlighted item (menu contract).
    /// When `false`, searches sequentially from the first enabled item without collapsing
    /// repeated characters (select contract).
    pub cycle_repeated_char: bool,
    /// When `true`, a leading space is accepted into an empty query buffer; when `false`,
    /// a leading space is ignored so `Space` can activate the currently highlighted item.
    /// In both modes, mid-search spaces (e.g. `"new y"` / `"more t"`) narrow an active query.
    pub allow_space_in_query: bool,
}

impl TypeaheadConfig {
    /// Canonical menu preset (`1000ms` timeout, repeated-char cycling, Space activates when idle).
    pub const MENU: Self = Self {
        timeout_ms: 1000,
        cycle_repeated_char: true,
        allow_space_in_query: false,
    };

    /// Canonical select preset (`500ms` timeout, direct prefix matching, spaces accepted).
    pub const SELECT: Self = Self {
        timeout_ms: 500,
        cycle_repeated_char: false,
        allow_space_in_query: true,
    };
}

impl Default for TypeaheadConfig {
    fn default() -> Self {
        Self::MENU
    }
}

/// Additive matching policy refining repeated-character and active-query Space semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TypeaheadPolicy {
    /// When `true` (default), before collapsing a repeated-character query like `"ll"`
    /// into single-character cycling (`"l"`), first check if any enabled item literally
    /// starts with `"ll"` (e.g. `"Llama"`). If found, rapid cycling is suppressed in favor
    /// of the literal double-letter prefix match.
    pub prefer_literal_repeated_prefix: bool,
    /// When `true` (default), pressing `Space` while a query is already active (within
    /// `timeout_ms`) extends the query buffer even when `allow_space_in_query` is `false`
    /// for idle leading spaces.
    pub allow_space_in_active_query: bool,
}

impl TypeaheadPolicy {
    /// Default smart policy: literal double-letter prefix wins before cycling, and active
    /// queries continue on Space.
    pub const SMART: Self = Self {
        prefer_literal_repeated_prefix: true,
        allow_space_in_active_query: true,
    };

    /// Strict cycling policy: always collapses repeated characters when `cycle_repeated_char`
    /// is enabled without checking literal double-letter prefixes first.
    pub const STRICT_CYCLE: Self = Self {
        prefer_literal_repeated_prefix: false,
        allow_space_in_active_query: true,
    };

    #[inline]
    pub const fn with_prefer_literal_repeated_prefix(mut self, enabled: bool) -> Self {
        self.prefer_literal_repeated_prefix = enabled;
        self
    }

    #[inline]
    pub const fn with_allow_space_in_active_query(mut self, enabled: bool) -> Self {
        self.allow_space_in_active_query = enabled;
        self
    }
}

impl Default for TypeaheadPolicy {
    fn default() -> Self {
        Self::SMART
    }
}

/// Trait implemented by collection items participating in typeahead prefix search.
pub trait TypeaheadItem {
    /// Stable identifier returned on match (e.g. menu item DOM ID or select option value).
    fn typeahead_id(&self) -> &str;

    /// Primary human-readable label text matched case-insensitively by prefix.
    fn typeahead_label(&self) -> &str;

    /// Optional secondary value token matched case-insensitively by prefix (used by `Select`).
    fn typeahead_value(&self) -> Option<&str> {
        None
    }

    /// Returns `true` when the item is disabled and must be skipped.
    fn typeahead_disabled(&self) -> bool {
        false
    }
}

/// Borrowed zero-allocation adapter implementing [`TypeaheadItem`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeaheadCandidate<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub value: Option<&'a str>,
    pub disabled: bool,
}

impl<'a> TypeaheadCandidate<'a> {
    #[inline]
    pub const fn label_only(id: &'a str, label: &'a str, disabled: bool) -> Self {
        Self {
            id,
            label,
            value: None,
            disabled,
        }
    }

    #[inline]
    pub const fn with_value(id: &'a str, label: &'a str, value: &'a str, disabled: bool) -> Self {
        Self {
            id,
            label,
            value: Some(value),
            disabled,
        }
    }
}

impl TypeaheadItem for TypeaheadCandidate<'_> {
    #[inline]
    fn typeahead_id(&self) -> &str {
        self.id
    }

    #[inline]
    fn typeahead_label(&self) -> &str {
        self.label
    }

    #[inline]
    fn typeahead_value(&self) -> Option<&str> {
        self.value
    }

    #[inline]
    fn typeahead_disabled(&self) -> bool {
        self.disabled
    }
}

/// Stateful typeahead prefix buffer supporting both Menu and Select contracts.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TypeaheadBuffer {
    config: TypeaheadConfig,
    #[cfg_attr(feature = "serde", serde(default))]
    policy: TypeaheadPolicy,
    search: String,
    last_typed_ms: Option<u64>,
}

impl TypeaheadBuffer {
    pub const fn new(config: TypeaheadConfig) -> Self {
        Self {
            config,
            policy: TypeaheadPolicy::SMART,
            search: String::new(),
            last_typed_ms: None,
        }
    }

    #[inline]
    pub const fn with_policy(mut self, policy: TypeaheadPolicy) -> Self {
        self.policy = policy;
        self
    }

    #[inline]
    pub const fn config(&self) -> TypeaheadConfig {
        self.config
    }

    #[inline]
    pub const fn policy(&self) -> TypeaheadPolicy {
        self.policy
    }

    #[inline]
    pub fn search(&self) -> &str {
        &self.search
    }

    #[inline]
    pub const fn last_typed_ms(&self) -> Option<u64> {
        self.last_typed_ms
    }

    /// Returns `true` while the buffer holds a non-empty query within `config.timeout_ms`.
    #[inline]
    pub fn is_active(&self, now_ms: u64) -> bool {
        !self.search.is_empty()
            && self
                .last_typed_ms
                .is_some_and(|typed_at| now_ms.saturating_sub(typed_at) < self.config.timeout_ms)
    }

    /// Returns `true` when a `Space` keystroke at `now_ms` should be consumed by typeahead
    /// rather than triggering item activation.
    #[inline]
    pub fn should_consume_space(&self, now_ms: u64) -> bool {
        if self.is_active(now_ms) {
            self.config.allow_space_in_query || self.policy.allow_space_in_active_query
        } else {
            self.config.allow_space_in_query
        }
    }

    /// Clears the buffer if `config.timeout_ms` has elapsed since the last keypress.
    /// Returns `true` if a non-empty buffer was cleared.
    pub fn expire_if_elapsed(&mut self, now_ms: u64) -> bool {
        if self.search.is_empty() {
            return false;
        }
        let elapsed = self
            .last_typed_ms
            .map(|typed_at| now_ms.saturating_sub(typed_at))
            .unwrap_or(self.config.timeout_ms);
        if elapsed >= self.config.timeout_ms {
            self.reset();
            true
        } else {
            false
        }
    }

    /// Resets the buffered query and timestamp immediately.
    pub fn reset(&mut self) {
        self.search.clear();
        self.last_typed_ms = None;
    }

    /// Appends a character to the query buffer according to [`TypeaheadConfig`] and
    /// [`TypeaheadPolicy`], returning the updated query slice if the character was accepted.
    pub fn push_query_char(&mut self, ch: char, now_ms: u64) -> Option<&str> {
        if ch.is_control() {
            return None;
        }

        self.expire_if_elapsed(now_ms);

        if ch == ' ' {
            if self.search.is_empty() {
                if !self.config.allow_space_in_query {
                    return None;
                }
            } else if !self.config.allow_space_in_query && !self.policy.allow_space_in_active_query
            {
                return None;
            }
        }

        self.search.push(ch);
        self.last_typed_ms = Some(now_ms);
        Some(&self.search)
    }

    /// Pushes a printable character and returns the matching enabled item's ID, if any.
    pub fn push_char<T: TypeaheadItem>(
        &mut self,
        ch: char,
        now_ms: u64,
        items: &[T],
        current_highlighted_id: Option<&str>,
    ) -> Option<String> {
        let query = self.push_query_char(ch, now_ms)?.to_owned();
        match_next_typeahead_item_with_policy(
            items,
            &query,
            current_highlighted_id,
            self.config.cycle_repeated_char,
            self.policy,
        )
    }
}

impl Default for TypeaheadBuffer {
    fn default() -> Self {
        Self::new(TypeaheadConfig::default())
    }
}

fn item_matches_prefix<T: TypeaheadItem>(candidate: &T, prefix_lower: &str) -> bool {
    let label_matches = candidate
        .typeahead_label()
        .trim_start()
        .to_lowercase()
        .starts_with(prefix_lower);
    let value_matches = candidate.typeahead_value().is_some_and(|value| {
        value
            .trim_start()
            .to_lowercase()
            .starts_with(prefix_lower)
    });
    label_matches || value_matches
}

/// Pure case-insensitive typeahead prefix matcher supporting both single-label (`Menu`) and
/// dual `label` + `value` (`Select`) matching, double-letter-aware rapid-cycle suppression,
/// repeated-character cycling, and mid-search spaces.
pub fn match_next_typeahead_item<T: TypeaheadItem>(
    items: &[T],
    raw_search: &str,
    current_highlighted_id: Option<&str>,
    cycle_repeated_char: bool,
) -> Option<String> {
    match_next_typeahead_item_with_policy(
        items,
        raw_search,
        current_highlighted_id,
        cycle_repeated_char,
        TypeaheadPolicy::SMART,
    )
}

/// Policy-parameterized variant of [`match_next_typeahead_item`].
pub fn match_next_typeahead_item_with_policy<T: TypeaheadItem>(
    items: &[T],
    raw_search: &str,
    current_highlighted_id: Option<&str>,
    cycle_repeated_char: bool,
    policy: TypeaheadPolicy,
) -> Option<String> {
    if raw_search.trim().is_empty() {
        return None;
    }

    let enabled: Vec<&T> = items
        .iter()
        .filter(|item| {
            !item.typeahead_disabled()
                && (!item.typeahead_label().trim().is_empty()
                    || item
                        .typeahead_value()
                        .is_some_and(|value| !value.trim().is_empty()))
        })
        .collect();
    if enabled.is_empty() {
        return None;
    }

    let lowered = raw_search.to_lowercase();
    let mut chars = lowered.chars();
    let first_char = chars.next()?;
    let is_repeated =
        cycle_repeated_char && lowered.chars().count() > 1 && chars.all(|c| c == first_char);

    let current_index = if cycle_repeated_char {
        current_highlighted_id
            .and_then(|current| enabled.iter().position(|item| item.typeahead_id() == current))
    } else {
        None
    };

    // Double-letter-aware rapid-cycle suppression: if an enabled item literally starts with
    // the repeated prefix (e.g. `"ll"` -> `"Llama"`), match it before falling back to
    // single-character cycling (`"l"`).
    if is_repeated && policy.prefer_literal_repeated_prefix {
        let start_index = current_index.unwrap_or(0);
        for offset in 0..enabled.len() {
            let candidate = enabled[(start_index + offset) % enabled.len()];
            if item_matches_prefix(candidate, &lowered) {
                return Some(candidate.typeahead_id().to_owned());
            }
        }
    }

    let normalized = if is_repeated {
        first_char.to_string()
    } else {
        lowered
    };
    let single_char_cycle = cycle_repeated_char && normalized.chars().count() == 1;

    let start_index = match current_index {
        Some(idx) if single_char_cycle => (idx + 1) % enabled.len(),
        Some(idx) => idx,
        None => 0,
    };

    for offset in 0..enabled.len() {
        let candidate = enabled[(start_index + offset) % enabled.len()];
        if item_matches_prefix(candidate, &normalized) {
            return Some(candidate.typeahead_id().to_owned());
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_preset_cycles_repeated_chars_guards_leading_space_and_allows_mid_space() {
        let items = [
            TypeaheadCandidate::label_only("i-1", "Cut", false),
            TypeaheadCandidate::label_only("i-2", "Copy", true),
            TypeaheadCandidate::label_only("i-3", "Paste", false),
            TypeaheadCandidate::label_only("i-4", "Print", false),
            TypeaheadCandidate::label_only("i-5", "More Tools", false),
        ];

        let mut buffer = TypeaheadBuffer::new(TypeaheadConfig::MENU);
        assert_eq!(buffer.config().timeout_ms, 1000);
        assert!(buffer.config().cycle_repeated_char);
        assert!(!buffer.config().allow_space_in_query);

        // Leading space does not start a search in menu mode.
        assert!(!buffer.should_consume_space(100));
        assert_eq!(buffer.push_char(' ', 100, &items, Some("i-1")), None);
        assert!(!buffer.is_active(100));

        // Repeated 'p' cycles across enabled items ("Paste" -> "Print" -> "Paste").
        assert_eq!(
            buffer.push_char('p', 200, &items, None),
            Some("i-3".to_owned())
        );
        assert!(buffer.is_active(250));
        assert!(buffer.should_consume_space(250));
        assert_eq!(
            buffer.push_char('p', 300, &items, Some("i-3")),
            Some("i-4".to_owned())
        );
        assert_eq!(
            buffer.push_char('p', 400, &items, Some("i-4")),
            Some("i-3".to_owned())
        );

        // 1000ms timeout resets buffer; multi-word query with mid-search space matches "More Tools".
        assert!(buffer.expire_if_elapsed(1400));
        assert!(!buffer.is_active(1400));
        assert!(!buffer.should_consume_space(1400));
        assert_eq!(
            buffer.push_char('m', 1500, &items, Some("i-3")),
            Some("i-5".to_owned())
        );
        assert_eq!(
            buffer.push_char('o', 1600, &items, Some("i-5")),
            Some("i-5".to_owned())
        );
        assert_eq!(
            buffer.push_char('r', 1700, &items, Some("i-5")),
            Some("i-5".to_owned())
        );
        assert_eq!(
            buffer.push_char('e', 1800, &items, Some("i-5")),
            Some("i-5".to_owned())
        );
        assert_eq!(
            buffer.push_char(' ', 1850, &items, Some("i-5")),
            Some("i-5".to_owned())
        );
        assert_eq!(
            buffer.push_char('t', 1900, &items, Some("i-5")),
            Some("i-5".to_owned())
        );
    }

    #[test]
    fn select_preset_matches_label_and_value_mid_space_and_500ms_timeout() {
        let items = [
            TypeaheadCandidate::with_value("ny", "New York", "ny", false),
            TypeaheadCandidate::with_value("nj", "New Jersey", "nj", false),
            TypeaheadCandidate::with_value("aa", "Aardvark", "aardvark", false),
            TypeaheadCandidate::with_value("ap", "Apple", "apple", false),
            TypeaheadCandidate::with_value("dis", "New Zealand", "nz", true),
        ];

        let mut buffer = TypeaheadBuffer::new(TypeaheadConfig::SELECT);
        assert_eq!(buffer.config().timeout_ms, 500);
        assert!(!buffer.config().cycle_repeated_char);
        assert!(buffer.config().allow_space_in_query);

        // Multi-word query with mid-search space ("new j" -> "New Jersey").
        assert_eq!(
            buffer.push_char('n', 100, &items, None),
            Some("ny".to_owned())
        );
        assert_eq!(
            buffer.push_char('e', 150, &items, Some("ny")),
            Some("ny".to_owned())
        );
        assert_eq!(
            buffer.push_char('w', 200, &items, Some("ny")),
            Some("ny".to_owned())
        );
        assert_eq!(
            buffer.push_char(' ', 250, &items, Some("ny")),
            Some("ny".to_owned())
        );
        assert_eq!(
            buffer.push_char('j', 300, &items, Some("ny")),
            Some("nj".to_owned())
        );

        // Disabled "New Zealand" is skipped even if typed.
        assert!(!buffer.is_active(800));

        // Dual label+value matching: typing "nj" matches value "nj" even though label is "New Jersey".
        assert_eq!(
            buffer.push_char('n', 900, &items, None),
            Some("ny".to_owned())
        );
        assert_eq!(
            buffer.push_char('j', 950, &items, Some("ny")),
            Some("nj".to_owned())
        );

        // Without repeated-char cycling, "aa" matches "Aardvark" instead of cycling to "Apple".
        buffer.reset();
        assert_eq!(
            buffer.push_char('a', 1500, &items, None),
            Some("aa".to_owned())
        );
        assert_eq!(
            buffer.push_char('a', 1600, &items, Some("aa")),
            Some("aa".to_owned())
        );
    }

    #[test]
    fn double_letter_prefix_matches_enabled_llama_before_cycling_and_extends_on_space() {
        let items = [
            TypeaheadCandidate::label_only("leo", "Leopard", false),
            TypeaheadCandidate::label_only("lion", "Lion", false),
            TypeaheadCandidate::label_only("llama", "Llama", false),
            TypeaheadCandidate::label_only("llama-farm", "Llama Farm", false),
        ];

        // Menu preset has cycle_repeated_char = true and allow_space_in_query = false.
        let mut buffer = TypeaheadBuffer::new(TypeaheadConfig::MENU);
        assert_eq!(
            buffer.push_char('l', 100, &items, None),
            Some("leo".to_owned())
        );
        // Typing second 'l' ("ll") matches enabled "Llama" directly before cycling "l" -> "Lion".
        assert_eq!(
            buffer.push_char('l', 200, &items, Some("leo")),
            Some("llama".to_owned())
        );

        // Continuing active query with "ama" keeps "Llama", then Space + "f" narrows to "Llama Farm".
        for (ch, ts) in [('a', 250), ('m', 300), ('a', 350)] {
            assert_eq!(
                buffer.push_char(ch, ts, &items, Some("llama")),
                Some("llama".to_owned())
            );
        }
        assert_eq!(
            buffer.push_char(' ', 400, &items, Some("llama")),
            Some("llama-farm".to_owned())
        );
        assert_eq!(
            buffer.push_char('f', 450, &items, Some("llama-farm")),
            Some("llama-farm".to_owned())
        );
        assert_eq!(buffer.search(), "llama f");

        // When "Llama" is disabled, "ll" finds no enabled literal match and falls back to cycling "l" -> "Lion".
        let disabled_llama = [
            TypeaheadCandidate::label_only("leo", "Leopard", false),
            TypeaheadCandidate::label_only("lion", "Lion", false),
            TypeaheadCandidate::label_only("llama", "Llama", true),
        ];
        buffer.reset();
        assert_eq!(
            buffer.push_char('l', 1000, &disabled_llama, None),
            Some("leo".to_owned())
        );
        assert_eq!(
            buffer.push_char('l', 1100, &disabled_llama, Some("leo")),
            Some("lion".to_owned())
        );
    }
}
