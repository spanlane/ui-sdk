use alloc::{string::ToString, vec, vec::Vec};
use core::cmp::Ordering;

use crate::foundation::shared::ScopeHandle;
use crate::math::{ceil_f64, floor_f64, powi_f64, round_f64, round_value_to_step_f64};

use super::types::{
    Direction, Orientation, SliderStepSpec, SliderThumbAlignment, SliderThumbCollisionBehavior,
    SliderThumbOrderPolicy, ThumbCollisionResult,
};

/// Tolerance applied when checking whether a dragged thumb has reached a neighbor
/// threshold in `SliderThumbCollisionBehavior::Swap` mode.
pub const SLIDER_SWAP_EPSILON: f64 = 1e-7;

/// IEEE-754 `f64` integer-precision threshold (`2^52`).
const TWO_POW_52: f64 = 4_503_599_627_370_496.0;

#[inline]
fn normalize_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

#[inline]
fn safe_clamp(value: f64, low: f64, high: f64) -> f64 {
    if !value.is_finite() {
        return if low.is_finite() { low } else { 0.0 };
    }
    let lo = if low.is_finite() { low } else { value };
    let hi = if high.is_finite() { high } else { value };
    if lo <= hi {
        value.clamp(lo, hi)
    } else {
        lo
    }
}

/// Computes the number of decimal fractional places in a numeric value,
/// correctly parsing scientific notation (e.g. `1e-5`, `1.23e-4`, `1e-7`)
/// to prevent floating-point representation drift.
pub fn get_decimal_count(val: f64) -> usize {
    if !val.is_finite() {
        return 0;
    }
    let s = val.to_string();
    if let Some(pos) = s.find(['e', 'E']) {
        let (base, exp_str) = s.split_at(pos);
        let exp: i32 = exp_str[1..].parse().unwrap_or(0);
        let base_decimals = if let Some(dot_pos) = base.find('.') {
            base.len() - dot_pos - 1
        } else {
            0
        };
        if exp < 0 {
            base_decimals + (-exp as usize)
        } else {
            base_decimals.saturating_sub(exp as usize)
        }
    } else if let Some(dot_pos) = s.find('.') {
        s.len() - dot_pos - 1
    } else {
        0
    }
}

/// Rounds a floating point value to the specified decimal precision.
/// Normalizes `-0.0` to `0.0` and guards against overflow for tiny/subnormal decimal counts.
pub fn round_to_precision(val: f64, decimal_count: usize) -> f64 {
    if !val.is_finite() {
        return val;
    }
    if decimal_count == 0 {
        return normalize_zero(round_f64(val));
    }
    if decimal_count > 308 {
        return normalize_zero(val);
    }
    let factor = powi_f64(10.0, decimal_count as i32);
    if !factor.is_finite() || factor == 0.0 {
        return normalize_zero(val);
    }
    let scaled = val * factor;
    if !scaled.is_finite() || scaled.abs() >= TWO_POW_52 {
        return normalize_zero(val);
    }
    normalize_zero(round_f64(scaled) / factor)
}

/// Rounds `value` to the nearest multiple of `step` offset from `min`, preserving
/// decimal precision of both `step` and `min` while guarding against subnormal steps.
pub fn round_value_to_step(value: f64, step: f64, min: f64) -> f64 {
    round_value_to_step_f64(value, step, min)
}

/// Validates and normalizes `min`, `max`, and `step` values against non-finite or invalid bounds.
pub fn validate_and_normalize_bounds(min: f64, max: f64, step: f64) -> (f64, f64, f64) {
    let valid_min = if min.is_finite() { min } else { 0.0 };
    let valid_max = if max.is_finite() && max > valid_min {
        max
    } else {
        valid_min + 100.0
    };
    let valid_step = if step.is_finite() && step > 0.0 {
        step
    } else {
        1.0
    };
    (valid_min, valid_max, valid_step)
}

/// Filters, sorts, and deduplicates custom discrete step points within `[min, max]`.
pub fn normalize_custom_steps(steps: &[f64], min: f64, max: f64) -> Vec<f64> {
    let mut filtered: Vec<f64> = steps
        .iter()
        .copied()
        .filter(|s| s.is_finite() && *s >= min && *s <= max)
        .collect();
    filtered.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    filtered.dedup();
    filtered
}

