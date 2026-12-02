use alloc::{
    borrow::ToOwned,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use crate::{
    foundation::{
        overlay::{DismissLayer, FocusGuards, FocusScope, NestedOverlayState, PortalHost, Presence},
        shared::{ScopeHandle, data_presence_attr},
        state::DataState,
    },
    math::round_f64,
};

use super::{
    attrs::{
        DrawerCloseAttributes, DrawerContentAttributes, DrawerDescriptionAttributes,
        DrawerHandleAttributes, DrawerOutletAttributes, DrawerOverlayAttributes,
        DrawerPortalAttributes, DrawerRootAttributes, DrawerTitleAttributes,
        DrawerTriggerAttributes,
    },
    relationships::DrawerRelationships,
    types::{
        DRAWER_PARTS, DrawerDirection, DrawerDragPhysics, DrawerHandleAction,
        DrawerHandleKeyIntent, DrawerMode, DrawerOpenChangeReason, DrawerPart,
        DrawerReleaseDecision, DrawerSnapContext, DrawerSnapPoint, DrawerSnapPointChangeReason,
        DrawerStateRequest, ResolvedSnapPoint,
    },
};

const VELOCITY_TRACKER_CAPACITY: usize = 20;
const DEFAULT_VELOCITY_HORIZON_MS: f64 = 70.0;
const DEFAULT_VELOCITY_STALE_AFTER_MS: f64 = 40.0;
const DEFAULT_VELOCITY_MAX_SPEED_PX_PER_MS: f64 = 8.0;

/// Fixed-capacity ring-buffer velocity tracker matching least-squares release
/// velocity estimation (degree-2 polynomial for `>= 4` samples, linear slope
/// for `2..=3` samples, `0.0` for `< 2` samples or stale input).
///
/// Allocates no heap memory and is `#![no_std]`-compatible.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawerVelocityTracker {
    times: [f64; VELOCITY_TRACKER_CAPACITY],
    positions: [f64; VELOCITY_TRACKER_CAPACITY],
    count: usize,
    newest_index: usize,
    horizon_ms: f64,
    stale_after_ms: f64,
    max_speed_px_per_ms: f64,
}

impl Default for DrawerVelocityTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl DrawerVelocityTracker {
    pub const fn new() -> Self {
        Self {
            times: [0.0; VELOCITY_TRACKER_CAPACITY],
            positions: [0.0; VELOCITY_TRACKER_CAPACITY],
            count: 0,
            newest_index: 0,
            horizon_ms: DEFAULT_VELOCITY_HORIZON_MS,
            stale_after_ms: DEFAULT_VELOCITY_STALE_AFTER_MS,
            max_speed_px_per_ms: DEFAULT_VELOCITY_MAX_SPEED_PX_PER_MS,
        }
    }

    pub const fn with_horizon_ms(mut self, horizon_ms: f64) -> Self {
        self.horizon_ms = horizon_ms;
        self
    }

    pub const fn with_stale_after_ms(mut self, stale_after_ms: f64) -> Self {
        self.stale_after_ms = stale_after_ms;
        self
    }

    pub const fn with_max_speed(mut self, max_speed_px_per_ms: f64) -> Self {
        self.max_speed_px_per_ms = max_speed_px_per_ms;
        self
    }

    pub const fn len(&self) -> usize {
        self.count
    }

    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Records a pointer sample `(position_px, timestamp_ms)`.
    /// Non-finite inputs and non-increasing timestamps are ignored.
    pub fn push(&mut self, position_px: f64, timestamp_ms: f64) {
        if !position_px.is_finite() || !timestamp_ms.is_finite() {
            return;
        }
        if self.count > 0 && timestamp_ms <= self.times[self.newest_index] {
            return;
        }
        let next_index = if self.count == 0 {
            0
        } else {
            (self.newest_index + 1) % VELOCITY_TRACKER_CAPACITY
        };
        self.newest_index = next_index;
        self.times[next_index] = timestamp_ms;
        self.positions[next_index] = position_px;
        if self.count < VELOCITY_TRACKER_CAPACITY {
            self.count += 1;
        }
    }

    /// Clears all recorded samples so the next gesture starts fresh.
    pub fn reset(&mut self) {
        self.count = 0;
        self.newest_index = 0;
    }

    /// Computes the estimated velocity in `px/ms` at `now_ms`.
    /// Returns `0.0` when fewer than 2 samples exist, when `now_ms` is non-finite,
    /// or when the newest sample is older than `stale_after_ms`.
    pub fn velocity_at(&self, now_ms: f64) -> f64 {
        if self.count < 2 || !now_ms.is_finite() {
            return 0.0;
        }
        let newest = self.times[self.newest_index];
        if !newest.is_finite() || now_ms - newest > self.stale_after_ms {
            return 0.0;
        }

        let mut window_times = [0.0; VELOCITY_TRACKER_CAPACITY];
        let mut window_positions = [0.0; VELOCITY_TRACKER_CAPACITY];
        let mut window_count = 0usize;

        let horizon = if self.horizon_ms.is_finite() && self.horizon_ms > 0.0 {
            self.horizon_ms
        } else {
            DEFAULT_VELOCITY_HORIZON_MS
        };

        for step in 0..self.count {
            let age = self.count - 1 - step;
            let index = (self.newest_index + VELOCITY_TRACKER_CAPACITY - age)
                % VELOCITY_TRACKER_CAPACITY;
            let t = self.times[index];
            if newest - t > horizon {
                continue;
            }
            window_times[window_count] = t;
            window_positions[window_count] = self.positions[index];
            window_count += 1;
        }

        let fitted = least_squares_velocity(
            &window_times[..window_count],
            &window_positions[..window_count],
        );
        if !fitted.is_finite() {
            return 0.0;
        }
        let max_speed = if self.max_speed_px_per_ms.is_finite() && self.max_speed_px_per_ms > 0.0 {
            self.max_speed_px_per_ms
        } else {
            DEFAULT_VELOCITY_MAX_SPEED_PX_PER_MS
        };
        fitted.clamp(-max_speed, max_speed)
    }
}

