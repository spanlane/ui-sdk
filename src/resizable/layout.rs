use alloc::{collections::BTreeMap, string::String, vec, vec::Vec};

use super::types::{
    HandleBounds, PanelConstraints, ResizableDirection, ResizableKeyIntent, ResizableOrientation,
};

/// Floating-point equality tolerance for percentage layouts.
pub const LAYOUT_EPSILON: f64 = 1e-6;

#[inline]
pub fn same_size(a: f64, b: f64) -> bool {
    (a - b).abs() < LAYOUT_EPSILON
}

pub fn same_layout(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(&left, &right)| same_size(left, right))
}

pub fn same_constraints(a: &[PanelConstraints], b: &[PanelConstraints]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(left, right)| {
            same_size(left.min, right.min)
                && same_size(left.max, right.max)
                && same_size(left.collapsed, right.collapsed)
                && left.collapsible == right.collapsible
                && match (left.initial, right.initial) {
                    (Some(l), Some(r)) => same_size(l, r),
                    (None, None) => true,
                    _ => false,
                }
        })
}

#[inline]
fn sum_sizes(sizes: &[f64]) -> f64 {
    sizes.iter().copied().sum()
}

/// Returns `true` when `panel` is collapsible and `size` sits at its collapsed size
/// strictly below its open minimum.
#[inline]
pub fn is_collapsed(panel: &PanelConstraints, size: f64) -> bool {
    panel.collapsible && size <= panel.collapsed + LAYOUT_EPSILON && panel.collapsed < panel.min
}

/// Returns `true` when `size` is within `[min, max]` or equals `collapsed` for a collapsible panel.
#[inline]
pub fn is_allowed(panel: &PanelConstraints, size: f64) -> bool {
    if size >= panel.min - LAYOUT_EPSILON && size <= panel.max + LAYOUT_EPSILON {
        return true;
    }
    panel.collapsible && same_size(size, panel.collapsed)
}

/// Resolves a panel's target size coming from `current` with snap threshold `threshold`
/// (`0.5` for pointer drags, `1.0` for keyboard steps).
pub fn settle(panel: &PanelConstraints, target: f64, current: f64, threshold: f64) -> f64 {
    if target >= panel.min - LAYOUT_EPSILON {
        return target.clamp(panel.min, panel.max);
    }
    if !panel.collapsible {
        return panel.min;
    }
    let span = panel.min - panel.collapsed;
    if current <= panel.collapsed + LAYOUT_EPSILON {
        if target > panel.collapsed + span * (1.0 - threshold) + LAYOUT_EPSILON {
            panel.min
        } else {
            panel.collapsed
        }
    } else if target < panel.collapsed + span * threshold - LAYOUT_EPSILON {
        panel.collapsed
    } else {
        panel.min
    }
}

fn is_handle_locked(locked: &[bool], handle: usize) -> bool {
    locked.get(handle).copied().unwrap_or(false)
}

fn shrinkable_indices(count: usize, handle: usize, forward: bool, locked: &[bool]) -> Vec<usize> {
    let mut indices = Vec::new();
    if forward {
        let mut index = handle + 1;
        while index < count && (index == handle + 1 || !is_handle_locked(locked, index - 1)) {
            indices.push(index);
            index += 1;
        }
    } else {
        let mut index = handle;
        loop {
            if index != handle && is_handle_locked(locked, index) {
                break;
            }
            indices.push(index);
            if index == 0 {
                break;
            }
            index -= 1;
        }
    }
    indices
}

