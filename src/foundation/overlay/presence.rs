#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PresenceState {
    Unmounted,
    Mounted,
    Suspended,
}

pub type PresencePhase = PresenceState;

/// Animation / transition lifecycle phase exposed as `data-starting-style` / `data-ending-style`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TransitionStatus {
    #[default]
    None,
    Starting,
    Idle,
    Ending,
}

impl TransitionStatus {
    #[inline]
    pub const fn as_str(&self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Starting => Some("starting"),
            Self::Idle => Some("idle"),
            Self::Ending => Some("ending"),
        }
    }

    #[inline]
    pub const fn is_starting(self) -> bool {
        matches!(self, Self::Starting)
    }

    #[inline]
    pub const fn is_idle(self) -> bool {
        matches!(self, Self::Idle)
    }

    #[inline]
    pub const fn is_ending(self) -> bool {
        matches!(self, Self::Ending)
    }
}

/// Reason why a transition should bypass enter/exit animations immediately.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum InstantTransition {
    #[default]
    None,
    Dismiss,
    Click,
    Group,
    ReducedMotion,
    Custom,
}

impl InstantTransition {
    #[inline]
    pub const fn is_instant(self) -> bool {
        !matches!(self, Self::None)
    }

    #[inline]
    pub const fn as_str(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Dismiss => Some("dismiss"),
            Self::Click => Some("click"),
            Self::Group => Some("group"),
            Self::ReducedMotion => Some("reduced-motion"),
            Self::Custom => Some("custom"),
        }
    }
}

/// Host attachment / enter-frame handoff state for `Starting -> Idle` transitions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PendingAttach {
    #[default]
    Idle,
    AwaitingAttach,
    AwaitingFrame,
}

