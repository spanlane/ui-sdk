//! Safe pointer grace area geometry calculations.
//!
//! Provides headless, pure-Rust geometry primitives for computing pointer grace areas
//! (safe corridors) between triggers and floating overlays (e.g., tooltips, popovers, hover cards).
//! Contains zero host dependencies or DOM assumptions.

use alloc::vec::Vec;
use core::cmp::Ordering;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::floating::Rect;

/// A 2D point in screen coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// A 2D axis-aligned bounding rectangle in screen coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rect2D {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect2D {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn left(&self) -> f64 {
        self.x
    }

    pub fn top(&self) -> f64 {
        self.y
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    /// Returns the 4 corners of the rectangle: [top-left, top-right, bottom-right, bottom-left].
    pub fn corners(&self) -> [Point2D; 4] {
        [
            Point2D::new(self.left(), self.top()),
            Point2D::new(self.right(), self.top()),
            Point2D::new(self.right(), self.bottom()),
            Point2D::new(self.left(), self.bottom()),
        ]
    }

    /// Checks if a point lies within or on the boundary of the rectangle.
    pub fn contains_point(&self, point: Point2D) -> bool {
        point.x >= self.left()
            && point.x <= self.right()
            && point.y >= self.top()
            && point.y <= self.bottom()
    }
}

impl From<Rect> for Rect2D {
    fn from(rect: Rect) -> Self {
        Self::new(
            rect.x() as f64,
            rect.y() as f64,
            rect.width() as f64,
            rect.height() as f64,
        )
    }
}

/// The cardinal side of a rectangle through which a pointer exited.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CardinalSide {
    Top,
    Bottom,
    Left,
    Right,
}

impl CardinalSide {
    #[inline]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// Default padding applied to the pointer exit point when creating a grace area.
pub const DEFAULT_GRACE_PADDING: f64 = 5.0;

/// Minimum monotonic pointer movement in pixels required to re-arm a submenu hover corridor timer.
pub const SUBMENU_INTENT_MIN_PROGRESS_PX: f64 = 1.0;

/// Minimum cursor speed (`px/ms`) required to keep a non-trough polygonal corridor alive.
/// Moving slower than `0.1 px/ms` outside the axis-aligned trough closes the overlay promptly.
pub const GRACE_MIN_VELOCITY_PX_PER_MS: f64 = 0.1;

/// Default cross-axis buffer (in pixels) applied around the axis-aligned rectangular trough.
pub const DEFAULT_GRACE_TROUGH_BUFFER_PX: f64 = 1.0;

/// Classification of a live pointer coordinate relative to an active [`GraceTransit`] corridor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum GraceTransitStatus {
    InTransit,
    ReachedTarget,
    ExitedCorridor,
}

/// Returns which cardinal side of `from` the `to` rectangle lies on when separated,
/// or `None` if the rectangles overlap on both axes.
pub fn target_relative_side(from: &Rect2D, to: &Rect2D) -> Option<CardinalSide> {
    if to.top() >= from.bottom() {
        Some(CardinalSide::Bottom)
    } else if to.bottom() <= from.top() {
        Some(CardinalSide::Top)
    } else if to.left() >= from.right() {
        Some(CardinalSide::Right)
    } else if to.right() <= from.left() {
        Some(CardinalSide::Left)
    } else {
        None
    }
}

/// Returns `true` when `point` has crossed past the far side of `from_rect` directly opposite
/// to `to_rect` (indicating the user exited away from the floating target).
pub fn is_on_opposite_side(point: Point2D, from_rect: &Rect2D, to_rect: &Rect2D) -> bool {
    match target_relative_side(from_rect, to_rect) {
        Some(CardinalSide::Bottom) => point.y < from_rect.top(),
        Some(CardinalSide::Top) => point.y > from_rect.bottom(),
        Some(CardinalSide::Right) => point.x < from_rect.left(),
        Some(CardinalSide::Left) => point.x > from_rect.right(),
        None => false,
    }
}