/// Snaps a value to the nearest discrete step point in `steps`.
pub fn snap_to_steps(value: f64, steps: &[f64]) -> f64 {
    if steps.is_empty() {
        return value;
    }
    let mut closest = steps[0];
    let mut min_diff = (value - closest).abs();
    for &s in &steps[1..] {
        let diff = (value - s).abs();
        if diff < min_diff {
            min_diff = diff;
            closest = s;
        }
    }
    closest
}

/// Implements off-grid step recovery and keyboard stepping math.
///
/// When the current value is aligned with the grid, stepping increments/decrements by `step * multiplier`.
/// When the current value is off-grid, stepping snaps to the nearest aligned boundary in the specified
/// direction without skipping a step.
pub fn get_next_step_value(
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    direction: i32,
    multiplier: usize,
) -> f64 {
    if max <= min || step <= 0.0 || !value.is_finite() || !min.is_finite() || !max.is_finite() || !step.is_finite() {
        return min;
    }
    let step_difference = value - min;
    let quotient = step_difference / step;
    if !quotient.is_finite() {
        return safe_clamp(value, min, max);
    }
    let nearest_steps = round_f64(quotient);
    let tolerance = if step < 1e-12 {
        step.abs() * 1e-6
    } else {
        (step.abs() * 1e-6).max(1e-12)
    };
    let is_aligned = (value - (nearest_steps * step + min)).abs() <= tolerance;

    let next_steps = if is_aligned {
        nearest_steps + (multiplier as f64) * (direction as f64)
    } else if direction > 0 {
        ceil_f64(quotient) + ((multiplier.saturating_sub(1)) as f64) * (direction as f64)
    } else {
        floor_f64(quotient) + ((multiplier.saturating_sub(1)) as f64) * (direction as f64)
    };

    let raw_next = next_steps * step + min;
    let next_value = if step < 1e-12 {
        normalize_zero(raw_next)
    } else {
        let decimal_count = get_decimal_count(step).max(get_decimal_count(min));
        round_to_precision(raw_next, decimal_count)
    };
    safe_clamp(next_value, min, max)
}

/// Steps to the adjacent step value in a discrete custom steps array.
pub fn get_next_custom_step_value(
    value: f64,
    steps: &[f64],
    direction: i32,
    multiplier: usize,
) -> f64 {
    if steps.is_empty() {
        return value;
    }

    let mut current_idx = 0;
    let mut found_exact = false;
    for (i, &s) in steps.iter().enumerate() {
        if (s - value).abs() < 1e-9 {
            current_idx = i;
            found_exact = true;
            break;
        }
    }

    if !found_exact {
        if direction > 0 {
            if let Some(pos) = steps.iter().position(|&s| s > value) {
                current_idx = pos;
            } else {
                return *steps.last().unwrap();
            }
        } else if let Some(pos) = steps.iter().rposition(|&s| s < value) {
            current_idx = pos;
        } else {
            return steps[0];
        }
        let extra = multiplier.saturating_sub(1);
        if direction > 0 {
            current_idx = (current_idx + extra).min(steps.len() - 1);
        } else {
            current_idx = current_idx.saturating_sub(extra);
        }
    } else if direction > 0 {
        current_idx = (current_idx + multiplier).min(steps.len() - 1);
    } else {
        current_idx = current_idx.saturating_sub(multiplier);
    }

    steps[current_idx]
}

/// Converts a domain value within `[min, max]` to a percentage in `[0.0, 100.0]`.
pub fn value_to_percent(value: f64, min: f64, max: f64) -> f64 {
    if max <= min || !value.is_finite() || !min.is_finite() || !max.is_finite() {
        return 0.0;
    }
    let clamped = value.clamp(min, max);
    ((clamped - min) / (max - min)) * 100.0
}

/// Converts a percentage in `[0.0, 100.0]` to a domain value within `[min, max]`.
pub fn percent_to_value(percent: f64, min: f64, max: f64) -> f64 {
    if max <= min || !percent.is_finite() || !min.is_finite() || !max.is_finite() {
        return min;
    }
    let clamped_pct = percent.clamp(0.0, 100.0);
    min + (clamped_pct / 100.0) * (max - min)
}

