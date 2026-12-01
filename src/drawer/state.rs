use alloc::{
    borrow::ToOwned,
    vec,
    vec::Vec,
};

use crate::{
    foundation::{
        overlay::PortalHost,
        shared::{ScopeHandle, data_presence_attr},
        state::DataState,
    },
    math::round_f64,
};

use super::{
    attrs::{
        DrawerCloseAttributes, DrawerContentAttributes, DrawerDescriptionAttributes,
        DrawerHandleAttributes, DrawerOverlayAttributes, DrawerPortalAttributes,
        DrawerRootAttributes, DrawerTitleAttributes, DrawerTriggerAttributes,
    },
    relationships::DrawerRelationships,
    types::{
        DRAWER_PARTS, DrawerDirection, DrawerDragPhysics, DrawerHandleAction,
        DrawerHandleKeyIntent, DrawerMode, DrawerOpenChangeReason, DrawerPart,
        DrawerReleaseDecision, DrawerSnapContext, DrawerSnapPoint, DrawerSnapPointChangeReason,
        DrawerStateRequest, ResolvedSnapPoint,
    },
};

/// Resolves snap points to ascending pixel extents capped by `ctx.content`.
///
/// Points resolving within `1.0` px of each other merge into a single entry;
/// the point listed later in `points` supplies the canonical id/value so
/// overlapping entries (e.g. `Content` matching `1.0` on a short viewport)
/// do not produce dead snap stops.
pub fn resolve_snap_points(
    points: &[DrawerSnapPoint],
    ctx: DrawerSnapContext,
) -> Vec<ResolvedSnapPoint> {
    let fallback = [DrawerSnapPoint::Content];
    let source = if points.is_empty() { &fallback[..] } else { points };

    let mut measured: Vec<(usize, DrawerSnapPoint, f64)> = Vec::with_capacity(source.len());
    for (index, &value) in source.iter().enumerate() {
        let Some(raw_extent) = value.resolve_extent(ctx) else {
            continue;
        };
        let extent = if ctx.content > 0.0 && ctx.content.is_finite() {
            raw_extent.min(ctx.content)
        } else {
            raw_extent
        };
        if extent.is_finite() && extent > 0.0 {
            measured.push((index, value, extent));
        }
    }

    measured.sort_by(|a, b| {
        a.2.total_cmp(&b.2).then_with(|| a.0.cmp(&b.0))
    });

    let mut merged: Vec<(usize, ResolvedSnapPoint)> = Vec::with_capacity(measured.len());
    for (index, value, extent) in measured {
        let id = value.id();
        if let Some((prev_index, prev)) = merged.last_mut() {
            if extent - prev.extent < 1.0 {
                prev.ids.push(id.clone());
                if index > *prev_index {
                    prev.id = id;
                    prev.value = value;
                    *prev_index = index;
                }
                if extent > prev.extent {
                    prev.extent = round_f64(extent * 100.0) / 100.0;
                }
                continue;
            }
        }
        merged.push((
            index,
            ResolvedSnapPoint {
                id: id.clone(),
                value,
                extent: round_f64(extent * 100.0) / 100.0,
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
pub fn choose_snap_target(
    extent: f64,
    velocity: f64,
    candidates: &[f64],
    rate: f64,
    min_fling_velocity: f64,
    skip_snap_points: bool,
) -> Option<usize> {
    if candidates.is_empty() {
        return None;
    }
    if velocity.abs() < min_fling_velocity {
        return Some(nearest_candidate_index(candidates, extent));
    }
    let projected = extent + project_distance(velocity, rate);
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
        if dist < best_dist {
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

/// Evaluates whether a drag release should dismiss, snap to a target snap point,
/// or spring back to the active snap point.
pub fn evaluate_drag_release(input: DrawerDragReleaseInput<'_>) -> DrawerReleaseDecision {
    let physics = input.physics;

    if input.resolved_snaps.len() <= 1 {
        if !input.dismissible {
            return DrawerReleaseDecision::SpringBack;
        }
        // Fast fling toward dismiss.
        if input.velocity_px_per_ms >= physics.velocity_threshold && input.drag_offset_px > 0.0 {
            return DrawerReleaseDecision::Dismiss;
        }
        // Threshold-based dismissal when not flinging back open.
        if input.active_extent_px > 0.0
            && input.drag_offset_px >= input.active_extent_px * physics.close_threshold
            && input.velocity_px_per_ms > -physics.velocity_threshold
        {
            return DrawerReleaseDecision::Dismiss;
        }
        return DrawerReleaseDecision::SpringBack;
    }

    let mut candidates = Vec::with_capacity(input.resolved_snaps.len() + usize::from(input.dismissible));
    if input.dismissible {
        candidates.push(0.0);
    }
    for snap in input.resolved_snaps {
        candidates.push(snap.extent);
    }

    let current_extent = (input.active_extent_px - input.drag_offset_px).max(0.0);
    let extent_velocity = -input.velocity_px_per_ms;

    let Some(target_idx) = choose_snap_target(
        current_extent,
        extent_velocity,
        &candidates,
        physics.projection_rate,
        physics.velocity_threshold,
        physics.skip_snap_points,
    ) else {
        return DrawerReleaseDecision::SpringBack;
    };

    if input.dismissible && target_idx == 0 {
        return DrawerReleaseDecision::Dismiss;
    }

    let snap_index = if input.dismissible {
        target_idx - 1
    } else {
        target_idx
    };

    DrawerReleaseDecision::SnapTo {
        index: snap_index,
        point: input.resolved_snaps[snap_index].value,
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
    portal_host: PortalHost,
    open: bool,
    direction: DrawerDirection,
    mode: DrawerMode,
    dismissible: bool,
    nested: bool,
    nested_open_count: usize,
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
        let active_snap_point = if open {
            Some(def.effective_default_snap())
        } else {
            None
        };
        Self {
            relationships: DrawerRelationships::new(scope),
            portal_host: PortalHost::default_host(),
            open,
            direction: def.direction,
            mode: def.mode,
            dismissible: def.dismissible,
            nested: def.nested,
            nested_open_count: 0,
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
        }
    }

    pub const fn parts() -> &'static [DrawerPart] {
        &DRAWER_PARTS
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
    }

    pub const fn is_dismissible(&self) -> bool {
        self.dismissible
    }

    pub fn set_dismissible(&mut self, dismissible: bool) {
        self.dismissible = dismissible;
    }

    pub const fn is_nested(&self) -> bool {
        self.nested
    }

    pub fn set_nested(&mut self, nested: bool) {
        self.nested = nested;
    }

    pub const fn nested_open_count(&self) -> usize {
        self.nested_open_count
    }

    pub fn set_nested_open_count(&mut self, count: usize) {
        self.nested_open_count = count;
    }

    pub const fn has_nested_open(&self) -> bool {
        self.nested_open_count > 0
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
        &self.resolved_snap_points
    }

    /// Opens or closes the drawer. Respects `dismissible` for user-initiated
    /// dismissal reasons (`EscapeKey`, `OutsidePress`, `Swipe`).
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
        if open && self.active_snap_point.is_none() {
            self.active_snap_point = Some(self.default_snap());
        } else if !open {
            self.active_snap_point = None;
        }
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
        true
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
                -(room_to_expand + rubber_band(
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

    pub fn root(&self) -> DrawerRootAttributes {
        DrawerRootAttributes {
            id: self.relationships.root_id().to_owned(),
            data_state: self.data_state(),
            data_drawer_direction: self.direction.as_str(),
        }
    }

    pub fn trigger(&self) -> DrawerTriggerAttributes {
        DrawerTriggerAttributes {
            id: self.relationships.trigger_id().to_owned(),
            target_content_id: self.relationships.content_id().to_owned(),
            aria_controls: if self.open {
                Some(self.relationships.content_id().to_owned())
            } else {
                None
            },
            aria_expanded: self.open,
            disabled: false,
            data_state: self.data_state(),
            open_request: DrawerStateRequest::Open,
        }
    }

    pub fn portal(&self) -> DrawerPortalAttributes {
        DrawerPortalAttributes {
            host: self.portal_host.clone(),
        }
    }

    pub fn overlay(&self) -> DrawerOverlayAttributes {
        DrawerOverlayAttributes {
            id: self.relationships.overlay_id().to_owned(),
            role: "presentation",
            data_state: self.data_state(),
            data_drawer_direction: self.direction.as_str(),
            data_side: self.direction.as_str(),
            data_dragging: data_presence_attr(self.dragging),
            data_nested: data_presence_attr(self.nested),
            data_nested_open: data_presence_attr(self.has_nested_open()),
            data_interactive: data_presence_attr(self.is_interactive()),
        }
    }

    pub fn content(&self) -> DrawerContentAttributes {
        DrawerContentAttributes {
            id: self.relationships.content_id().to_owned(),
            role: "dialog",
            aria_modal: self.is_modal(),
            aria_labelledby: self.relationships.title_id().to_owned(),
            aria_describedby: self.relationships.description_id().to_owned(),
            data_state: self.data_state(),
            data_drawer_direction: self.direction.as_str(),
            data_side: self.direction.as_str(),
            data_dragging: data_presence_attr(self.dragging),
            data_snap_point: self.active_snap_point.map(|point| point.id()),
            data_expanded: data_presence_attr(self.is_expanded()),
            data_interactive: data_presence_attr(self.is_interactive()),
            data_nested: data_presence_attr(self.nested),
            data_nested_open: data_presence_attr(self.has_nested_open()),
        }
    }

    pub fn handle(&self) -> DrawerHandleAttributes {
        DrawerHandleAttributes {
            id: self.relationships.handle_id().to_owned(),
            button_type: "button",
            aria_controls: if self.open {
                Some(self.relationships.content_id().to_owned())
            } else {
                None
            },
            data_snap_point: self.active_snap_point.map(|point| point.id()),
            data_expanded: data_presence_attr(self.is_expanded()),
            data_dragging: data_presence_attr(self.dragging),
            can_expand: self.can_expand(),
            can_collapse: self.can_collapse(),
        }
    }

    pub fn title(&self) -> DrawerTitleAttributes {
        DrawerTitleAttributes {
            id: self.relationships.title_id().to_owned(),
        }
    }

    pub fn description(&self) -> DrawerDescriptionAttributes {
        DrawerDescriptionAttributes {
            id: self.relationships.description_id().to_owned(),
        }
    }

    pub fn close(&self) -> DrawerCloseAttributes {
        DrawerCloseAttributes {
            id: self.relationships.close_id().to_owned(),
            disabled: false,
            data_state: self.data_state(),
            close_request: DrawerStateRequest::Close,
        }
    }
}