/// Computes the layout after moving `handle` (between panels `handle` and `handle + 1`)
/// by `delta` percent. Positive moves toward the end.
pub fn resize_at(
    layout: &[f64],
    panels: &[PanelConstraints],
    handle: usize,
    delta: f64,
    threshold: f64,
    locked: &[bool],
) -> Vec<f64> {
    if !delta.is_finite()
        || delta.abs() < LAYOUT_EPSILON
        || layout.len() != panels.len()
        || layout.len() < 2
        || handle >= layout.len() - 1
    {
        return layout.to_vec();
    }

    let forward = delta > 0.0;
    let pivot = if forward { handle } else { handle + 1 };
    let shrinking = shrinkable_indices(layout.len(), handle, forward, locked);
    let start = layout[pivot];
    let room = panels[pivot].max - start;
    let capacity: f64 = shrinking
        .iter()
        .map(|&index| (layout[index] - panels[index].lowest()).max(0.0))
        .sum();
    let asked = delta.abs().min(room).min(capacity);
    let wanted = settle(&panels[pivot], start + asked, start, threshold) - start;
    if wanted <= LAYOUT_EPSILON {
        return layout.to_vec();
    }

    let mut next = layout.to_vec();
    let mut given = 0.0;
    for index in shrinking {
        let remaining = wanted - given;
        if remaining <= LAYOUT_EPSILON {
            break;
        }
        let size = layout[index];
        let panel = &panels[index];
        let mut settled = size.min(settle(panel, size - remaining, size, threshold));
        // A collapse that frees more than the growing panel can take stops at minimum instead.
        if given + size - settled > room + LAYOUT_EPSILON {
            settled = size.min(panel.min.max(size - remaining));
        }
        next[index] = settled;
        given += size - settled;
    }

    if given <= LAYOUT_EPSILON || !is_allowed(&panels[pivot], start + given) {
        return layout.to_vec();
    }
    next[pivot] = start + given;
    next
}

/// Delta required for `Home` on `handle`: shrinks its panel to its lowest size.
pub fn home_delta(layout: &[f64], panels: &[PanelConstraints], handle: usize) -> f64 {
    if handle >= layout.len() || handle >= panels.len() {
        return 0.0;
    }
    panels[handle].lowest() - layout[handle]
}

/// Delta required for `End` on `handle`: grows its panel to its maximum size.
pub fn end_delta(layout: &[f64], panels: &[PanelConstraints], handle: usize) -> f64 {
    if handle >= layout.len() || handle >= panels.len() {
        return 0.0;
    }
    panels[handle].max - layout[handle]
}

/// Computes `[min, max]` reachable bounds for `handle`'s panel (for `aria-valuemin`/`aria-valuemax`).
pub fn handle_bounds(
    layout: &[f64],
    panels: &[PanelConstraints],
    handle: usize,
    locked: &[bool],
) -> HandleBounds {
    if layout.len() != panels.len() || handle >= layout.len().saturating_sub(1) {
        let current = layout.get(handle).copied().unwrap_or(0.0);
        return HandleBounds {
            min: current,
            max: current,
        };
    }
    let min_layout = resize_at(
        layout,
        panels,
        handle,
        home_delta(layout, panels, handle),
        1.0,
        locked,
    );
    let max_layout = resize_at(
        layout,
        panels,
        handle,
        end_delta(layout, panels, handle),
        1.0,
        locked,
    );
    HandleBounds {
        min: min_layout[handle],
        max: max_layout[handle],
    }
}

/// Computes [`HandleBounds`] for every handle in the group.
pub fn all_handle_bounds(
    layout: &[f64],
    panels: &[PanelConstraints],
    locked: &[bool],
) -> Vec<HandleBounds> {
    if layout.len() != panels.len() || layout.len() < 2 {
        return Vec::new();
    }
    let handle_count = layout.len() - 1;
    let fast_path = panels
        .iter()
        .enumerate()
        .all(|(index, panel)| !panel.collapsible && is_allowed(panel, layout[index]));

    if !fast_path {
        return (0..handle_count)
            .map(|handle| handle_bounds(layout, panels, handle, locked))
            .collect();
    }

    let mut spare = vec![0.0; layout.len()];
    for index in (0..layout.len()).rev() {
        let trailing = if is_handle_locked(locked, index) {
            0.0
        } else {
            spare.get(index + 1).copied().unwrap_or(0.0)
        };
        spare[index] = (layout[index] - panels[index].min).max(0.0) + trailing;
    }

    (0..handle_count)
        .map(|handle| {
            let size = layout[handle];
            let shrink = (size - panels[handle].min)
                .min(panels[handle + 1].max - layout[handle + 1])
                .max(0.0);
            let grow = (panels[handle].max - size)
                .min(spare[handle + 1])
                .max(0.0);
            HandleBounds {
                min: size - shrink,
                max: size + grow,
            }
        })
        .collect()
}