/// Computes a normalized `[0.0, 1.0]` slider track fraction from an axis-aligned
/// pointer coordinate, track origin/size, border+padding offsets, optional inset thumb
/// radius, orientation, text direction, and inversion flag.
#[allow(clippy::too_many_arguments)]
pub fn pointer_fraction_for_axis(
    pointer_pos: f64,
    track_start: f64,
    track_size: f64,
    start_offset: f64,
    end_offset: f64,
    inset_thumb_offset: f64,
    orientation: Orientation,
    direction: Direction,
    inverted: bool,
) -> f64 {
    if !pointer_pos.is_finite()
        || !track_start.is_finite()
        || !track_size.is_finite()
        || !start_offset.is_finite()
        || !end_offset.is_finite()
        || !inset_thumb_offset.is_finite()
    {
        return 0.0;
    }

    let usable_size = track_size - start_offset - end_offset - inset_thumb_offset * 2.0;
    if !usable_size.is_finite() || usable_size <= 0.0 {
        return 0.0;
    }

    let track_end = track_start + track_size;
    let value_size = match orientation {
        Orientation::Vertical => {
            if !inverted {
                (track_end - pointer_pos) - end_offset
            } else {
                (pointer_pos - track_start) - start_offset
            }
        }
        Orientation::Horizontal | Orientation::Both => {
            let is_sliding_from_left = (direction == Direction::Ltr && !inverted)
                || (direction == Direction::Rtl && inverted);
            if is_sliding_from_left {
                (pointer_pos - track_start) - start_offset
            } else {
                (track_end - pointer_pos) - start_offset
            }
        }
    };

    ((value_size - inset_thumb_offset) / usable_size).clamp(0.0, 1.0)
}

/// Computes the effective percentage offset for a thumb under the given alignment policy.
///
/// In `Exact` mode, returns the raw percentage.
/// In `Contain` mode, compresses the scale into `[padding, 100.0 - padding]` so the thumb edges
/// remain fully within the track bounds.
pub fn get_contained_percent(
    percent: f64,
    alignment: SliderThumbAlignment,
    track_padding: Option<f64>,
    track_size: Option<f64>,
    thumb_size: Option<f64>,
) -> f64 {
    match alignment {
        SliderThumbAlignment::Exact => percent,
        SliderThumbAlignment::Contain => {
            let padding = if let Some(p) = track_padding {
                p
            } else if let (Some(t_size), Some(th_size)) = (track_size, thumb_size) {
                if t_size > 0.0 && th_size > 0.0 {
                    (th_size / 2.0 / t_size) * 100.0
                } else {
                    0.0
                }
            } else {
                0.0
            };
            if padding <= 0.0 || padding >= 50.0 {
                percent
            } else {
                padding + (percent / 100.0) * (100.0 - 2.0 * padding)
            }
        }
    }
}

/// Validates that every adjacent pair in `values` is separated by at least
/// `step * min_steps_between_values`. Single-thumb and empty slices are always valid.
pub fn validate_minimum_distance(
    values: &[f64],
    step: f64,
    min_steps_between_values: f64,
) -> bool {
    if values.len() <= 1 {
        return true;
    }
    if !step.is_finite() || !min_steps_between_values.is_finite() {
        return false;
    }
    let min_distance = step * min_steps_between_values;
    if !min_distance.is_finite() {
        return false;
    }
    if min_distance <= 0.0 {
        return values.iter().all(|v| v.is_finite());
    }
    let clean_min_distance = if min_distance < 1e-12 {
        min_distance
    } else {
        round_to_precision(min_distance, 12)
    };
    for pair in values.windows(2) {
        if !pair[0].is_finite() || !pair[1].is_finite() {
            return false;
        }
        let diff = (pair[0] - pair[1]).abs();
        let clean_diff = if min_distance < 1e-12 {
            diff
        } else {
            round_to_precision(diff, 12)
        };
        if !matches!(
            clean_diff.partial_cmp(&clean_min_distance),
            Some(core::cmp::Ordering::Greater | core::cmp::Ordering::Equal)
        ) {
            return false;
        }
    }
    true
}