fn least_squares_velocity(times: &[f64], positions: &[f64]) -> f64 {
    let count = times.len();
    if count < 2 {
        return 0.0;
    }
    if count < 4 {
        return linear_slope(times, positions);
    }
    let newest = times[count - 1];
    let mut s0 = 0.0;
    let mut s1 = 0.0;
    let mut s2 = 0.0;
    let mut s3 = 0.0;
    let mut s4 = 0.0;
    let mut x0 = 0.0;
    let mut x1 = 0.0;
    let mut x2 = 0.0;

    for index in 0..count {
        let t = times[index] - newest;
        let x = positions[index];
        let t2 = t * t;
        s0 += 1.0;
        s1 += t;
        s2 += t2;
        s3 += t2 * t;
        s4 += t2 * t2;
        x0 += x;
        x1 += x * t;
        x2 += x * t2;
    }

    let determinant = s0 * (s2 * s4 - s3 * s3)
        - s1 * (s1 * s4 - s3 * s2)
        + s2 * (s1 * s3 - s2 * s2);
    if !determinant.is_finite() || determinant.abs() < 1e-9 {
        return linear_slope(times, positions);
    }
    let numerator = s0 * (x1 * s4 - s3 * x2)
        - x0 * (s1 * s4 - s3 * s2)
        + s2 * (s1 * x2 - x1 * s2);
    let slope = numerator / determinant;
    if slope.is_finite() { slope } else { 0.0 }
}

fn linear_slope(times: &[f64], positions: &[f64]) -> f64 {
    let count = times.len();
    if count < 2 {
        return 0.0;
    }
    let count_f = count as f64;
    let mut mean_time = 0.0;
    let mut mean_pos = 0.0;
    for index in 0..count {
        mean_time += times[index] / count_f;
        mean_pos += positions[index] / count_f;
    }
    let mut covariance = 0.0;
    let mut variance = 0.0;
    for index in 0..count {
        let dt = times[index] - mean_time;
        covariance += dt * (positions[index] - mean_pos);
        variance += dt * dt;
    }
    if variance > 0.0 && covariance.is_finite() && variance.is_finite() {
        let slope = covariance / variance;
        if slope.is_finite() { slope } else { 0.0 }
    } else {
        0.0
    }
}

/// Resolves snap points to ascending pixel extents capped by `ctx.content`.
///
/// Returns an empty `Vec` when `ctx.content <= 0.0` or non-finite.
/// Points resolving within `1.0` px of each other merge into a single entry;
/// the point listed later in `points` supplies the canonical id/value so
/// overlapping entries (e.g. `Content` matching `1.0` on a short viewport)
/// do not produce dead snap stops.
pub fn resolve_snap_points(
    points: &[DrawerSnapPoint],
    ctx: DrawerSnapContext,
) -> Vec<ResolvedSnapPoint> {
    if !ctx.content.is_finite() || ctx.content <= 0.0 {
        return Vec::new();
    }

    let fallback = [DrawerSnapPoint::Content];
    let source = if points.is_empty() { &fallback[..] } else { points };

    let mut measured: Vec<(usize, DrawerSnapPoint, f64)> = Vec::with_capacity(source.len());
    for (index, &value) in source.iter().enumerate() {
        let Some(raw_extent) = value.resolve_extent(ctx) else {
            continue;
        };
        let extent = raw_extent.min(ctx.content);
        if extent.is_finite() && extent > 0.0 {
            let rounded_extent = round_f64(extent * 100.0) / 100.0;
            if rounded_extent > 0.0 {
                measured.push((index, value, rounded_extent));
            }
        }
    }

    measured.sort_by(|a, b| a.2.total_cmp(&b.2).then_with(|| a.0.cmp(&b.0)));

    let mut merged: Vec<(usize, ResolvedSnapPoint)> = Vec::with_capacity(measured.len());
    for (index, value, rounded_extent) in measured {
        let id = value.id();
        if let Some((prev_index, prev)) = merged.last_mut() {
            if rounded_extent - prev.extent < 1.0 {
                if !prev.ids.iter().any(|existing| existing == &id) {
                    prev.ids.push(id.clone());
                }
                if index > *prev_index {
                    prev.id = id;
                    prev.value = value;
                    *prev_index = index;
                }
                if rounded_extent > prev.extent {
                    prev.extent = rounded_extent;
                }
                continue;
            }
        }
        merged.push((
            index,
            ResolvedSnapPoint {
                id: id.clone(),
                value,
                extent: rounded_extent,
                ids: vec![id],
            },
        ));
    }

    merged.into_iter().map(|(_, entry)| entry).collect()
}

/// Returns the index of the resolved snap point that `point` maps to, if any.
pub fn find_snap_index(
    resolved: &[ResolvedSnapPoint],
    point: Option<&DrawerSnapPoint>,
) -> Option<usize> {
    let point = point?;
    resolved.iter().position(|entry| entry.matches(point))
}

/// Returns `true` when `point` is at or below `limit` in the resolved snap-point order.
pub fn is_snap_at_or_below(
    resolved: &[ResolvedSnapPoint],
    point: Option<&DrawerSnapPoint>,
    limit: Option<&DrawerSnapPoint>,
) -> bool {
    let Some(limit_index) = find_snap_index(resolved, limit) else {
        return false;
    };
    let Some(index) = find_snap_index(resolved, point) else {
        return false;
    };
    index <= limit_index
}

/// Computes the next snap-point index for a handle interaction.
///
/// - `Cycle` advances to the next larger snap point and wraps to `0`.
/// - `Expand` and `Collapse` step once without wrapping.
/// - `First` and `Last` jump to `0` and `count - 1`.
pub const fn step_snap_index(
    index: Option<usize>,
    count: usize,
    action: DrawerHandleAction,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match action {
        DrawerHandleAction::First => Some(0),
        DrawerHandleAction::Last => Some(count - 1),
        DrawerHandleAction::Cycle => match index {
            Some(current) => Some((current + 1) % count),
            None => Some(0),
        },
        DrawerHandleAction::Expand => match index {
            Some(current) => {
                let next = current + 1;
                if next >= count {
                    Some(count - 1)
                } else {
                    Some(next)
                }
            }
            None => Some(0),
        },
        DrawerHandleAction::Collapse => match index {
            Some(current) => Some(current.saturating_sub(1)),
            None => Some(0),
        },
    }
}

/// Rubber-band stretch formula: `(1 - 1 / (x * c / d + 1)) * d`, approaching
/// but never exceeding `dimension`.
pub fn rubber_band(overshoot: f64, dimension: f64, coefficient: f64) -> f64 {
    if !overshoot.is_finite()
        || !dimension.is_finite()
        || !coefficient.is_finite()
        || overshoot <= 0.0
        || dimension <= 0.0
        || coefficient <= 0.0
    {
        return 0.0;
    }
    (1.0 - 1.0 / ((overshoot * coefficient) / dimension + 1.0)) * dimension
}

/// Inverse of [`rubber_band`], recovering raw travel from displayed offset.
pub fn rubber_band_inverse(shown: f64, dimension: f64, coefficient: f64) -> f64 {
    if !shown.is_finite()
        || !dimension.is_finite()
        || !coefficient.is_finite()
        || shown <= 0.0
        || dimension <= 0.0
        || coefficient <= 0.0
    {
        return 0.0;
    }
    let ratio = (shown / dimension).min(0.999_999);
    ((1.0 / (1.0 - ratio) - 1.0) * dimension) / coefficient
}

