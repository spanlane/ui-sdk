//! Unified host-neutral keyboard key, modifier, and navigation intent model.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Host-neutral logical key representation independent of `keyboard-types` or DOM `KeyboardEvent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavKey {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    Enter,
    Space,
    Escape,
    Backspace,
    Delete,
    Character(char),
}

impl NavKey {
    /// Parses a W3C `KeyboardEvent.key` string (including legacy aliases
    /// `"Space"`, `"Spacebar"`, `"Esc"`, and `"Del"`) into a [`NavKey`].
    ///
    /// Single non-control Unicode scalar values map to [`NavKey::Character`].
    /// Empty strings, control characters, and unknown multi-character tokens
    /// (such as `"Shift"`, `"Dead"`, `"Process"`, `"Unidentified"`) return
    /// `None`.
    pub fn from_key_str(key: &str) -> Option<Self> {
        match key {
            "ArrowUp" => Some(Self::ArrowUp),
            "ArrowDown" => Some(Self::ArrowDown),
            "ArrowLeft" => Some(Self::ArrowLeft),
            "ArrowRight" => Some(Self::ArrowRight),
            "Home" => Some(Self::Home),
            "End" => Some(Self::End),
            "PageUp" => Some(Self::PageUp),
            "PageDown" => Some(Self::PageDown),
            "Tab" => Some(Self::Tab),
            "Enter" => Some(Self::Enter),
            " " | "Space" | "Spacebar" => Some(Self::Space),
            "Escape" | "Esc" => Some(Self::Escape),
            "Backspace" => Some(Self::Backspace),
            "Delete" | "Del" => Some(Self::Delete),
            other => {
                let mut chars = other.chars();
                match (chars.next(), chars.next()) {
                    (Some(ch), None) if !ch.is_control() => Some(Self::Character(ch)),
                    _ => None,
                }
            }
        }
    }

    /// Returns `true` for activation keys (`Enter`, `Space`, or `Character(' ')`).
    #[inline]
    pub const fn is_activation(self) -> bool {
        matches!(self, Self::Enter | Self::Space | Self::Character(' '))
    }

    /// Returns `true` for the four directional arrow keys.
    #[inline]
    pub const fn is_arrow(self) -> bool {
        matches!(
            self,
            Self::ArrowUp | Self::ArrowDown | Self::ArrowLeft | Self::ArrowRight
        )
    }

    /// Returns `true` for [`NavKey::Space`] and `NavKey::Character(' ')`.
    #[inline]
    pub const fn is_space(self) -> bool {
        matches!(self, Self::Space | Self::Character(' '))
    }
}

/// Modifier key state paired with [`NavKey`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct KeyModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl KeyModifiers {
    #[inline]
    pub const fn none() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        !self.shift && !self.ctrl && !self.alt && !self.meta
    }

    #[inline]
    pub const fn has_non_shift(self) -> bool {
        self.ctrl || self.alt || self.meta
    }

    #[inline]
    pub const fn only_shift(self) -> bool {
        self.shift && !self.ctrl && !self.alt && !self.meta
    }
}

/// High-level semantic navigation intent resolved from [`NavKey`] + orientation + RTL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NavIntent {
    Next,
    Previous,
    First,
    Last,
    PageNext,
    PagePrevious,
    Activate,
    Dismiss,
    OpenSubmenu,
    CloseSubmenu,
    StepUp,
    StepDown,
    Clear,
    Typeahead(char),
}

/// Translates a logical key into a directional navigation intent for a linear
/// horizontal or vertical collection, applying RTL inversion on horizontal axes.
#[inline]
pub fn resolve_linear_nav_intent(
    key: NavKey,
    modifiers: KeyModifiers,
    horizontal: bool,
    rtl: bool,
) -> Option<NavIntent> {
    resolve_linear_nav_intent_with_typeahead(key, modifiers, horizontal, rtl, false)
}