/// Computes a new array of slider values where moving the thumb at `index` to `next_value`
/// cascades across adjacent thumbs while preserving `min_steps_between_values`.
///
/// When `initial_values` is `None`, displaced neighbors remain where they were pushed when
/// the active thumb moves back (no-cling push behavior). When `initial_values` is supplied,
/// displaced neighbors relax back toward their baseline positions as space re-opens.
#[allow(clippy::too_many_arguments)]
pub fn get_pushed_thumb_values(
    values: &[f64],
    index: usize,
    next_value: f64,
    min: f64,
    max: f64,
    step: f64,
    min_steps_between_values: f64,
    initial_values: Option<&[f64]>,
) -> Vec<f64> {
    if values.is_empty() || index >= values.len() {
        return values.to_vec();
    }

    let mut next_values = values.to_vec();
    let min_value_difference = if step.is_finite() && min_steps_between_values.is_finite() {
        (step * min_steps_between_values).max(0.0)
    } else {
        0.0
    };
    let last_index = next_values.len() - 1;

    let index_min = min + (index as f64) * min_value_difference;
    let index_max = max - ((last_index - index) as f64) * min_value_difference;
    next_values[index] = safe_clamp(next_value, index_min, index_max);

    for i in (index + 1)..=last_index {
        let min_allowed = next_values[i - 1] + min_value_difference;
        let max_allowed = max - ((last_index - i) as f64) * min_value_difference;
        let initial_value = initial_values
            .and_then(|init| init.get(i).copied())
            .unwrap_or(values[i]);
        let mut candidate = next_values[i].max(min_allowed);
        if initial_value < candidate {
            candidate = initial_value.max(min_allowed);
        }
        next_values[i] = safe_clamp(candidate, min_allowed, max_allowed);
    }

    for i in (0..index).rev() {
        let max_allowed = next_values[i + 1] - min_value_difference;
        let min_allowed = min + (i as f64) * min_value_difference;
        let initial_value = initial_values
            .and_then(|init| init.get(i).copied())
            .unwrap_or(values[i]);
        let mut candidate = next_values[i].min(max_allowed);
        if initial_value > candidate {
            candidate = initial_value.min(max_allowed);
        }
        next_values[i] = safe_clamp(candidate, min_allowed, max_allowed);
    }

    if step >= 1e-12 {
        for v in &mut next_values {
            *v = round_to_precision(*v, 12);
        }
    } else {
        for v in &mut next_values {
            *v = normalize_zero(*v);
        }
    }

    next_values
}