/// Computes the axis-aligned rectangular trough bridging the gap between `from_rect` and
/// `to_rect` along their separation axis, padded on the cross-axis by `buffer_px`.
pub fn axis_aligned_trough(
    from_rect: &Rect2D,
    to_rect: &Rect2D,
    buffer_px: f64,
) -> Option<Rect2D> {
    let buffer = buffer_px.max(0.0);
    match target_relative_side(from_rect, to_rect)? {
        CardinalSide::Bottom => {
            let x = from_rect.left().min(to_rect.left()) - buffer;
            let right = from_rect.right().max(to_rect.right()) + buffer;
            let y = from_rect.bottom();
            let height = (to_rect.top() - from_rect.bottom()).max(0.0);
            Some(Rect2D::new(x, y, (right - x).max(0.0), height))
        }
        CardinalSide::Top => {
            let x = from_rect.left().min(to_rect.left()) - buffer;
            let right = from_rect.right().max(to_rect.right()) + buffer;
            let y = to_rect.bottom();
            let height = (from_rect.top() - to_rect.bottom()).max(0.0);
            Some(Rect2D::new(x, y, (right - x).max(0.0), height))
        }
        CardinalSide::Right => {
            let x = from_rect.right();
            let width = (to_rect.left() - from_rect.right()).max(0.0);
            let y = from_rect.top().min(to_rect.top()) - buffer;
            let bottom = from_rect.bottom().max(to_rect.bottom()) + buffer;
            Some(Rect2D::new(x, y, width, (bottom - y).max(0.0)))
        }
        CardinalSide::Left => {
            let x = to_rect.right();
            let width = (from_rect.left() - to_rect.right()).max(0.0);
            let y = from_rect.top().min(to_rect.top()) - buffer;
            let bottom = from_rect.bottom().max(to_rect.bottom()) + buffer;
            Some(Rect2D::new(x, y, width, (bottom - y).max(0.0)))
        }
    }
}

/// Unified pure pointer grace corridor tracking transit between a source and target rect
/// (shared by `HoverCard`, `Tooltip`, and `Menu` submenus).
#[derive(Clone, Debug, PartialEq)]
pub struct GraceTransit {
    pub exit_point: Point2D,
    pub from_rect: Rect2D,
    pub to_rect: Rect2D,
    pub corridor: Vec<Point2D>,
    has_landed: bool,
    last_sample: Option<(Point2D, f64)>,
    trough_buffer_px: f64,
}

impl GraceTransit {
    /// Constructs a grace corridor from `from_rect` to `to_rect`.
    ///
    /// When `clamp_exit_point` is `true` (e.g. `HoverCard`), clamps `exit_point` onto `from_rect`'s
    /// boundary before computing the convex-hull corridor.
    pub fn new(
        exit_point: Point2D,
        from_rect: Rect2D,
        to_rect: Rect2D,
        padding: Option<f64>,
        clamp_exit_point: bool,
    ) -> Self {
        let resolved_exit = if clamp_exit_point {
            Point2D::new(
                exit_point.x.clamp(from_rect.left(), from_rect.right()),
                exit_point.y.clamp(from_rect.top(), from_rect.bottom()),
            )
        } else {
            exit_point
        };
        let corridor = create_grace_area(resolved_exit, &from_rect, &to_rect, padding);
        Self {
            exit_point: resolved_exit,
            from_rect,
            to_rect,
            corridor,
            has_landed: false,
            last_sample: None,
            trough_buffer_px: DEFAULT_GRACE_TROUGH_BUFFER_PX,
        }
    }

    pub const fn with_trough_buffer(mut self, buffer_px: f64) -> Self {
        self.trough_buffer_px = buffer_px;
        self
    }

    #[inline]
    pub const fn has_landed(&self) -> bool {
        self.has_landed
    }

    #[inline]
    pub fn mark_landed(&mut self) {
        self.has_landed = true;
    }

    /// Returns `true` when `point` lies within the axis-aligned rectangular trough between
    /// `from_rect` and `to_rect`.
    pub fn is_in_trough(&self, point: Point2D) -> bool {
        axis_aligned_trough(&self.from_rect, &self.to_rect, self.trough_buffer_px)
            .is_some_and(|trough| trough.contains_point(point))
    }

    /// Evaluates whether `point` has reached `to_rect`, remains inside the safe corridor
    /// (including points on or inside `from_rect`), or has exited the corridor.
    pub fn inspect_point(&self, point: Point2D) -> GraceTransitStatus {
        if self.to_rect.contains_point(point) {
            GraceTransitStatus::ReachedTarget
        } else if self.from_rect.contains_point(point)
            || is_point_in_polygon(point, &self.corridor)
        {
            GraceTransitStatus::InTransit
        } else {
            GraceTransitStatus::ExitedCorridor
        }
    }