/// Fits `layout` into `panels` constraints so all panels sum to `100.0`.
/// Collapsed panels remain collapsed during residual distribution.
pub fn fit_layout(layout: &[f64], panels: &[PanelConstraints]) -> Vec<f64> {
    if panels.is_empty() {
        return Vec::new();
    }
    let total = sum_sizes(layout);
    let scale = if total > LAYOUT_EPSILON && !same_size(total, 100.0) {
        100.0 / total
    } else {
        1.0
    };

    let mut next: Vec<f64> = panels
        .iter()
        .enumerate()
        .map(|(index, panel)| {
            let scaled = layout.get(index).copied().unwrap_or(0.0) * scale;
            settle(panel, scaled, scaled, 0.5)
        })
        .collect();

    let mut left = 100.0 - sum_sizes(&next);
    for (index, panel) in panels.iter().enumerate() {
        if left.abs() <= LAYOUT_EPSILON {
            break;
        }
        if is_collapsed(panel, next[index]) {
            continue;
        }
        let change = if left > 0.0 {
            left.min(panel.max - next[index])
        } else {
            left.max(panel.min - next[index])
        };
        next[index] += change;
        left -= change;
    }

    if left.abs() > LAYOUT_EPSILON {
        if let Some(last) = next.last_mut() {
            *last += left;
        }
    }
    next
}

/// Computes the initial layout from each panel's `initial` size, distributing
/// remaining percentage evenly across unspecified panels.
pub fn initial_layout(panels: &[PanelConstraints]) -> Vec<f64> {
    if panels.is_empty() {
        return Vec::new();
    }
    let mut given_count = 0usize;
    let mut given_sum = 0.0;
    for panel in panels {
        if let Some(initial) = panel.initial {
            given_count += 1;
            given_sum += initial;
        }
    }
    let left = (100.0 - given_sum).max(0.0);
    let unspecified = panels.len().saturating_sub(given_count);
    let share = if unspecified > 0 {
        left / (unspecified as f64)
    } else {
        0.0
    };
    let raw: Vec<f64> = panels
        .iter()
        .map(|panel| panel.initial.unwrap_or(share))
        .collect();
    fit_layout(&raw, panels)
}

/// Carries over relative sizes of panels that persist across a panel list change,
/// assigning new panels their `initial` size or an even share.
pub fn carry_layout(
    previous_ids: &[String],
    previous_layout: &[f64],
    next_ids: &[String],
    panels: &[PanelConstraints],
) -> Vec<f64> {
    if next_ids.is_empty() || panels.is_empty() {
        return Vec::new();
    }
    let mut kept = BTreeMap::<&str, f64>::new();
    for (id, &size) in previous_ids.iter().zip(previous_layout.iter()) {
        kept.insert(id.as_str(), size);
    }

    if !next_ids.iter().any(|id| kept.contains_key(id.as_str())) {
        return initial_layout(panels);
    }

    let even_share = 100.0 / (next_ids.len() as f64);
    let fresh: Vec<Option<f64>> = next_ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            if kept.contains_key(id.as_str()) {
                None
            } else {
                Some(
                    panels
                        .get(index)
                        .and_then(|panel| panel.initial)
                        .unwrap_or(even_share),
                )
            }
        })
        .collect();

    let kept_total: f64 = next_ids
        .iter()
        .map(|id| kept.get(id.as_str()).copied().unwrap_or(0.0))
        .sum();
    let fresh_total: f64 = fresh.iter().flatten().copied().sum();
    let room = (100.0 - fresh_total).max(0.0);
    let denom = if kept_total > LAYOUT_EPSILON {
        kept_total
    } else {
        1.0
    };

    let raw: Vec<f64> = next_ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            fresh[index].unwrap_or_else(|| {
                (kept.get(id.as_str()).copied().unwrap_or(0.0) / denom) * room
            })
        })
        .collect();

    fit_layout(&raw, panels)
}

