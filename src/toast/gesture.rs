use alloc::{vec, vec::Vec};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::types::{SwipeDirection, ToastConfig};
use crate::{foundation::overlay::Point2D, math::sqrt_f64};

pub type ToastPoint = Point2D;

pub const DEFAULT_SWIPE_THRESHOLD: f64 = 40.0;
pub const MIN_DRAG_THRESHOLD: f64 = 1.0;
pub const REVERSE_CANCEL_THRESHOLD: f64 = 10.0;

/// The primary axis locked for a swipe gesture once movement exceeds the initial deadband.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SwipeAxis {
    X,
    Y,
}

impl SwipeAxis {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
        }
    }
}

/// Configuration governing swipe threshold crossing, damping, reverse-cancel, and velocity triggers.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SwipeReducerConfig {
    /// Minimum distance in pixels required to dismiss a toast when moving slowly (default 40.0 px).
    pub threshold: f64,
    /// Minimum Euclidean pointer displacement in pixels before a real swipe begins (default 1.0 px).
    pub min_drag_threshold: f64,
    /// Reverse displacement in pixels from peak displacement that cancels an active swipe (default 10.0 px).
    pub reverse_cancel_threshold: f64,
    /// Minimum velocity in px/ms required to dismiss on a quick flick (default 0.11 px/ms).
    pub velocity_threshold: f64,
    /// Minimum absolute displacement in pixels required even if flick velocity is high (default 10.0 px).
    pub min_velocity_delta: f64,
    /// Allowed swipe directions for dismissing toasts.
    pub allowed_directions: Vec<SwipeDirection>,
}

impl SwipeReducerConfig {
    pub fn new(threshold: f64, allowed_directions: Vec<SwipeDirection>) -> Self {
        Self {
            threshold,
            min_drag_threshold: MIN_DRAG_THRESHOLD,
            reverse_cancel_threshold: REVERSE_CANCEL_THRESHOLD,
            velocity_threshold: 0.11,
            min_velocity_delta: 10.0,
            allowed_directions,
        }
    }

    pub fn from_toast_config(config: &ToastConfig) -> Self {
        Self::new(config.swipe_threshold, config.effective_swipe_directions())
    }

    pub fn is_direction_allowed(&self, direction: SwipeDirection) -> bool {
        self.allowed_directions.contains(&direction)
    }

    pub fn with_threshold(mut self, threshold: f64) -> Self {
        self.threshold = threshold;
        self
    }

    pub fn with_min_drag_threshold(mut self, min_drag_threshold: f64) -> Self {
        self.min_drag_threshold = min_drag_threshold;
        self
    }

    pub fn with_reverse_cancel_threshold(mut self, reverse_cancel_threshold: f64) -> Self {
        self.reverse_cancel_threshold = reverse_cancel_threshold;
        self
    }

    pub fn with_velocity_threshold(mut self, velocity_threshold: f64) -> Self {
        self.velocity_threshold = velocity_threshold;
        self
    }

    pub fn with_min_velocity_delta(mut self, min_velocity_delta: f64) -> Self {
        self.min_velocity_delta = min_velocity_delta;
        self
    }

    pub fn with_allowed_directions(mut self, directions: Vec<SwipeDirection>) -> Self {
        self.allowed_directions = directions;
        self
    }
}

impl Default for SwipeReducerConfig {
    fn default() -> Self {
        Self::new(
            DEFAULT_SWIPE_THRESHOLD,
            vec![SwipeDirection::Bottom, SwipeDirection::Right],
        )
    }
}

/// Dispatched gesture actions emitted by the pure Rust swipe state machine.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SwipeAction {
    /// Gesture met dismissal criteria (threshold or velocity) in an allowed direction.
    Dismiss(u64),
    /// Gesture was released below dismissal criteria or cancelled; card should animate back to origin.
    SnapBack,
    /// Intermediate position update while actively dragging.
    Update { delta_x: f64, delta_y: f64 },
}

/// Computes signed displacement along a specific [`SwipeDirection`].
#[inline]
pub fn get_swipe_displacement(direction: SwipeDirection, delta_x: f64, delta_y: f64) -> f64 {
    match direction {
        SwipeDirection::Top => -delta_y,
        SwipeDirection::Bottom => delta_y,
        SwipeDirection::Left => -delta_x,
        SwipeDirection::Right => delta_x,
    }
}