    /// Stateful safe-polygon evaluation incorporating:
    /// - `has_open_child` veto (never closes while a descendant overlay/submenu is open),
    /// - `has_landed` tracking (once landed on `to_rect`, exiting outside the trough closes),
    /// - opposite-side immediate close (exiting past the far edge of `from_rect`),
    /// - axis-aligned rectangular trough forgiveness between `from_rect` and `to_rect`,
    /// - cursor velocity `< 0.1 px/ms` guard (squared-distance comparison, zero `std`).
    pub fn inspect_sample(
        &mut self,
        point: Point2D,
        now_ms: f64,
        has_open_child: bool,
    ) -> GraceTransitStatus {
        let prev_sample = self.last_sample;
        self.last_sample = Some((point, now_ms));

        if self.to_rect.contains_point(point) {
            self.has_landed = true;
            return GraceTransitStatus::ReachedTarget;
        }

        if has_open_child {
            return GraceTransitStatus::InTransit;
        }

        if is_on_opposite_side(point, &self.from_rect, &self.to_rect) {
            return GraceTransitStatus::ExitedCorridor;
        }

        if self.from_rect.contains_point(point) {
            return GraceTransitStatus::InTransit;
        }

        if self.is_in_trough(point) {
            return GraceTransitStatus::InTransit;
        }

        if self.has_landed {
            return GraceTransitStatus::ExitedCorridor;
        }

        if !is_point_in_polygon(point, &self.corridor) {
            return GraceTransitStatus::ExitedCorridor;
        }

        if let Some((prev_point, prev_ms)) = prev_sample {
            let dt = now_ms - prev_ms;
            if dt > 0.0 {
                let dx = point.x - prev_point.x;
                let dy = point.y - prev_point.y;
                let dist_sq = dx * dx + dy * dy;
                let min_dist = GRACE_MIN_VELOCITY_PX_PER_MS * dt;
                if dist_sq < min_dist * min_dist {
                    return GraceTransitStatus::ExitedCorridor;
                }
            }
        }

        GraceTransitStatus::InTransit
    }
}

/// Determines which cardinal edge of `rect` is closest to the given `point`.
///
/// In the case of equidistant sides (e.g. exact corners), precedence is
/// Left, Right, Top, Bottom.
pub fn get_exit_side_from_rect(point: Point2D, rect: &Rect2D) -> CardinalSide {
    let top = (rect.top() - point.y).abs();
    let bottom = (rect.bottom() - point.y).abs();
    let right = (rect.right() - point.x).abs();
    let left = (rect.left() - point.x).abs();

    let min_dist = left.min(right).min(top).min(bottom);
    if (left - min_dist).abs() < 1e-9 {
        CardinalSide::Left
    } else if (right - min_dist).abs() < 1e-9 {
        CardinalSide::Right
    } else if (top - min_dist).abs() < 1e-9 {
        CardinalSide::Top
    } else {
        CardinalSide::Bottom
    }
}

/// Generates a 3-point triangular wedge around the exit point extending in the direction
/// of pointer exit to provide a forgiving corridor base.
pub fn get_padded_exit_points(point: Point2D, side: CardinalSide, padding: f64) -> [Point2D; 3] {
    let tip_padding = padding * 1.5;
    match side {
        CardinalSide::Top => [
            Point2D::new(point.x - padding, point.y + padding),
            Point2D::new(point.x, point.y - tip_padding),
            Point2D::new(point.x + padding, point.y + padding),
        ],
        CardinalSide::Bottom => [
            Point2D::new(point.x - padding, point.y - padding),
            Point2D::new(point.x, point.y + tip_padding),
            Point2D::new(point.x + padding, point.y - padding),
        ],
        CardinalSide::Left => [
            Point2D::new(point.x + padding, point.y - padding),
            Point2D::new(point.x - tip_padding, point.y),
            Point2D::new(point.x + padding, point.y + padding),
        ],
        CardinalSide::Right => [
            Point2D::new(point.x - padding, point.y - padding),
            Point2D::new(point.x + tip_padding, point.y),
            Point2D::new(point.x - padding, point.y + padding),
        ],
    }
}