/// Derivative `d(shown)/d(travel)` of [`rubber_band`] at `overshoot`.
pub fn rubber_band_slope(overshoot: f64, dimension: f64, coefficient: f64) -> f64 {
    if !overshoot.is_finite()
        || !dimension.is_finite()
        || !coefficient.is_finite()
        || overshoot <= 0.0
        || dimension <= 0.0
        || coefficient <= 0.0
    {
        return 1.0;
    }
    let base = (overshoot * coefficient) / dimension + 1.0;
    coefficient / (base * base)
}

/// Signed rubber-band dampening using `physics.rubber_band_dimension` and `physics.rubber_band`.
pub fn rubber_band_dampen(overshoot_px: f64, physics: &DrawerDragPhysics) -> f64 {
    if !overshoot_px.is_finite() || overshoot_px == 0.0 {
        return 0.0;
    }
    let damped = rubber_band(
        overshoot_px.abs(),
        physics.rubber_band_dimension,
        physics.rubber_band,
    );
    if overshoot_px.is_sign_negative() {
        -damped
    } else {
        damped
    }
}

/// Projected stopping distance in pixels for a release at `velocity` px/ms
/// decelerating at `rate` per ms: `velocity * rate / (1 - rate)`.
pub fn project_distance(velocity: f64, rate: f64) -> f64 {
    if !velocity.is_finite() || !rate.is_finite() || rate <= 0.0 || rate >= 1.0 {
        return 0.0;
    }
    (velocity * rate) / (1.0 - rate)
}

/// Picks the candidate index in ascending `candidates` that a release at
/// `extent` (px) and `velocity` (px/ms, positive when growing) settles on.
///
/// Returns `None` if `candidates` is empty or `extent` is non-finite.
/// Non-finite `velocity` is treated as `0.0`.
pub fn choose_snap_target(
    extent: f64,
    velocity: f64,
    candidates: &[f64],
    rate: f64,
    min_fling_velocity: f64,
    skip_snap_points: bool,
) -> Option<usize> {
    if candidates.is_empty() || !extent.is_finite() {
        return None;
    }
    let velocity = if velocity.is_finite() { velocity } else { 0.0 };
    let min_fling_velocity = if min_fling_velocity.is_finite() && min_fling_velocity >= 0.0 {
        min_fling_velocity
    } else {
        0.0
    };
    if velocity.abs() < min_fling_velocity {
        return Some(nearest_candidate_index(candidates, extent));
    }
    let projected = extent + project_distance(velocity, rate);
    if !projected.is_finite() {
        return Some(nearest_candidate_index(candidates, extent));
    }
    let next_in_direction = first_candidate_beyond(candidates, extent, velocity > 0.0);
    let mut target = nearest_candidate_index(candidates, projected);

    let is_behind = if velocity > 0.0 {
        candidates[target] <= extent + 0.5
    } else {
        candidates[target] >= extent - 0.5
    };
    if is_behind {
        if let Some(next) = next_in_direction {
            target = next;
        }
    }
    if !skip_snap_points {
        if let Some(next) = next_in_direction {
            target = if velocity > 0.0 {
                target.min(next)
            } else {
                target.max(next)
            };
        }
    }
    Some(target)
}

fn nearest_candidate_index(candidates: &[f64], value: f64) -> usize {
    let mut best = 0;
    let mut best_dist = (candidates[0] - value).abs();
    for (index, &candidate) in candidates.iter().enumerate().skip(1) {
        let dist = (candidate - value).abs();
        if dist < best_dist || (!best_dist.is_finite() && dist.is_finite()) {
            best = index;
            best_dist = dist;
        }
    }
    best
}

fn first_candidate_beyond(candidates: &[f64], extent: f64, growing: bool) -> Option<usize> {
    if growing {
        candidates.iter().position(|&c| c > extent + 0.5)
    } else {
        candidates.iter().rposition(|&c| c < extent - 0.5)
    }
}

/// Input to [`evaluate_drag_release`].
///
/// Sign convention:
/// - `drag_offset_px > 0.0` means dragged toward dismissal (shrinking extent);
///   `drag_offset_px < 0.0` means dragged toward expansion (growing extent).
/// - `velocity_px_per_ms > 0.0` means flinging toward dismissal;
///   `velocity_px_per_ms < 0.0` means flinging toward expansion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerDragReleaseInput<'a> {
    pub active_extent_px: f64,
    pub drag_offset_px: f64,
    pub velocity_px_per_ms: f64,
    pub dismissible: bool,
    pub resolved_snaps: &'a [ResolvedSnapPoint],
    pub physics: DrawerDragPhysics,
}

/// Evaluates whether a drag release should dismiss, report a refused dismiss
/// attempt (`AttemptDismiss`), snap to a target snap point, or spring back.
///
/// Uses a unified `choose_snap_target` model across both single-snap and
/// multi-snap drawers (`candidates = [0.0, ...snap_extents]`), scaling release
/// velocity by `rubber_band_slope` when inside the rubber band.
pub fn evaluate_drag_release(input: DrawerDragReleaseInput<'_>) -> DrawerReleaseDecision {
    if !input.active_extent_px.is_finite() || !input.drag_offset_px.is_finite() {
        return DrawerReleaseDecision::SpringBack;
    }

    let physics = input.physics;
    let raw_velocity = if input.velocity_px_per_ms.is_finite() {
        input.velocity_px_per_ms
    } else {
        0.0
    };

    let mut candidates = Vec::with_capacity(input.resolved_snaps.len().max(1) + 1);
    candidates.push(0.0);
    if input.resolved_snaps.is_empty() {
        if input.active_extent_px <= 0.0 {
            return DrawerReleaseDecision::SpringBack;
        }
        candidates.push(input.active_extent_px);
    } else {
        for snap in input.resolved_snaps {
            if snap.extent.is_finite() && snap.extent > 0.0 {
                candidates.push(snap.extent);
            }
        }
        if candidates.len() < 2 {
            return DrawerReleaseDecision::SpringBack;
        }
    }

    let smallest = candidates[1];
    let largest = candidates[candidates.len() - 1];
    let shown_extent = (input.active_extent_px - input.drag_offset_px).max(0.0);

    let band_overshoot = if shown_extent > largest {
        shown_extent - largest
    } else if !input.dismissible && shown_extent < smallest {
        smallest - shown_extent
    } else {
        0.0
    };

    let slope = if band_overshoot > 0.0 {
        let raw_overshoot = rubber_band_inverse(
            band_overshoot,
            physics.rubber_band_dimension,
            physics.rubber_band,
        );
        rubber_band_slope(
            raw_overshoot,
            physics.rubber_band_dimension,
            physics.rubber_band,
        )
    } else {
        1.0
    };

    let extent_velocity = -raw_velocity * slope;

    let Some(candidate) = choose_snap_target(
        shown_extent,
        extent_velocity,
        &candidates,
        physics.projection_rate,
        physics.velocity_threshold,
        physics.skip_snap_points,
    ) else {
        return DrawerReleaseDecision::SpringBack;
    };

    if input.dismissible {
        if candidate == 0 {
            return DrawerReleaseDecision::Dismiss;
        }
        if input.resolved_snaps.len() <= 1 {
            return DrawerReleaseDecision::SpringBack;
        }
        let snap_index = candidate - 1;
        return DrawerReleaseDecision::SnapTo {
            index: snap_index,
            point: input.resolved_snaps[snap_index].value,
        };
    }

    // Non-dismissible: judge dismiss attempts against unconstrained finger travel.
    let unconstrained_extent = if shown_extent > largest {
        largest
            + rubber_band_inverse(
                shown_extent - largest,
                physics.rubber_band_dimension,
                physics.rubber_band,
            )
    } else if shown_extent < smallest {
        smallest
            - rubber_band_inverse(
                smallest - shown_extent,
                physics.rubber_band_dimension,
                physics.rubber_band,
            )
    } else {
        shown_extent
    };

    let would_dismiss = choose_snap_target(
        unconstrained_extent,
        -raw_velocity,
        &candidates,
        physics.projection_rate,
        physics.velocity_threshold,
        physics.skip_snap_points,
    ) == Some(0);

    if would_dismiss {
        return DrawerReleaseDecision::AttemptDismiss;
    }

    if input.resolved_snaps.len() <= 1 {
        return DrawerReleaseDecision::SpringBack;
    }

    let snap_index = candidate.saturating_sub(1);
    DrawerReleaseDecision::SnapTo {
        index: snap_index,
        point: input.resolved_snaps[snap_index].value,
    }
}

