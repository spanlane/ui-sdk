use alloc::{format, string::String, vec, vec::Vec};

use crate::{
    foundation::shared::Direction,
    kernel::{KeyModifiers, NavKey},
};

use super::{
    attrs::{
        CarouselContentAttrs, CarouselIndicatorAttrs, CarouselIndicatorGroupAttrs,
        CarouselItemAttrs, CarouselPlayToggleAttrs, CarouselRootAttrs, CarouselStepAttrs,
        CarouselViewportAttrs,
    },
    relationships::CarouselRelationships,
    types::{
        CAROUSEL_PARTS, CarouselAlign, CarouselChangeReason, CarouselKeyIntent, CarouselOptions,
        CarouselOrientation, CarouselPage, CarouselPart, CarouselPauseCause,
        CarouselPlayingChangeReason, CarouselSlideBox, CarouselSlidesPerMove,
    },
};

/// Pages closer than this distance (in axis pixels) share one scroll position
/// and merge into a single page.
const MERGE_DISTANCE: f64 = 1.0;

/// Internal pause-mask bit used by legacy `SetPaused(true)` callers without
/// conflating with a specific [`CarouselPauseCause`].
const MANUAL_PAUSE_BIT: u8 = 1 << 5;

#[inline]
const fn abs_f64(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & 0x7fff_ffff_ffff_ffff)
}

#[inline]
fn clamp_f64(x: f64, min: f64, max: f64) -> f64 {
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

#[inline]
fn normalize_zero(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x }
}

/// Computes the CSS `translate3d(x%, y%, 0)` percentage pair `(x, y)` for a
/// uniform-slide carousel track at `active_index`.
///
/// - Horizontal LTR shifts left: `(-100 * active_index, 0)`
/// - Horizontal RTL shifts right: `(+100 * active_index, 0)`
/// - Vertical shifts up: `(0, -100 * active_index)`
pub fn track_translate_percent(
    active_index: usize,
    orientation: CarouselOrientation,
    direction: Direction,
) -> (f64, f64) {
    let offset = (active_index as f64) * 100.0;
    match orientation {
        CarouselOrientation::Horizontal => match direction {
            Direction::Ltr => (normalize_zero(-offset), 0.0),
            Direction::Rtl => (normalize_zero(offset), 0.0),
        },
        CarouselOrientation::Vertical => (0.0, normalize_zero(-offset)),
    }
}

/// Groups slides into pages: `Count(n)` slides at a time (clamped to at least
/// 1), or with `Auto`, as many consecutive slides as fit inside `snapport`
/// (with 0.5px slack for sub-pixel measurements).
pub fn group_slides(
    slides: &[CarouselSlideBox],
    snapport: f64,
    per_move: CarouselSlidesPerMove,
) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    match per_move {
        CarouselSlidesPerMove::Count(count) => {
            let size = count.max(1);
            let mut index = 0;
            while index < slides.len() {
                let end = (index + size).min(slides.len());
                groups.push((index..end).collect());
                index += size;
            }
        }
        CarouselSlidesPerMove::Auto => {
            for (index, slide) in slides.iter().enumerate() {
                let fits = groups.last().and_then(|g| g.first()).is_some_and(|&first| {
                    let end = slide.start + slide.size;
                    end - slides[first].start <= snapport + 0.5
                });
                if fits {
                    if let Some(last) = groups.last_mut() {
                        last.push(index);
                    }
                } else {
                    groups.push(vec![index]);
                }
            }
        }
    }
    groups
}

/// Computes how far before the snapport's start edge a page's first slide sits
/// so the page lines up according to `align`.
pub fn align_offset(align: CarouselAlign, snapport: f64, size: f64) -> f64 {
    match align {
        CarouselAlign::Start => 0.0,
        CarouselAlign::Center => (snapport - size) / 2.0,
        CarouselAlign::End => snapport - size,
    }
}