/// Square-root resistance formula for disallowed swipe directions: `sign(d) * sqrt(|d|)`.
#[inline]
pub fn compute_sqrt_damping(delta: f64) -> f64 {
    if !delta.is_finite() || delta == 0.0 {
        return 0.0;
    }
    let sign = if delta.is_sign_negative() { -1.0 } else { 1.0 };
    sign * sqrt_f64(delta.abs())
}

/// Applies directional square-root damping on disallowed directions along both axes.
#[inline]
pub fn apply_directional_damping(
    delta_x: f64,
    delta_y: f64,
    allowed_directions: &[SwipeDirection],
) -> (f64, f64) {
    let damp_axis = |delta: f64, negative: SwipeDirection, positive: SwipeDirection| {
        if (delta < 0.0 && !allowed_directions.contains(&negative))
            || (delta > 0.0 && !allowed_directions.contains(&positive))
        {
            compute_sqrt_damping(delta)
        } else {
            delta
        }
    };

    (
        damp_axis(delta_x, SwipeDirection::Left, SwipeDirection::Right),
        damp_axis(delta_y, SwipeDirection::Top, SwipeDirection::Bottom),
    )
}

/// Returns whether a reversal from `max_displacement` to `current_displacement`
/// should cancel the active swipe.
#[inline]
pub fn should_cancel_reverse_swipe(
    allowed_directions: &[SwipeDirection],
    max_displacement: f64,
    current_displacement: f64,
    reverse_cancel_threshold: f64,
) -> bool {
    let both_horizontal = allowed_directions.contains(&SwipeDirection::Left)
        && allowed_directions.contains(&SwipeDirection::Right);
    let both_vertical = allowed_directions.contains(&SwipeDirection::Top)
        && allowed_directions.contains(&SwipeDirection::Bottom);

    !both_horizontal
        && !both_vertical
        && (max_displacement - current_displacement) >= reverse_cancel_threshold
}

/// Pure state snapshot tracking an in-flight pointer swipe gesture.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SwipeState {
    pub drag_start: Point2D,
    pub current_point: Point2D,
    pub start_time_ms: f64,
    pub axis: Option<SwipeAxis>,
    pub is_swiping: bool,
    pub is_real_swipe: bool,
    pub current_swipe_direction: Option<SwipeDirection>,
    pub intended_swipe_direction: Option<SwipeDirection>,
    pub max_swipe_displacement: f64,
    pub cancelled: bool,
}

impl SwipeState {
    pub fn new(start_point: Point2D, start_time_ms: f64) -> Self {
        Self {
            drag_start: start_point,
            current_point: start_point,
            start_time_ms,
            axis: None,
            is_swiping: false,
            is_real_swipe: false,
            current_swipe_direction: None,
            intended_swipe_direction: None,
            max_swipe_displacement: 0.0,
            cancelled: false,
        }
    }

    /// Horizontal displacement from start position in screen pixels.
    pub fn delta_x(&self) -> f64 {
        self.current_point.x - self.drag_start.x
    }

    /// Vertical displacement from start position in screen pixels.
    pub fn delta_y(&self) -> f64 {
        self.current_point.y - self.drag_start.y
    }

    /// Square-root resistance damping formula for disallowed swipe directions:
    /// `sign(delta) * sqrt(|delta|)`.
    pub fn compute_dampened_delta(delta: f64) -> f64 {
        compute_sqrt_damping(delta)
    }

    /// Evaluates whether the gesture qualifies for dismissal at release time.
    ///
    /// Requires an uncancelled active swipe in an allowed direction, and either:
    /// 1. `abs_delta >= config.threshold` (default 40.0 px), OR
    /// 2. `velocity > config.velocity_threshold` (0.11 px/ms) AND `abs_delta > config.min_velocity_delta` (10.0 px).
    pub fn evaluate_dismissal(&self, elapsed_ms: f64, config: &SwipeReducerConfig) -> bool {
        if !self.is_swiping || self.cancelled {
            return false;
        }
        let (raw_delta, dir) = match self.axis {
            Some(SwipeAxis::X) => {
                let dx = self.delta_x();
                if dx > 0.0 {
                    (dx, SwipeDirection::Right)
                } else if dx < 0.0 {
                    (dx, SwipeDirection::Left)
                } else {
                    return false;
                }
            }
            Some(SwipeAxis::Y) => {
                let dy = self.delta_y();
                if dy > 0.0 {
                    (dy, SwipeDirection::Bottom)
                } else if dy < 0.0 {
                    (dy, SwipeDirection::Top)
                } else {
                    return false;
                }
            }
            None => return false,
        };

        if !config.is_direction_allowed(dir) {
            return false;
        }

        let abs_delta = raw_delta.abs();
        let elapsed = elapsed_ms.max(1.0);
        let velocity = abs_delta / elapsed;

        abs_delta >= config.threshold
            || (velocity > config.velocity_threshold && abs_delta > config.min_velocity_delta)
    }

