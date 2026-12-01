use alloc::{collections::BTreeSet, string::String, vec::Vec};

use crate::math::ceil_f64;

use super::types::{
    BlockPadding, ItemGeometry, MessageScrollerScrollable, MessageScrollerVisibilityState,
    SCROLL_POSITION_EPSILON, ScrollAlign, ViewportMetrics,
};

/// Computes the distance from the top of the scroll container to the bottom of
/// the lowest transcript item, including block padding.
pub fn content_bottom(
    items: &[ItemGeometry],
    viewport: &ViewportMetrics,
    padding: BlockPadding,
) -> f64 {
    let mut bottom = padding.start + padding.end;

    for item in items {
        let item_bottom = item.bottom - viewport.top + viewport.scroll_top + padding.end;
        if item_bottom > bottom {
            bottom = item_bottom;
        }
    }

    bottom
}

/// Computes whether the viewport can scroll toward the start and/or end edges.
pub fn compute_scrollable(
    items: &[ItemGeometry],
    viewport: &ViewportMetrics,
    padding: BlockPadding,
    scroll_edge_threshold: f64,
) -> MessageScrollerScrollable {
    let bottom = content_bottom(items, viewport, padding);

    MessageScrollerScrollable {
        start: viewport.scroll_top > scroll_edge_threshold,
        end: (bottom - viewport.scroll_top - viewport.client_height) > scroll_edge_threshold,
    }
}

/// Computes the visibility snapshot (`current_anchor_id` and document-order
/// `visible_message_ids`) relative to the reading line (`viewport.top + scroll_margin + scroll_previous_item_peek`).
///
/// When `observed_visible_ids` is `Some`, non-layout observer membership is used
/// for `visible_message_ids`; when `None`, layout rect intersection against the
/// reading line and viewport bottom is used.
pub fn compute_visibility_state(
    items: &[ItemGeometry],
    viewport: &ViewportMetrics,
    scroll_margin: f64,
    scroll_previous_item_peek: f64,
    observed_visible_ids: Option<&BTreeSet<String>>,
) -> MessageScrollerVisibilityState {
    let line_top = viewport.top + scroll_margin + scroll_previous_item_peek;
    let mut visible = Vec::new();
    let mut current_anchor_id: Option<String> = None;

    for item in items {
        let Some(message_id) = item.message_id.as_deref() else {
            continue;
        };
        if message_id.is_empty() {
            continue;
        }

        let is_visible = match observed_visible_ids {
            Some(observed) => observed.contains(message_id),
            None => item.bottom > line_top && item.top < viewport.bottom,
        };

        if is_visible {
            visible.push(String::from(message_id));
        }

        if item.scroll_anchor && item.top <= line_top + SCROLL_POSITION_EPSILON {
            current_anchor_id = Some(String::from(message_id));
        }
    }

    if visible.is_empty() && current_anchor_id.is_none() {
        return MessageScrollerVisibilityState::empty();
    }

    MessageScrollerVisibilityState {
        current_anchor_id,
        visible_message_ids: visible,
    }
}

/// Returns an item's offset from the top of the scrollable content area.
#[inline]
pub fn element_top(item: &ItemGeometry, viewport: &ViewportMetrics) -> f64 {
    item.top - viewport.top + viewport.scroll_top
}

/// Returns an item's top coordinate relative to the viewport's top edge.
#[inline]
pub fn element_viewport_top(item: &ItemGeometry, viewport: &ViewportMetrics) -> f64 {
    item.top - viewport.top
}