/// Resolves thumb collision for `Push`, `Swap`, and `None` behaviors while guarding
/// against mid-drag thumb-count changes (`current_values` growing or shrinking).
#[allow(clippy::too_many_arguments)]
pub fn resolve_thumb_collision(
    behavior: SliderThumbCollisionBehavior,
    values: &[f64],
    current_values: Option<&[f64]>,
    initial_values: Option<&[f64]>,
    pressed_index: usize,
    next_value: f64,
    min: f64,
    max: f64,
    step: f64,
    min_steps_between_values: f64,
) -> ThumbCollisionResult {
    let active_values = current_values.unwrap_or(values);
    let baseline_values = initial_values.unwrap_or(values);

    if active_values.is_empty() {
        return ThumbCollisionResult {
            values: Vec::new(),
            thumb_index: 0,
            did_swap: false,
        };
    }

    if active_values.len() == 1 {
        let clamped = safe_clamp(next_value, min, max);
        let cleaned = if step >= 1e-12 {
            round_to_precision(clamped, 12)
        } else {
            normalize_zero(clamped)
        };
        return ThumbCollisionResult {
            values: vec![cleaned],
            thumb_index: 0,
            did_swap: false,
        };
    }

    if pressed_index >= active_values.len() {
        return ThumbCollisionResult {
            values: active_values.to_vec(),
            thumb_index: active_values.len() - 1,
            did_swap: false,
        };
    }

    let min_value_difference = if step.is_finite() && min_steps_between_values.is_finite() {
        (step * min_steps_between_values).max(0.0)
    } else {
        0.0
    };

    if behavior == SliderThumbCollisionBehavior::Push {
        return ThumbCollisionResult {
            values: get_pushed_thumb_values(
                active_values,
                pressed_index,
                next_value,
                min,
                max,
                step,
                min_steps_between_values,
                None,
            ),
            thumb_index: pressed_index,
            did_swap: false,
        };
    }

    let mut candidate_values = active_values.to_vec();
    let previous_neighbor = pressed_index
        .checked_sub(1)
        .and_then(|idx| candidate_values.get(idx).copied());
    let next_neighbor = candidate_values.get(pressed_index + 1).copied();
    let lower_bound = previous_neighbor.map_or(min, |prev| prev + min_value_difference);
    let upper_bound = next_neighbor.map_or(max, |next| next - min_value_difference);
    let clamped_pressed = safe_clamp(next_value, lower_bound, upper_bound);
    let pressed_value_after_clamp = if step >= 1e-12 {
        round_to_precision(clamped_pressed, 12)
    } else {
        normalize_zero(clamped_pressed)
    };
    candidate_values[pressed_index] = pressed_value_after_clamp;

    match behavior {
        SliderThumbCollisionBehavior::Swap => {
            let pressed_initial_value = active_values[pressed_index];
            let moving_forward = next_value > pressed_initial_value;
            let moving_backward = next_value < pressed_initial_value;

            let should_swap_forward = moving_forward
                && next_neighbor.is_some_and(|neighbor| next_value >= neighbor - SLIDER_SWAP_EPSILON);
            let should_swap_backward = moving_backward
                && previous_neighbor
                    .is_some_and(|neighbor| next_value <= neighbor + SLIDER_SWAP_EPSILON);

            if !should_swap_forward && !should_swap_backward {
                return ThumbCollisionResult {
                    values: candidate_values,
                    thumb_index: pressed_index,
                    did_swap: false,
                };
            }

            let target_index = if should_swap_forward {
                pressed_index + 1
            } else {
                pressed_index - 1
            };

            let initial_values_for_push: Vec<f64> = (0..candidate_values.len())
                .map(|index| {
                    if index == pressed_index {
                        pressed_value_after_clamp
                    } else if let Some(&baseline) = baseline_values.get(index) {
                        baseline
                    } else {
                        active_values[index]
                    }
                })
                .collect();

            let next_value_for_target = if should_swap_forward {
                next_value.max(candidate_values[target_index])
            } else {
                next_value.min(candidate_values[target_index])
            };

            let mut adjusted_values = get_pushed_thumb_values(
                &candidate_values,
                target_index,
                next_value_for_target,
                min,
                max,
                step,
                min_steps_between_values,
                Some(&initial_values_for_push),
            );

            let neighbor_index = if should_swap_forward {
                target_index - 1
            } else {
                target_index + 1
            };

            let previous_value = neighbor_index
                .checked_sub(1)
                .and_then(|idx| adjusted_values.get(idx).copied());
            let next_value_after = adjusted_values.get(neighbor_index + 1).copied();

            let mut neighbor_lower_bound =
                previous_value.map_or(min, |prev| prev + min_value_difference);
            neighbor_lower_bound =
                neighbor_lower_bound.max(min + (neighbor_index as f64) * min_value_difference);

            let mut neighbor_upper_bound =
                next_value_after.map_or(max, |next| next - min_value_difference);
            neighbor_upper_bound = neighbor_upper_bound.min(
                max - ((adjusted_values.len() - 1 - neighbor_index) as f64) * min_value_difference,
            );

            let restored_value = safe_clamp(
                pressed_value_after_clamp,
                neighbor_lower_bound,
                neighbor_upper_bound,
            );
            adjusted_values[neighbor_index] = if step >= 1e-12 {
                round_to_precision(restored_value, 12)
            } else {
                normalize_zero(restored_value)
            };

            ThumbCollisionResult {
                values: adjusted_values,
                thumb_index: target_index,
                did_swap: true,
            }
        }
        SliderThumbCollisionBehavior::None | SliderThumbCollisionBehavior::Push => {
            ThumbCollisionResult {
                values: candidate_values,
                thumb_index: pressed_index,
                did_swap: false,
            }
        }
    }
}