/// Helper function to check if a point lies on a 2D line segment between `a` and `b`.
pub fn is_point_on_segment(p: Point2D, a: Point2D, b: Point2D, epsilon: f64) -> bool {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let seg_len = crate::math::sqrt_f64(dx * dx + dy * dy);
    if seg_len < epsilon {
        return (p.x - a.x).abs() <= epsilon && (p.y - a.y).abs() <= epsilon;
    }
    let cross = (dx * (p.y - a.y) - dy * (p.x - a.x)).abs();
    if cross / seg_len > epsilon {
        return false;
    }

    let min_x = a.x.min(b.x) - epsilon;
    let max_x = a.x.max(b.x) + epsilon;
    let min_y = a.y.min(b.y) - epsilon;
    let max_y = a.y.max(b.y) + epsilon;

    p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y
}

/// Tests whether a point lies within or on the boundary of a 2D polygon using
/// ray-casting algorithm (crossing number) with boundary edge inclusion.
pub fn is_point_in_polygon(point: Point2D, polygon: &[Point2D]) -> bool {
    if polygon.len() < 3 {
        return false;
    }

    const EPSILON: f64 = 1e-9;
    for i in 0..polygon.len() {
        let j = if i == 0 { polygon.len() - 1 } else { i - 1 };
        if is_point_on_segment(point, polygon[j], polygon[i], EPSILON) {
            return true;
        }
    }

    let x = point.x;
    let y = point.y;
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let xi = polygon[i].x;
        let yi = polygon[i].y;
        let xj = polygon[j].x;
        let yj = polygon[j].y;

        let intersect = ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Computes the convex hull of 2D points using Andrew's monotone chain algorithm
/// in screen-space coordinates (Y pointing downwards).
///
/// Returns the vertices of the convex hull in cyclic boundary traversal order.
pub fn get_convex_hull(points: &[Point2D]) -> Vec<Point2D> {
    if points.len() <= 1 {
        return points.to_vec();
    }

    let mut new_points = points.to_vec();
    new_points.sort_by(|a, b| {
        a.x.partial_cmp(&b.x)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.y.partial_cmp(&b.y).unwrap_or(Ordering::Equal))
    });

    // Upper hull
    let mut upper_hull: Vec<Point2D> = Vec::new();
    for &p in &new_points {
        while upper_hull.len() >= 2 {
            let q = upper_hull[upper_hull.len() - 1];
            let r = upper_hull[upper_hull.len() - 2];
            if (q.x - r.x) * (p.y - r.y) >= (q.y - r.y) * (p.x - r.x) {
                upper_hull.pop();
            } else {
                break;
            }
        }
        upper_hull.push(p);
    }
    upper_hull.pop();

    // Lower hull
    let mut lower_hull: Vec<Point2D> = Vec::new();
    for &p in new_points.iter().rev() {
        while lower_hull.len() >= 2 {
            let q = lower_hull[lower_hull.len() - 1];
            let r = lower_hull[lower_hull.len() - 2];
            if (q.x - r.x) * (p.y - r.y) >= (q.y - r.y) * (p.x - r.x) {
                lower_hull.pop();
            } else {
                break;
            }
        }
        lower_hull.push(p);
    }
    lower_hull.pop();

    if upper_hull.len() == 1 && lower_hull.len() == 1 && upper_hull[0] == lower_hull[0] {
        return upper_hull;
    }

    upper_hull.extend(lower_hull);
    upper_hull
}