/// Computes a carousel's resting pages from measured slide boxes.
///
/// Each page's position is clamped to `0.0..=max_scroll`, and adjacent pages
/// resting within `1.0` pixel of each other merge into one page.
pub fn carousel_pages(
    slides: &[CarouselSlideBox],
    snapport: f64,
    padding_start: f64,
    max_scroll: f64,
    align: CarouselAlign,
    per_move: CarouselSlidesPerMove,
) -> Vec<CarouselPage> {
    let max_scroll = if max_scroll > 0.0 { max_scroll } else { 0.0 };
    let mut pages: Vec<CarouselPage> = Vec::new();

    for group in group_slides(slides, snapport, per_move) {
        let Some(&first_idx) = group.first() else {
            continue;
        };
        let Some(&last_idx) = group.last() else {
            continue;
        };
        let first = slides[first_idx];
        let last = slides[last_idx];
        let group_size = last.start + last.size - first.start;
        let margin = align_offset(align, snapport, group_size);
        let position = clamp_f64(first.start - margin - padding_start, 0.0, max_scroll);

        if let Some(previous) = pages.last_mut() {
            if abs_f64(position - previous.position) < MERGE_DISTANCE {
                previous.slides.extend_from_slice(&group);
                continue;
            }
        }

        pages.push(CarouselPage {
            slides: group,
            position,
            leader: first_idx,
            margin,
        });
    }

    pages
}

/// Returns the index of the page resting nearest to `position`, or `None` when
/// `pages` is empty. Earlier pages win exact distance ties.
pub fn nearest_page(pages: &[CarouselPage], position: f64) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (index, page) in pages.iter().enumerate() {
        let distance = abs_f64(page.position - position);
        if best.is_none_or(|(_, best_dist)| distance < best_dist) {
            best = Some((index, distance));
        }
    }
    best.map(|(index, _)| index)
}

/// Reports whether a slide counts as in view at scroll `position` inside a
/// viewport of extent `viewport`: at least half of the slide is visible, or
/// (for slides larger than the viewport) it fills at least half of the
/// viewport, with 0.5px slack.
pub fn is_slide_in_view(slide: CarouselSlideBox, position: f64, viewport: f64) -> bool {
    if viewport <= 0.0 || slide.size <= 0.0 {
        return false;
    }
    let visible_end = (slide.start + slide.size).min(position + viewport);
    let visible_start = slide.start.max(position);
    let shown = visible_end - visible_start;
    let threshold = slide.size.min(viewport) / 2.0 - 0.5;
    shown >= threshold
}