    /// Updates pointer position, enforces the `1.0px` drag start threshold, locks the gesture axis
    /// when both axes are enabled, tracks live `current_swipe_direction`, detects `>= 10.0px`
    /// reverse-swipe cancellation, applies `sign(d) * sqrt(|d|)` damping on disallowed directions,
    /// and returns the updated swipe action.
    pub fn update(&mut self, point: Point2D, config: &SwipeReducerConfig) -> SwipeAction {
        self.current_point = point;

        let raw_dx = self.delta_x();
        let raw_dy = self.delta_y();

        let has_horizontal = config.is_direction_allowed(SwipeDirection::Left)
            || config.is_direction_allowed(SwipeDirection::Right);
        let has_vertical = config.is_direction_allowed(SwipeDirection::Top)
            || config.is_direction_allowed(SwipeDirection::Bottom);

        let distance = sqrt_f64(raw_dx * raw_dx + raw_dy * raw_dy);
        if !self.is_real_swipe && distance >= config.min_drag_threshold {
            self.is_real_swipe = true;
            if has_horizontal && has_vertical {
                self.axis = Some(if raw_dx.abs() > raw_dy.abs() {
                    SwipeAxis::X
                } else {
                    SwipeAxis::Y
                });
            } else if has_horizontal {
                self.axis = Some(SwipeAxis::X);
            } else if has_vertical {
                self.axis = Some(SwipeAxis::Y);
            }
        }

        if self.is_real_swipe {
            if let Some(direction) = self.intended_swipe_direction {
                let current_displacement = get_swipe_displacement(direction, raw_dx, raw_dy);
                if current_displacement > self.max_swipe_displacement {
                    self.max_swipe_displacement = current_displacement;
                }
                if current_displacement > config.threshold {
                    self.cancelled = false;
                    self.current_swipe_direction = Some(direction);
                } else if should_cancel_reverse_swipe(
                    &config.allowed_directions,
                    self.max_swipe_displacement,
                    current_displacement,
                    config.reverse_cancel_threshold,
                ) {
                    self.cancelled = true;
                }
            } else {
                let candidate = match self.axis {
                    Some(SwipeAxis::Y) => {
                        if raw_dy > 0.0 {
                            Some(SwipeDirection::Bottom)
                        } else if raw_dy < 0.0 {
                            Some(SwipeDirection::Top)
                        } else {
                            None
                        }
                    }
                    Some(SwipeAxis::X) => {
                        if raw_dx > 0.0 {
                            Some(SwipeDirection::Right)
                        } else if raw_dx < 0.0 {
                            Some(SwipeDirection::Left)
                        } else {
                            None
                        }
                    }
                    None => {
                        if raw_dx.abs() >= raw_dy.abs() && raw_dx != 0.0 {
                            Some(if raw_dx > 0.0 {
                                SwipeDirection::Right
                            } else {
                                SwipeDirection::Left
                            })
                        } else if raw_dy != 0.0 {
                            Some(if raw_dy > 0.0 {
                                SwipeDirection::Bottom
                            } else {
                                SwipeDirection::Top
                            })
                        } else {
                            None
                        }
                    }
                };

                if let Some(dir) = candidate {
                    if config.is_direction_allowed(dir) {
                        self.intended_swipe_direction = Some(dir);
                        self.max_swipe_displacement = get_swipe_displacement(dir, raw_dx, raw_dy);
                        self.current_swipe_direction = Some(dir);
                    }
                }
            }
        }

        let (damped_x, damped_y) =
            apply_directional_damping(raw_dx, raw_dy, &config.allowed_directions);

        let (effective_dx, effective_dy) = if !self.is_real_swipe {
            (0.0, 0.0)
        } else {
            let dx = if self.axis != Some(SwipeAxis::Y) && has_horizontal {
                damped_x
            } else {
                0.0
            };
            let dy = if self.axis != Some(SwipeAxis::X) && has_vertical {
                damped_y
            } else {
                0.0
            };
            (dx, dy)
        };

        if self.is_real_swipe && (effective_dx.abs() > 0.0 || effective_dy.abs() > 0.0) {
            self.is_swiping = true;
        }

        SwipeAction::Update {
            delta_x: effective_dx,
            delta_y: effective_dy,
        }
    }