/// Composed overlay lifecycle state for a drawer primitive, aligned with
/// `foundation::overlay` (`Presence`, `FocusScope`, `FocusGuards`,
/// `DismissLayer`, `NestedOverlayState`, and `PortalHost`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerLifecycle {
    portal_host: PortalHost,
    presence: Presence,
    focus_scope: FocusScope<String>,
    focus_guards: FocusGuards<String>,
    dismiss_layer: DismissLayer<String>,
    nested_state: NestedOverlayState,
}

impl DrawerLifecycle {
    pub fn new(
        relationships: &DrawerRelationships,
        open: bool,
        modal: bool,
        dismissible: bool,
        nested: bool,
    ) -> Self {
        let mut focus_scope = FocusScope::new(relationships.content_id().to_owned())
            .with_trap_focus(modal)
            .with_loop_focus(true);
        focus_scope.capture_restore_target(Some(relationships.trigger_id().to_owned()));
        focus_scope.set_autofocus_enabled(true);

        let mut dismiss_layer =
            DismissLayer::new(relationships.content_id().to_owned()).with_modal(modal);
        dismiss_layer.set_escape_dismiss(dismissible);
        dismiss_layer.set_pointer_down_outside_dismiss(modal && dismissible);
        dismiss_layer.set_focus_outside_dismiss(false);

        Self {
            portal_host: PortalHost::default_host(),
            presence: Presence::new(open).with_retained_mount(true),
            focus_scope,
            focus_guards: FocusGuards::new(
                relationships.focus_guard_before_id().to_owned(),
                relationships.focus_guard_after_id().to_owned(),
            ),
            dismiss_layer,
            nested_state: NestedOverlayState::new(nested),
        }
    }

    pub fn with_portal_host(mut self, portal_host: PortalHost) -> Self {
        self.portal_host = portal_host;
        self
    }

    pub fn set_portal_host(&mut self, portal_host: PortalHost) {
        self.portal_host = portal_host;
    }

    pub const fn portal_host(&self) -> &PortalHost {
        &self.portal_host
    }

    pub const fn presence(&self) -> &Presence {
        &self.presence
    }

    pub fn presence_mut(&mut self) -> &mut Presence {
        &mut self.presence
    }

    pub const fn focus_scope(&self) -> &FocusScope<String> {
        &self.focus_scope
    }

    pub fn focus_scope_mut(&mut self) -> &mut FocusScope<String> {
        &mut self.focus_scope
    }

    pub const fn focus_guards(&self) -> &FocusGuards<String> {
        &self.focus_guards
    }

    pub fn focus_guards_mut(&mut self) -> &mut FocusGuards<String> {
        &mut self.focus_guards
    }

    pub fn focus_guard_before_id(&self) -> &str {
        self.focus_guards.before().as_str()
    }

    pub fn focus_guard_after_id(&self) -> &str {
        self.focus_guards.after().as_str()
    }

    pub const fn dismiss_layer(&self) -> &DismissLayer<String> {
        &self.dismiss_layer
    }

    pub fn dismiss_layer_mut(&mut self) -> &mut DismissLayer<String> {
        &mut self.dismiss_layer
    }

    pub const fn nested_state(&self) -> &NestedOverlayState {
        &self.nested_state
    }

    pub fn nested_state_mut(&mut self) -> &mut NestedOverlayState {
        &mut self.nested_state
    }

    pub fn set_nested_state(&mut self, nested_state: NestedOverlayState) {
        self.nested_state = nested_state;
    }

    pub fn set_content_id(&mut self, content_id: impl Into<String>) {
        let id = content_id.into();
        self.focus_scope.set_root(id.clone());
        self.dismiss_layer.set_id(id);
    }

    pub fn set_trigger_id(&mut self, trigger_id: impl Into<String>) {
        self.focus_scope
            .capture_restore_target(Some(trigger_id.into()));
    }

    pub fn register_branch(&mut self, branch: impl Into<String>) -> bool {
        let branch = branch.into();
        let focus_registered = self.focus_scope.register_branch(branch.clone());
        let dismiss_registered = self.dismiss_layer.register_branch(branch);
        focus_registered && dismiss_registered
    }

    pub fn unregister_branch(&mut self, branch: &str) -> bool {
        let branch_str = branch.to_string();
        let focus_unregistered = self.focus_scope.unregister_branch(&branch_str);
        let dismiss_unregistered = self.dismiss_layer.unregister_branch(&branch_str);
        focus_unregistered || dismiss_unregistered
    }

    pub(crate) fn sync_policies(&mut self, modal: bool, dismissible: bool) {
        self.focus_scope.set_trap_focus(modal);
        self.focus_scope.set_loop_focus(true);
        self.dismiss_layer.set_modal(modal);
        self.dismiss_layer.set_escape_dismiss(dismissible);
        self.dismiss_layer
            .set_pointer_down_outside_dismiss(modal && dismissible);
    }
}

