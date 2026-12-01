use alloc::{format, string::String, vec, vec::Vec};

use crate::foundation::shared::Direction;

use super::{
    attrs::{
        CarouselContentAttrs, CarouselIndicatorAttrs, CarouselIndicatorGroupAttrs,
        CarouselItemAttrs, CarouselRootAttrs, CarouselStepAttrs, CarouselViewportAttrs,
    },
    relationships::CarouselRelationships,
    types::{
        CAROUSEL_PARTS, CarouselAlign, CarouselChangeReason, CarouselKeyIntent, CarouselOptions,
        CarouselOrientation, CarouselPage, CarouselPart, CarouselSlideBox, CarouselSlidesPerMove,
    },
};

/// Pages closer than this distance (in axis pixels) share one scroll position
/// and merge into a single page.
const MERGE_DISTANCE: f64 = 1.0;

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
    SetSlideCount(usize),
    SetOptions(CarouselOptions),
    SetPlaying(bool),
    TogglePlaying,
    SetPaused(bool),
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
}

impl CarouselTransition {
    const fn unchanged(active_index: usize) -> Self {
        Self {
            changed: false,
            previous_index: active_index,
            active_index,
            reason: None,
            playing_changed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CarouselState {
    pub active_index: usize,
    pub slide_count: usize,
    pub options: CarouselOptions,
    pub playing: bool,
    pub paused: bool,
    pub dragging: bool,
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
            paused: false,
            dragging: false,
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

    pub const fn with_paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    pub const fn with_dragging(mut self, dragging: bool) -> Self {
        self.dragging = dragging;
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

    pub const fn snap_count(&self) -> usize {
        compute_snap_count(self.slide_count, self.options.slides_per_move)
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
        self.paused
    }

    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub const fn is_disabled(&self) -> bool {
        self.options.disabled
    }

    /// Returns the normalized `[0.0..=1.0]` scroll snap positions for every
    /// snap point in the carousel.
    pub fn scroll_snap_list(&self) -> Vec<f64> {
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

    pub const fn can_scroll_prev(&self) -> bool {
        let count = self.snap_count();
        if self.options.disabled || count <= 1 {
            return false;
        }
        self.options.loop_slides || self.active_index > 0
    }

    pub const fn can_scroll_next(&self) -> bool {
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
        clamp_f64((self.active_index as f64) / ((count - 1) as f64), 0.0, 1.0)
    }

    /// Returns the `(x_percent, y_percent)` track translation for the current
    /// active snap, orientation, and reading direction.
    pub fn track_translate_percent(&self) -> (f64, f64) {
        track_translate_percent(
            self.active_index,
            self.options.orientation,
            self.options.direction,
        )
    }

    /// Formats the current track translation as a CSS `translate3d(...)` value.
    pub fn track_transform_css(&self) -> String {
        let (x, y) = self.track_translate_percent();
        format!("translate3d({x}%, {y}%, 0)")
    }

    /// Reports whether slide `slide_index` belongs to the active snap page.
    pub const fn is_slide_active(&self, slide_index: usize) -> bool {
        if slide_index >= self.slide_count || self.snap_count() == 0 {
            return false;
        }
        let step = match self.options.slides_per_move.fixed_step() {
            Some(step) => step,
            None => 1,
        };
        let start = self.active_index * step;
        slide_index >= start && slide_index < start + step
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

    pub fn set_slide_count(&mut self, slide_count: usize) -> CarouselTransition {
        self.apply(CarouselAction::SetSlideCount(slide_count))
    }

    pub fn set_options(&mut self, options: CarouselOptions) -> CarouselTransition {
        self.apply(CarouselAction::SetOptions(options))
    }

    pub fn set_playing(&mut self, playing: bool) -> CarouselTransition {
        self.apply(CarouselAction::SetPlaying(playing))
    }

    pub fn toggle_playing(&mut self) -> CarouselTransition {
        self.apply(CarouselAction::TogglePlaying)
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn set_dragging(&mut self, dragging: bool) {
        self.dragging = dragging;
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
                let target = step_page(
                    self.active_index,
                    1,
                    self.snap_count(),
                    self.options.loop_slides,
                );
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
            CarouselAction::SetSlideCount(slide_count) => {
                let previous_index = self.active_index;
                let was_playing = self.playing;
                self.slide_count = slide_count;
                let count = self.snap_count();
                self.active_index = clamp_snap_index(self.active_index, count);
                if count <= 1 {
                    self.playing = false;
                }
                let changed = self.active_index != previous_index;
                CarouselTransition {
                    changed,
                    previous_index,
                    active_index: self.active_index,
                    reason: changed.then_some(CarouselChangeReason::ContentResize),
                    playing_changed: self.playing != was_playing,
                }
            }
            CarouselAction::SetOptions(options) => {
                let previous_index = self.active_index;
                let was_playing = self.playing;
                self.options = options;
                let count = self.snap_count();
                self.active_index = clamp_snap_index(self.active_index, count);
                if self.options.disabled || count <= 1 {
                    self.playing = false;
                }
                let changed = self.active_index != previous_index;
                CarouselTransition {
                    changed,
                    previous_index,
                    active_index: self.active_index,
                    reason: changed.then_some(CarouselChangeReason::ContentResize),
                    playing_changed: self.playing != was_playing,
                }
            }
            CarouselAction::SetPlaying(playing) => {
                let was_playing = self.playing;
                self.playing = playing && !self.options.disabled && self.snap_count() > 1;
                CarouselTransition {
                    changed: false,
                    previous_index: self.active_index,
                    active_index: self.active_index,
                    reason: None,
                    playing_changed: self.playing != was_playing,
                }
            }
            CarouselAction::TogglePlaying => {
                let next = !self.playing;
                self.apply(CarouselAction::SetPlaying(next))
            }
            CarouselAction::SetPaused(paused) => {
                self.paused = paused;
                CarouselTransition::unchanged(self.active_index)
            }
            CarouselAction::SetDragging(dragging) => {
                self.dragging = dragging;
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
        CarouselTransition {
            changed,
            previous_index,
            active_index: self.active_index,
            reason: changed.then_some(reason),
            playing_changed: self.playing != was_playing,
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