    /// Evaluates gesture termination upon pointer release.
    pub fn release(&self, toast_id: u64, elapsed_ms: f64, config: &SwipeReducerConfig) -> SwipeAction {
        if self.is_swiping && !self.cancelled && self.evaluate_dismissal(elapsed_ms, config) {
            SwipeAction::Dismiss(toast_id)
        } else {
            SwipeAction::SnapBack
        }
    }

    /// Cancels active swipe, requiring the card to snap back.
    pub fn cancel(&self) -> SwipeAction {
        SwipeAction::SnapBack
    }
}

/// Stateful reducer wrapping `SwipeState` and configuration for a specific toast.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SwipeGestureReducer {
    pub toast_id: u64,
    pub state: SwipeState,
    pub config: SwipeReducerConfig,
}

impl SwipeGestureReducer {
    pub fn new(
        toast_id: u64,
        start_point: Point2D,
        start_time_ms: f64,
        config: SwipeReducerConfig,
    ) -> Self {
        Self {
            toast_id,
            state: SwipeState::new(start_point, start_time_ms),
            config,
        }
    }

    pub fn handle_move(&mut self, point: Point2D) -> SwipeAction {
        self.state.update(point, &self.config)
    }

    pub fn handle_release(&self, current_time_ms: f64) -> SwipeAction {
        let elapsed = (current_time_ms - self.state.start_time_ms).max(1.0);
        self.state.release(self.toast_id, elapsed, &self.config)
    }

    pub fn handle_cancel(&self) -> SwipeAction {
        self.state.cancel()
    }

    pub fn is_swiping(&self) -> bool {
        self.state.is_swiping
    }

    pub fn is_cancelled(&self) -> bool {
        self.state.cancelled
    }

    pub fn axis(&self) -> Option<SwipeAxis> {
        self.state.axis
    }

