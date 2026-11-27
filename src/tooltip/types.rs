use alloc::string::String;

use crate::foundation::state::DataState;

pub const TOOLTIP_GEOMETRY_NAMESPACE: &str = "tooltip";
pub const TOOLTIP_HOVER_TRANSFER_GRACE_MS: u64 = 40;

pub const TOOLTIP_PARTS: [TooltipPart; 6] = [
    TooltipPart::Root,
    TooltipPart::Trigger,
    TooltipPart::Portal,
    TooltipPart::Content,
    TooltipPart::Arrow,
    TooltipPart::Provider,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TooltipPart {
    Root,
    Trigger,
    Portal,
    Content,
    Arrow,
    Provider,
}

impl TooltipPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Trigger => "trigger",
            Self::Portal => "portal",
            Self::Content => "content",
            Self::Arrow => "arrow",
            Self::Provider => "provider",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TooltipStateRequest {
    Open,
    Close,
}

impl TooltipStateRequest {
    pub const fn next_open(self) -> bool {
        matches!(self, Self::Open)
    }

    pub fn data_state(self) -> DataState {
        if self.next_open() {
            DataState::Open
        } else {
            DataState::Closed
        }
    }
}

/// Reason a tooltip transition should skip CSS enter/exit animations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TooltipInstantTransition {
    Delay,
    Dismiss,
    Focus,
    TrackingCursor,
}

impl TooltipInstantTransition {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Delay => "delay",
            Self::Dismiss => "dismiss",
            Self::Focus => "focus",
            Self::TrackingCursor => "tracking-cursor",
        }
    }
}

/// Inputs used by [`resolve_tooltip_instant_type`] to decide whether CSS transitions should be skipped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TooltipInstantTransitionInput {
    pub next_open: bool,
    pub tracking_cursor: bool,
    pub is_instant_phase: bool,
    pub is_ending: bool,
    pub closed_for_sibling: bool,
    pub opened_via_focus: bool,
    pub dismissed_by_escape_or_press: bool,
}

/// Resolves whether a tooltip transition should be instant and for which reason.
///
/// Precedence:
/// 1. Cursor-tracking tooltips always disable positioning/visibility transitions (`TrackingCursor`).
/// 2. Sibling handoff within a delay group (opening during the instant phase, or closing because
///    another tooltip in the group opened) resolves to `Delay`.
/// 3. Opening via focus resolves to `Focus`; closing via Escape or trigger press resolves to `Dismiss`.
/// 4. Normal hover transitions animate (`None`).
pub const fn resolve_tooltip_instant_type(
    input: TooltipInstantTransitionInput,
) -> Option<TooltipInstantTransition> {
    if input.tracking_cursor {
        return Some(TooltipInstantTransition::TrackingCursor);
    }
    if (input.is_ending && input.closed_for_sibling)
        || (!input.is_ending && input.is_instant_phase)
    {
        return Some(TooltipInstantTransition::Delay);
    }
    if input.next_open && input.opened_via_focus {
        return Some(TooltipInstantTransition::Focus);
    }
    if !input.next_open && input.dismissed_by_escape_or_press {
        return Some(TooltipInstantTransition::Dismiss);
    }
    None
}

/// Result of a tooltip delay-group state transition.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TooltipDelayGroupHandoff {
    pub previous_tooltip_to_close: Option<String>,
    pub is_instant_phase: bool,
    pub effective_open_delay_ms: u64,
    pub effective_close_delay_ms: u64,
    pub schedule_reset_timeout_ms: Option<u64>,
    pub cancel_reset_timeout: bool,
}

/// Pure delay-group coordinator for sibling tooltips sharing a provider/group.
///
/// Once one tooltip opens, subsequent tooltips open with `0ms` delay and instant handoff
/// until `timeout_ms` elapses after the active tooltip closes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TooltipDelayGroupState {
    initial_open_delay_ms: u64,
    initial_close_delay_ms: u64,
    current_open_delay_ms: u64,
    current_close_delay_ms: u64,
    timeout_ms: u64,
    active_tooltip_id: Option<String>,
    is_instant_phase: bool,
}