impl PendingAttach {
    #[inline]
    pub const fn is_pending(self) -> bool {
        !matches!(self, Self::Idle)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Presence {
    desired_present: bool,
    retain_mount: bool,
    state: PresenceState,
}

impl Presence {
    pub const fn new(desired_present: bool) -> Self {
        Self {
            desired_present,
            retain_mount: false,
            state: if desired_present {
                PresenceState::Mounted
            } else {
                PresenceState::Unmounted
            },
        }
    }

    pub const fn with_retained_mount(mut self, retain_mount: bool) -> Self {
        self.retain_mount = retain_mount;
        self
    }

    pub const fn desired_present(&self) -> bool {
        self.desired_present
    }

    pub const fn retain_mount(&self) -> bool {
        self.retain_mount
    }

    pub const fn state(&self) -> PresenceState {
        self.state
    }

    pub const fn is_mounted(&self) -> bool {
        !matches!(self.state, PresenceState::Unmounted)
    }

    pub fn sync(&mut self, desired_present: bool) -> PresenceState {
        self.desired_present = desired_present;
        self.state = match desired_present {
            true => PresenceState::Mounted,
            false if self.retain_mount && self.is_mounted() => PresenceState::Suspended,
            false => PresenceState::Unmounted,
        };
        self.state
    }

    pub fn complete_unmount(&mut self) -> bool {
        if self.desired_present || self.state != PresenceState::Suspended {
            return false;
        }

        self.state = PresenceState::Unmounted;
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PresenceCloseCycleId(u64);

impl PresenceCloseCycleId {
    pub const fn get(self) -> u64 {
        self.0
    }

    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PresenceControllerUpdate {
    desired_present: bool,
    state: PresenceState,
    active_close_cycle: Option<PresenceCloseCycleId>,
    started_close_cycle: Option<PresenceCloseCycleId>,
    invalidated_close_cycle: Option<PresenceCloseCycleId>,
    transition_status: TransitionStatus,
    open_session: u64,
    keep_mounted: bool,
    prevent_unmount_active: bool,
}

pub type PresenceUpdate = PresenceControllerUpdate;

impl PresenceControllerUpdate {
    pub const fn desired_present(&self) -> bool {
        self.desired_present
    }

    pub const fn state(&self) -> PresenceState {
        self.state
    }

    pub const fn should_render(&self) -> bool {
        self.keep_mounted
            || self.prevent_unmount_active
            || !matches!(self.state, PresenceState::Unmounted)
    }

    pub const fn active_close_cycle(&self) -> Option<PresenceCloseCycleId> {
        self.active_close_cycle
    }

    pub const fn started_close_cycle(&self) -> Option<PresenceCloseCycleId> {
        self.started_close_cycle
    }

    pub const fn invalidated_close_cycle(&self) -> Option<PresenceCloseCycleId> {
        self.invalidated_close_cycle
    }

    pub const fn transition_status(&self) -> TransitionStatus {
        self.transition_status
    }

    pub const fn open_session(&self) -> u64 {
        self.open_session
    }

    pub const fn is_visible(&self) -> bool {
        self.desired_present
            || matches!(self.state, PresenceState::Suspended)
            || matches!(self.transition_status, TransitionStatus::Ending)
    }

    /// Returns `true` when closing is suspended on Frame 0 awaiting deferred transition to
    /// [`TransitionStatus::Ending`].
    pub const fn is_ending_deferred(&self) -> bool {
        matches!(self.state, PresenceState::Suspended)
            && !matches!(self.transition_status, TransitionStatus::Ending)
    }

    pub const fn is_inert(&self) -> bool {
        !self.desired_present
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PresenceController {
    presence: Presence,
    active_close_cycle: Option<PresenceCloseCycleId>,
    next_close_cycle: u64,
    transition_status: TransitionStatus,
    instant_transition: InstantTransition,
    animate_initial_open: bool,
    defer_ending: bool,
    keep_mounted: bool,
    open_session: u64,
    prevent_unmount_on_close_session: Option<u64>,
    pending_attach: PendingAttach,
}

impl PresenceController {
    pub const fn new(desired_present: bool) -> Self {
        Self {
            presence: Presence::new(desired_present),
            active_close_cycle: None,
            next_close_cycle: 1,
            transition_status: if desired_present {
                TransitionStatus::Idle
            } else {
                TransitionStatus::None
            },
            instant_transition: InstantTransition::None,
            animate_initial_open: false,
            defer_ending: false,
            keep_mounted: false,
            open_session: if desired_present { 1 } else { 0 },
            prevent_unmount_on_close_session: None,
            pending_attach: PendingAttach::Idle,
        }
    }

    pub const fn with_retained_mount(mut self, retain_mount: bool) -> Self {
        self.presence = self.presence.with_retained_mount(retain_mount);
        self
    }

    pub const fn with_animate_initial_open(mut self, animate_initial_open: bool) -> Self {
        self.animate_initial_open = animate_initial_open;
        if animate_initial_open
            && self.presence.desired_present()
            && !self.instant_transition.is_instant()
        {
            self.transition_status = TransitionStatus::Starting;
            self.pending_attach = PendingAttach::AwaitingAttach;
        }
        self
    }

    pub const fn with_defer_ending(mut self, defer_ending: bool) -> Self {
        self.defer_ending = defer_ending;
        if defer_ending {
            self.presence = self.presence.with_retained_mount(true);
        }
        self
    }

    pub const fn with_keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    pub const fn with_instant_transition(mut self, instant: InstantTransition) -> Self {
        self.instant_transition = instant;
        if instant.is_instant() && matches!(self.transition_status, TransitionStatus::Starting) {
            self.transition_status = TransitionStatus::Idle;
            self.pending_attach = PendingAttach::Idle;
        }
        self
    }

    pub const fn desired_present(&self) -> bool {
        self.presence.desired_present()
    }

    pub const fn retain_mount(&self) -> bool {
        self.presence.retain_mount()
    }

    pub const fn state(&self) -> PresenceState {
        self.presence.state()
    }

    pub const fn transition_status(&self) -> TransitionStatus {
        self.transition_status
    }

    pub const fn instant_transition(&self) -> InstantTransition {
        self.instant_transition
    }

    pub const fn animate_initial_open(&self) -> bool {
        self.animate_initial_open
    }

    pub const fn defer_ending(&self) -> bool {
        self.defer_ending
    }

    pub const fn keep_mounted(&self) -> bool {
        self.keep_mounted
    }

    pub const fn open_session(&self) -> u64 {
        self.open_session
    }

    pub const fn pending_attach(&self) -> PendingAttach {
        self.pending_attach
    }

    pub const fn is_prevent_unmount_on_close_active(&self) -> bool {
        match self.prevent_unmount_on_close_session {
            Some(session) => session == self.open_session && self.open_session > 0,
            None => false,
        }
    }

    pub const fn should_render(&self) -> bool {
        self.keep_mounted
            || self.is_prevent_unmount_on_close_active()
            || self.presence.is_mounted()
    }

    /// Returns `true` while the overlay is visibly open or actively playing its exit transition
    /// (separated from `should_render` when `keep_mounted` is enabled).
    pub const fn is_visible(&self) -> bool {
        self.presence.desired_present()
            || matches!(self.presence.state(), PresenceState::Suspended)
            || matches!(self.transition_status, TransitionStatus::Ending)
    }

    /// Returns `true` when closing is suspended on Frame 0 awaiting deferred transition to
    /// [`TransitionStatus::Ending`] via [`Self::commit_ending_phase`].
    pub const fn is_ending_deferred(&self) -> bool {
        matches!(self.presence.state(), PresenceState::Suspended)
            && !matches!(self.transition_status, TransitionStatus::Ending)
    }

    /// Returns `true` when the overlay is closed and should be non-interactive / inert
    /// (relevant especially when `keep_mounted` keeps it in the DOM).
    pub const fn is_inert(&self) -> bool {
        !self.presence.desired_present()
    }

    pub const fn active_close_cycle(&self) -> Option<PresenceCloseCycleId> {
        self.active_close_cycle
    }

    pub const fn has_active_close_cycle(&self) -> bool {
        self.active_close_cycle.is_some()
    }

    pub const fn presence(&self) -> &Presence {
        &self.presence
    }

    pub fn set_instant_transition(&mut self, instant: InstantTransition) {
        self.instant_transition = instant;
        if instant.is_instant() && self.transition_status == TransitionStatus::Starting {
            self.transition_status = TransitionStatus::Idle;
            self.pending_attach = PendingAttach::Idle;
        }
    }

    /// Prevents unmounting on close for the **current** `open_session` only.
    /// Automatically expires when the overlay reopens (advancing `open_session`).
    pub fn prevent_unmount_on_close(&mut self) {
        if self.open_session > 0 {
            self.prevent_unmount_on_close_session = Some(self.open_session);
        }
    }

    pub fn clear_prevent_unmount_on_close(&mut self) {
        self.prevent_unmount_on_close_session = None;
    }

    /// Marks the DOM node as attached after opening, advancing `AwaitingAttach -> AwaitingFrame`.
    pub fn mark_attached(&mut self) -> bool {
        if self.pending_attach == PendingAttach::AwaitingAttach {
            self.pending_attach = PendingAttach::AwaitingFrame;
            true
        } else {
            false
        }
    }

    /// Completes the initial enter animation frame, advancing `Starting -> Idle`.
    pub fn complete_enter_frame(&mut self) -> bool {
        let was_pending = self.pending_attach.is_pending();
        self.pending_attach = PendingAttach::Idle;
        if self.transition_status == TransitionStatus::Starting {
            self.transition_status = TransitionStatus::Idle;
            true
        } else {
            was_pending
        }
    }

    pub fn sync(&mut self, desired_present: bool) -> PresenceControllerUpdate {
        let was_desired = self.presence.desired_present();
        let previous_state = self.presence.state();
        let previous_cycle = self.active_close_cycle;
        let mut started_close_cycle = None;
        let mut invalidated_close_cycle = None;

        if desired_present {
            let state = self.presence.sync(true);
            if !was_desired {
                self.open_session = self.open_session.saturating_add(1);
                self.prevent_unmount_on_close_session = None;
                if previous_state == PresenceState::Suspended {
                    invalidated_close_cycle = previous_cycle;
                }
                self.active_close_cycle = None;
                if self.instant_transition.is_instant() {
                    self.transition_status = TransitionStatus::Idle;
                    self.pending_attach = PendingAttach::Idle;
                } else if self.defer_ending && previous_state == PresenceState::Suspended {
                    // Reopening an already-mounted closing surface cancels the close cycle and
                    // resumes directly in `Idle` so it reverses smoothly without re-applying
                    // `Starting` styles.
                    self.transition_status = TransitionStatus::Idle;
                    self.pending_attach = PendingAttach::Idle;
                } else {
                    self.transition_status = TransitionStatus::Starting;
                    self.pending_attach = PendingAttach::AwaitingAttach;
                }
            } else {
                self.active_close_cycle = None;
            }
            return PresenceControllerUpdate {
                desired_present: self.presence.desired_present(),
                state,
                active_close_cycle: self.active_close_cycle,
                started_close_cycle,
                invalidated_close_cycle,
                transition_status: self.transition_status,
                open_session: self.open_session,
                keep_mounted: self.keep_mounted,
                prevent_unmount_active: self.is_prevent_unmount_on_close_active(),
            };
        }

        // Closing (`desired_present == false`)
        let prevent_unmount = self.is_prevent_unmount_on_close_active();
        if self.instant_transition.is_instant() && !prevent_unmount {
            let _ = self.presence.sync(false);
            let _ = self.presence.complete_unmount();
            if previous_state == PresenceState::Suspended {
                invalidated_close_cycle = previous_cycle;
            }
            self.active_close_cycle = None;
            self.transition_status = TransitionStatus::None;
            self.pending_attach = PendingAttach::Idle;
            return PresenceControllerUpdate {
                desired_present: self.presence.desired_present(),
                state: self.presence.state(),
                active_close_cycle: None,
                started_close_cycle: None,
                invalidated_close_cycle,
                transition_status: self.transition_status,
                open_session: self.open_session,
                keep_mounted: self.keep_mounted,
                prevent_unmount_active: false,
            };
        }

        let state = self.presence.sync(false);
        self.pending_attach = PendingAttach::Idle;

        match state {
            PresenceState::Mounted => {
                self.active_close_cycle = None;
            }
            PresenceState::Unmounted => {
                self.active_close_cycle = None;
                self.transition_status = TransitionStatus::None;
            }
            PresenceState::Suspended => {
                if previous_state == PresenceState::Suspended && previous_cycle.is_some() {
                    self.active_close_cycle = previous_cycle;
                } else {
                    let cycle_id = self.next_close_cycle_id();
                    self.active_close_cycle = Some(cycle_id);
                    started_close_cycle = Some(cycle_id);
                    self.transition_status = if self.defer_ending {
                        TransitionStatus::Idle
                    } else {
                        TransitionStatus::Ending
                    };
                }
            }
        }

        PresenceControllerUpdate {
            desired_present: self.presence.desired_present(),
            state,
            active_close_cycle: self.active_close_cycle,
            started_close_cycle,
            invalidated_close_cycle,
            transition_status: self.transition_status,
            open_session: self.open_session,
            keep_mounted: self.keep_mounted,
            prevent_unmount_active: prevent_unmount,
        }
    }

    /// Commits a deferred close cycle from Frame 0 (`Idle` + `Suspended`) into
    /// [`TransitionStatus::Ending`]. Returns `false` if `cycle_id` is stale, no longer
    /// `Suspended`, or already in [`TransitionStatus::Ending`].
    pub fn commit_ending_phase(&mut self, cycle_id: PresenceCloseCycleId) -> bool {
        if self.active_close_cycle != Some(cycle_id)
            || self.presence.state() != PresenceState::Suspended
            || self.transition_status == TransitionStatus::Ending
        {
            return false;
        }
        self.transition_status = TransitionStatus::Ending;
        true
    }

    pub fn complete_close_cycle(&mut self, cycle_id: PresenceCloseCycleId) -> bool {
        if self.active_close_cycle != Some(cycle_id) {
            return false;
        }
        if self.is_prevent_unmount_on_close_active() {
            return false;
        }

        let completed = self.presence.complete_unmount();
        if completed {
            self.active_close_cycle = None;
            self.transition_status = TransitionStatus::None;
            self.pending_attach = PendingAttach::Idle;
        }
        completed
    }

    /// Idempotently forces the presence state to `Unmounted` and clears any active close cycle,
    /// transition status, or session unmount prevention. Returns `true` on the first transition
    /// and `false` if already cleanly unmounted.
    pub fn force_unmount(&mut self) -> bool {
        let already_clean = !self.presence.desired_present()
            && self.presence.state() == PresenceState::Unmounted
            && self.active_close_cycle.is_none()
            && self.transition_status == TransitionStatus::None
            && self.pending_attach == PendingAttach::Idle
            && self.prevent_unmount_on_close_session.is_none();

        if already_clean {
            return false;
        }

        self.prevent_unmount_on_close_session = None;
        self.active_close_cycle = None;
        self.transition_status = TransitionStatus::None;
        self.pending_attach = PendingAttach::Idle;
        let _ = self.presence.sync(false);
        let _ = self.presence.complete_unmount();
        true
    }

    fn next_close_cycle_id(&mut self) -> PresenceCloseCycleId {
        let cycle_id = PresenceCloseCycleId(self.next_close_cycle);
        self.next_close_cycle = self
            .next_close_cycle
            .checked_add(1)
            .expect("presence close cycle overflow");
        cycle_id
    }
}

#[cfg(test)]
mod tests {
    use super::{
        InstantTransition, PendingAttach, Presence, PresenceCloseCycleId, PresenceController,
        PresenceControllerUpdate, PresencePhase, PresenceState, PresenceUpdate, TransitionStatus,
    };

    fn assert_copy<T: Copy>() {}

    #[test]
    fn presence_controller_remains_copy_and_aliases_match_primary_types() {
        assert_copy::<PresenceController>();
        assert_copy::<PresenceControllerUpdate>();
        assert_copy::<TransitionStatus>();
        assert_copy::<InstantTransition>();
        assert_copy::<PendingAttach>();

        let mut presence = Presence::new(true).with_retained_mount(true);
        let phase: PresencePhase = presence.sync(false);
        assert_eq!(phase, PresenceState::Suspended);

        let mut controller = PresenceController::new(true).with_retained_mount(true);
        let update: PresenceUpdate = controller.sync(false);
        let cycle = update.started_close_cycle().unwrap();
        assert_eq!(PresenceCloseCycleId::from_raw(cycle.get()), cycle);
    }

    #[test]
    fn rapid_open_close_open_cancels_close_cycle_and_scopes_prevent_unmount_to_session() {
        let mut controller = PresenceController::new(false).with_retained_mount(true);
        assert_eq!(controller.open_session(), 0);
        assert_eq!(controller.transition_status(), TransitionStatus::None);

        // Open session 1 -> Starting + PendingAttach::AwaitingAttach.
        let open1 = controller.sync(true);
        assert_eq!(open1.open_session(), 1);
        assert_eq!(open1.transition_status(), TransitionStatus::Starting);
        assert_eq!(controller.pending_attach(), PendingAttach::AwaitingAttach);
        assert!(controller.mark_attached());
        assert_eq!(controller.pending_attach(), PendingAttach::AwaitingFrame);
        assert!(controller.complete_enter_frame());
        assert_eq!(controller.transition_status(), TransitionStatus::Idle);
        assert_eq!(controller.pending_attach(), PendingAttach::Idle);

        // Request prevent_unmount_on_close during session 1.
        controller.prevent_unmount_on_close();
        assert!(controller.is_prevent_unmount_on_close_active());

        // Close enters Suspended / Ending with close cycle 1, and blocks complete_close_cycle.
        let close1 = controller.sync(false);
        let cycle1 = close1.started_close_cycle().unwrap();
        assert_eq!(close1.state(), PresenceState::Suspended);
        assert_eq!(close1.transition_status(), TransitionStatus::Ending);
        assert!(close1.should_render());
        assert!(!controller.complete_close_cycle(cycle1));

        // Rapid reopen cancels cycle1, clears TransitionStatus::Ending, increments open_session -> 2,
        // and clears prevent_unmount_on_close so it does NOT leak into session 2.
        let open2 = controller.sync(true);
        assert_eq!(open2.open_session(), 2);
        assert_eq!(open2.invalidated_close_cycle(), Some(cycle1));
        assert_eq!(open2.transition_status(), TransitionStatus::Starting);
        assert!(!open2.transition_status().is_ending());
        assert!(!controller.is_prevent_unmount_on_close_active());

        // Closing session 2 now unmounts cleanly on cycle2 completion.
        let close2 = controller.sync(false);
        let cycle2 = close2.started_close_cycle().unwrap();
        assert_ne!(cycle1, cycle2);
        assert!(!controller.complete_close_cycle(cycle1));
        assert!(controller.complete_close_cycle(cycle2));
        assert_eq!(controller.state(), PresenceState::Unmounted);
        assert_eq!(controller.transition_status(), TransitionStatus::None);
        assert!(!controller.should_render());
    }

    #[test]
    fn keep_mounted_instant_transition_animate_initial_open_and_idempotent_force_unmount() {
        let mut initial_anim = PresenceController::new(true).with_animate_initial_open(true);
        assert_eq!(initial_anim.transition_status(), TransitionStatus::Starting);
        assert_eq!(initial_anim.pending_attach(), PendingAttach::AwaitingAttach);
        assert!(initial_anim.complete_enter_frame());
        assert_eq!(initial_anim.transition_status(), TransitionStatus::Idle);

        // keep_mounted separates should_render from is_visible / is_inert.
        let mut kept = PresenceController::new(true)
            .with_defer_ending(true)
            .with_keep_mounted(true);
        assert!(kept.should_render());
        assert!(kept.is_visible());
        assert!(!kept.is_inert());

        let closing = kept.sync(false);
        let cycle = closing.started_close_cycle().unwrap();
        assert!(kept.should_render());
        assert!(kept.is_visible()); // still visible while Ending
        assert!(kept.is_inert());

        assert!(kept.complete_close_cycle(cycle));
        assert_eq!(kept.state(), PresenceState::Unmounted);
        assert!(kept.should_render()); // keep_mounted keeps DOM mounted
        assert!(!kept.is_visible());
        assert!(kept.is_inert());

        // InstantTransition bypasses Starting and Ending.
        let mut instant = PresenceController::new(false)
            .with_retained_mount(true)
            .with_instant_transition(InstantTransition::ReducedMotion);
        let opened = instant.sync(true);
        assert_eq!(opened.transition_status(), TransitionStatus::Idle);
        let closed = instant.sync(false);
        assert_eq!(closed.state(), PresenceState::Unmounted);
        assert_eq!(closed.transition_status(), TransitionStatus::None);

        // force_unmount is idempotent.
        let mut forced = PresenceController::new(true).with_retained_mount(true);
        forced.prevent_unmount_on_close();
        let _ = forced.sync(false);
        assert!(forced.force_unmount());
        assert_eq!(forced.state(), PresenceState::Unmounted);
        assert_eq!(forced.transition_status(), TransitionStatus::None);
        assert!(!forced.should_render());
        assert!(!forced.force_unmount());
    }

    #[test]
    fn defer_ending_holds_frame_zero_commits_ending_and_guards_reopen_races() {
        // 1. Initial open with defer_ending mounts in Idle (never Starting).
        let mut controller = PresenceController::new(true).with_defer_ending(true);
        assert!(controller.defer_ending());
        assert!(controller.retain_mount());
        assert_eq!(controller.transition_status(), TransitionStatus::Idle);
        assert!(!controller.is_ending_deferred());

        // 2. Close enters Suspended without Ending yet (Frame 0 snapshot window).
        let close1 = controller.sync(false);
        let cycle1 = close1.started_close_cycle().unwrap();
        assert_eq!(close1.state(), PresenceState::Suspended);
        assert_eq!(close1.transition_status(), TransitionStatus::Idle);
        assert!(close1.is_ending_deferred());
        assert!(controller.is_ending_deferred());
        assert!(close1.should_render());
        assert!(close1.is_visible());

        // Redundant sync(false) during Frame 0 preserves deferred status and cycle1.
        let close1_repeat = controller.sync(false);
        assert_eq!(close1_repeat.started_close_cycle(), None);
        assert_eq!(close1_repeat.active_close_cycle(), Some(cycle1));
        assert!(close1_repeat.is_ending_deferred());
        assert_eq!(close1_repeat.transition_status(), TransitionStatus::Idle);

        // 3. Reopen during Frame 0 cancels cycle1 cleanly and stays Idle (no Starting flash).
        let reopen_f0 = controller.sync(true);
        assert_eq!(reopen_f0.invalidated_close_cycle(), Some(cycle1));
        assert_eq!(reopen_f0.state(), PresenceState::Mounted);
        assert_eq!(reopen_f0.transition_status(), TransitionStatus::Idle);
        assert!(!reopen_f0.is_ending_deferred());
        assert!(!controller.commit_ending_phase(cycle1));
        assert!(!controller.complete_close_cycle(cycle1));
        assert_eq!(controller.state(), PresenceState::Mounted);

        // 4. Close again, commit Frame 1 -> Ending, verify idempotency and stale-cycle guard.
        let close2 = controller.sync(false);
        let cycle2 = close2.started_close_cycle().unwrap();
        assert_ne!(cycle1, cycle2);
        assert!(close2.is_ending_deferred());
        assert!(!controller.commit_ending_phase(cycle1));
        assert!(controller.commit_ending_phase(cycle2));
        assert_eq!(controller.transition_status(), TransitionStatus::Ending);
        assert!(!controller.is_ending_deferred());
        assert!(!controller.commit_ending_phase(cycle2));

        // 5. Reopen mid-exit clears Ending directly to Idle and invalidates cycle2.
        let reopen_mid = controller.sync(true);
        assert_eq!(reopen_mid.invalidated_close_cycle(), Some(cycle2));
        assert_eq!(reopen_mid.transition_status(), TransitionStatus::Idle);
        assert!(!controller.complete_close_cycle(cycle2));
        assert_eq!(controller.state(), PresenceState::Mounted);

        // 6. Close -> commit Ending -> complete -> Unmounted, then fresh open enters Starting.
        let close3 = controller.sync(false);
        let cycle3 = close3.started_close_cycle().unwrap();
        assert!(controller.commit_ending_phase(cycle3));
        assert!(controller.complete_close_cycle(cycle3));
        assert_eq!(controller.state(), PresenceState::Unmounted);
        assert_eq!(controller.transition_status(), TransitionStatus::None);

        let fresh_open = controller.sync(true);
        assert_eq!(fresh_open.state(), PresenceState::Mounted);
        assert_eq!(fresh_open.transition_status(), TransitionStatus::Starting);
    }
}
