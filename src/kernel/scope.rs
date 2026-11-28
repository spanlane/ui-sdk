//! Deterministic scoped ARIA/part ID builder with zero DOM queries.

use alloc::format;
use alloc::string::{String, ToString};
use core::fmt::Write as _;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Deterministic namespace for generating ARIA relationship IDs (`aria-controls`,
/// `aria-labelledby`, `aria-describedby`, `aria-activedescendant`) without DOM access.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ScopeIds {
    prefix: String,
}

impl ScopeIds {
    /// Creates a normalized scope prefix. Empty or non-alphanumeric-only inputs
    /// fall back to `"scope"`.
    pub fn new(prefix: impl AsRef<str>) -> Self {
        let sanitized = sanitize_segment(prefix.as_ref());
        let prefix = if sanitized.is_empty() {
            String::from("scope")
        } else {
            sanitized
        };
        Self { prefix }
    }

    #[inline]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Builds `<prefix>-<part>`, honoring an explicit author override when non-empty.
    pub fn part(&self, part: &str) -> String {
        let part = sanitize_segment(part);
        if part.is_empty() {
            self.prefix.clone()
        } else {
            format!("{}-{part}", self.prefix)
        }
    }

    /// Resolves either an author-supplied ID override or the deterministic part ID.
    pub fn part_or_override(&self, part: &str, author_override: Option<&str>) -> String {
        if let Some(custom) = author_override.map(str::trim).filter(|s| !s.is_empty()) {
            return custom.to_string();
        }
        self.part(part)
    }

    /// Builds `<prefix>-<part>-<index>`.
    pub fn indexed(&self, part: &str, index: usize) -> String {
        format!("{}-{index}", self.part(part))
    }

    /// Builds `<prefix>-<part>-<sanitized_key>` with collision-safe fallback for
    /// empty/symbol-only keys.
    ///
    /// Note: this produces a human-readable, lossy ASCII slug (for example,
    /// `"Dark Mode"` and `"dark-mode"`, or `"a b"` and `"a/b"`, normalize to
    /// the same slug). Use [`ScopeIds::keyed_unique`] when distinct arbitrary
    /// keys must never collide.
    pub fn keyed(&self, part: &str, key: &str) -> String {
        let clean = sanitize_segment(key);
        if clean.is_empty() {
            let hash = fnv1a_32(key.as_bytes());
            format!("{}-k{hash:08x}", self.part(part))
        } else {
            format!("{}-{clean}", self.part(part))
        }
    }

    /// Builds `<prefix>-<part>-<encoded_key>` using [`encode_unique_key`],
    /// guaranteeing a strictly injective, HTML5 and CSS-selector safe
    /// (`[a-z0-9_-]`) ID for every distinct `key`.
    pub fn keyed_unique(&self, part: &str, key: &str) -> String {
        format!("{}-{}", self.part(part), encode_unique_key(key))
    }
}

/// Strictly injective, HTML5 and raw CSS-selector safe (`[a-z0-9_-]`) key
/// encoder for deterministic ARIA IDs.
///
/// Encoding rules:
/// - `""` -> `"_empty"` (distinct from literal `"_empty"`, which encodes to `"__empty"`).
/// - ASCII lowercase `[a-z0-9-]` -> emitted verbatim.
/// - `'_'` -> `"__"`.
/// - Any other character -> `"_{hex}_"` where `{hex}` is the lowercase
///   hexadecimal Unicode scalar value (`ch as u32`, e.g. `' '` -> `"_20_"`,
///   `'A'` -> `"_41_"`).
pub fn encode_unique_key(key: &str) -> String {
    if key.is_empty() {
        return String::from("_empty");
    }
    let mut out = String::with_capacity(key.len());
    for ch in key.chars() {
        match ch {
            'a'..='z' | '0'..='9' | '-' => out.push(ch),
            '_' => out.push_str("__"),
            _ => {
                let _ = write!(out, "_{:x}_", ch as u32);
            }
        }
    }
    out
}

fn sanitize_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for &b in bytes {
        hash ^= b as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    #[test]
    fn generates_deterministic_part_and_override_ids() {
        let ids = ScopeIds::new("Dialog Root #1");
        assert_eq!(ids.prefix(), "dialog-root-1");
        assert_eq!(ids.part("content"), "dialog-root-1-content");
        assert_eq!(
            ids.part_or_override("content", Some("  custom-id  ")),
            "custom-id"
        );
        assert_eq!(
            ids.part_or_override("content", Some("   ")),
            "dialog-root-1-content"
        );
        assert_eq!(ids.indexed("item", 3), "dialog-root-1-item-3");
        assert_eq!(ids.keyed("option", "Dark Mode"), "dialog-root-1-option-dark-mode");
        assert!(ids.keyed("option", "!!!").starts_with("dialog-root-1-option-k"));
    }

    #[test]
    fn encode_unique_key_and_keyed_unique_are_injective_and_css_safe() {
        assert_eq!(encode_unique_key(""), "_empty");
        assert_eq!(encode_unique_key("_empty"), "__empty");
        assert_eq!(encode_unique_key("a-b"), "a-b");
        assert_eq!(encode_unique_key("item-1"), "item-1");
        assert_eq!(encode_unique_key("a b"), "a_20_b");
        assert_eq!(encode_unique_key("a/b"), "a_2f_b");
        assert_eq!(encode_unique_key("A-B"), "_41_-_42_");
        assert_eq!(encode_unique_key("_"), "__");
        assert_eq!(encode_unique_key("_20_"), "__20__");
        assert_eq!(encode_unique_key(" "), "_20_");

        let ids = ScopeIds::new("Select #1");
        let keys = [
            "",
            "_empty",
            "a b",
            "a-b",
            "a/b",
            "A-B",
            "a_b",
            " ",
            "_20_",
            "Dark Mode",
            "dark-mode",
            "한국어a",
            "日本語a",
            "!!!",
            "???",
        ];

        let encoded: Vec<String> = keys
            .iter()
            .map(|k| ids.keyed_unique("option", k))
            .collect();

        // Every encoded ID must consist strictly of ASCII [a-z0-9_-].
        for id in &encoded {
            assert!(
                id.bytes()
                    .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_')),
                "ID `{id}` contains characters outside [a-z0-9_-]"
            );
        }

        // Strict pairwise injectivity across all distinct keys.
        for (i, left) in encoded.iter().enumerate() {
            for (j, right) in encoded.iter().enumerate() {
                if i != j {
                    assert_ne!(
                        left, right,
                        "collision between `{}` and `{}`",
                        keys[i], keys[j]
                    );
                }
            }
        }
    }
}