/// Computes the target `scrollTop` that aligns `item` according to `align`,
/// `content_padding`, and `scroll_margin`.
pub fn element_scroll_top(
    item: &ItemGeometry,
    viewport: &ViewportMetrics,
    content_padding: BlockPadding,
    align: ScrollAlign,
    scroll_margin: f64,
) -> f64 {
    let elem_top = element_top(item, viewport);

    match align {
        ScrollAlign::Center => {
            let inset_height =
                (viewport.client_height - content_padding.start - content_padding.end).max(0.0);
            elem_top - content_padding.start - (inset_height - item.height) / 2.0 - scroll_margin
        }
        ScrollAlign::End => {
            elem_top - viewport.client_height + item.height + content_padding.end + scroll_margin
        }
        ScrollAlign::Nearest => {
            let elem_bottom = elem_top + item.height;
            let viewport_top = viewport.scroll_top + content_padding.start;
            let viewport_bottom =
                viewport.scroll_top + viewport.client_height - content_padding.end;

            if elem_top >= viewport_top && elem_bottom <= viewport_bottom {
                viewport.scroll_top
            } else if elem_top < viewport_top {
                elem_top - content_padding.start - scroll_margin
            } else {
                elem_bottom - viewport.client_height + content_padding.end + scroll_margin
            }
        }
        ScrollAlign::Start => elem_top - content_padding.start - scroll_margin,
    }
}

/// Computes the non-negative ceiled height (in pixels) needed for the tail spacer
/// so `target_scroll_top` can be reached without clamping.
pub fn tail_spacer_height(
    items: &[ItemGeometry],
    viewport: &ViewportMetrics,
    padding: BlockPadding,
    target_scroll_top: f64,
) -> f64 {
    let bottom = content_bottom(items, viewport, padding);
    let raw = target_scroll_top + viewport.client_height - bottom;
    ceil_f64(raw).max(0.0)
}

/// Computes the maximum valid `scrollTop` for the viewport.
#[inline]
pub fn max_scroll_top(viewport: &ViewportMetrics) -> f64 {
    (viewport.scroll_height - viewport.client_height).max(0.0)
}

/// Computes the `scrollTop` correction delta needed to keep a prepended anchor
/// at its prior viewport-relative top coordinate, or `None` if already within
/// `SCROLL_POSITION_EPSILON`.
pub fn prepend_restore_delta(previous_viewport_top: f64, next_viewport_top: f64) -> Option<f64> {
    let delta = next_viewport_top - previous_viewport_top;
    if delta.abs() <= SCROLL_POSITION_EPSILON {
        None
    } else {
        Some(delta)
    }
}

/// Returns the first item with a `message_id` that intersects the viewport.
pub fn first_visible_message_item<'a>(
    items: &'a [ItemGeometry],
    viewport: &ViewportMetrics,
) -> Option<&'a ItemGeometry> {
    items.iter().find(|item| {
        item.message_id
            .as_deref()
            .is_some_and(|id| !id.is_empty())
            && item.bottom > viewport.top
            && item.top < viewport.bottom
    })
}

/// Returns the first newly appended item (at or after `previous_item_count`)
/// marked with `scroll_anchor == true`.
pub fn new_scroll_anchor<'a>(
    items: &'a [ItemGeometry],
    previous_item_count: usize,
) -> Option<&'a ItemGeometry> {
    if previous_item_count >= items.len() {
        return None;
    }
    items[previous_item_count..]
        .iter()
        .find(|item| item.scroll_anchor)
}

/// Returns `true` if more than one newly appended item has `scroll_anchor == true`.
pub fn has_multiple_new_scroll_anchors(
    items: &[ItemGeometry],
    previous_item_count: usize,
) -> bool {
    if previous_item_count >= items.len() {
        return false;
    }
    let mut count = 0usize;
    for item in &items[previous_item_count..] {
        if item.scroll_anchor {
            count += 1;
            if count > 1 {
                return true;
            }
        }
    }
    false
}

/// Returns the last item in `items` marked with `scroll_anchor == true`.
pub fn last_scroll_anchor<'a>(items: &'a [ItemGeometry]) -> Option<&'a ItemGeometry> {
    items.iter().rev().find(|item| item.scroll_anchor)
}

/// Returns the first item marked with `scroll_anchor == true` whose `message_id`
/// has not yet been recorded in `handled_anchor_ids`.
pub fn unanchored_scroll_anchor<'a>(
    items: &'a [ItemGeometry],
    handled_anchor_ids: &BTreeSet<String>,
) -> Option<&'a ItemGeometry> {
    items.iter().find(|item| {
        if !item.scroll_anchor {
            return false;
        }
        match item.message_id.as_deref() {
            Some(id) => !handled_anchor_ids.contains(id),
            None => true,
        }
    })
}
