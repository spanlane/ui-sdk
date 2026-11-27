//! Deterministic scoped ARIA/part ID builder with zero DOM queries.

use alloc::format;
use alloc::string::{String, ToString};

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
    pub fn keyed(&self, part: &str, key: &str) -> String {
        let clean = sanitize_segment(key);
        if clean.is_empty() {
            let hash = fnv1a_32(key.as_bytes());
            format!("{}-k{hash:08x}", self.part(part))
        } else {
            format!("{}-{clean}", self.part(part))
        }
    }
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
}