/// Computes the starting layout for a new panel topology using the 5-tier precedence:
/// 1. `controlled_layout` (exact length match, all finite — returned directly)
/// 2. `saved_layout` (exact length match, all finite — fitted to `panels`)
/// 3. `carry_layout` (when `previous_ids` is non-empty)
/// 4. `default_layout` (exact length match, all finite — fitted to `panels`)
/// 5. `initial_layout` (from each panel's `initial` constraint)
pub fn start_layout(
    previous_ids: &[String],
    previous_layout: &[f64],
    next_ids: &[String],
    panels: &[PanelConstraints],
    controlled_layout: Option<&[f64]>,
    saved_layout: Option<&[f64]>,
    default_layout: Option<&[f64]>,
) -> Vec<f64> {
    if next_ids.is_empty() || panels.is_empty() {
        return Vec::new();
    }
    let count = next_ids.len().min(panels.len());
    let ids = &next_ids[..count];
    let panels = &panels[..count];

    if let Some(controlled) = controlled_layout {
        if controlled.len() == count && controlled.iter().all(|v| v.is_finite()) {
            return controlled.to_vec();
        }
    }
    if let Some(saved) = saved_layout {
        if saved.len() == count && saved.iter().all(|v| v.is_finite()) {
            return fit_layout(saved, panels);
        }
    }
    if !previous_ids.is_empty() {
        return carry_layout(previous_ids, previous_layout, ids, panels);
    }
    if let Some(default) = default_layout {
        if default.len() == count && default.iter().all(|v| v.is_finite()) {
            return fit_layout(default, panels);
        }
    }
    initial_layout(panels)
}

/// Resizes panel `index` toward `target` percent through whichever adjacent unlocked
/// handle gets closest.
pub fn resize_panel(
    layout: &[f64],
    panels: &[PanelConstraints],
    index: usize,
    target: f64,
    threshold: f64,
    locked: &[bool],
) -> Vec<f64> {
    if index >= layout.len() || layout.len() != panels.len() || !target.is_finite() {
        return layout.to_vec();
    }
    let delta = target - layout[index];
    let mut best = layout.to_vec();

    if index + 1 < layout.len() && !is_handle_locked(locked, index) {
        let candidate = resize_at(layout, panels, index, delta, threshold, locked);
        if (candidate[index] - target).abs() < (best[index] - target).abs() - LAYOUT_EPSILON {
            best = candidate;
        }
    }
    if index > 0 && !is_handle_locked(locked, index - 1) {
        let candidate = resize_at(layout, panels, index - 1, -delta, threshold, locked);
        if (candidate[index] - target).abs() < (best[index] - target).abs() - LAYOUT_EPSILON {
            best = candidate;
        }
    }

    best
}

/// Determines which panel `Enter` or double-click on `handle` toggles:
/// prefers the panel before the handle, falling back to the panel after it.
pub fn toggle_target(panels: &[PanelConstraints], handle: usize) -> Option<usize> {
    if panels.get(handle).is_some_and(|panel| panel.collapsible) {
        return Some(handle);
    }
    if panels.get(handle + 1).is_some_and(|panel| panel.collapsible) {
        return Some(handle + 1);
    }
    None
}

/// Returns the signed percentage delta for an arrow key intent on a handle,
/// accounting for orientation, RTL reversal, and Shift large-step modifier.
pub const fn key_delta(
    intent: ResizableKeyIntent,
    orientation: ResizableOrientation,
    direction: ResizableDirection,
    step: f64,
    large_step: f64,
    shift_key: bool,
) -> Option<f64> {
    let magnitude = if shift_key { large_step } else { step };
    match orientation {
        ResizableOrientation::Vertical => match intent {
            ResizableKeyIntent::ArrowDown => Some(magnitude),
            ResizableKeyIntent::ArrowUp => Some(-magnitude),
            _ => None,
        },
        ResizableOrientation::Horizontal => match (direction, intent) {
            (ResizableDirection::Ltr, ResizableKeyIntent::ArrowRight)
            | (ResizableDirection::Rtl, ResizableKeyIntent::ArrowLeft) => Some(magnitude),
            (ResizableDirection::Ltr, ResizableKeyIntent::ArrowLeft)
            | (ResizableDirection::Rtl, ResizableKeyIntent::ArrowRight) => Some(-magnitude),
            _ => None,
        },
    }
}