/// Translates a logical key into a directional navigation intent for a linear
/// horizontal or vertical collection, applying RTL inversion on horizontal axes
/// and typeahead-aware Space handling.
///
/// When `typeahead_active` is `true` and `Shift` is not held, [`NavKey::Space`]
/// and `NavKey::Character(' ')` resolve to `NavIntent::Typeahead(' ')` so
/// multi-word typeahead queries continue instead of activating the focused item.
/// Otherwise Space resolves to [`NavIntent::Activate`]. Control characters are
/// rejected (`None`).
#[inline]
pub fn resolve_linear_nav_intent_with_typeahead(
    key: NavKey,
    modifiers: KeyModifiers,
    horizontal: bool,
    rtl: bool,
    typeahead_active: bool,
) -> Option<NavIntent> {
    if modifiers.has_non_shift() {
        return None;
    }
    match key {
        NavKey::ArrowRight if horizontal => {
            Some(if rtl { NavIntent::Previous } else { NavIntent::Next })
        }
        NavKey::ArrowLeft if horizontal => {
            Some(if rtl { NavIntent::Next } else { NavIntent::Previous })
        }
        NavKey::ArrowDown if !horizontal => Some(NavIntent::Next),
        NavKey::ArrowUp if !horizontal => Some(NavIntent::Previous),
        NavKey::Home => Some(NavIntent::First),
        NavKey::End => Some(NavIntent::Last),
        NavKey::PageDown => Some(NavIntent::PageNext),
        NavKey::PageUp => Some(NavIntent::PagePrevious),
        NavKey::Enter => Some(NavIntent::Activate),
        NavKey::Space | NavKey::Character(' ') => {
            if typeahead_active && !modifiers.shift {
                Some(NavIntent::Typeahead(' '))
            } else {
                Some(NavIntent::Activate)
            }
        }
        NavKey::Escape => Some(NavIntent::Dismiss),
        NavKey::Character(ch) if !ch.is_control() => Some(NavIntent::Typeahead(ch)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_horizontal_ltr_and_rtl_and_blocks_unlisted_modifiers() {
        let none = KeyModifiers::none();
        assert_eq!(
            resolve_linear_nav_intent(NavKey::ArrowRight, none, true, false),
            Some(NavIntent::Next)
        );
        assert_eq!(
            resolve_linear_nav_intent(NavKey::ArrowRight, none, true, true),
            Some(NavIntent::Previous)
        );
        assert_eq!(
            resolve_linear_nav_intent(NavKey::ArrowLeft, none, true, true),
            Some(NavIntent::Next)
        );

        let with_ctrl = KeyModifiers {
            ctrl: true,
            ..none
        };
        assert_eq!(
            resolve_linear_nav_intent(NavKey::ArrowRight, with_ctrl, true, false),
            None
        );
    }

    #[test]
    fn parses_w3c_legacy_and_unicode_keys_and_rejects_invalid_tokens() {
        assert_eq!(NavKey::from_key_str("ArrowUp"), Some(NavKey::ArrowUp));
        assert_eq!(NavKey::from_key_str("ArrowDown"), Some(NavKey::ArrowDown));
        assert_eq!(NavKey::from_key_str("ArrowLeft"), Some(NavKey::ArrowLeft));
        assert_eq!(NavKey::from_key_str("ArrowRight"), Some(NavKey::ArrowRight));
        assert_eq!(NavKey::from_key_str("Home"), Some(NavKey::Home));
        assert_eq!(NavKey::from_key_str("End"), Some(NavKey::End));
        assert_eq!(NavKey::from_key_str("PageUp"), Some(NavKey::PageUp));
        assert_eq!(NavKey::from_key_str("PageDown"), Some(NavKey::PageDown));
        assert_eq!(NavKey::from_key_str("Tab"), Some(NavKey::Tab));
        assert_eq!(NavKey::from_key_str("Enter"), Some(NavKey::Enter));
        assert_eq!(NavKey::from_key_str(" "), Some(NavKey::Space));
        assert_eq!(NavKey::from_key_str("Space"), Some(NavKey::Space));
        assert_eq!(NavKey::from_key_str("Spacebar"), Some(NavKey::Space));
        assert_eq!(NavKey::from_key_str("Escape"), Some(NavKey::Escape));
        assert_eq!(NavKey::from_key_str("Esc"), Some(NavKey::Escape));
        assert_eq!(NavKey::from_key_str("Backspace"), Some(NavKey::Backspace));
        assert_eq!(NavKey::from_key_str("Delete"), Some(NavKey::Delete));
        assert_eq!(NavKey::from_key_str("Del"), Some(NavKey::Delete));

        assert_eq!(NavKey::from_key_str("a"), Some(NavKey::Character('a')));
        assert_eq!(NavKey::from_key_str("Z"), Some(NavKey::Character('Z')));
        assert_eq!(NavKey::from_key_str("한"), Some(NavKey::Character('한')));
        assert_eq!(NavKey::from_key_str("😀"), Some(NavKey::Character('😀')));

        for rejected in [
            "",
            "\0",
            "\n",
            "\r",
            "\t",
            "\x1b",
            "\x7f",
            "Shift",
            "Control",
            "Dead",
            "Process",
            "Unidentified",
            "ab",
        ] {
            assert_eq!(NavKey::from_key_str(rejected), None, "expected None for {rejected:?}");
        }

        assert!(NavKey::Enter.is_activation());
        assert!(NavKey::Space.is_activation());
        assert!(NavKey::Character(' ').is_activation());
        assert!(!NavKey::Character('a').is_activation());

        assert!(NavKey::Space.is_space());
        assert!(NavKey::Character(' ').is_space());
        assert!(!NavKey::Enter.is_space());

        assert!(NavKey::ArrowUp.is_arrow());
        assert!(NavKey::ArrowDown.is_arrow());
        assert!(NavKey::ArrowLeft.is_arrow());
        assert!(NavKey::ArrowRight.is_arrow());
        assert!(!NavKey::Home.is_arrow());
    }

    #[test]
    fn resolves_space_typeahead_shift_and_rejects_control_chars() {
        let none = KeyModifiers::none();
        let shift = KeyModifiers {
            shift: true,
            ..none
        };

        for space_key in [NavKey::Space, NavKey::Character(' ')] {
            // Idle (typeahead inactive) -> Activate.
            assert_eq!(
                resolve_linear_nav_intent(space_key, none, false, false),
                Some(NavIntent::Activate)
            );
            assert_eq!(
                resolve_linear_nav_intent_with_typeahead(space_key, none, false, false, false),
                Some(NavIntent::Activate)
            );
            // Active typeahead without Shift -> Typeahead(' ').
            assert_eq!(
                resolve_linear_nav_intent_with_typeahead(space_key, none, false, false, true),
                Some(NavIntent::Typeahead(' '))
            );
            // Shift+Space activates even while typeahead is active.
            assert_eq!(
                resolve_linear_nav_intent_with_typeahead(space_key, shift, false, false, true),
                Some(NavIntent::Activate)
            );
        }

        // Printable characters resolve to Typeahead, while control chars are rejected.
        assert_eq!(
            resolve_linear_nav_intent_with_typeahead(
                NavKey::Character('k'),
                none,
                false,
                false,
                false
            ),
            Some(NavIntent::Typeahead('k'))
        );
        for ctrl_ch in ['\0', '\n', '\r', '\t', '\x1b', '\x7f'] {
            assert_eq!(
                resolve_linear_nav_intent_with_typeahead(
                    NavKey::Character(ctrl_ch),
                    none,
                    false,
                    false,
                    true
                ),
                None
            );
            assert_eq!(
                resolve_linear_nav_intent(NavKey::Character(ctrl_ch), none, false, false),
                None
            );
        }
    }
}