impl TooltipDelayGroupState {
    pub const fn new(open_delay_ms: u64, close_delay_ms: u64, timeout_ms: u64) -> Self {
        Self {
            initial_open_delay_ms: open_delay_ms,
            initial_close_delay_ms: close_delay_ms,
            current_open_delay_ms: open_delay_ms,
            current_close_delay_ms: close_delay_ms,
            timeout_ms,
            active_tooltip_id: None,
            is_instant_phase: false,
        }
    }

    pub fn active_tooltip_id(&self) -> Option<&str> {
        self.active_tooltip_id.as_deref()
    }

    pub const fn is_instant_phase(&self) -> bool {
        self.is_instant_phase
    }

    pub const fn effective_open_delay_ms(&self) -> u64 {
        self.current_open_delay_ms
    }

    pub const fn effective_close_delay_ms(&self) -> u64 {
        self.current_close_delay_ms
    }

    pub const fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }

    /// Registers a tooltip opening within the delay group.
    ///
    /// Cancels any pending reset timer, drops the group's open delay to `0ms`, and returns the
    /// prior sibling tooltip ID to close immediately when handing off between distinct tooltips.
    pub fn on_tooltip_open(&mut self, tooltip_id: impl Into<String>) -> TooltipDelayGroupHandoff {
        let tooltip_id = tooltip_id.into();
        let prev_id = self.active_tooltip_id.take();
        self.active_tooltip_id = Some(tooltip_id.clone());
        self.current_open_delay_ms = 0;
        self.current_close_delay_ms = self.initial_close_delay_ms;

        let previous_tooltip_to_close = match prev_id {
            Some(prev) if prev != tooltip_id => {
                self.is_instant_phase = true;
                Some(prev)
            }
            _ => {
                self.is_instant_phase = false;
                None
            }
        };

        TooltipDelayGroupHandoff {
            previous_tooltip_to_close,
            is_instant_phase: self.is_instant_phase,
            effective_open_delay_ms: self.current_open_delay_ms,
            effective_close_delay_ms: self.current_close_delay_ms,
            schedule_reset_timeout_ms: None,
            cancel_reset_timeout: true,
        }
    }

    /// Handles the active tooltip closing.
    ///
    /// If `timeout_ms > 0`, keeps the group warm (zero open delay) until the caller's timer
    /// invokes [`Self::on_group_timeout`]; otherwise resets immediately. Closing a tooltip that
    /// no longer owns the group is a no-op.
    pub fn on_tooltip_close(&mut self, tooltip_id: &str) -> TooltipDelayGroupHandoff {
        if self.active_tooltip_id.as_deref() != Some(tooltip_id) {
            return TooltipDelayGroupHandoff {
                previous_tooltip_to_close: None,
                is_instant_phase: self.is_instant_phase,
                effective_open_delay_ms: self.current_open_delay_ms,
                effective_close_delay_ms: self.current_close_delay_ms,
                schedule_reset_timeout_ms: None,
                cancel_reset_timeout: false,
            };
        }

        self.is_instant_phase = false;

        if self.timeout_ms > 0 {
            TooltipDelayGroupHandoff {
                previous_tooltip_to_close: None,
                is_instant_phase: false,
                effective_open_delay_ms: self.current_open_delay_ms,
                effective_close_delay_ms: self.current_close_delay_ms,
                schedule_reset_timeout_ms: Some(self.timeout_ms),
                cancel_reset_timeout: false,
            }
        } else {
            self.reset();
            TooltipDelayGroupHandoff {
                previous_tooltip_to_close: None,
                is_instant_phase: false,
                effective_open_delay_ms: self.current_open_delay_ms,
                effective_close_delay_ms: self.current_close_delay_ms,
                schedule_reset_timeout_ms: None,
                cancel_reset_timeout: true,
            }
        }
    }

    /// Completes the scheduled reset timeout if `closing_tooltip_id` is still closed and no
    /// sibling tooltip has taken over the group in the meantime.
    pub fn on_group_timeout(&mut self, closing_tooltip_id: &str, still_open: bool) -> bool {
        if still_open {
            return false;
        }
        if matches!(
            self.active_tooltip_id.as_deref(),
            Some(active) if active != closing_tooltip_id
        ) {
            return false;
        }
        self.reset();
        true
    }

    pub fn reset(&mut self) {
        self.active_tooltip_id = None;
        self.is_instant_phase = false;
        self.current_open_delay_ms = self.initial_open_delay_ms;
        self.current_close_delay_ms = self.initial_close_delay_ms;
    }
}