/// Resolves which thumb index owns a pointer press.
///
/// - When a thumb is directly pressed (`pressed_thumb_index == Some(idx)`), if it sits at `max`
///   with lower stacked neighbors also at `max`, selects the lowest stacked index so dragging
///   downward away from `max` is never blocked by an underlying thumb.
/// - When the track itself is pressed (`pressed_thumb_index == None`), selects the thumb closest
///   to `pointer_value`, breaking ties toward the higher index except when stacked at `max`,
///   where the lowest stacked index at `max` is selected.
pub fn resolve_pressed_thumb_index(
    values: &[f64],
    pressed_thumb_index: Option<usize>,
    pointer_value: f64,
    max: f64,
) -> Option<usize> {
    if values.is_empty() {
        return None;
    }

    if let Some(pressed) = pressed_thumb_index
        && pressed < values.len()
    {
        if values[pressed] == max {
            let mut candidate = pressed;
            while candidate > 0 && values[candidate - 1] == max {
                candidate -= 1;
            }
            return Some(candidate);
        }
        return Some(pressed);
    }

    let mut closest_index = 0usize;
    let mut min_distance = (pointer_value - values[0]).abs();
    for (idx, &val) in values.iter().enumerate().skip(1) {
        let distance = (pointer_value - val).abs();
        if distance <= min_distance {
            min_distance = distance;
            closest_index = idx;
        }
    }

    if values[closest_index] == max {
        while closest_index > 0 && values[closest_index - 1] == max {
            closest_index -= 1;
        }
    }

    Some(closest_index)
}

/// Returns `true` when cached drag interaction values remain valid to commit on pointer release.
///
/// Rejects commits if no drag value was recorded, if either slice is empty, if the thumb count
/// changed mid-drag, or if any cached value is non-finite.
pub fn should_commit_drag_values(
    interaction_values: Option<&[f64]>,
    current_values: &[f64],
) -> bool {
    let Some(cached) = interaction_values else {
        return false;
    };
    !cached.is_empty()
        && cached.len() == current_values.len()
        && cached.iter().all(|v| v.is_finite())
}

/// Updates a thumb's value, enforcing either `Preserve` (blocking crossover and respecting
/// `min_steps_between_thumbs`) or `Swap` (reordering thumbs and returning the new active index).
#[allow(clippy::too_many_arguments)]
pub fn update_thumb_value(
    values: &[f64],
    thumb_index: usize,
    mut new_val: f64,
    min: f64,
    max: f64,
    step: f64,
    steps: Option<&[f64]>,
    min_steps_between_thumbs: usize,
    policy: SliderThumbOrderPolicy,
) -> (Vec<f64>, usize) {
    if values.is_empty() || thumb_index >= values.len() {
        return (values.to_vec(), thumb_index);
    }

    new_val = if let Some(custom_steps) = steps {
        snap_to_steps(new_val, custom_steps)
    } else {
        round_value_to_step(new_val, step, min)
    };

    let min_distance = min_steps_between_thumbs as f64 * step;
    let mut next_values = values.to_vec();

    match policy {
        SliderThumbOrderPolicy::Preserve => {
            let lower = if thumb_index > 0 {
                next_values[thumb_index - 1] + min_distance
            } else {
                min
            };
            let upper = if thumb_index + 1 < next_values.len() {
                next_values[thumb_index + 1] - min_distance
            } else {
                max
            };

            let effective_lower = lower.min(upper);
            let effective_upper = upper.max(lower);
            let clamped = safe_clamp(new_val, effective_lower, effective_upper);
            next_values[thumb_index] = clamped;
            (next_values, thumb_index)
        }
        SliderThumbOrderPolicy::Swap => {
            new_val = safe_clamp(new_val, min, max);
            next_values[thumb_index] = new_val;

            let mut indexed: Vec<(usize, f64)> = next_values.into_iter().enumerate().collect();
            indexed.sort_by(|(idx_a, val_a), (idx_b, val_b)| {
                val_a
                    .partial_cmp(val_b)
                    .unwrap_or(Ordering::Equal)
                    .then_with(|| idx_a.cmp(idx_b))
            });

            let new_active_index = indexed
                .iter()
                .position(|(orig_idx, _)| *orig_idx == thumb_index)
                .unwrap_or(thumb_index);

            let sorted_vals: Vec<f64> = indexed.into_iter().map(|(_, val)| val).collect();
            (sorted_vals, new_active_index)
        }
    }
}