    pub fn current_swipe_direction(&self) -> Option<SwipeDirection> {
        self.state.current_swipe_direction
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    #[test]
    fn test_axis_lock_on_movement() {
        let start = Point2D::new(100.0, 100.0);
        let mut state = SwipeState::new(start, 0.0);
        let config = SwipeReducerConfig::default();

        assert_eq!(state.axis, None);
        // Movement below 1.0px deadband does not lock axis or start swipe.
        let sub_threshold = state.update(Point2D::new(100.5, 100.0), &config);
        assert_eq!(state.axis, None);
        assert!(!state.is_swiping);
        assert_eq!(
            sub_threshold,
            SwipeAction::Update {
                delta_x: 0.0,
                delta_y: 0.0
            }
        );

        let action = state.update(Point2D::new(105.0, 101.0), &config);
        assert_eq!(state.axis, Some(SwipeAxis::X));
        assert_eq!(state.current_swipe_direction, Some(SwipeDirection::Right));
        match action {
            SwipeAction::Update { delta_x, delta_y } => {
                assert!((delta_x - 5.0).abs() < 1e-4);
                assert_eq!(delta_y, 0.0);
            }
            _ => panic!("Expected Update action"),
        }

        let action2 = state.update(Point2D::new(110.0, 180.0), &config);
        assert_eq!(state.axis, Some(SwipeAxis::X));
        match action2 {
            SwipeAction::Update { delta_x, delta_y } => {
                assert!((delta_x - 10.0).abs() < 1e-4);
                assert_eq!(delta_y, 0.0);
            }
            _ => panic!("Expected Update action"),
        }

        let mut state_y = SwipeState::new(start, 0.0);
        let action_y = state_y.update(Point2D::new(101.0, 106.0), &config);
        assert_eq!(state_y.axis, Some(SwipeAxis::Y));
        assert_eq!(
            state_y.current_swipe_direction,
            Some(SwipeDirection::Bottom)
        );
        match action_y {
            SwipeAction::Update { delta_x, delta_y } => {
                assert_eq!(delta_x, 0.0);
                assert!((delta_y - 6.0).abs() < 1e-4);
            }
            _ => panic!("Expected Update action"),
        }
    }

    #[test]
    fn test_direction_filtering_and_sqrt_damping() {
        let start = Point2D::new(50.0, 50.0);
        let config = SwipeReducerConfig::new(40.0, vec![SwipeDirection::Right]);

        let mut state_right = SwipeState::new(start, 0.0);
        let action_right = state_right.update(Point2D::new(80.0, 50.0), &config);
        match action_right {
            SwipeAction::Update { delta_x, delta_y } => {
                assert_eq!(delta_x, 30.0);
                assert_eq!(delta_y, 0.0);
            }
            _ => panic!("Expected Update action"),
        }
        assert_eq!(
            state_right.current_swipe_direction,
            Some(SwipeDirection::Right)
        );

        let mut state_left = SwipeState::new(start, 0.0);
        let action_left = state_left.update(Point2D::new(25.0, 50.0), &config);
        match action_left {
            SwipeAction::Update { delta_x, delta_y } => {
                assert!((delta_x - (-5.0)).abs() < 1e-6);
                assert_eq!(delta_y, 0.0);
            }
            _ => panic!("Expected Update action"),
        }
        assert_eq!(state_left.current_swipe_direction, None);

        let (dx, dy) = apply_directional_damping(-16.0, -9.0, &[SwipeDirection::Right]);
        assert!((dx - (-4.0)).abs() < 1e-6);
        assert!((dy - (-3.0)).abs() < 1e-6);
    }

    #[test]
    fn test_sqrt_damping_formula() {
        assert_eq!(SwipeState::compute_dampened_delta(0.0), 0.0);
        assert!((SwipeState::compute_dampened_delta(16.0) - 4.0).abs() < 1e-6);
        assert!((SwipeState::compute_dampened_delta(-16.0) - (-4.0)).abs() < 1e-6);
        assert!((SwipeState::compute_dampened_delta(25.0) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_reverse_swipe_cancel_at_10px() {
        let config = SwipeReducerConfig::default();
        let start = ToastPoint::new(0.0, 0.0);
        let mut reducer = SwipeGestureReducer::new(7, start, 0.0, config);

        // Drag right by 30px -> live direction is Right, not cancelled.
        reducer.handle_move(ToastPoint::new(30.0, 0.0));
        assert_eq!(reducer.current_swipe_direction(), Some(SwipeDirection::Right));
        assert!(!reducer.is_cancelled());

        // Reverse left by 9px -> still below 10px cancel threshold.
        reducer.handle_move(ToastPoint::new(21.0, 0.0));
        assert!(!reducer.is_cancelled());

        // Reverse further to 19px (11px reversal >= 10px) -> cancelled.
        reducer.handle_move(ToastPoint::new(19.0, 0.0));
        assert!(reducer.is_cancelled());

        // Even a fast release snaps back because the swipe was cancelled.
        assert_eq!(reducer.handle_release(50.0), SwipeAction::SnapBack);
    }

    #[test]
    fn test_threshold_crossing_at_40px_vs_velocity_fast_swipe() {
        let config = SwipeReducerConfig::new(40.0, vec![SwipeDirection::Right]);
        let start = Point2D::new(0.0, 0.0);

        let mut state = SwipeState::new(start, 0.0);
        state.update(Point2D::new(40.0, 0.0), &config);
        assert!(state.evaluate_dismissal(1000.0, &config));

        let mut state_slow_short = SwipeState::new(start, 0.0);
        state_slow_short.update(Point2D::new(39.0, 0.0), &config);
        assert!(!state_slow_short.evaluate_dismissal(1000.0, &config));

        let mut state_fast = SwipeState::new(start, 0.0);
        state_fast.update(Point2D::new(15.0, 0.0), &config);
        assert!(state_fast.evaluate_dismissal(50.0, &config));

        let mut state_disallowed = SwipeState::new(start, 0.0);
        state_disallowed.update(Point2D::new(-60.0, 0.0), &config);
        assert!(!state_disallowed.evaluate_dismissal(50.0, &config));
    }

    #[test]
    fn test_snap_back_on_cancelled_or_insufficient_swipe() {
        let config = SwipeReducerConfig::default();
        let start = ToastPoint::new(0.0, 0.0);
        let mut reducer = SwipeGestureReducer::new(42, start, 0.0, config);

        reducer.handle_move(ToastPoint::new(15.0, 0.0));
        assert!(reducer.is_swiping());
        assert_eq!(reducer.handle_release(1000.0), SwipeAction::SnapBack);

        let mut cancel_reducer =
            SwipeGestureReducer::new(42, start, 0.0, SwipeReducerConfig::default());
        cancel_reducer.handle_move(ToastPoint::new(60.0, 0.0));
        assert_eq!(cancel_reducer.handle_cancel(), SwipeAction::SnapBack);

        let mut dismiss_reducer =
            SwipeGestureReducer::new(99, start, 0.0, SwipeReducerConfig::default());
        dismiss_reducer.handle_move(ToastPoint::new(45.0, 0.0));
        assert_eq!(
            dismiss_reducer.handle_release(500.0),
            SwipeAction::Dismiss(99)
        );
    }
}