/// Immutable configuration definition for a drawer primitive.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawerDef {
    pub direction: DrawerDirection,
    pub mode: DrawerMode,
    pub dismissible: bool,
    pub nested: bool,
    pub should_scale_background: bool,
    pub snap_points: Vec<DrawerSnapPoint>,
    pub default_snap_point: Option<DrawerSnapPoint>,
    pub modal_above: Option<DrawerSnapPoint>,
    pub physics: DrawerDragPhysics,
}

impl Default for DrawerDef {
    fn default() -> Self {
        Self::new()
    }
}

impl DrawerDef {
    pub fn new() -> Self {
        Self {
            direction: DrawerDirection::Bottom,
            mode: DrawerMode::Modal,
            dismissible: true,
            nested: false,
            should_scale_background: false,
            snap_points: Vec::new(),
            default_snap_point: None,
            modal_above: None,
            physics: DrawerDragPhysics::ios_default(),
        }
    }

    pub const fn with_direction(mut self, direction: DrawerDirection) -> Self {
        self.direction = direction;
        self
    }

    pub const fn with_mode(mut self, mode: DrawerMode) -> Self {
        self.mode = mode;
        self
    }

    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.nested = nested;
        self
    }

    pub const fn with_should_scale_background(mut self, should_scale_background: bool) -> Self {
        self.should_scale_background = should_scale_background;
        self
    }

    pub fn with_snap_points(mut self, snap_points: Vec<DrawerSnapPoint>) -> Self {
        self.snap_points = snap_points;
        self
    }

    pub const fn with_default_snap_point(mut self, point: Option<DrawerSnapPoint>) -> Self {
        self.default_snap_point = point;
        self
    }

    pub const fn with_modal_above(mut self, modal_above: Option<DrawerSnapPoint>) -> Self {
        self.modal_above = modal_above;
        self
    }

    pub const fn with_physics(mut self, physics: DrawerDragPhysics) -> Self {
        self.physics = physics;
        self
    }

    pub fn effective_default_snap(&self) -> DrawerSnapPoint {
        self.default_snap_point
            .or_else(|| self.snap_points.first().copied())
            .unwrap_or(DrawerSnapPoint::Content)
    }
}

/// Pure headless state machine for a drawer primitive.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawerState {
    relationships: DrawerRelationships,
    lifecycle: DrawerLifecycle,
    open: bool,
    direction: DrawerDirection,
    mode: DrawerMode,
    dismissible: bool,
    should_scale_background: bool,
    dragging: bool,
    drag_offset_px: f64,
    snap_points: Vec<DrawerSnapPoint>,
    default_snap_point: Option<DrawerSnapPoint>,
    active_snap_point: Option<DrawerSnapPoint>,
    modal_above: Option<DrawerSnapPoint>,
    resolved_snap_points: Vec<ResolvedSnapPoint>,
    physics: DrawerDragPhysics,
    last_open_reason: Option<DrawerOpenChangeReason>,
    last_snap_reason: Option<DrawerSnapPointChangeReason>,
}

impl DrawerState {
    pub fn new(scope: ScopeHandle, def: DrawerDef, open: bool) -> Self {
        let relationships = DrawerRelationships::new(scope);
        let active_snap_point = if open {
            Some(def.effective_default_snap())
        } else {
            None
        };
        let lifecycle = DrawerLifecycle::new(
            &relationships,
            open,
            def.mode.is_modal(),
            def.dismissible,
            def.nested,
        );
        let mut state = Self {
            relationships,
            lifecycle,
            open,
            direction: def.direction,
            mode: def.mode,
            dismissible: def.dismissible,
            should_scale_background: def.should_scale_background,
            dragging: false,
            drag_offset_px: 0.0,
            snap_points: def.snap_points,
            default_snap_point: def.default_snap_point,
            active_snap_point,
            modal_above: def.modal_above,
            resolved_snap_points: Vec::new(),
            physics: def.physics,
            last_open_reason: None,
            last_snap_reason: None,
        };
        state.sync_lifecycle_policies();
        state
    }