/// Steps a 0-based page index by `delta` within `0..count`, wrapping around
/// when `loop_slides` is enabled or clamping to the ends otherwise.
pub fn step_page(current: usize, delta: isize, count: usize, loop_slides: bool) -> usize {
    if count == 0 {
        return 0;
    }
    let clamped = current.min(count - 1);
    if count == 1 || delta == 0 {
        return clamped;
    }
    if loop_slides {
        let count_i = count as isize;
        (clamped as isize + delta).rem_euclid(count_i) as usize
    } else {
        let next = clamped as isize + delta;
        if next < 0 {
            0
        } else if next as usize >= count {
            count - 1
        } else {
            next as usize
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselAction {
    ScrollPrev {
        reason: CarouselChangeReason,
    },
    ScrollNext {
        reason: CarouselChangeReason,
    },
    ScrollTo {
        index: usize,
        reason: CarouselChangeReason,
    },
    KeyDown {
        intent: CarouselKeyIntent,
    },
    IndicatorKeyDown {
        intent: CarouselKeyIntent,
    },
    SetSlideCount(usize),
    SetOptions(CarouselOptions),
    SetPlaying(bool),
    SetPlayingWithReason {
        playing: bool,
        reason: CarouselPlayingChangeReason,
    },
    TogglePlaying,
    FocusIn,
    SetPaused(bool),
    AddPauseCause(CarouselPauseCause),
    RemovePauseCause(CarouselPauseCause),
    SetDragging(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CarouselTransition {
    pub changed: bool,
    pub previous_index: usize,
    pub active_index: usize,
    pub reason: Option<CarouselChangeReason>,
    pub playing_changed: bool,
    pub playing_reason: Option<CarouselPlayingChangeReason>,
}

impl CarouselTransition {
    pub const fn unchanged(active_index: usize) -> Self {
        Self {
            changed: false,
            previous_index: active_index,
            active_index,
            reason: None,
            playing_changed: false,
            playing_reason: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CarouselState {
    pub active_index: usize,
    pub slide_count: usize,
    pub options: CarouselOptions,
    pub playing: bool,
    pub dragging: bool,
    pub pages: Vec<CarouselPage>,
    pub slide_boxes: Vec<CarouselSlideBox>,
    pub viewport_size: Option<f64>,
    pub max_scroll: Option<f64>,
    pub focused_slide: Option<usize>,
    pause_causes: u8,
    padding_start: f64,
}

impl Default for CarouselState {
    fn default() -> Self {
        Self::new(0, CarouselOptions::default())
    }
}

impl CarouselState {
    pub fn new(slide_count: usize, options: CarouselOptions) -> Self {
        let snap_count = compute_snap_count(slide_count, options.slides_per_move);
        let active_index = clamp_snap_index(options.start_index, snap_count);
        let playing = options.autoplay && !options.disabled && snap_count > 1;
        Self {
            active_index,
            slide_count,
            options,
            playing,
            dragging: false,
            pages: Vec::new(),
            slide_boxes: Vec::new(),
            viewport_size: None,
            max_scroll: None,
            focused_slide: None,
            pause_causes: 0,
            padding_start: 0.0,
        }
    }

    pub const fn parts() -> &'static [CarouselPart] {
        &CAROUSEL_PARTS
    }

    pub fn with_active_index(mut self, index: usize) -> Self {
        self.active_index = clamp_snap_index(index, self.snap_count());
        self
    }

    pub fn with_playing(mut self, playing: bool) -> Self {
        self.playing = playing && !self.options.disabled && self.snap_count() > 1;
        self
    }

    pub fn with_paused(mut self, paused: bool) -> Self {
        self.set_paused(paused);
        self
    }

    pub fn with_pause_cause(mut self, cause: CarouselPauseCause) -> Self {
        self.add_pause_cause(cause);
        self
    }

    pub fn with_dragging(mut self, dragging: bool) -> Self {
        self.set_dragging(dragging);
        self
    }

    pub fn with_focused_slide(mut self, slide: Option<usize>) -> Self {
        self.focused_slide = slide;
        self
    }

    pub const fn active_index(&self) -> usize {
        self.active_index
    }

    pub const fn selected_scroll_snap(&self) -> usize {
        self.active_index
    }

    pub const fn slide_count(&self) -> usize {
        self.slide_count
    }

    pub fn snap_count(&self) -> usize {
        if !self.pages.is_empty() {
            self.pages.len()
        } else {
            compute_snap_count(self.slide_count, self.options.slides_per_move)
        }
    }

    pub const fn options(&self) -> &CarouselOptions {
        &self.options
    }

    pub const fn orientation(&self) -> CarouselOrientation {
        self.options.orientation
    }

    pub const fn direction(&self) -> Direction {
        self.options.direction
    }

    pub const fn is_playing(&self) -> bool {
        self.playing
    }

    pub const fn is_paused(&self) -> bool {
        self.pause_causes != 0
    }

    pub const fn has_pause_cause(&self, cause: CarouselPauseCause) -> bool {
        (self.pause_causes & cause.bit()) != 0
    }

    pub const fn pause_cause_mask(&self) -> u8 {
        self.pause_causes
    }

    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub const fn is_disabled(&self) -> bool {
        self.options.disabled
    }

    pub fn has_measured_layout(&self) -> bool {
        !self.pages.is_empty()
    }

    pub fn pages(&self) -> &[CarouselPage] {
        &self.pages
    }

    pub fn slide_boxes(&self) -> &[CarouselSlideBox] {
        &self.slide_boxes
    }

    pub const fn viewport_size(&self) -> Option<f64> {
        self.viewport_size
    }

    pub const fn max_scroll(&self) -> Option<f64> {
        self.max_scroll
    }

    pub const fn focused_slide(&self) -> Option<usize> {
        self.focused_slide
    }

    /// Stores a measured slide layout and computes resting pages using
    /// `self.options.align` and `self.options.slides_per_move`, clamping
    /// `active_index` to the resulting page count.
    pub fn set_layout(
        &mut self,
        slide_boxes: Vec<CarouselSlideBox>,
        viewport_size: f64,
        padding_start: f64,
        max_scroll: f64,
    ) -> CarouselTransition {
        let previous_index = self.active_index;
        let was_playing = self.playing;
        let viewport_size = if viewport_size.is_finite() && viewport_size > 0.0 {
            viewport_size
        } else {
            0.0
        };
        let padding_start = if padding_start.is_finite() && padding_start > 0.0 {
            padding_start
        } else {
            0.0
        };
        let max_scroll = if max_scroll.is_finite() && max_scroll > 0.0 {
            max_scroll
        } else {
            0.0
        };
        let snapport = (viewport_size - padding_start).max(0.0);

        self.slide_count = slide_boxes.len();
        self.pages = carousel_pages(
            &slide_boxes,
            snapport,
            padding_start,
            max_scroll,
            self.options.align,
            self.options.slides_per_move,
        );
        self.slide_boxes = slide_boxes;
        self.viewport_size = Some(viewport_size);
        self.max_scroll = Some(max_scroll);
        self.padding_start = padding_start;

        let count = self.snap_count();
        self.active_index = clamp_snap_index(self.active_index, count);
        if self.focused_slide.is_some_and(|i| i >= self.slide_count) {
            self.focused_slide = None;
        }
        if count <= 1 {
            self.playing = false;
        }

        let changed = self.active_index != previous_index;
        let playing_changed = self.playing != was_playing;
        CarouselTransition {
            changed,
            previous_index,
            active_index: self.active_index,
            reason: changed.then_some(CarouselChangeReason::ContentResize),
            playing_changed,
            playing_reason: playing_changed.then_some(CarouselPlayingChangeReason::Imperative),
        }
    }

    /// Clears any measured layout and falls back to uniform slide math.
    pub fn clear_layout(&mut self) {
        self.pages.clear();
        self.slide_boxes.clear();
        self.viewport_size = None;
        self.max_scroll = None;
        self.padding_start = 0.0;
        let count = self.snap_count();
        self.active_index = clamp_snap_index(self.active_index, count);
        if count <= 1 {
            self.playing = false;
        }
    }

    /// Records the slide currently holding focus so it remains exempt from
    /// `inert` and `aria-hidden="true"` until focus leaves it.
    pub fn set_focused_slide(&mut self, slide: Option<usize>) {
        self.focused_slide = slide;
    }

    /// Returns the normalized `[0.0..=1.0]` scroll snap positions for every
    /// snap point in the carousel.
    pub fn scroll_snap_list(&self) -> Vec<f64> {
        if !self.pages.is_empty() {
            let count = self.pages.len();
            if count == 1 {
                return vec![0.0];
            }
            if let Some(max_scroll) = self.max_scroll {
                if max_scroll > 0.0 {
                    return self
                        .pages
                        .iter()
                        .map(|page| clamp_f64(page.position / max_scroll, 0.0, 1.0))
                        .collect();
                }
            }
            let denom = (count - 1) as f64;
            return (0..count).map(|i| (i as f64) / denom).collect();
        }

        let count = self.snap_count();
        match count {
            0 => Vec::new(),
            1 => vec![0.0],
            n => {
                let denom = (n - 1) as f64;
                (0..n).map(|i| (i as f64) / denom).collect()
            }
        }
    }

    pub fn can_scroll_prev(&self) -> bool {
        let count = self.snap_count();
        if self.options.disabled || count <= 1 {
            return false;
        }
        self.options.loop_slides || self.active_index > 0
    }

    pub fn can_scroll_next(&self) -> bool {
        let count = self.snap_count();
        if self.options.disabled || count <= 1 {
            return false;
        }
        self.options.loop_slides || self.active_index + 1 < count
    }

    /// Normalized progress from `0.0` (first snap) to `1.0` (last snap).
    pub fn progress(&self) -> f64 {
        let count = self.snap_count();
        if count <= 1 {
            return 0.0;
        }
        if !self.pages.is_empty() {
            if let (Some(page), Some(max_scroll)) =
                (self.pages.get(self.active_index), self.max_scroll)
            {
                if max_scroll > 0.0 {
                    return clamp_f64(page.position / max_scroll, 0.0, 1.0);
                }
            }
        }
        clamp_f64((self.active_index as f64) / ((count - 1) as f64), 0.0, 1.0)
    }

    /// Returns the zero-based slide indices belonging to `page_index`, using
    /// measured `pages` when present or uniform `slides_per_move` grouping.
    pub fn page_slides(&self, page_index: usize) -> Vec<usize> {
        if !self.pages.is_empty() {
            return self
                .pages
                .get(page_index)
                .map(|page| page.slides.clone())
                .unwrap_or_default();
        }
        if self.slide_count == 0 {
            return Vec::new();
        }
        let step = self.options.slides_per_move.fixed_step().unwrap_or(1);
        let start = page_index.saturating_mul(step);
        if start >= self.slide_count {
            return Vec::new();
        }
        let end = (start + step).min(self.slide_count);
        (start..end).collect()
    }

    /// Returns the `(x_px, y_px)` track translation in pixels when a measured
    /// layout is present, or `None` when operating in uniform fallback mode.
    pub fn track_translate_px(&self) -> Option<(f64, f64)> {
        if self.pages.is_empty() {
            return None;
        }
        let pos = self
            .pages
            .get(self.active_index)
            .map(|page| page.position)
            .unwrap_or(0.0);
        let pair = match self.options.orientation {
            CarouselOrientation::Horizontal => match self.options.direction {
                Direction::Ltr => (normalize_zero(-pos), 0.0),
                Direction::Rtl => (normalize_zero(pos), 0.0),
            },
            CarouselOrientation::Vertical => (0.0, normalize_zero(-pos)),
        };
        Some(pair)
    }

    /// Returns the `(x_percent, y_percent)` track translation for the current
    /// active snap, orientation, and reading direction.
    ///
    /// When measured `pages` and a positive `viewport_size` are present,
    /// percentages are derived from `page.position / viewport_size * 100.0`.
    /// Otherwise, uniform fallback shifts by `active_index * step * 100.0`,
    /// clamped cleanly to `(slide_count - 1) * 100.0`.
    pub fn track_translate_percent(&self) -> (f64, f64) {
        if !self.pages.is_empty() {
            if let Some(viewport_size) = self.viewport_size {
                if viewport_size > 0.0 {
                    let pos = self
                        .pages
                        .get(self.active_index)
                        .map(|page| page.position)
                        .unwrap_or(0.0);
                    let offset = (pos / viewport_size) * 100.0;
                    return match self.options.orientation {
                        CarouselOrientation::Horizontal => match self.options.direction {
                            Direction::Ltr => (normalize_zero(-offset), 0.0),
                            Direction::Rtl => (normalize_zero(offset), 0.0),
                        },
                        CarouselOrientation::Vertical => (0.0, normalize_zero(-offset)),
                    };
                }
            }
        }

        let step = self.options.slides_per_move.fixed_step().unwrap_or(1);
        let raw_offset = (self.active_index.saturating_mul(step) as f64) * 100.0;
        let offset = if self.slide_count == 0 {
            0.0
        } else {
            let max_offset = (self.slide_count.saturating_sub(1) as f64) * 100.0;
            clamp_f64(raw_offset, 0.0, max_offset)
        };
        match self.options.orientation {
            CarouselOrientation::Horizontal => match self.options.direction {
                Direction::Ltr => (normalize_zero(-offset), 0.0),
                Direction::Rtl => (normalize_zero(offset), 0.0),
            },
            CarouselOrientation::Vertical => (0.0, normalize_zero(-offset)),
        }
    }

    /// Formats the current track translation as a CSS `translate3d(...)` value.
    pub fn track_transform_css(&self) -> String {
        if let Some((x, y)) = self.track_translate_px() {
            format!("translate3d({x}px, {y}px, 0)")
        } else {
            let (x, y) = self.track_translate_percent();
            format!("translate3d({x}%, {y}%, 0)")
        }
    }

    /// Reports whether slide `slide_index` belongs to the active snap page.
    pub fn is_slide_active(&self, slide_index: usize) -> bool {
        if slide_index >= self.slide_count || self.snap_count() == 0 {
            return false;
        }
        if !self.pages.is_empty() {
            return self
                .pages
                .get(self.active_index)
                .is_some_and(|page| page.slides.contains(&slide_index));
        }
        let step = self.options.slides_per_move.fixed_step().unwrap_or(1);
        let start = self.active_index.saturating_mul(step);
        slide_index >= start && slide_index < start.saturating_add(step)
    }

    /// Reports whether slide `slide_index` is in view at the active page,
    /// using measured geometry when available or falling back to
    /// [`Self::is_slide_active`].
    pub fn is_slide_in_view(&self, slide_index: usize) -> bool {
        if slide_index >= self.slide_count || self.snap_count() == 0 {
            return false;
        }
        if !self.pages.is_empty() {
            if let (Some(&slide), Some(page), Some(viewport)) = (
                self.slide_boxes.get(slide_index),
                self.pages.get(self.active_index),
                self.viewport_size,
            ) {
                return is_slide_in_view(slide, page.position, viewport);
            }
        }
        self.is_slide_active(slide_index)
    }

    pub fn scroll_prev(&mut self) -> CarouselTransition {
        self.apply(CarouselAction::ScrollPrev {
            reason: CarouselChangeReason::PreviousPress,
        })
    }

    pub fn scroll_next(&mut self) -> CarouselTransition {
        self.apply(CarouselAction::ScrollNext {
            reason: CarouselChangeReason::NextPress,
        })
    }

    pub fn scroll_to(&mut self, index: usize) -> CarouselTransition {
        self.scroll_to_with_reason(index, CarouselChangeReason::Imperative)
    }

    pub fn scroll_to_with_reason(
        &mut self,
        index: usize,
        reason: CarouselChangeReason,
    ) -> CarouselTransition {
        self.apply(CarouselAction::ScrollTo { index, reason })
    }

    pub fn handle_key_intent(&mut self, intent: CarouselKeyIntent) -> CarouselTransition {
        self.apply(CarouselAction::KeyDown { intent })
    }

    pub fn handle_key(&mut self, key: &str) -> CarouselTransition {
        match CarouselKeyIntent::from_key(key, self.options.orientation, self.options.direction) {
            Some(intent) => self.handle_key_intent(intent),
            None => CarouselTransition::unchanged(self.active_index),
        }
    }

    pub fn handle_nav_key(&mut self, key: NavKey, modifiers: KeyModifiers) -> CarouselTransition {
        match CarouselKeyIntent::from_nav_key(
            key,
            modifiers,
            self.options.orientation,
            self.options.direction,
        ) {
            Some(intent) => self.handle_key_intent(intent),
            None => CarouselTransition::unchanged(self.active_index),
        }
    }

    pub fn handle_indicator_key_intent(&mut self, intent: CarouselKeyIntent) -> CarouselTransition {
        self.apply(CarouselAction::IndicatorKeyDown { intent })
    }

    pub fn handle_indicator_key(&mut self, key: &str) -> CarouselTransition {
        match CarouselKeyIntent::from_indicator_key(key, self.options.direction) {
            Some(intent) => self.handle_indicator_key_intent(intent),
            None => CarouselTransition::unchanged(self.active_index),
        }
    }

    pub fn handle_indicator_nav_key(
        &mut self,
        key: NavKey,
        modifiers: KeyModifiers,
    ) -> CarouselTransition {
        match CarouselKeyIntent::from_indicator_nav_key(key, modifiers, self.options.direction) {
            Some(intent) => self.handle_indicator_key_intent(intent),
            None => CarouselTransition::unchanged(self.active_index),
        }
    }

    pub fn set_slide_count(&mut self, slide_count: usize) -> CarouselTransition {
        self.apply(CarouselAction::SetSlideCount(slide_count))
    }

    pub fn set_options(&mut self, options: CarouselOptions) -> CarouselTransition {
        self.apply(CarouselAction::SetOptions(options))
    }

    pub fn set_playing(&mut self, playing: bool) -> CarouselTransition {
        self.apply(CarouselAction::SetPlaying(playing))
    }

    pub fn set_playing_with_reason(
        &mut self,
        playing: bool,
        reason: CarouselPlayingChangeReason,
    ) -> CarouselTransition {
        self.apply(CarouselAction::SetPlayingWithReason { playing, reason })
    }

    pub fn toggle_playing(&mut self) -> CarouselTransition {
        self.apply(CarouselAction::TogglePlaying)
    }

    pub fn handle_focus_in(&mut self) -> CarouselTransition {
        self.apply(CarouselAction::FocusIn)
    }

    pub fn set_paused(&mut self, paused: bool) {
        let _ = self.apply(CarouselAction::SetPaused(paused));
    }

    pub fn add_pause_cause(&mut self, cause: CarouselPauseCause) {
        let _ = self.apply(CarouselAction::AddPauseCause(cause));
    }

    pub fn remove_pause_cause(&mut self, cause: CarouselPauseCause) {
        let _ = self.apply(CarouselAction::RemovePauseCause(cause));
    }

    pub fn set_pause_cause(&mut self, cause: CarouselPauseCause, active: bool) {
        if active {
            self.add_pause_cause(cause);
        } else {
            self.remove_pause_cause(cause);
        }
    }

    pub fn clear_pause_causes(&mut self) {
        self.pause_causes = 0;
    }

    pub fn set_dragging(&mut self, dragging: bool) {
        let _ = self.apply(CarouselAction::SetDragging(dragging));
    }

    pub fn apply(&mut self, action: CarouselAction) -> CarouselTransition {
        match action {
            CarouselAction::ScrollPrev { reason } => {
                if self.options.disabled || self.snap_count() == 0 {
                    return CarouselTransition::unchanged(self.active_index);
                }
                let target = step_page(
                    self.active_index,
                    -1,
                    self.snap_count(),
                    self.options.loop_slides,
                );
                self.commit_index(target, reason)
            }
            CarouselAction::ScrollNext { reason } => {
                if self.options.disabled || self.snap_count() == 0 {
                    return CarouselTransition::unchanged(self.active_index);
                }
                let should_loop =
                    self.options.loop_slides || matches!(reason, CarouselChangeReason::Timeout);
                let target = step_page(self.active_index, 1, self.snap_count(), should_loop);
                self.commit_index(target, reason)
            }
            CarouselAction::ScrollTo { index, reason } => {
                if self.options.disabled || self.snap_count() == 0 {
                    return CarouselTransition::unchanged(self.active_index);
                }
                let target = if self.options.loop_slides {
                    index % self.snap_count()
                } else {
                    clamp_snap_index(index, self.snap_count())
                };
                self.commit_index(target, reason)
            }
            CarouselAction::KeyDown { intent } => {
                if self.options.disabled || self.snap_count() == 0 {
                    return CarouselTransition::unchanged(self.active_index);
                }
                let count = self.snap_count();
                let target = match intent {
                    CarouselKeyIntent::Previous => {
                        step_page(self.active_index, -1, count, self.options.loop_slides)
                    }
                    CarouselKeyIntent::Next => {
                        step_page(self.active_index, 1, count, self.options.loop_slides)
                    }
                    CarouselKeyIntent::First => 0,
                    CarouselKeyIntent::Last => count - 1,
                };
                self.commit_index(target, CarouselChangeReason::ListNavigation)
            }
            CarouselAction::IndicatorKeyDown { intent } => {
                if self.options.disabled || self.snap_count() == 0 {
                    return CarouselTransition::unchanged(self.active_index);
                }
                let count = self.snap_count();
                let target = match intent {
                    CarouselKeyIntent::Previous => step_page(self.active_index, -1, count, true),
                    CarouselKeyIntent::Next => step_page(self.active_index, 1, count, true),
                    CarouselKeyIntent::First => 0,
                    CarouselKeyIntent::Last => count - 1,
                };
                self.commit_index(target, CarouselChangeReason::ListNavigation)
            }
            CarouselAction::SetSlideCount(slide_count) => {
                let previous_index = self.active_index;
                let was_playing = self.playing;
                if !self.slide_boxes.is_empty() && slide_count != self.slide_boxes.len() {
                    self.pages.clear();
                    self.slide_boxes.clear();
                    self.viewport_size = None;
                    self.max_scroll = None;
                    self.padding_start = 0.0;
                }
                self.slide_count = slide_count;
                let count = self.snap_count();
                self.active_index = clamp_snap_index(self.active_index, count);
                if self.focused_slide.is_some_and(|i| i >= self.slide_count) {
                    self.focused_slide = None;
                }
                if count <= 1 {
                    self.playing = false;
                }
                let changed = self.active_index != previous_index;
                let playing_changed = self.playing != was_playing;
                CarouselTransition {
                    changed,
                    previous_index,
                    active_index: self.active_index,
                    reason: changed.then_some(CarouselChangeReason::ContentResize),
                    playing_changed,
                    playing_reason: playing_changed
                        .then_some(CarouselPlayingChangeReason::Imperative),
                }
            }
            CarouselAction::SetOptions(options) => {
                let previous_index = self.active_index;
                let was_playing = self.playing;
                self.options = options;
                if self.options.disabled {
                    self.dragging = false;
                    self.pause_causes &=
                        !(CarouselPauseCause::Touch.bit() | CarouselPauseCause::Drag.bit());
                }
                if !self.slide_boxes.is_empty() {
                    if let (Some(viewport_size), Some(max_scroll)) =
                        (self.viewport_size, self.max_scroll)
                    {
                        let snapport = (viewport_size - self.padding_start).max(0.0);
                        self.pages = carousel_pages(
                            &self.slide_boxes,
                            snapport,
                            self.padding_start,
                            max_scroll,
                            self.options.align,
                            self.options.slides_per_move,
                        );
                    }
                }
                let count = self.snap_count();
                self.active_index = clamp_snap_index(self.active_index, count);
                if self.options.disabled || count <= 1 {
                    self.playing = false;
                }
                let changed = self.active_index != previous_index;
                let playing_changed = self.playing != was_playing;
                CarouselTransition {
                    changed,
                    previous_index,
                    active_index: self.active_index,
                    reason: changed.then_some(CarouselChangeReason::ContentResize),
                    playing_changed,
                    playing_reason: playing_changed
                        .then_some(CarouselPlayingChangeReason::Imperative),
                }
            }
            CarouselAction::SetPlaying(playing) => {
                self.apply(CarouselAction::SetPlayingWithReason {
                    playing,
                    reason: CarouselPlayingChangeReason::Imperative,
                })
            }
            CarouselAction::SetPlayingWithReason { playing, reason } => {
                let was_playing = self.playing;
                self.playing = playing && !self.options.disabled && self.snap_count() > 1;
                let playing_changed = self.playing != was_playing;
                CarouselTransition {
                    changed: false,
                    previous_index: self.active_index,
                    active_index: self.active_index,
                    reason: None,
                    playing_changed,
                    playing_reason: playing_changed.then_some(reason),
                }
            }
            CarouselAction::TogglePlaying => {
                let next = !self.playing;
                self.apply(CarouselAction::SetPlayingWithReason {
                    playing: next,
                    reason: CarouselPlayingChangeReason::TogglePress,
                })
            }
            CarouselAction::FocusIn => {
                if self.playing && !self.options.disabled {
                    self.apply(CarouselAction::SetPlayingWithReason {
                        playing: false,
                        reason: CarouselPlayingChangeReason::FocusIn,
                    })
                } else {
                    CarouselTransition::unchanged(self.active_index)
                }
            }
            CarouselAction::SetPaused(paused) => {
                if paused {
                    self.pause_causes |= MANUAL_PAUSE_BIT;
                } else {
                    self.pause_causes = 0;
                }
                CarouselTransition::unchanged(self.active_index)
            }
            CarouselAction::AddPauseCause(cause) => {
                self.pause_causes |= cause.bit();
                CarouselTransition::unchanged(self.active_index)
            }
            CarouselAction::RemovePauseCause(cause) => {
                self.pause_causes &= !cause.bit();
                CarouselTransition::unchanged(self.active_index)
            }
            CarouselAction::SetDragging(dragging) => {
                self.dragging = dragging;
                if dragging {
                    self.pause_causes |= CarouselPauseCause::Drag.bit();
                } else {
                    self.pause_causes &= !CarouselPauseCause::Drag.bit();
                }
                CarouselTransition::unchanged(self.active_index)
            }
        }
    }

    fn commit_index(&mut self, target: usize, reason: CarouselChangeReason) -> CarouselTransition {
        let previous_index = self.active_index;
        let was_playing = self.playing;
        let changed = target != previous_index;
        if changed {
            self.active_index = target;
        }
        if reason.stops_autoplay() && self.playing {
            self.playing = false;
        }
        let playing_changed = self.playing != was_playing;
        CarouselTransition {
            changed,
            previous_index,
            active_index: self.active_index,
            reason: changed.then_some(reason),
            playing_changed,
            playing_reason: playing_changed.then_some(CarouselPlayingChangeReason::UserNavigation),
        }
    }

    pub fn root_attrs(&self, relationships: &CarouselRelationships) -> CarouselRootAttrs {
        CarouselRootAttrs::from_state(self, relationships)
    }

    pub fn viewport_attrs(&self, relationships: &CarouselRelationships) -> CarouselViewportAttrs {
        CarouselViewportAttrs::from_state(self, relationships)
    }

    pub fn content_attrs(&self, relationships: &CarouselRelationships) -> CarouselContentAttrs {
        CarouselContentAttrs::from_state(self, relationships)
    }

    pub fn item_attrs(
        &self,
        relationships: &CarouselRelationships,
        index: usize,
        in_view: bool,
    ) -> CarouselItemAttrs {
        CarouselItemAttrs::from_state(self, relationships, index, in_view)
    }

    pub fn previous_attrs(&self, relationships: &CarouselRelationships) -> CarouselStepAttrs {
        CarouselStepAttrs::previous(self, relationships)
    }

    pub fn next_attrs(&self, relationships: &CarouselRelationships) -> CarouselStepAttrs {
        CarouselStepAttrs::next(self, relationships)
    }

    pub fn indicator_group_attrs(
        &self,
        relationships: &CarouselRelationships,
    ) -> CarouselIndicatorGroupAttrs {
        CarouselIndicatorGroupAttrs::from_state(self, relationships)
    }

    pub fn indicator_attrs(
        &self,
        relationships: &CarouselRelationships,
        index: usize,
    ) -> CarouselIndicatorAttrs {
        CarouselIndicatorAttrs::from_state(self, relationships, index)
    }

    pub fn play_toggle_attrs(
        &self,
        relationships: &CarouselRelationships,
    ) -> CarouselPlayToggleAttrs {
        CarouselPlayToggleAttrs::from_state(self, relationships)
    }
}

const fn compute_snap_count(slide_count: usize, per_move: CarouselSlidesPerMove) -> usize {
    if slide_count == 0 {
        return 0;
    }
    match per_move.fixed_step() {
        Some(step) => slide_count.div_ceil(step),
        None => slide_count,
    }
}

const fn clamp_snap_index(index: usize, snap_count: usize) -> usize {
    if snap_count == 0 {
        0
    } else if index >= snap_count {
        snap_count - 1
    } else {
        index
    }
}
