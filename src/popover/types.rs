use alloc::{borrow::ToOwned, string::String};

use crate::foundation::{overlay::DismissBehavior, state::DataState};

pub const POPOVER_GEOMETRY_NAMESPACE: &str = "popover";
pub const POPOVER_PATIENT_CLICK_THRESHOLD_MS: u64 = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PopoverOpenFocusPolicy {
    FirstFocusable,
    Target(String),
    Selector(String),
    Suppress,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PopoverCloseFocusPolicy {
    Trigger,
    Target(String),
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PopoverOutsideDismissBehavior {
    Dismiss,
    Ignore,
}

impl PopoverOutsideDismissBehavior {
    pub const fn dismisses(self) -> bool {
        matches!(self, Self::Dismiss)
    }
}

impl From<PopoverOutsideDismissBehavior> for DismissBehavior {
    fn from(behavior: PopoverOutsideDismissBehavior) -> Self {
        match behavior {
            PopoverOutsideDismissBehavior::Dismiss => Self::Close,
            PopoverOutsideDismissBehavior::Ignore => Self::Ignore,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PopoverOutsideInteractionPolicy {
    pointer_down_outside: PopoverOutsideDismissBehavior,
    focus_outside: PopoverOutsideDismissBehavior,
}

impl PopoverOutsideInteractionPolicy {
    pub const fn new(
        pointer_down_outside: PopoverOutsideDismissBehavior,
        focus_outside: PopoverOutsideDismissBehavior,
    ) -> Self {
        Self {
            pointer_down_outside,
            focus_outside,
        }
    }

    pub const fn modal_default() -> Self {
        Self::new(
            PopoverOutsideDismissBehavior::Dismiss,
            PopoverOutsideDismissBehavior::Ignore,
        )
    }

    pub const fn non_modal_default() -> Self {
        Self::new(
            PopoverOutsideDismissBehavior::Dismiss,
            PopoverOutsideDismissBehavior::Dismiss,
        )
    }

    pub const fn pointer_down_outside(&self) -> PopoverOutsideDismissBehavior {
        self.pointer_down_outside
    }

    pub const fn focus_outside(&self) -> PopoverOutsideDismissBehavior {
        self.focus_outside
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PopoverScrollLockPolicy {
    enabled: bool,
    restore_delay: Option<u64>,
}

impl PopoverScrollLockPolicy {
    pub const fn new(enabled: bool) -> Self {
        Self {
            enabled,
            restore_delay: None,
        }
    }

    pub const fn enabled() -> Self {
        Self::new(true)
    }

    pub const fn disabled() -> Self {
        Self::new(false)
    }

    pub const fn with_restore_delay(mut self, restore_delay: Option<u64>) -> Self {
        self.restore_delay = restore_delay;
        self
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub const fn restore_delay(&self) -> Option<u64> {
        self.restore_delay
    }
}

pub const POPOVER_PARTS: [PopoverPart; 9] = [
    PopoverPart::Root,
    PopoverPart::Trigger,
    PopoverPart::Portal,
    PopoverPart::Content,
    PopoverPart::Arrow,
    PopoverPart::Anchor,
    PopoverPart::Close,
    PopoverPart::Title,
    PopoverPart::Description,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PopoverPart {
    Root,
    Trigger,
    Portal,
    Content,
    Arrow,
    Anchor,
    Close,
    Title,
    Description,
}

impl PopoverPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Trigger => "trigger",
            Self::Portal => "portal",
            Self::Content => "content",
            Self::Arrow => "arrow",
            Self::Anchor => "anchor",
            Self::Close => "close",
            Self::Title => "title",
            Self::Description => "description",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PopoverStateRequest {
    Open,
    Close,
    Toggle,
}

impl PopoverStateRequest {
    pub const fn next_open(self, current_open: bool) -> bool {
        match self {
            Self::Open => true,
            Self::Close => false,
            Self::Toggle => !current_open,
        }
    }

    pub fn data_state(self, current_open: bool) -> DataState {
        if self.next_open(current_open) {
            DataState::Open
        } else {
            DataState::Closed
        }
    }
}

/// Reason a popover transition should skip CSS enter/exit animations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PopoverInstantType {
    Dismiss,
    Click,
    Focus,
    TriggerChange,
}

impl PopoverInstantType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dismiss => "dismiss",
            Self::Click => "click",
            Self::Focus => "focus",
            Self::TriggerChange => "trigger-change",
        }
    }

    /// Drops `TriggerChange` once the popover is closed so a closing popover never skips its
    /// exit transition due to a stale trigger-switch instant marker.
    pub const fn resolve_for_open(self, open: bool) -> Option<Self> {
        match self {
            Self::TriggerChange if !open => None,
            other => Some(other),
        }
    }
}

/// Tracks multi-trigger ownership and hover-to-click patient-click stickiness for a popover.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PopoverTriggerOwnership {
    pub active_trigger_id: Option<String>,
    pub trigger_count: usize,
    pub opened_without_trigger: bool,
    pub stick_if_open: bool,
}

impl Default for PopoverTriggerOwnership {
    fn default() -> Self {
        Self::new()
    }
}

impl PopoverTriggerOwnership {
    pub const fn new() -> Self {
        Self {
            active_trigger_id: None,
            trigger_count: 0,
            opened_without_trigger: false,
            stick_if_open: true,
        }
    }

    pub const fn with_trigger_count(mut self, trigger_count: usize) -> Self {
        self.trigger_count = trigger_count;
        self
    }

    pub fn set_trigger_count(&mut self, trigger_count: usize) {
        self.trigger_count = trigger_count;
    }

    /// Records an accepted open/close change and updates trigger ownership and stickiness.
    ///
    /// When `next_open` is `true`, `active_trigger_id` moves to `trigger_id`,
    /// `opened_without_trigger` reflects whether `trigger_id` was omitted, and a hover-driven
    /// open re-arms `stick_if_open` for the [`POPOVER_PATIENT_CLICK_THRESHOLD_MS`] window.
    /// When `next_open` is `false`, `active_trigger_id` is retained for exit transitions and
    /// focus restoration unless a different closing trigger is explicitly supplied.
    pub fn record_open_change(
        &mut self,
        next_open: bool,
        trigger_id: Option<&str>,
        opened_via_hover: bool,
    ) {
        if next_open {
            self.active_trigger_id = trigger_id.map(ToOwned::to_owned);
            self.opened_without_trigger = trigger_id.is_none();
            if opened_via_hover {
                self.stick_if_open = true;
            }
        } else if let Some(id) = trigger_id {
            if self.active_trigger_id.as_deref() != Some(id) {
                self.active_trigger_id = Some(id.to_owned());
            }
        }
    }

    /// Clears `stick_if_open` once the patient-click threshold has elapsed.
    pub fn clear_stick_if_open(&mut self) {
        self.stick_if_open = false;
    }

    /// Resets transient session state once the popover finishes closing and unmounts.
    pub fn reset_on_unmount(&mut self) {
        self.active_trigger_id = None;
        self.opened_without_trigger = false;
        self.stick_if_open = true;
    }

    /// Whether the popover is open and explicitly owned by `trigger_id`.
    pub fn is_opened_by_trigger(&self, open: bool, trigger_id: Option<&str>) -> bool {
        let Some(trigger_id) = trigger_id else {
            return false;
        };
        open && self.active_trigger_id.as_deref() == Some(trigger_id)
    }

    /// Whether `trigger_id` owns the open popup directly or implicitly as the sole registered
    /// trigger (provided the popup was not opened deliberately without a trigger).
    pub fn trigger_owns_open_popup_or_is_only_trigger(
        &self,
        open: bool,
        trigger_id: Option<&str>,
    ) -> bool {
        if self.is_opened_by_trigger(open, trigger_id) {
            return true;
        }
        trigger_id.is_some()
            && open
            && self.active_trigger_id.is_none()
            && !self.opened_without_trigger
            && self.trigger_count == 1
    }

    /// Computes the next open state when `trigger_id` is pressed.
    ///
    /// Pressing an inactive trigger while open transfers ownership and keeps the popover open.
    /// Pressing the owning trigger keeps it open when `!toggle` or while `stick_if_open` is
    /// armed for a non-click open (such as hover within [`POPOVER_PATIENT_CLICK_THRESHOLD_MS`]);
    /// otherwise it toggles closed.
    pub fn next_open_on_trigger_press(
        &self,
        open: bool,
        trigger_id: &str,
        toggle: bool,
        opened_by_click_like_event: bool,
    ) -> bool {
        if !open {
            return true;
        }
        let clicked_inactive_trigger =
            !self.trigger_owns_open_popup_or_is_only_trigger(open, Some(trigger_id));
        if clicked_inactive_trigger || !toggle {
            return true;
        }
        if self.stick_if_open && !opened_by_click_like_event {
            return true;
        }
        false
    }
}