    pub const fn parts() -> &'static [DrawerPart] {
        &DRAWER_PARTS
    }

    pub const fn lifecycle(&self) -> &DrawerLifecycle {
        &self.lifecycle
    }

    pub fn lifecycle_mut(&mut self) -> &mut DrawerLifecycle {
        &mut self.lifecycle
    }

    pub const fn presence(&self) -> &Presence {
        self.lifecycle.presence()
    }

    pub fn presence_mut(&mut self) -> &mut Presence {
        self.lifecycle.presence_mut()
    }

    pub const fn focus_scope(&self) -> &FocusScope<String> {
        self.lifecycle.focus_scope()
    }

    pub fn focus_scope_mut(&mut self) -> &mut FocusScope<String> {
        self.lifecycle.focus_scope_mut()
    }

    pub const fn focus_guards(&self) -> &FocusGuards<String> {
        self.lifecycle.focus_guards()
    }

    pub fn focus_guards_mut(&mut self) -> &mut FocusGuards<String> {
        self.lifecycle.focus_guards_mut()
    }

    pub fn focus_guard_before_id(&self) -> &str {
        self.lifecycle.focus_guard_before_id()
    }

    pub fn focus_guard_after_id(&self) -> &str {
        self.lifecycle.focus_guard_after_id()
    }

    pub const fn dismiss_layer(&self) -> &DismissLayer<String> {
        self.lifecycle.dismiss_layer()
    }

    pub fn dismiss_layer_mut(&mut self) -> &mut DismissLayer<String> {
        self.lifecycle.dismiss_layer_mut()
    }

    pub const fn nested_state(&self) -> &NestedOverlayState {
        self.lifecycle.nested_state()
    }

    pub fn nested_state_mut(&mut self) -> &mut NestedOverlayState {
        self.lifecycle.nested_state_mut()
    }

    pub fn with_nested_state(mut self, nested_state: NestedOverlayState) -> Self {
        self.lifecycle.set_nested_state(nested_state);
        self
    }

    pub fn set_nested_state(&mut self, nested_state: NestedOverlayState) {
        self.lifecycle.set_nested_state(nested_state);
    }

    pub fn with_portal_host(mut self, portal_host: PortalHost) -> Self {
        self.lifecycle = self.lifecycle.with_portal_host(portal_host);
        self
    }

    pub fn set_portal_host(&mut self, portal_host: PortalHost) {
        self.lifecycle.set_portal_host(portal_host);
    }

    pub const fn portal_host(&self) -> &PortalHost {
        self.lifecycle.portal_host()
    }

    pub fn with_content_id(mut self, content_id: impl Into<String>) -> Self {
        let content_id = content_id.into();
        self.lifecycle.set_content_id(content_id.clone());
        self.relationships = self.relationships.with_content_id(content_id);
        self
    }

    pub fn set_content_id(&mut self, content_id: impl Into<String>) {
        let content_id = content_id.into();
        self.lifecycle.set_content_id(content_id.clone());
        self.relationships.set_content_id(content_id);
    }

    pub fn with_trigger_id(mut self, trigger_id: impl Into<String>) -> Self {
        let trigger_id = trigger_id.into();
        self.lifecycle.set_trigger_id(trigger_id.clone());
        self.relationships = self.relationships.with_trigger_id(trigger_id);
        self
    }

    pub fn set_trigger_id(&mut self, trigger_id: impl Into<String>) {
        let trigger_id = trigger_id.into();
        self.lifecycle.set_trigger_id(trigger_id.clone());
        self.relationships.set_trigger_id(trigger_id);
    }

    pub const fn relationships(&self) -> &DrawerRelationships {
        &self.relationships
    }

    pub fn relationships_mut(&mut self) -> &mut DrawerRelationships {
        &mut self.relationships
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn data_state(&self) -> DataState {
        if self.open {
            DataState::Open
        } else {
            DataState::Closed
        }
    }

    pub const fn direction(&self) -> DrawerDirection {
        self.direction
    }

    pub fn set_direction(&mut self, direction: DrawerDirection) {
        self.direction = direction;
    }

    pub const fn mode(&self) -> DrawerMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: DrawerMode) {
        self.mode = mode;
        self.sync_lifecycle_policies();
    }

    pub const fn is_dismissible(&self) -> bool {
        self.dismissible
    }

    pub fn set_dismissible(&mut self, dismissible: bool) {
        self.dismissible = dismissible;
        self.sync_lifecycle_policies();
    }

    pub const fn is_nested(&self) -> bool {
        self.lifecycle.nested_state().is_nested()
    }

    pub fn set_nested(&mut self, nested: bool) {
        self.lifecycle.nested_state_mut().set_nested(nested);
    }

    pub const fn nested_open_count(&self) -> usize {
        self.lifecycle.nested_state().nested_open_drawer_count()
    }

    /// Updates the descendant open-drawer count. Ignored while the drawer is closed.
    pub fn set_nested_open_count(&mut self, count: usize) {
        self.lifecycle
            .nested_state_mut()
            .on_nested_drawer_open(count, self.open);
    }

    pub const fn has_nested_open(&self) -> bool {
        self.lifecycle.nested_state().has_nested_open()
    }

    pub const fn should_scale_background(&self) -> bool {
        self.should_scale_background
    }

    pub fn set_should_scale_background(&mut self, should_scale_background: bool) {
        self.should_scale_background = should_scale_background;
    }

    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub const fn drag_offset_px(&self) -> f64 {
        self.drag_offset_px
    }

    pub fn snap_points(&self) -> &[DrawerSnapPoint] {
        &self.snap_points
    }

    pub fn resolved_snap_points(&self) -> &[ResolvedSnapPoint] {
        &self.resolved_snap_points
    }

    pub const fn active_snap_point(&self) -> Option<DrawerSnapPoint> {
        self.active_snap_point
    }

    pub const fn modal_above(&self) -> Option<DrawerSnapPoint> {
        self.modal_above
    }

    pub fn set_modal_above(&mut self, modal_above: Option<DrawerSnapPoint>) {
        self.modal_above = modal_above;
        self.sync_lifecycle_policies();
    }

    pub const fn physics(&self) -> &DrawerDragPhysics {
        &self.physics
    }

    pub fn set_physics(&mut self, physics: DrawerDragPhysics) {
        self.physics = physics;
    }

    pub const fn last_open_reason(&self) -> Option<DrawerOpenChangeReason> {
        self.last_open_reason
    }

    pub const fn last_snap_reason(&self) -> Option<DrawerSnapPointChangeReason> {
        self.last_snap_reason
    }

    /// Returns `true` when the page behind the drawer stays interactive because
    /// the active snap point is at or below `modal_above`.
    pub fn is_interactive(&self) -> bool {
        if !self.open {
            return false;
        }
        let Some(limit) = self.modal_above else {
            return false;
        };
        let Some(active) = self.active_snap_point else {
            return false;
        };
        if !self.resolved_snap_points.is_empty() {
            return is_snap_at_or_below(
                &self.resolved_snap_points,
                Some(&active),
                Some(&limit),
            );
        }
        let fallback = [DrawerSnapPoint::Content];
        let points = if self.snap_points.is_empty() {
            &fallback[..]
        } else {
            &self.snap_points[..]
        };
        let limit_idx = points.iter().position(|entry| entry.same_value(&limit));
        let active_idx = points.iter().position(|entry| entry.same_value(&active));
        match (active_idx, limit_idx) {
            (Some(a), Some(l)) => a <= l,
            _ => false,
        }
    }

    /// Effective modality, accounting for `modal_above` interactive snap points.
    pub fn is_modal(&self) -> bool {
        self.mode.is_modal() && !self.is_interactive()
    }

    pub fn active_snap_index(&self) -> Option<usize> {
        if !self.resolved_snap_points.is_empty() {
            return find_snap_index(
                &self.resolved_snap_points,
                self.active_snap_point.as_ref(),
            );
        }
        let active = self.active_snap_point?;
        let points = if self.snap_points.is_empty() {
            return Some(0);
        } else {
            &self.snap_points
        };
        points.iter().position(|entry| entry.same_value(&active))
    }

    pub fn snap_count(&self) -> usize {
        if !self.resolved_snap_points.is_empty() {
            self.resolved_snap_points.len()
        } else if !self.snap_points.is_empty() {
            self.snap_points.len()
        } else {
            1
        }
    }

    pub fn is_expanded(&self) -> bool {
        let count = self.snap_count();
        count > 0 && self.active_snap_index() == Some(count - 1)
    }

    pub fn can_expand(&self) -> bool {
        let count = self.snap_count();
        match self.active_snap_index() {
            Some(index) => index + 1 < count,
            None => false,
        }
    }

    pub fn can_collapse(&self) -> bool {
        matches!(self.active_snap_index(), Some(index) if index > 0)
    }

    pub fn default_snap(&self) -> DrawerSnapPoint {
        self.default_snap_point
            .or_else(|| self.snap_points.first().copied())
            .unwrap_or(DrawerSnapPoint::Content)
    }

    /// Resolves configured snap points against measured viewport/content geometry.
    pub fn resolve_snaps(&mut self, ctx: DrawerSnapContext) -> &[ResolvedSnapPoint] {
        self.resolved_snap_points = resolve_snap_points(&self.snap_points, ctx);
        self.sync_lifecycle_policies();
        &self.resolved_snap_points
    }

    /// Dynamically updates configured snap points, re-resolves them against `ctx`,
    /// and reconciles `active_snap_point` when the previously active point is no
    /// longer present (falling back to `default_snap_point` if retained, else the
    /// first available snap point). Returns `true` if `active_snap_point` changed.
    pub fn set_snap_points(
        &mut self,
        snaps: Vec<DrawerSnapPoint>,
        ctx: DrawerSnapContext,
    ) -> bool {
        self.snap_points = snaps;
        self.resolved_snap_points = resolve_snap_points(&self.snap_points, ctx);

        let mut changed = false;
        if let Some(current) = self.active_snap_point {
            if !self.is_snap_retained(&current) {
                let fallback = match self.default_snap_point {
                    Some(default_pt) if self.is_snap_retained(&default_pt) => default_pt,
                    _ => self
                        .resolved_snap_points
                        .first()
                        .map(|entry| entry.value)
                        .or_else(|| self.snap_points.first().copied())
                        .unwrap_or(DrawerSnapPoint::Content),
                };
                if !current.same_value(&fallback) {
                    self.active_snap_point = Some(fallback);
                    self.last_snap_reason = Some(DrawerSnapPointChangeReason::ContentResize);
                    changed = true;
                }
            }
        }

        self.sync_lifecycle_policies();
        changed
    }

    fn is_snap_retained(&self, point: &DrawerSnapPoint) -> bool {
        if !self.resolved_snap_points.is_empty() {
            return find_snap_index(&self.resolved_snap_points, Some(point)).is_some();
        }
        let fallback = [DrawerSnapPoint::Content];
        let points = if self.snap_points.is_empty() {
            &fallback[..]
        } else {
            &self.snap_points[..]
        };
        points.iter().any(|entry| entry.same_value(point))
    }

    /// Opens or closes the drawer. Respects `dismissible` for user-initiated
    /// dismissal reasons (`EscapeKey`, `OutsidePress`, `Swipe`).
    ///
    /// Closing resets descendant nested counts via `NestedOverlayState::reset_nested_counts`
    /// and restores `active_snap_point` to `default_snap_point` (or first snap point) on reopen.
    pub fn set_open(&mut self, open: bool, reason: DrawerOpenChangeReason) -> bool {
        if self.open == open {
            return false;
        }
        if !open
            && !self.dismissible
            && matches!(
                reason,
                DrawerOpenChangeReason::EscapeKey
                    | DrawerOpenChangeReason::OutsidePress
                    | DrawerOpenChangeReason::Swipe
            )
        {
            return false;
        }
        self.open = open;
        self.last_open_reason = Some(reason);
        self.dragging = false;
        self.drag_offset_px = 0.0;
        self.lifecycle.presence_mut().sync(open);
        if open && self.active_snap_point.is_none() {
            self.active_snap_point = Some(self.default_snap());
        } else if !open {
            self.lifecycle.nested_state_mut().reset_nested_counts();
            self.active_snap_point = None;
        }
        self.sync_lifecycle_policies();
        true
    }

    /// Sets the active snap point.
    pub fn set_snap_point(
        &mut self,
        point: DrawerSnapPoint,
        reason: DrawerSnapPointChangeReason,
    ) -> bool {
        if self
            .active_snap_point
            .as_ref()
            .is_some_and(|current| current.same_value(&point))
        {
            return false;
        }
        self.active_snap_point = Some(point);
        self.last_snap_reason = Some(reason);
        self.sync_lifecycle_policies();
        true
    }

    /// Steps the active snap point down by one level for back navigation
    /// (emitting [`DrawerSnapPointChangeReason::Back`]).
    ///
    /// Returns `None` when closed or already at the smallest snap point
    /// (indicating the back action should dismiss the drawer instead).
    pub fn step_down_for_back(&mut self) -> Option<DrawerSnapPoint> {
        if !self.open {
            return None;
        }
        let index = self.active_snap_index()?;
        if index == 0 {
            return None;
        }
        let target_index = index - 1;
        let next_point = if !self.resolved_snap_points.is_empty() {
            self.resolved_snap_points
                .get(target_index)
                .map(|entry| entry.value)
        } else if !self.snap_points.is_empty() {
            self.snap_points.get(target_index).copied()
        } else {
            None
        }?;
        self.set_snap_point(next_point, DrawerSnapPointChangeReason::Back);
        Some(next_point)
    }

    /// Steps the active snap point using a handle action.
    pub fn step_handle(
        &mut self,
        action: DrawerHandleAction,
        reason: DrawerSnapPointChangeReason,
    ) -> Option<DrawerSnapPoint> {
        let count = self.snap_count();
        let next_index = step_snap_index(self.active_snap_index(), count, action)?;
        let next_point = if !self.resolved_snap_points.is_empty() {
            self.resolved_snap_points.get(next_index).map(|entry| entry.value)
        } else if !self.snap_points.is_empty() {
            self.snap_points.get(next_index).copied()
        } else {
            Some(DrawerSnapPoint::Content)
        }?;
        self.set_snap_point(next_point, reason);
        Some(next_point)
    }

    /// Handles a keyboard intent on the drawer handle, mapping direction-aware arrows
    /// plus `Home`/`End` to snap-point steps.
    pub fn handle_key(&mut self, intent: DrawerHandleKeyIntent) -> Option<DrawerSnapPoint> {
        let action = intent.to_action(self.direction)?;
        self.step_handle(action, DrawerSnapPointChangeReason::HandleKey)
    }

    /// Begins a pointer drag session.
    pub fn start_drag(&mut self) -> bool {
        if !self.open || self.dragging {
            return false;
        }
        self.dragging = true;
        self.drag_offset_px = 0.0;
        true
    }

    /// Updates drag offset from raw pointer travel along the dismiss axis
    /// (`> 0` toward dismissal, `< 0` toward expansion), applying rubber-band
    /// dampening when dragging past the maximum extent or when dismissal is refused.
    pub fn update_drag(&mut self, raw_dismiss_offset_px: f64) -> f64 {
        if !self.dragging || !raw_dismiss_offset_px.is_finite() {
            return self.drag_offset_px;
        }

        let active_extent = self.active_extent_px();
        let max_extent = self
            .resolved_snap_points
            .last()
            .map(|entry| entry.extent)
            .unwrap_or(active_extent);

        let effective = if raw_dismiss_offset_px < 0.0 {
            let expand_distance = -raw_dismiss_offset_px;
            let room_to_expand = (max_extent - active_extent).max(0.0);
            if expand_distance <= room_to_expand {
                raw_dismiss_offset_px
            } else {
                let overshoot = expand_distance - room_to_expand;
                -(room_to_expand
                    + rubber_band(
                        overshoot,
                        self.physics.rubber_band_dimension,
                        self.physics.rubber_band,
                    ))
            }
        } else if !self.dismissible {
            let min_extent = self
                .resolved_snap_points
                .first()
                .map(|entry| entry.extent)
                .unwrap_or(active_extent);
            let room_to_shrink = (active_extent - min_extent).max(0.0);
            if raw_dismiss_offset_px <= room_to_shrink {
                raw_dismiss_offset_px
            } else {
                let overshoot = raw_dismiss_offset_px - room_to_shrink;
                room_to_shrink
                    + rubber_band(
                        overshoot,
                        self.physics.rubber_band_dimension,
                        self.physics.rubber_band,
                    )
            }
        } else {
            raw_dismiss_offset_px
        };

        self.drag_offset_px = effective;
        effective
    }

    /// Finishes the active drag session, evaluating release velocity and thresholds
    /// and applying the resulting state transition.
    pub fn end_drag(&mut self, velocity_px_per_ms: f64) -> DrawerReleaseDecision {
        if !self.dragging {
            return DrawerReleaseDecision::SpringBack;
        }
        let active_extent_px = self.active_extent_px();
        let decision = evaluate_drag_release(DrawerDragReleaseInput {
            active_extent_px,
            drag_offset_px: self.drag_offset_px,
            velocity_px_per_ms,
            dismissible: self.dismissible,
            resolved_snaps: &self.resolved_snap_points,
            physics: self.physics,
        });

        self.dragging = false;
        self.drag_offset_px = 0.0;

        match decision {
            DrawerReleaseDecision::Dismiss => {
                self.set_open(false, DrawerOpenChangeReason::Swipe);
            }
            DrawerReleaseDecision::AttemptDismiss => {
                if let Some(first) = self.resolved_snap_points.first() {
                    let first_point = first.value;
                    self.set_snap_point(first_point, DrawerSnapPointChangeReason::Swipe);
                }
            }
            DrawerReleaseDecision::SnapTo { point, .. } => {
                self.set_snap_point(point, DrawerSnapPointChangeReason::Swipe);
            }
            DrawerReleaseDecision::SpringBack => {}
        }
        decision
    }

    /// Cancels an active drag without changing open state or snap point.
    pub fn cancel_drag(&mut self) {
        self.dragging = false;
        self.drag_offset_px = 0.0;
    }

    fn sync_lifecycle_policies(&mut self) {
        let modal = self.is_modal();
        self.lifecycle.sync_policies(modal, self.dismissible);
    }

    fn active_extent_px(&self) -> f64 {
        if let Some(index) = self.active_snap_index() {
            if let Some(entry) = self.resolved_snap_points.get(index) {
                return entry.extent;
            }
        }
        self.resolved_snap_points
            .last()
            .map(|entry| entry.extent)
            .unwrap_or(0.0)
    }

    fn outlet_progress_and_expand(&self) -> (f64, f64) {
        if !self.open {
            return (0.0, 0.0);
        }
        let active_extent = self.active_extent_px();
        let max_extent = self
            .resolved_snap_points
            .last()
            .map(|entry| entry.extent)
            .unwrap_or(active_extent);
        let min_extent = self
            .resolved_snap_points
            .first()
            .map(|entry| entry.extent)
            .unwrap_or(active_extent);

        if !max_extent.is_finite() || max_extent <= 0.0 {
            return (1.0, 1.0);
        }

        let current_extent = (active_extent - self.drag_offset_px).max(0.0);
        let progress = (current_extent / max_extent).clamp(0.0, 1.0);
        let expand = if max_extent > min_extent {
            ((current_extent - min_extent) / (max_extent - min_extent)).clamp(0.0, 1.0)
        } else {
            progress
        };
        (progress, expand)
    }

    pub fn root(&self) -> DrawerRootAttributes {
        DrawerRootAttributes::new(
            self.relationships.root_id().to_owned(),
            self.data_state(),
            self.direction.as_str(),
        )
    }

    pub fn trigger(&self) -> DrawerTriggerAttributes {
        DrawerTriggerAttributes::new(
            self.relationships.trigger_id().to_owned(),
            self.relationships.content_id().to_owned(),
            if self.open {
                Some(self.relationships.content_id().to_owned())
            } else {
                None
            },
            self.open,
            false,
            self.data_state(),
            DrawerStateRequest::Open,
        )
    }

    pub fn portal(&self) -> DrawerPortalAttributes {
        DrawerPortalAttributes::new(self.lifecycle.portal_host().clone())
    }

    pub fn overlay(&self) -> DrawerOverlayAttributes {
        DrawerOverlayAttributes::new(
            self.relationships.overlay_id().to_owned(),
            "presentation",
            self.data_state(),
            self.direction.as_str(),
            self.direction.as_str(),
        )
        .with_dragging(self.dragging)
        .with_nested(self.is_nested())
        .with_nested_open(self.has_nested_open())
        .with_interactive(self.is_interactive())
    }

    pub fn content(&self) -> DrawerContentAttributes {
        DrawerContentAttributes::new(
            self.relationships.content_id().to_owned(),
            "dialog",
            self.is_modal(),
            self.relationships.title_id().to_owned(),
            self.relationships.description_id().to_owned(),
            self.data_state(),
            self.direction.as_str(),
            self.direction.as_str(),
        )
        .with_dragging(self.dragging)
        .with_snap_point(self.active_snap_point.map(|point| point.id()))
        .with_expanded(self.is_expanded())
        .with_interactive(self.is_interactive())
        .with_nested(self.is_nested())
        .with_nested_open(self.has_nested_open())
    }

    pub fn handle(&self) -> DrawerHandleAttributes {
        DrawerHandleAttributes::new(
            self.relationships.handle_id().to_owned(),
            "button",
            if self.open {
                Some(self.relationships.content_id().to_owned())
            } else {
                None
            },
            self.can_expand(),
            self.can_collapse(),
        )
        .with_snap_point(self.active_snap_point.map(|point| point.id()))
        .with_expanded(self.is_expanded())
        .with_dragging(self.dragging)
    }

    pub fn title(&self) -> DrawerTitleAttributes {
        DrawerTitleAttributes::new(self.relationships.title_id().to_owned())
    }

    pub fn description(&self) -> DrawerDescriptionAttributes {
        DrawerDescriptionAttributes::new(self.relationships.description_id().to_owned())
    }

    pub fn close(&self) -> DrawerCloseAttributes {
        DrawerCloseAttributes::new(
            self.relationships.close_id().to_owned(),
            false,
            self.data_state(),
            DrawerStateRequest::Close,
        )
    }

    pub fn outlet(&self, rel: &DrawerRelationships) -> DrawerOutletAttributes {
        let (progress, expand) = self.outlet_progress_and_expand();
        DrawerOutletAttributes::new(
            rel.outlet_id().to_owned(),
            self.data_state(),
            data_presence_attr(self.open),
            data_presence_attr(self.has_nested_open()),
            self.should_scale_background,
            progress,
            expand,
        )
    }
}