/// Resolves the step direction (+1 or -1) and multiplier (1 or 10) from keyboard events.
pub fn resolve_keyboard_step_direction(
    key: &str,
    orientation: Orientation,
    direction: Direction,
    inverted: bool,
) -> Option<(i32, usize)> {
    match key {
        "ArrowRight" => {
            if orientation == Orientation::Vertical {
                Some((1, 1))
            } else {
                let is_sliding_from_left = (direction == Direction::Ltr && !inverted)
                    || (direction == Direction::Rtl && inverted);
                if is_sliding_from_left {
                    Some((1, 1))
                } else {
                    Some((-1, 1))
                }
            }
        }
        "ArrowLeft" => {
            if orientation == Orientation::Vertical {
                Some((-1, 1))
            } else {
                let is_sliding_from_left = (direction == Direction::Ltr && !inverted)
                    || (direction == Direction::Rtl && inverted);
                if is_sliding_from_left {
                    Some((-1, 1))
                } else {
                    Some((1, 1))
                }
            }
        }
        "ArrowUp" => {
            if orientation == Orientation::Vertical {
                let is_sliding_from_bottom = !inverted;
                if is_sliding_from_bottom {
                    Some((1, 1))
                } else {
                    Some((-1, 1))
                }
            } else {
                Some((1, 1))
            }
        }
        "ArrowDown" => {
            if orientation == Orientation::Vertical {
                let is_sliding_from_bottom = !inverted;
                if is_sliding_from_bottom {
                    Some((-1, 1))
                } else {
                    Some((1, 1))
                }
            } else {
                Some((-1, 1))
            }
        }
        "PageUp" => {
            if orientation == Orientation::Vertical {
                let is_sliding_from_bottom = !inverted;
                if is_sliding_from_bottom {
                    Some((1, 10))
                } else {
                    Some((-1, 10))
                }
            } else {
                let is_sliding_from_left = (direction == Direction::Ltr && !inverted)
                    || (direction == Direction::Rtl && inverted);
                if is_sliding_from_left {
                    Some((1, 10))
                } else {
                    Some((-1, 10))
                }
            }
        }
        "PageDown" => {
            if orientation == Orientation::Vertical {
                let is_sliding_from_bottom = !inverted;
                if is_sliding_from_bottom {
                    Some((-1, 10))
                } else {
                    Some((1, 10))
                }
            } else {
                let is_sliding_from_left = (direction == Direction::Ltr && !inverted)
                    || (direction == Direction::Rtl && inverted);
                if is_sliding_from_left {
                    Some((-1, 10))
                } else {
                    Some((1, 10))
                }
            }
        }
        _ => None,
    }
}

/// Immutable definition struct representing pure configuration of a Slider widget.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderDefinition {
    pub scope: ScopeHandle,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub steps: Option<Vec<f64>>,
    pub min_steps_between_thumbs: usize,
    pub order_policy: SliderThumbOrderPolicy,
    pub thumb_alignment: SliderThumbAlignment,
    pub track_padding: Option<f64>,
    pub orientation: Orientation,
    pub direction: Direction,
    pub inverted: bool,
    pub disabled: bool,
}

impl SliderDefinition {
    /// Creates a new SliderDefinition with sensible defaults.
    pub fn new(scope: ScopeHandle) -> Self {
        Self {
            scope,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            steps: None,
            min_steps_between_thumbs: 0,
            order_policy: SliderThumbOrderPolicy::Swap,
            thumb_alignment: SliderThumbAlignment::Contain,
            track_padding: None,
            orientation: Orientation::Horizontal,
            direction: Direction::Ltr,
            inverted: false,
            disabled: false,
        }
    }

    pub fn with_min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn with_max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn with_step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn with_steps(mut self, steps: Option<Vec<f64>>) -> Self {
        self.steps = steps;
        self
    }

    pub fn with_step_spec(mut self, spec: SliderStepSpec) -> Self {
        self.step = spec.step;
        self.steps = spec.steps;
        self
    }

    pub fn with_min_steps_between_thumbs(mut self, min_steps: usize) -> Self {
        self.min_steps_between_thumbs = min_steps;
        self
    }

    pub fn with_order_policy(mut self, policy: SliderThumbOrderPolicy) -> Self {
        self.order_policy = policy;
        self
    }

    pub fn with_thumb_alignment(mut self, alignment: SliderThumbAlignment) -> Self {
        self.thumb_alignment = alignment;
        self
    }

    pub fn with_track_padding(mut self, padding: Option<f64>) -> Self {
        self.track_padding = padding;
        self
    }

    pub fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Normalizes bounds and custom steps within this definition.
    pub fn normalize(mut self) -> Self {
        let (min, max, step) = validate_and_normalize_bounds(self.min, self.max, self.step);
        self.min = min;
        self.max = max;
        self.step = step;
        if let Some(steps) = self.steps.as_ref() {
            self.steps = Some(normalize_custom_steps(steps, min, max));
        }
        self
    }
}
