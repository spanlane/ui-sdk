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
        NavKey::Enter | NavKey::Space => Some(NavIntent::Activate),
        NavKey::Escape => Some(NavIntent::Dismiss),
        NavKey::Character(ch) if !modifiers.ctrl && !modifiers.alt && !modifiers.meta => {
            Some(NavIntent::Typeahead(ch))
        }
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
}
