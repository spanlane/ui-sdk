use alloc::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum DismissEvent {
    Escape,
    PointerDownOutside,
    FocusOutside,
}

/// 4-way overlay dismissal and propagation policy for Escape and outside-interaction handling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum DismissBehavior {
    /// Dismiss this layer and consume the event (`dismiss=true, bubbles=false`).
    #[default]
    Close,
    /// Defer to parent layers while also dismissing this layer (`dismiss=true, bubbles=true`).
    DeferOtherwiseClose,
    /// Defer to parent layers without dismissing this layer (`dismiss=false, bubbles=true`).
    DeferOtherwiseIgnore,
    /// Ignore the event and block propagation to parent layers (`dismiss=false, bubbles=false`).
    Ignore,
}

impl DismissBehavior {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::DeferOtherwiseClose => "defer-otherwise-close",
            Self::DeferOtherwiseIgnore => "defer-otherwise-ignore",
            Self::Ignore => "ignore",
        }
    }

    #[inline]
    pub const fn dismisses(self) -> bool {
        matches!(self, Self::Close | Self::DeferOtherwiseClose)
    }

    #[inline]
    pub const fn bubbles(self) -> bool {
        matches!(self, Self::DeferOtherwiseClose | Self::DeferOtherwiseIgnore)
    }

    #[inline]
    pub const fn defers(self) -> bool {
        self.bubbles()
    }

    #[inline]
    pub const fn from_flags(dismiss: bool, bubbles: bool) -> Self {
        match (dismiss, bubbles) {
            (true, false) => Self::Close,
            (true, true) => Self::DeferOtherwiseClose,
            (false, true) => Self::DeferOtherwiseIgnore,
            (false, false) => Self::Ignore,
        }
    }

    #[inline]
    pub const fn to_flags(self) -> (bool, bool) {
        (self.dismisses(), self.bubbles())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DismissLayer<T> {
    id: T,
    branches: Vec<T>,
    modal: bool,
    dismiss_on_escape: bool,
    dismiss_on_pointer_down_outside: bool,
    dismiss_on_focus_outside: bool,
}

impl<T> DismissLayer<T>
where
    T: PartialEq,
{
    pub fn new(id: T) -> Self {
        Self {
            id,
            branches: Vec::new(),
            modal: false,
            dismiss_on_escape: true,
            dismiss_on_pointer_down_outside: true,
            dismiss_on_focus_outside: true,
        }
    }

    pub fn id(&self) -> &T {
        &self.id
    }

    pub fn set_id(&mut self, id: T) {
        self.id = id;
    }

    pub fn branches(&self) -> &[T] {
        &self.branches
    }

    pub fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn set_modal(&mut self, modal: bool) {
        self.modal = modal;
    }

    pub fn with_escape_dismiss(mut self, enabled: bool) -> Self {
        self.dismiss_on_escape = enabled;
        self
    }

    pub fn set_escape_dismiss(&mut self, enabled: bool) {
        self.dismiss_on_escape = enabled;
    }

    pub fn with_pointer_down_outside_dismiss(mut self, enabled: bool) -> Self {
        self.dismiss_on_pointer_down_outside = enabled;
        self
    }

    pub fn set_pointer_down_outside_dismiss(&mut self, enabled: bool) {
        self.dismiss_on_pointer_down_outside = enabled;
    }

    pub fn with_focus_outside_dismiss(mut self, enabled: bool) -> Self {
        self.dismiss_on_focus_outside = enabled;
        self
    }

    pub fn set_focus_outside_dismiss(&mut self, enabled: bool) {
        self.dismiss_on_focus_outside = enabled;
    }

    pub fn is_modal(&self) -> bool {
        self.modal
    }

    pub fn register_branch(&mut self, branch: T) -> bool {
        if self.id == branch || self.branches.iter().any(|candidate| candidate == &branch) {
            return false;
        }

        self.branches.push(branch);
        true
    }

    pub fn unregister_branch(&mut self, branch: &T) -> bool {
        let Some(position) = self
            .branches
            .iter()
            .position(|candidate| candidate == branch)
        else {
            return false;
        };

        self.branches.remove(position);
        true
    }

    pub fn contains(&self, target: &T) -> bool {
        &self.id == target || self.branches.iter().any(|branch| branch == target)
    }

    pub fn is_topmost(&self, stack: &[T]) -> bool {
        stack.last().is_some_and(|top| top == &self.id)
    }

    pub fn should_dismiss_escape(&self, stack: &[T]) -> bool {
        self.dismiss_on_escape && self.is_topmost(stack)
    }

    pub fn should_dismiss_outside_pointer(&self, target: Option<&T>, stack: &[T]) -> bool {
        self.dismiss_on_pointer_down_outside
            && self.is_topmost(stack)
            && target.map(|target| !self.contains(target)).unwrap_or(true)
    }

    pub fn should_dismiss_outside_focus(&self, target: Option<&T>, stack: &[T]) -> bool {
        self.dismiss_on_focus_outside
            && self.is_topmost(stack)
            && target.map(|target| !self.contains(target)).unwrap_or(true)
    }

    pub fn blocks_outside_interaction(&self) -> bool {
        self.modal
    }
}