/// Constructs a safe pointer grace polygon connecting an exit point from `current_rect`
/// to the target boundary of `target_rect`.
///
/// If `padding` is omitted, [`DEFAULT_GRACE_PADDING`] (5.0px) is used.
pub fn create_grace_area(
    exit_point: Point2D,
    current_rect: &Rect2D,
    target_rect: &Rect2D,
    padding: Option<f64>,
) -> Vec<Point2D> {
    let padding = padding.unwrap_or(DEFAULT_GRACE_PADDING);
    let exit_side = get_exit_side_from_rect(exit_point, current_rect);
    let padded_exit_points = get_padded_exit_points(exit_point, exit_side, padding);
    let target_corners = target_rect.corners();

    let mut points = Vec::with_capacity(7);
    points.extend_from_slice(&padded_exit_points);
    points.extend_from_slice(&target_corners);

    get_convex_hull(&points)
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    #[test]
    fn test_rect2d_corners_and_contains() {
        let rect = Rect2D::new(10.0, 20.0, 100.0, 50.0);
        assert_eq!(rect.left(), 10.0);
        assert_eq!(rect.top(), 20.0);
        assert_eq!(rect.right(), 110.0);
        assert_eq!(rect.bottom(), 70.0);

        let corners = rect.corners();
        assert_eq!(
            corners,
            [
                Point2D::new(10.0, 20.0),
                Point2D::new(110.0, 20.0),
                Point2D::new(110.0, 70.0),
                Point2D::new(10.0, 70.0),
            ]
        );

        assert!(rect.contains_point(Point2D::new(50.0, 40.0)));
        assert!(rect.contains_point(Point2D::new(10.0, 20.0)));
        assert!(rect.contains_point(Point2D::new(110.0, 70.0)));
        assert!(!rect.contains_point(Point2D::new(9.9, 40.0)));
        assert!(!rect.contains_point(Point2D::new(110.1, 40.0)));
    }

    #[test]
    fn test_exit_side_detection() {
        let rect = Rect2D::new(100.0, 100.0, 100.0, 50.0);

        assert_eq!(
            get_exit_side_from_rect(Point2D::new(150.0, 99.0), &rect),
            CardinalSide::Top
        );
        assert_eq!(
            get_exit_side_from_rect(Point2D::new(150.0, 151.0), &rect),
            CardinalSide::Bottom
        );
        assert_eq!(
            get_exit_side_from_rect(Point2D::new(99.0, 125.0), &rect),
            CardinalSide::Left
        );
        assert_eq!(
            get_exit_side_from_rect(Point2D::new(201.0, 125.0), &rect),
            CardinalSide::Right
        );
        assert_eq!(
            get_exit_side_from_rect(Point2D::new(100.0, 100.0), &rect),
            CardinalSide::Left
        );
    }

    #[test]
    fn test_padded_exit_points() {
        let pt = Point2D::new(100.0, 100.0);
        let padding = 10.0;
        let tip_padding = 15.0;

        let top_pts = get_padded_exit_points(pt, CardinalSide::Top, padding);
        assert_eq!(
            top_pts,
            [
                Point2D::new(90.0, 110.0),
                Point2D::new(100.0, 85.0),
                Point2D::new(110.0, 110.0),
            ]
        );

        let bottom_pts = get_padded_exit_points(pt, CardinalSide::Bottom, padding);
        assert_eq!(
            bottom_pts,
            [
                Point2D::new(90.0, 90.0),
                Point2D::new(100.0, 100.0 + tip_padding),
                Point2D::new(110.0, 90.0),
            ]
        );

        let left_pts = get_padded_exit_points(pt, CardinalSide::Left, padding);
        assert_eq!(
            left_pts,
            [
                Point2D::new(110.0, 90.0),
                Point2D::new(85.0, 100.0),
                Point2D::new(110.0, 110.0),
            ]
        );

        let right_pts = get_padded_exit_points(pt, CardinalSide::Right, padding);
        assert_eq!(
            right_pts,
            [
                Point2D::new(90.0, 90.0),
                Point2D::new(115.0, 100.0),
                Point2D::new(90.0, 110.0),
            ]
        );
    }

    #[test]
    fn test_point_in_polygon_inside_outside_edge() {
        let poly = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(10.0, 0.0),
            Point2D::new(10.0, 10.0),
            Point2D::new(0.0, 10.0),
        ];

        assert!(is_point_in_polygon(Point2D::new(5.0, 5.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(1.0, 1.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(9.0, 9.0), &poly));

        assert!(!is_point_in_polygon(Point2D::new(15.0, 5.0), &poly));
        assert!(!is_point_in_polygon(Point2D::new(-5.0, 5.0), &poly));
        assert!(!is_point_in_polygon(Point2D::new(5.0, -1.0), &poly));
        assert!(!is_point_in_polygon(Point2D::new(5.0, 11.0), &poly));

        assert!(is_point_in_polygon(Point2D::new(5.0, 0.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(10.0, 5.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(5.0, 10.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(0.0, 5.0), &poly));

        assert!(is_point_in_polygon(Point2D::new(0.0, 0.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(10.0, 0.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(10.0, 10.0), &poly));
        assert!(is_point_in_polygon(Point2D::new(0.0, 10.0), &poly));

        assert!(!is_point_in_polygon(Point2D::new(0.0, 0.0), &[]));
        assert!(!is_point_in_polygon(
            Point2D::new(0.0, 0.0),
            &[Point2D::new(0.0, 0.0)]
        ));
        assert!(!is_point_in_polygon(
            Point2D::new(0.0, 0.0),
            &[Point2D::new(0.0, 0.0), Point2D::new(1.0, 1.0)]
        ));
    }

    #[test]
    fn test_point_on_segment() {
        let a = Point2D::new(0.0, 0.0);
        let b = Point2D::new(10.0, 10.0);

        assert!(is_point_on_segment(Point2D::new(5.0, 5.0), a, b, 1e-9));
        assert!(is_point_on_segment(a, a, b, 1e-9));
        assert!(is_point_on_segment(b, a, b, 1e-9));
        assert!(!is_point_on_segment(Point2D::new(11.0, 11.0), a, b, 1e-9));
        assert!(!is_point_on_segment(Point2D::new(5.0, 6.0), a, b, 1e-9));
    }

    #[test]
    fn test_convex_hull_degenerate_and_collinear() {
        assert_eq!(get_convex_hull(&[]), vec![]);

        let single = Point2D::new(42.0, 42.0);
        assert_eq!(get_convex_hull(&[single]), vec![single]);

        let dupes = vec![single, single, single];
        assert_eq!(get_convex_hull(&dupes), vec![single]);

        let p1 = Point2D::new(0.0, 0.0);
        let p2 = Point2D::new(10.0, 10.0);
        let two = get_convex_hull(&[p1, p2]);
        assert_eq!(two.len(), 2);
        assert!(two.contains(&p1) && two.contains(&p2));

        let collinear = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(3.0, 3.0),
            Point2D::new(7.0, 7.0),
            Point2D::new(10.0, 10.0),
        ];
        let hull = get_convex_hull(&collinear);
        assert_eq!(hull.len(), 2);
        assert_eq!(hull[0], Point2D::new(0.0, 0.0));
        assert_eq!(hull[1], Point2D::new(10.0, 10.0));
    }

    #[test]
    fn test_convex_hull_triangle_and_rectangle() {
        let triangle = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(10.0, 0.0),
            Point2D::new(5.0, 10.0),
            Point2D::new(5.0, 3.0),
        ];
        let hull = get_convex_hull(&triangle);
        assert_eq!(hull.len(), 3);
        assert!(!hull.contains(&Point2D::new(5.0, 3.0)));

        let rect_pts = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(10.0, 0.0),
            Point2D::new(10.0, 10.0),
            Point2D::new(0.0, 10.0),
            Point2D::new(5.0, 5.0),
            Point2D::new(2.0, 8.0),
        ];
        let hull_rect = get_convex_hull(&rect_pts);
        assert_eq!(hull_rect.len(), 4);
        assert!(!hull_rect.contains(&Point2D::new(5.0, 5.0)));
        assert!(!hull_rect.contains(&Point2D::new(2.0, 8.0)));
    }

    #[test]
    fn test_create_grace_area() {
        let trigger = Rect2D::new(100.0, 50.0, 50.0, 20.0);
        let tooltip = Rect2D::new(80.0, 100.0, 90.0, 40.0);

        let exit_point = Point2D::new(125.0, 70.0);
        let grace_area = create_grace_area(exit_point, &trigger, &tooltip, Some(5.0));

        assert!(grace_area.len() >= 3);

        let corridor_point = Point2D::new(125.0, 85.0);
        assert!(is_point_in_polygon(corridor_point, &grace_area));

        let tooltip_center = Point2D::new(125.0, 120.0);
        assert!(is_point_in_polygon(tooltip_center, &grace_area));

        assert!(!is_point_in_polygon(Point2D::new(0.0, 85.0), &grace_area));
        assert!(!is_point_in_polygon(Point2D::new(300.0, 85.0), &grace_area));
    }

    #[test]
    fn test_grace_transit_clamping_and_status_classification() {
        assert_eq!(SUBMENU_INTENT_MIN_PROGRESS_PX, 1.0);

        let trigger = Rect2D::new(100.0, 50.0, 50.0, 20.0);
        let content = Rect2D::new(80.0, 100.0, 90.0, 40.0);

        // Unclamped preserves raw exit point.
        let raw_exit = Point2D::new(125.0, 82.0);
        let unclamped = GraceTransit::new(raw_exit, trigger, content, Some(5.0), false);
        assert_eq!(unclamped.exit_point, raw_exit);

        // Clamped pins exit point onto trigger boundary.
        let clamped = GraceTransit::new(raw_exit, trigger, content, Some(5.0), true);
        assert_eq!(clamped.exit_point, Point2D::new(125.0, 70.0));

        assert_eq!(
            clamped.inspect_point(Point2D::new(125.0, 60.0)),
            GraceTransitStatus::InTransit
        );
        assert_eq!(
            clamped.inspect_point(Point2D::new(125.0, 70.0)),
            GraceTransitStatus::InTransit
        );
        assert_eq!(
            clamped.inspect_point(Point2D::new(125.0, 120.0)),
            GraceTransitStatus::ReachedTarget
        );
        assert_eq!(
            clamped.inspect_point(Point2D::new(125.0, 85.0)),
            GraceTransitStatus::InTransit
        );
        assert_eq!(
            clamped.inspect_point(Point2D::new(10.0, 85.0)),
            GraceTransitStatus::ExitedCorridor
        );
    }

    #[test]
    fn grace_transit_upgrades_cover_opposite_side_trough_velocity_landing_and_open_child_veto() {
        // Trigger on left (x: 0..100, y: 100..130), submenu on right (x: 110..260, y: 0..300).
        let trigger = Rect2D::new(0.0, 100.0, 100.0, 30.0);
        let submenu = Rect2D::new(110.0, 0.0, 150.0, 300.0);
        let mut transit = GraceTransit::new(Point2D::new(100.0, 115.0), trigger, submenu, Some(5.0), true);

        // Opposite side of trigger (left of x = 0 while submenu is to the right) closes immediately.
        assert_eq!(
            transit.inspect_sample(Point2D::new(-5.0, 115.0), 10.0, false),
            GraceTransitStatus::ExitedCorridor
        );

        // has_open_child vetoes exit even far outside corridor.
        assert_eq!(
            transit.inspect_sample(Point2D::new(-50.0, 500.0), 20.0, true),
            GraceTransitStatus::InTransit
        );

        // Axis-aligned trough (x: 100..110, y: 0..300) keeps overlay open even at slow speed.
        assert!(transit.is_in_trough(Point2D::new(105.0, 115.0)));
        assert_eq!(
            transit.inspect_sample(Point2D::new(105.0, 115.0), 100.0, false),
            GraceTransitStatus::InTransit
        );
        assert_eq!(
            transit.inspect_sample(Point2D::new(105.1, 115.0), 200.0, false),
            GraceTransitStatus::InTransit
        );

        // Diagonal polygonal corridor outside trough: fast move (>= 0.1 px/ms) stays InTransit,
        // while stalled move (< 0.1 px/ms) exits corridor.
        let mut poly_transit = GraceTransit::new(
            Point2D::new(10.0, 110.0),
            Rect2D::new(0.0, 110.0, 60.0, 30.0),
            Rect2D::new(120.0, 0.0, 100.0, 300.0),
            Some(5.0),
            false,
        )
        .with_trough_buffer(0.0);
        // Point at (40.0, 95.0) is outside from_rect (y < 110) and outside trough (x < 60),
        // yet inside the convex hull from (10,110) to (120,0)..(120,300).
        assert!(!poly_transit.is_in_trough(Point2D::new(40.0, 95.0)));
        assert_eq!(
            poly_transit.inspect_sample(Point2D::new(40.0, 95.0), 0.0, false),
            GraceTransitStatus::InTransit
        );
        // Fast move: ~5.83px in 10ms (~0.58 px/ms >= 0.1) -> InTransit.
        assert_eq!(
            poly_transit.inspect_sample(Point2D::new(45.0, 92.0), 10.0, false),
            GraceTransitStatus::InTransit
        );
        // Slow move: 0.5px in 100ms = 0.005 px/ms (< 0.1) -> ExitedCorridor.
        assert_eq!(
            poly_transit.inspect_sample(Point2D::new(45.5, 92.0), 110.0, false),
            GraceTransitStatus::ExitedCorridor
        );

        // Landing on target sets has_landed; leaving target into non-trough area closes immediately.
        assert!(!poly_transit.has_landed());
        assert_eq!(
            poly_transit.inspect_sample(Point2D::new(150.0, 150.0), 120.0, false),
            GraceTransitStatus::ReachedTarget
        );
        assert!(poly_transit.has_landed());
        assert_eq!(
            poly_transit.inspect_sample(Point2D::new(18.0, 88.0), 130.0, false),
            GraceTransitStatus::ExitedCorridor
        );
    }
}
