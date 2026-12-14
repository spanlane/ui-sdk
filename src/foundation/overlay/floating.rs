use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::foundation::shared::Direction;

const DEFAULT_ARROW_EDGE_MARGIN: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn x(&self) -> f32 {
        self.x
    }

    pub const fn y(&self) -> f32 {
        self.y
    }

    pub const fn width(&self) -> f32 {
        self.width
    }

    pub const fn height(&self) -> f32 {
        self.height
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn center_x(&self) -> f32 {
        self.x + (self.width / 2.0)
    }

    pub fn center_y(&self) -> f32 {
        self.y + (self.height / 2.0)
    }
}

impl From<(f32, f32, f32, f32)> for Rect {
    fn from((x, y, width, height): (f32, f32, f32, f32)) -> Self {
        Self::new(x, y, width, height)
    }
}

impl From<[f32; 4]> for Rect {
    fn from([x, y, width, height]: [f32; 4]) -> Self {
        Self::new(x, y, width, height)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Size {
    width: f32,
    height: f32,
}

impl Size {
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    pub const fn width(&self) -> f32 {
        self.width
    }

    pub const fn height(&self) -> f32 {
        self.height
    }
}

impl From<(f32, f32)> for Size {
    fn from((width, height): (f32, f32)) -> Self {
        Self::new(width, height)
    }
}

impl From<[f32; 2]> for Size {
    fn from([width, height]: [f32; 2]) -> Self {
        Self::new(width, height)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PlacementSide {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
    InlineStart,
    InlineEnd,
}

impl PlacementSide {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::InlineStart => Self::InlineEnd,
            Self::InlineEnd => Self::InlineStart,
        }
    }

    pub const fn is_logical(self) -> bool {
        matches!(self, Self::InlineStart | Self::InlineEnd)
    }

    /// Resolves logical inline sides (`InlineStart`, `InlineEnd`) into physical
    /// horizontal sides (`Left`, `Right`) according to `direction`.
    pub const fn resolve_physical(self, direction: Direction) -> Self {
        match (self, direction) {
            (Self::InlineStart, Direction::Ltr) => Self::Left,
            (Self::InlineStart, Direction::Rtl) => Self::Right,
            (Self::InlineEnd, Direction::Ltr) => Self::Right,
            (Self::InlineEnd, Direction::Rtl) => Self::Left,
            (other, _) => other,
        }
    }

    /// Projects a rendered physical side back to a logical side when `requested`
    /// was specified as `InlineStart` or `InlineEnd`.
    pub const fn to_logical(self, requested: Self, direction: Direction) -> Self {
        if !requested.is_logical() {
            return self;
        }
        match (self, direction) {
            (Self::Left, Direction::Ltr) => Self::InlineStart,
            (Self::Left, Direction::Rtl) => Self::InlineEnd,
            (Self::Right, Direction::Ltr) => Self::InlineEnd,
            (Self::Right, Direction::Rtl) => Self::InlineStart,
            (other, _) => other,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PlacementAlign {
    Start,
    #[default]
    Center,
    End,
}

impl PlacementAlign {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum StickyStrategy {
    #[default]
    Partial,
    Always,
}

pub type StickyMode = StickyStrategy;

impl StickyStrategy {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Partial => "partial",
            Self::Always => "always",
        }
    }
}

/// CSS `position` strategy used by a floating positioner element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FloatingPositionMethod {
    #[default]
    Absolute,
    Fixed,
}

impl FloatingPositionMethod {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Absolute => "absolute",
            Self::Fixed => "fixed",
        }
    }
}

/// Collision-avoidance behavior along either the side or alignment axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FloatingCollisionAvoidanceMode {
    #[default]
    Flip,
    Shift,
    None,
}

impl FloatingCollisionAvoidanceMode {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Flip => "flip",
            Self::Shift => "shift",
            Self::None => "none",
        }
    }
}

/// Perpendicular-axis fallback preference when neither side on the primary axis fits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FloatingFallbackAxisSide {
    None,
    Start,
    #[default]
    End,
}

impl FloatingFallbackAxisSide {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Structured collision-avoidance configuration for floating overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FloatingCollisionAvoidance {
    pub side: FloatingCollisionAvoidanceMode,
    pub align: FloatingCollisionAvoidanceMode,
    pub fallback_axis_side: FloatingFallbackAxisSide,
}

impl Default for FloatingCollisionAvoidance {
    fn default() -> Self {
        Self::popup()
    }
}

impl FloatingCollisionAvoidance {
    pub const fn new(
        side: FloatingCollisionAvoidanceMode,
        align: FloatingCollisionAvoidanceMode,
        fallback_axis_side: FloatingFallbackAxisSide,
    ) -> Self {
        Self {
            side,
            align,
            fallback_axis_side,
        }
    }

    /// Flip side and alignment while disallowing perpendicular-axis fallback.
    pub const fn dropdown() -> Self {
        Self {
            side: FloatingCollisionAvoidanceMode::Flip,
            align: FloatingCollisionAvoidanceMode::Flip,
            fallback_axis_side: FloatingFallbackAxisSide::None,
        }
    }

    /// Flip side and alignment, falling back to the logical end side on the perpendicular axis.
    pub const fn popup() -> Self {
        Self {
            side: FloatingCollisionAvoidanceMode::Flip,
            align: FloatingCollisionAvoidanceMode::Flip,
            fallback_axis_side: FloatingFallbackAxisSide::End,
        }
    }

    /// Shift along both axes without flipping sides or falling back perpendicularly.
    pub const fn shift_only() -> Self {
        Self {
            side: FloatingCollisionAvoidanceMode::Shift,
            align: FloatingCollisionAvoidanceMode::Shift,
            fallback_axis_side: FloatingFallbackAxisSide::None,
        }
    }
}

/// Horizontal inset property used by [`FloatingPositionStyleMode::InsetAdaptiveOrigin`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FloatingInsetSideX {
    #[default]
    Left,
    Right,
}

impl FloatingInsetSideX {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Vertical inset property used by [`FloatingPositionStyleMode::InsetAdaptiveOrigin`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FloatingInsetSideY {
    #[default]
    Top,
    Bottom,
}

impl FloatingInsetSideY {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// Style emission strategy for floating positioner coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FloatingPositionStyleMode {
    #[default]
    TransformTranslate,
    InsetAdaptiveOrigin {
        side_x: FloatingInsetSideX,
        side_y: FloatingInsetSideY,
    },
}

impl FloatingPositionStyleMode {
    /// Derives adaptive inset origin sides for a placement side:
    /// - physical `Left` -> `side_x = Right`, `side_y = Top`
    /// - physical `Top` -> `side_x = Left`, `side_y = Bottom`
    /// - physical `Right` | `Bottom` -> `side_x = Left`, `side_y = Top`
    pub const fn adaptive_origin_for_side(side: PlacementSide, direction: Direction) -> Self {
        let physical = side.resolve_physical(direction);
        let side_x = match physical {
            PlacementSide::Left => FloatingInsetSideX::Right,
            _ => FloatingInsetSideX::Left,
        };
        let side_y = match physical {
            PlacementSide::Top => FloatingInsetSideY::Bottom,
            _ => FloatingInsetSideY::Top,
        };
        Self::InsetAdaptiveOrigin { side_x, side_y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FloatingReadiness {
    #[default]
    Measuring,
    Ready,
}

impl FloatingReadiness {
    pub const fn from_is_positioned(is_positioned: bool) -> Self {
        if is_positioned {
            Self::Ready
        } else {
            Self::Measuring
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Measuring => "measuring",
            Self::Ready => "ready",
        }
    }

    pub const fn positioning_state(&self) -> &'static str {
        match self {
            Self::Measuring => "unpositioned",
            Self::Ready => "positioned",
        }
    }

    pub const fn is_positioned(&self) -> bool {
        matches!(self, Self::Ready)
    }

    /// Standard unpositioned CSS style hiding the element during initial measurement.
    pub const fn unpositioned_style() -> &'static str {
        "position: fixed; left: 0px; top: 0px; min-width: max-content; width: max-content; visibility: hidden; pointer-events: none;"
    }

    /// Adaptive-origin unpositioned CSS style hiding the element during initial measurement
    /// without `min-width: max-content` or `width: max-content`, and with explicit opposite
    /// inset resets so style-property preservation runtimes do not retain stale constraints.
    pub const fn unpositioned_style_adaptive() -> &'static str {
        "position: fixed; left: 0px; right: auto; top: 0px; bottom: auto; visibility: hidden; pointer-events: none;"
    }

    /// Returns standard position style given readiness and placement.
    pub fn position_style(&self, placement: Option<&FloatingPlacement>) -> String {
        match (self, placement) {
            (Self::Ready, Some(p)) => {
                let pos = p.position_method().as_str();
                match p.style_mode() {
                    FloatingPositionStyleMode::TransformTranslate => {
                        let geom = p.geometry();
                        format!(
                            "position: {pos}; left: 0px; top: 0px; transform: translate({}px, {}px); visibility: visible; pointer-events: auto;",
                            geom.x(),
                            geom.y()
                        )
                    }
                    FloatingPositionStyleMode::InsetAdaptiveOrigin { side_x, side_y } => {
                        let inset_x = match side_x {
                            FloatingInsetSideX::Left => {
                                format!("left: {}px; right: auto;", p.inset_x())
                            }
                            FloatingInsetSideX::Right => {
                                format!("right: {}px; left: auto;", p.inset_x())
                            }
                        };
                        let inset_y = match side_y {
                            FloatingInsetSideY::Top => {
                                format!("top: {}px; bottom: auto;", p.inset_y())
                            }
                            FloatingInsetSideY::Bottom => {
                                format!("bottom: {}px; top: auto;", p.inset_y())
                            }
                        };
                        format!(
                            "position: {pos}; {inset_x} {inset_y} visibility: visible; pointer-events: auto;"
                        )
                    }
                }
            }
            (Self::Measuring, Some(p))
                if matches!(
                    p.style_mode(),
                    FloatingPositionStyleMode::InsetAdaptiveOrigin { .. }
                ) =>
            {
                Self::unpositioned_style_adaptive().to_string()
            }
            _ => Self::unpositioned_style().to_string(),
        }
    }

    /// Canonical outer wrapper style during measurement before coordinates are locked.
    pub fn wrapper_measuring_style(z_index: Option<&str>) -> String {
        let z = z_index
            .map(|v| format!(" z-index: {v};"))
            .unwrap_or_default();
        format!("{}{}", Self::unpositioned_style(), z)
    }

    /// Adaptive-origin outer wrapper style during measurement before coordinates are locked.
    pub fn wrapper_measuring_style_adaptive(z_index: Option<&str>) -> String {
        let z = z_index
            .map(|v| format!(" z-index: {v};"))
            .unwrap_or_default();
        format!("{}{}", Self::unpositioned_style_adaptive(), z)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FloatingArrowPosition {
    x: Option<f32>,
    y: Option<f32>,
    hidden: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    uncentered: bool,
}

impl FloatingArrowPosition {
    pub const fn new(x: Option<f32>, y: Option<f32>, hidden: bool) -> Self {
        Self {
            x,
            y,
            hidden,
            uncentered: false,
        }
    }

    pub const fn with_uncentered(mut self, uncentered: bool) -> Self {
        self.uncentered = uncentered;
        self
    }

    pub const fn x(&self) -> Option<f32> {
        self.x
    }

    pub const fn y(&self) -> Option<f32> {
        self.y
    }

    pub const fn hidden(&self) -> bool {
        self.hidden
    }

    pub const fn uncentered(&self) -> bool {
        self.uncentered
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FloatingPlacement {
    side: PlacementSide,
    align: PlacementAlign,
    geometry: GeometryVars,
    arrow: FloatingArrowPosition,
    reference_hidden: bool,
    position_method: FloatingPositionMethod,
    style_mode: FloatingPositionStyleMode,
    inset_x: f32,
    inset_y: f32,
}

impl FloatingPlacement {
    pub fn new(
        side: PlacementSide,
        align: PlacementAlign,
        geometry: GeometryVars,
        arrow: FloatingArrowPosition,
        reference_hidden: bool,
    ) -> Self {
        let inset_x = geometry.x();
        let inset_y = geometry.y();
        Self {
            side,
            align,
            geometry,
            arrow,
            reference_hidden,
            position_method: FloatingPositionMethod::Fixed,
            style_mode: FloatingPositionStyleMode::TransformTranslate,
            inset_x,
            inset_y,
        }
    }

    pub fn with_position_method(mut self, position_method: FloatingPositionMethod) -> Self {
        self.position_method = position_method;
        self
    }

    pub fn with_style_mode(mut self, style_mode: FloatingPositionStyleMode) -> Self {
        self.style_mode = style_mode;
        self
    }

    pub fn with_inset_coords(mut self, inset_x: f32, inset_y: f32) -> Self {
        self.inset_x = inset_x;
        self.inset_y = inset_y;
        self
    }

    pub const fn position_method(&self) -> FloatingPositionMethod {
        self.position_method
    }

    pub const fn style_mode(&self) -> FloatingPositionStyleMode {
        self.style_mode
    }

    pub const fn inset_x(&self) -> f32 {
        self.inset_x
    }

    pub const fn inset_y(&self) -> f32 {
        self.inset_y
    }

    pub const fn side(&self) -> PlacementSide {
        self.side
    }

    pub const fn align(&self) -> PlacementAlign {
        self.align
    }

    pub fn geometry(&self) -> &GeometryVars {
        &self.geometry
    }

    pub const fn arrow(&self) -> &FloatingArrowPosition {
        &self.arrow
    }

    pub const fn reference_hidden(&self) -> bool {
        self.reference_hidden
    }

    pub fn hide_reference(mut self) -> Self {
        self.reference_hidden = true;
        self.arrow = FloatingArrowPosition::new(None, None, true);
        self
    }

    /// Canonical outer wrapper style combining positioned/measuring style, min-width, z-index, and reference_hidden.
    pub fn wrapper_style(&self, readiness: FloatingReadiness, z_index: Option<&str>) -> String {
        let z = z_index
            .map(|v| format!(" z-index: {v};"))
            .unwrap_or_default();
        let base = readiness.position_style(Some(self));
        let ref_hidden = if self.reference_hidden() {
            " visibility: hidden; pointer-events: none;"
        } else {
            ""
        };
        let min_w = if base.contains("min-width: max-content;")
            || matches!(
                self.style_mode(),
                FloatingPositionStyleMode::InsetAdaptiveOrigin { .. }
            )
        {
            ""
        } else {
            " min-width: max-content;"
        };
        format!("{base}{min_w}{z}{ref_hidden}")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FloatingLayer {
    side: PlacementSide,
    align: PlacementAlign,
    direction: Direction,
    side_offset: f32,
    align_offset: f32,
    available_size: Option<Size>,
    avoid_collisions: bool,
    collision_padding: f32,
    arrow_padding: f32,
    sticky: StickyStrategy,
    hide_when_detached: bool,
    namespace: Cow<'static, str>,
    css_prefix: Cow<'static, str>,
}

impl Default for FloatingLayer {
    fn default() -> Self {
        Self::new(PlacementSide::default())
    }
}

impl FloatingLayer {
    pub fn new(side: PlacementSide) -> Self {
        Self {
            side,
            align: PlacementAlign::Center,
            direction: Direction::Ltr,
            side_offset: 0.0,
            align_offset: 0.0,
            available_size: None,
            avoid_collisions: true,
            collision_padding: 0.0,
            arrow_padding: 0.0,
            sticky: StickyStrategy::Partial,
            hide_when_detached: false,
            namespace: Cow::Borrowed(GeometryVars::DEFAULT_NAMESPACE),
            css_prefix: Cow::Borrowed(GeometryVars::DEFAULT_CSS_PREFIX),
        }
    }

    pub fn with_align(mut self, align: PlacementAlign) -> Self {
        self.align = align;
        self
    }

    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_side_offset(mut self, side_offset: f32) -> Self {
        self.side_offset = side_offset;
        self
    }

    pub fn with_align_offset(mut self, align_offset: f32) -> Self {
        self.align_offset = align_offset;
        self
    }

    pub fn with_available_space(mut self, available_size: Size) -> Self {
        self.available_size = Some(available_size);
        self
    }

    pub fn with_avoid_collisions(mut self, avoid_collisions: bool) -> Self {
        self.avoid_collisions = avoid_collisions;
        self
    }

    pub fn with_collision_padding(mut self, collision_padding: f32) -> Self {
        self.collision_padding = collision_padding;
        self
    }

    pub fn with_arrow_padding(mut self, arrow_padding: f32) -> Self {
        self.arrow_padding = arrow_padding;
        self
    }

    pub fn with_sticky(mut self, sticky: StickyStrategy) -> Self {
        self.sticky = sticky;
        self
    }

    pub fn with_hide_when_detached(mut self, hide_when_detached: bool) -> Self {
        self.hide_when_detached = hide_when_detached;
        self
    }

    pub fn with_namespace(mut self, namespace: impl Into<Cow<'static, str>>) -> Self {
        self.namespace = namespace.into();
        self
    }

    pub fn with_css_prefix(mut self, css_prefix: impl Into<Cow<'static, str>>) -> Self {
        self.css_prefix = css_prefix.into();
        self
    }

    pub fn css_prefix(&self) -> &str {
        &self.css_prefix
    }

    pub const fn side(&self) -> PlacementSide {
        self.side
    }

    pub const fn align(&self) -> PlacementAlign {
        self.align
    }

    pub const fn side_offset(&self) -> f32 {
        self.side_offset
    }

    pub const fn align_offset(&self) -> f32 {
        self.align_offset
    }

    pub const fn direction(&self) -> Direction {
        self.direction
    }

    pub const fn available_size(&self) -> Option<Size> {
        self.available_size
    }

    pub const fn avoid_collisions(&self) -> bool {
        self.avoid_collisions
    }

    pub const fn collision_padding(&self) -> f32 {
        self.collision_padding
    }

    pub const fn arrow_padding(&self) -> f32 {
        self.arrow_padding
    }

    pub const fn sticky(&self) -> StickyStrategy {
        self.sticky
    }

    pub const fn hide_when_detached(&self) -> bool {
        self.hide_when_detached
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn data_side(&self) -> &'static str {
        self.side.as_str()
    }

    pub fn data_align(&self) -> &'static str {
        self.align.as_str()
    }

    pub fn geometry_vars(&self, anchor: Rect, content: Size) -> GeometryVars {
        self.position(anchor, content).geometry().clone()
    }

    pub fn position(&self, anchor: Rect, content: Size) -> FloatingPlacement {
        let physical_side = self.side.resolve_physical(self.direction);
        let available_size = self.available_size.unwrap_or_else(|| {
            default_available_size(anchor, content, physical_side, self.side_offset)
        });

        self.position_with_available_size(anchor, content, available_size)
    }

    pub fn position_with_available_size(
        &self,
        anchor: Rect,
        content: Size,
        available_size: Size,
    ) -> FloatingPlacement {
        self.position_in_boundary(
            anchor,
            content,
            Rect::new(0.0, 0.0, available_size.width(), available_size.height()),
        )
    }

    pub fn position_in_boundary(
        &self,
        anchor: Rect,
        content: Size,
        boundary: Rect,
    ) -> FloatingPlacement {
        let padding = self.collision_padding.max(0.0);
        let b_min_x = boundary.x() + padding;
        let b_max_x = (boundary.right() - padding).max(b_min_x);
        let b_min_y = boundary.y() + padding;
        let b_max_y = (boundary.bottom() - padding).max(b_min_y);

        let resolved_inline_align = resolve_inline_align(self.align, self.direction);
        let physical_requested = self.side.resolve_physical(self.direction);

        let side = if self.avoid_collisions {
            resolve_side(
                physical_requested,
                anchor,
                content,
                b_min_x,
                b_max_x,
                b_min_y,
                b_max_y,
                self.side_offset,
            )
        } else {
            physical_requested
        };

        let (x, y) = match side {
            PlacementSide::Top | PlacementSide::Bottom => {
                let raw_x =
                    aligned_horizontal(anchor, content, resolved_inline_align) + self.align_offset;
                let x = if self.avoid_collisions {
                    let max_x = (b_max_x - content.width()).max(b_min_x);
                    let mut clamped = raw_x.clamp(b_min_x, max_x);
                    if self.sticky == StickyStrategy::Partial {
                        let limit_min_x = anchor.x() - content.width();
                        let limit_max_x = anchor.right();
                        let lo = limit_min_x.min(limit_max_x);
                        let hi = limit_min_x.max(limit_max_x);
                        clamped = clamped.clamp(lo, hi);
                    }
                    clamped
                } else {
                    raw_x
                };
                let y = match side {
                    PlacementSide::Top => anchor.y() - content.height() - self.side_offset,
                    PlacementSide::Bottom => anchor.bottom() + self.side_offset,
                    _ => unreachable!(),
                };
                (x, y)
            }
            PlacementSide::Left
            | PlacementSide::Right
            | PlacementSide::InlineStart
            | PlacementSide::InlineEnd => {
                let raw_y = aligned_vertical(anchor, content, self.align) + self.align_offset;
                let y = if self.avoid_collisions {
                    let max_y = (b_max_y - content.height()).max(b_min_y);
                    let mut clamped = raw_y.clamp(b_min_y, max_y);
                    if self.sticky == StickyStrategy::Partial {
                        let limit_min_y = anchor.y() - content.height();
                        let limit_max_y = anchor.bottom();
                        let lo = limit_min_y.min(limit_max_y);
                        let hi = limit_min_y.max(limit_max_y);
                        clamped = clamped.clamp(lo, hi);
                    }
                    clamped
                } else {
                    raw_y
                };
                let x = match side {
                    PlacementSide::Left => anchor.x() - content.width() - self.side_offset,
                    PlacementSide::Right => anchor.right() + self.side_offset,
                    _ => unreachable!(),
                };
                (x, y)
            }
        };

        let transform_origin_x = match side {
            PlacementSide::Right => 0.0,
            PlacementSide::Left => content.width(),
            PlacementSide::Top | PlacementSide::Bottom => clamp_to_extent(
                aligned_horizontal_point(anchor, resolved_inline_align) - x,
                content.width(),
            ),
            PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
        };
        let transform_origin_y = match side {
            PlacementSide::Bottom => 0.0,
            PlacementSide::Top => content.height(),
            PlacementSide::Left | PlacementSide::Right => clamp_to_extent(
                aligned_vertical_point(anchor, self.align) - y,
                content.height(),
            ),
            PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
        };

        let is_y_axis = matches!(side, PlacementSide::Top | PlacementSide::Bottom);
        let floating_rect = Rect::new(x, y, content.width(), content.height());
        let avail = compute_available_size(
            side,
            self.align,
            self.direction,
            floating_rect,
            boundary,
            self.collision_padding,
            self.avoid_collisions && is_y_axis,
            self.avoid_collisions && !is_y_axis,
        );

        let geometry = GeometryVars::new(
            self.namespace.clone(),
            x,
            y,
            transform_origin_x,
            transform_origin_y,
            avail.width(),
            avail.height(),
            anchor.width(),
            anchor.height(),
            content.width(),
            content.height(),
        )
        .with_css_prefix(self.css_prefix.clone());

        let reference_hidden =
            self.hide_when_detached && reference_is_hidden_in_boundary(anchor, boundary);
        let arrow = if reference_hidden {
            FloatingArrowPosition::new(None, None, true)
        } else {
            arrow_position(side, anchor, content, x, y, self.arrow_padding)
        };

        FloatingPlacement::new(side, self.align, geometry, arrow, reference_hidden)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeometryVars {
    namespace: Cow<'static, str>,
    css_prefix: Cow<'static, str>,
    x: f32,
    y: f32,
    transform_origin_x: f32,
    transform_origin_y: f32,
    transform_origin_css: Option<String>,
    available_width: f32,
    available_height: f32,
    anchor_width: f32,
    anchor_height: f32,
    content_width: f32,
    content_height: f32,
}

impl GeometryVars {
    pub const DEFAULT_NAMESPACE: &'static str = "overlay";
    pub const DEFAULT_CSS_PREFIX: &'static str = "ui";
    const VAR_FLOATING_X: &'static str = "floating-x";
    const VAR_FLOATING_Y: &'static str = "floating-y";
    const VAR_TRANSFORM_ORIGIN_X: &'static str = "transform-origin-x";
    const VAR_TRANSFORM_ORIGIN_Y: &'static str = "transform-origin-y";
    const VAR_AVAILABLE_WIDTH: &'static str = "available-width";
    const VAR_AVAILABLE_HEIGHT: &'static str = "available-height";
    const VAR_ANCHOR_WIDTH: &'static str = "anchor-width";
    const VAR_ANCHOR_HEIGHT: &'static str = "anchor-height";
    const VAR_CONTENT_WIDTH: &'static str = "content-width";
    const VAR_CONTENT_HEIGHT: &'static str = "content-height";

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        namespace: impl Into<Cow<'static, str>>,
        x: f32,
        y: f32,
        transform_origin_x: f32,
        transform_origin_y: f32,
        available_width: f32,
        available_height: f32,
        anchor_width: f32,
        anchor_height: f32,
        content_width: f32,
        content_height: f32,
    ) -> Self {
        Self {
            namespace: namespace.into(),
            css_prefix: Cow::Borrowed(Self::DEFAULT_CSS_PREFIX),
            x,
            y,
            transform_origin_x,
            transform_origin_y,
            transform_origin_css: None,
            available_width,
            available_height,
            anchor_width,
            anchor_height,
            content_width,
            content_height,
        }
    }

    pub fn with_transform_origin_css(mut self, value: impl Into<String>) -> Self {
        self.transform_origin_css = Some(value.into());
        self
    }

    pub fn transform_origin_css(&self) -> Option<&str> {
        self.transform_origin_css.as_deref()
    }

    pub fn with_css_prefix(mut self, css_prefix: impl Into<Cow<'static, str>>) -> Self {
        self.css_prefix = css_prefix.into();
        self
    }

    pub fn css_prefix(&self) -> &str {
        &self.css_prefix
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub const fn x(&self) -> f32 {
        self.x
    }

    pub const fn y(&self) -> f32 {
        self.y
    }

    pub const fn transform_origin_x(&self) -> f32 {
        self.transform_origin_x
    }

    pub const fn transform_origin_y(&self) -> f32 {
        self.transform_origin_y
    }

    pub const fn available_width(&self) -> f32 {
        self.available_width
    }

    pub const fn available_height(&self) -> f32 {
        self.available_height
    }

    pub const fn anchor_width(&self) -> f32 {
        self.anchor_width
    }

    pub const fn anchor_height(&self) -> f32 {
        self.anchor_height
    }

    pub const fn content_width(&self) -> f32 {
        self.content_width
    }

    pub const fn content_height(&self) -> f32 {
        self.content_height
    }

    pub fn variable_name(namespace: &str, suffix: &str) -> String {
        Self::variable_name_with_prefix(Self::DEFAULT_CSS_PREFIX, namespace, suffix)
    }

    pub fn variable_name_with_prefix(prefix: &str, namespace: &str, suffix: &str) -> String {
        format!("--{prefix}-{namespace}-{suffix}")
    }

    pub fn namespace_variable_name(&self, suffix: &str) -> String {
        Self::variable_name_with_prefix(self.css_prefix(), self.namespace(), suffix)
    }

    pub fn css_get(&self, name: &str) -> Option<String> {
        self.css_iter()
            .find_map(|(candidate, value)| (candidate == name).then_some(value))
    }

    pub fn get(&self, name: &str) -> Option<f32> {
        self.iter()
            .find_map(|(candidate, value)| (candidate == name).then_some(value))
    }

    pub fn css_iter(&self) -> impl Iterator<Item = (String, String)> {
        self.css_entries().into_iter()
    }

    pub fn iter(&self) -> impl Iterator<Item = (String, f32)> {
        self.entries().into_iter()
    }

    pub fn compatibility_alias_iter<'a>(
        &'a self,
        prefix: &'a str,
        anchor_label: &'a str,
    ) -> impl Iterator<Item = (String, String)> + 'a {
        self.compatibility_alias_entries(prefix, anchor_label)
            .into_iter()
    }

    pub fn transform_origin_css_value(&self) -> String {
        format!(
            "{} {}",
            Self::css_length(self.transform_origin_x),
            Self::css_length(self.transform_origin_y),
        )
    }

    /// Returns the unprefixed `--transform-origin` CSS value, preferring any
    /// arrow-aware / shift-aware expression set via [`Self::with_transform_origin_css`].
    pub fn unprefixed_transform_origin_css_value(&self) -> String {
        self.transform_origin_css
            .clone()
            .unwrap_or_else(|| self.transform_origin_css_value())
    }

    /// Unprefixed floating CSS custom property pairs:
    /// `--available-width`, `--available-height`, `--anchor-width`, `--anchor-height`,
    /// and `--transform-origin`.
    pub fn unprefixed_css_entries(&self) -> Vec<(String, String)> {
        vec![
            (
                String::from("--available-width"),
                Self::css_length(self.available_width),
            ),
            (
                String::from("--available-height"),
                Self::css_length(self.available_height),
            ),
            (
                String::from("--anchor-width"),
                Self::css_length(self.anchor_width),
            ),
            (
                String::from("--anchor-height"),
                Self::css_length(self.anchor_height),
            ),
            (
                String::from("--transform-origin"),
                self.unprefixed_transform_origin_css_value(),
            ),
        ]
    }

    pub fn unprefixed_css_iter(&self) -> impl Iterator<Item = (String, String)> {
        self.unprefixed_css_entries().into_iter()
    }

    /// Formats the unprefixed floating CSS custom properties into an inline style string.
    pub fn unprefixed_css_custom_properties(&self) -> String {
        serialize_css_custom_properties(&self.unprefixed_css_entries())
    }

    /// Seeded unprefixed available-size CSS variables emitted prior to the first `Size`
    /// middleware measurement pass so consumer `max-height: min(..., var(--available-height))`
    /// declarations resolve cleanly on frame 0.
    pub const fn unprefixed_seeded_css_custom_properties() -> &'static str {
        "--available-width: 100vw; --available-height: 100vh;"
    }

    fn compatibility_alias_variable_name(prefix: &str, suffix: &str) -> String {
        format!("--{prefix}-{suffix}")
    }

    fn css_entries(&self) -> Vec<(String, String)> {
        self.entries()
            .into_iter()
            .map(|(name, value)| (name, Self::css_length(value)))
            .collect()
    }

    fn entries(&self) -> Vec<(String, f32)> {
        vec![
            (self.namespace_variable_name(Self::VAR_FLOATING_X), self.x),
            (self.namespace_variable_name(Self::VAR_FLOATING_Y), self.y),
            (
                self.namespace_variable_name(Self::VAR_TRANSFORM_ORIGIN_X),
                self.transform_origin_x,
            ),
            (
                self.namespace_variable_name(Self::VAR_TRANSFORM_ORIGIN_Y),
                self.transform_origin_y,
            ),
            (
                self.namespace_variable_name(Self::VAR_AVAILABLE_WIDTH),
                self.available_width,
            ),
            (
                self.namespace_variable_name(Self::VAR_AVAILABLE_HEIGHT),
                self.available_height,
            ),
            (
                self.namespace_variable_name(Self::VAR_ANCHOR_WIDTH),
                self.anchor_width,
            ),
            (
                self.namespace_variable_name(Self::VAR_ANCHOR_HEIGHT),
                self.anchor_height,
            ),
            (
                self.namespace_variable_name(Self::VAR_CONTENT_WIDTH),
                self.content_width,
            ),
            (
                self.namespace_variable_name(Self::VAR_CONTENT_HEIGHT),
                self.content_height,
            ),
        ]
    }

    fn compatibility_alias_entries(
        &self,
        prefix: &str,
        anchor_label: &str,
    ) -> Vec<(String, String)> {
        vec![
            (
                Self::compatibility_alias_variable_name(prefix, "content-transform-origin"),
                self.transform_origin_css_value(),
            ),
            (
                Self::compatibility_alias_variable_name(prefix, "content-available-width"),
                Self::css_length(self.available_width),
            ),
            (
                Self::compatibility_alias_variable_name(prefix, "content-available-height"),
                Self::css_length(self.available_height),
            ),
            (
                Self::compatibility_alias_variable_name(prefix, &format!("{anchor_label}-width")),
                Self::css_length(self.anchor_width),
            ),
            (
                Self::compatibility_alias_variable_name(prefix, &format!("{anchor_label}-height")),
                Self::css_length(self.anchor_height),
            ),
        ]
    }

    fn css_length(value: f32) -> String {
        format!("{value}px")
    }
}

pub fn resolve_inline_align(align: PlacementAlign, direction: Direction) -> PlacementAlign {
    match (align, direction) {
        (PlacementAlign::Start, Direction::Rtl) => PlacementAlign::End,
        (PlacementAlign::End, Direction::Rtl) => PlacementAlign::Start,
        _ => align,
    }
}

/// Computes available width and height for a floating element inside `boundary`
/// after `collision_padding`, matching `floating-ui`'s `size` middleware math
/// with a `0.0` floor for CSS length emission.
#[allow(clippy::too_many_arguments)]
pub fn compute_available_size(
    side: PlacementSide,
    align: PlacementAlign,
    direction: Direction,
    floating_rect: Rect,
    boundary: Rect,
    collision_padding: f32,
    shift_x: bool,
    shift_y: bool,
) -> Size {
    let pad = collision_padding.max(0.0);
    let b_left = boundary.x() + pad;
    let b_top = boundary.y() + pad;
    let b_right = boundary.right() - pad;
    let b_bottom = boundary.bottom() - pad;

    let max_clip_w = (b_right - b_left).max(0.0);
    let max_clip_h = (b_bottom - b_top).max(0.0);

    let ov_top = b_top - floating_rect.y();
    let ov_bottom = floating_rect.bottom() - b_bottom;
    let ov_left = b_left - floating_rect.x();
    let ov_right = floating_rect.right() - b_right;

    let physical_side = side.resolve_physical(direction);
    let is_y_axis = matches!(physical_side, PlacementSide::Top | PlacementSide::Bottom);

    let mut avail_h = match physical_side {
        PlacementSide::Bottom => (b_bottom - floating_rect.y()).min(max_clip_h),
        PlacementSide::Top => (floating_rect.bottom() - b_top).min(max_clip_h),
        PlacementSide::Left | PlacementSide::Right => {
            if align == PlacementAlign::End {
                (floating_rect.bottom() - b_top).min(max_clip_h)
            } else {
                (b_bottom - floating_rect.y()).min(max_clip_h)
            }
        }
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    };

    let mut avail_w = match physical_side {
        PlacementSide::Right => (b_right - floating_rect.x()).min(max_clip_w),
        PlacementSide::Left => (floating_rect.right() - b_left).min(max_clip_w),
        PlacementSide::Top | PlacementSide::Bottom => {
            let left_align = if direction == Direction::Rtl {
                PlacementAlign::Start
            } else {
                PlacementAlign::End
            };
            if align == left_align {
                (floating_rect.right() - b_left).min(max_clip_w)
            } else {
                (b_right - floating_rect.x()).min(max_clip_w)
            }
        }
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    };

    if shift_x {
        avail_w = max_clip_w;
    }
    if shift_y {
        avail_h = max_clip_h;
    }

    if !shift_x && !shift_y && align == PlacementAlign::Center {
        if is_y_axis {
            avail_w = floating_rect.width() - 2.0 * ov_left.max(ov_right);
        } else {
            avail_h = floating_rect.height() - 2.0 * ov_top.max(ov_bottom);
        }
    }

    Size::new(avail_w.max(0.0), avail_h.max(0.0))
}

fn default_available_size(
    anchor: Rect,
    content: Size,
    side: PlacementSide,
    side_offset: f32,
) -> Size {
    let width = match side {
        PlacementSide::Right => anchor.right() + side_offset + content.width(),
        _ => anchor.right().max(content.width()),
    };
    let height = match side {
        PlacementSide::Bottom => anchor.bottom() + side_offset + content.height(),
        _ => anchor.bottom().max(content.height()),
    };

    Size::new(width.max(content.width()), height.max(content.height()))
}

#[allow(clippy::too_many_arguments)]
fn resolve_side(
    preferred_side: PlacementSide,
    anchor: Rect,
    content: Size,
    b_min_x: f32,
    b_max_x: f32,
    b_min_y: f32,
    b_max_y: f32,
    side_offset: f32,
) -> PlacementSide {
    let preferred_space =
        available_side_space(preferred_side, anchor, b_min_x, b_max_x, b_min_y, b_max_y);
    let required_space = required_side_space(preferred_side, content, side_offset);
    if preferred_space >= required_space {
        return preferred_side;
    }

    let opposite_side = preferred_side.opposite();
    let opposite_space =
        available_side_space(opposite_side, anchor, b_min_x, b_max_x, b_min_y, b_max_y);
    if opposite_space > preferred_space {
        return opposite_side;
    }

    preferred_side
}

fn available_side_space(
    side: PlacementSide,
    anchor: Rect,
    b_min_x: f32,
    b_max_x: f32,
    b_min_y: f32,
    b_max_y: f32,
) -> f32 {
    match side.resolve_physical(Direction::Ltr) {
        PlacementSide::Top => anchor.y() - b_min_y,
        PlacementSide::Right => b_max_x - anchor.right(),
        PlacementSide::Bottom => b_max_y - anchor.bottom(),
        PlacementSide::Left => anchor.x() - b_min_x,
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    }
}

fn required_side_space(side: PlacementSide, content: Size, side_offset: f32) -> f32 {
    match side.resolve_physical(Direction::Ltr) {
        PlacementSide::Top | PlacementSide::Bottom => content.height() + side_offset,
        PlacementSide::Right | PlacementSide::Left => content.width() + side_offset,
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    }
}

fn reference_is_hidden_in_boundary(anchor: Rect, boundary: Rect) -> bool {
    anchor.width() <= 0.0
        || anchor.height() <= 0.0
        || anchor.right() <= boundary.x()
        || anchor.bottom() <= boundary.y()
        || anchor.x() >= boundary.right()
        || anchor.y() >= boundary.bottom()
}

pub fn arrow_position(
    side: PlacementSide,
    anchor: Rect,
    content: Size,
    x: f32,
    y: f32,
    arrow_padding: f32,
) -> FloatingArrowPosition {
    let margin = if arrow_padding > 0.0 {
        arrow_padding
    } else {
        DEFAULT_ARROW_EDGE_MARGIN
    };

    match side.resolve_physical(Direction::Ltr) {
        PlacementSide::Top | PlacementSide::Bottom => {
            let center_x = anchor.center_x() - x;
            let can_center = content.width() >= margin * 2.0
                && center_x >= margin
                && center_x <= content.width() - margin;
            FloatingArrowPosition::new(can_center.then_some(center_x), None, !can_center)
                .with_uncentered(!can_center)
        }
        PlacementSide::Right | PlacementSide::Left => {
            let center_y = anchor.center_y() - y;
            let can_center = content.height() >= margin * 2.0
                && center_y >= margin
                && center_y <= content.height() - margin;
            FloatingArrowPosition::new(None, can_center.then_some(center_y), !can_center)
                .with_uncentered(!can_center)
        }
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    }
}

fn aligned_horizontal(anchor: Rect, content: Size, align: PlacementAlign) -> f32 {
    match align {
        PlacementAlign::Start => anchor.x(),
        PlacementAlign::Center => anchor.x() + ((anchor.width() - content.width()) / 2.0),
        PlacementAlign::End => anchor.right() - content.width(),
    }
}

fn aligned_vertical(anchor: Rect, content: Size, align: PlacementAlign) -> f32 {
    match align {
        PlacementAlign::Start => anchor.y(),
        PlacementAlign::Center => anchor.y() + ((anchor.height() - content.height()) / 2.0),
        PlacementAlign::End => anchor.bottom() - content.height(),
    }
}

pub fn aligned_horizontal_point(anchor: Rect, align: PlacementAlign) -> f32 {
    match align {
        PlacementAlign::Start => anchor.x(),
        PlacementAlign::Center => anchor.center_x(),
        PlacementAlign::End => anchor.right(),
    }
}

pub fn aligned_vertical_point(anchor: Rect, align: PlacementAlign) -> f32 {
    match align {
        PlacementAlign::Start => anchor.y(),
        PlacementAlign::Center => anchor.center_y(),
        PlacementAlign::End => anchor.bottom(),
    }
}

pub fn clamp_to_extent(value: f32, extent: f32) -> f32 {
    value.clamp(0.0, extent.max(0.0))
}

/// Normalizes a CSSOM computed `z-index` string for floating wrapper hoisting.
///
/// Returns `None` for `None`, empty/whitespace-only strings, or `"auto"` (case-insensitive)
/// so the outer floating wrapper omits `z-index:` when no explicit stacking layer is set.
/// Preserves explicit integer values including `"0"` and negative integers like `"-1"`.
pub fn normalize_hoisted_z_index(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Serializes CSS custom property `(name, value)` pairs into a single inline style declaration string.
pub fn serialize_css_custom_properties<K, V>(entries: &[(K, V)]) -> String
where
    K: AsRef<str>,
    V: AsRef<str>,
{
    let mut style = String::new();
    for (index, (name, value)) in entries.iter().enumerate() {
        if index > 0 {
            style.push(' ');
        }
        style.push_str(name.as_ref());
        style.push_str(": ");
        style.push_str(value.as_ref());
        style.push(';');
    }
    style
}

/// Formats unprefixed floating CSS variables (`--available-width`, `--available-height`,
/// `--anchor-width`, `--anchor-height`, `--transform-origin`), seeding `--available-width: 100vw`
/// and `--available-height: 100vh` when `geometry` is `None` (prior to the first `Size` pass).
pub fn format_unprefixed_floating_css_vars(geometry: Option<&GeometryVars>) -> String {
    match geometry {
        Some(geom) => geom.unprefixed_css_custom_properties(),
        None => GeometryVars::unprefixed_seeded_css_custom_properties().to_string(),
    }
}

/// Computes adaptive inset style mode and `(inset_x, inset_y)` coordinates for
/// [`FloatingPositionStyleMode::InsetAdaptiveOrigin`]:
/// - Physical `Left` -> `right = container.width - (raw_x + floating.width)`
/// - Physical `Top` -> `bottom = container.height - (raw_y + floating.height)`
/// - Physical `Right` | `Bottom` -> `left = raw_x`, `top = raw_y`
pub fn compute_adaptive_origin_inset(
    side: PlacementSide,
    direction: Direction,
    raw_x: f32,
    raw_y: f32,
    floating_size: Size,
    container_size: Size,
) -> (FloatingPositionStyleMode, f32, f32) {
    let physical = side.resolve_physical(direction);
    let mode = FloatingPositionStyleMode::adaptive_origin_for_side(physical, direction);
    let inset_x = if physical == PlacementSide::Left {
        container_size.width() - (raw_x + floating_size.width())
    } else {
        raw_x
    };
    let inset_y = if physical == PlacementSide::Top {
        container_size.height() - (raw_y + floating_size.height())
    } else {
        raw_y
    };
    (mode, inset_x, inset_y)
}

/// Computes the arrow-aware and shift-aware CSS `--transform-origin` expression
/// (`"<crossOrigin> <sideOrigin>"` for vertical sides, `"<sideOrigin> <crossOrigin>"`
/// for horizontal sides).
#[allow(clippy::too_many_arguments)]
pub fn compute_floating_transform_origin(
    side: PlacementSide,
    align: PlacementAlign,
    direction: Direction,
    side_offset: f32,
    shift_x: f32,
    shift_y: f32,
    cross_axis_shift_enabled: bool,
    has_arrow: bool,
    arrow_offset: Option<f32>,
    arrow_size: f32,
    anchor_center_y_minus_y: f32,
) -> String {
    let physical = side.resolve_physical(direction);
    let is_vertical = matches!(physical, PlacementSide::Top | PlacementSide::Bottom);
    let is_rtl = direction == Direction::Rtl;

    let shift_along_cross = if is_vertical { shift_x } else { shift_y };
    let cross_origin =
        if !has_arrow && align != PlacementAlign::Center && shift_along_cross.abs() <= 1.0 {
            if (align == PlacementAlign::Start) == (is_vertical && is_rtl) {
                String::from("100%")
            } else {
                String::from("0%")
            }
        } else {
            let offset = arrow_offset.unwrap_or(0.0);
            format!("{}px", offset + arrow_size / 2.0)
        };

    let mut side_origin = if matches!(physical, PlacementSide::Top | PlacementSide::Left) {
        format!("calc(100% + {}px)", side_offset)
    } else {
        format!("{}px", -side_offset)
    };
    if cross_axis_shift_enabled && is_vertical && shift_y.abs() > side_offset {
        side_origin = format!("{}px", anchor_center_y_minus_y);
    }

    if is_vertical {
        format!("{cross_origin} {side_origin}")
    } else {
        format!("{side_origin} {cross_origin}")
    }
}

/// Computes outer `<span>` edge-anchor positioning and rotation styles for floating
/// overlay arrows across all four placement sides.
///
/// The inner `<svg>` uses a downward-pointing `<polygon points="0,0 30,0 15,10" />` whose
/// local `+Y` points away from the content box toward the anchor on every side after the
/// outer wrapper transform is applied.
pub fn compute_arrow_wrapper_style(
    side: PlacementSide,
    arrow_pos: Option<(Option<f32>, Option<f32>)>,
    hidden: bool,
) -> String {
    let physical = side.resolve_physical(Direction::Ltr);
    let base_side = physical.opposite().as_str();
    let (arrow_x, arrow_y) = arrow_pos.unwrap_or((None, None));
    let mut style = String::from("position: absolute;");
    if let Some(x) = arrow_x {
        style.push_str(&format!(" left: {x}px;"));
    }
    if let Some(y) = arrow_y {
        style.push_str(&format!(" top: {y}px;"));
    }
    style.push_str(&format!(" {base_side}: 0;"));
    match physical {
        PlacementSide::Top => {
            style.push_str(" transform: translateY(100%);");
        }
        PlacementSide::Right => {
            style.push_str(
                " transform-origin: 0 0; transform: translateY(50%) rotate(90deg) translateX(-50%);",
            );
        }
        PlacementSide::Bottom => {
            style.push_str(" transform-origin: center 0; transform: rotate(180deg);");
        }
        PlacementSide::Left => {
            style.push_str(
                " transform-origin: 100% 0; transform: translateY(50%) rotate(-90deg) translateX(50%);",
            );
        }
        PlacementSide::InlineStart | PlacementSide::InlineEnd => unreachable!(),
    }
    if hidden {
        style.push_str(" visibility: hidden;");
    }
    style
}

/// Computes canonical inline CSS edge-anchor positioning and rotation styles for floating
/// overlay arrows, delegating to [`compute_arrow_wrapper_style`] so all arrows anchor
/// consistently to the outer content edge across all four sides.
pub fn compute_arrow_inline_style(
    side: PlacementSide,
    arrow_pos: Option<(Option<f32>, Option<f32>)>,
    width: f32,
    height: f32,
    arrow_padding: f32,
    edge_offset: bool,
) -> String {
    let _ = (width, height, arrow_padding, edge_offset);
    compute_arrow_wrapper_style(side, arrow_pos, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_hoisted_z_index_distinguishes_auto_zero_and_negative() {
        assert_eq!(normalize_hoisted_z_index(None), None);
        assert_eq!(normalize_hoisted_z_index(Some("")), None);
        assert_eq!(normalize_hoisted_z_index(Some("   ")), None);
        assert_eq!(normalize_hoisted_z_index(Some("auto")), None);
        assert_eq!(normalize_hoisted_z_index(Some("AUTO")), None);
        assert_eq!(normalize_hoisted_z_index(Some("  Auto  ")), None);

        assert_eq!(normalize_hoisted_z_index(Some("0")), Some("0".to_string()));
        assert_eq!(
            normalize_hoisted_z_index(Some("-1")),
            Some("-1".to_string())
        );
        assert_eq!(
            normalize_hoisted_z_index(Some("50")),
            Some("50".to_string())
        );
        assert_eq!(
            normalize_hoisted_z_index(Some(" 9999 ")),
            Some("9999".to_string())
        );
    }

    #[test]
    fn wrapper_style_emits_or_omits_z_index_cleanly() {
        let placement = FloatingLayer::new(PlacementSide::Bottom)
            .position(Rect::new(10.0, 20.0, 100.0, 32.0), Size::new(160.0, 80.0));

        let ready_none = placement.wrapper_style(FloatingReadiness::Ready, None);
        assert!(!ready_none.contains("z-index:"));

        let ready_50 = placement.wrapper_style(FloatingReadiness::Ready, Some("50"));
        assert!(ready_50.contains(" z-index: 50;"));

        let ready_0 = placement.wrapper_style(FloatingReadiness::Ready, Some("0"));
        assert!(ready_0.contains(" z-index: 0;"));

        let ready_neg = placement.wrapper_style(FloatingReadiness::Ready, Some("-1"));
        assert!(ready_neg.contains(" z-index: -1;"));

        let measuring_none = FloatingReadiness::wrapper_measuring_style(None);
        assert!(!measuring_none.contains("z-index:"));

        let measuring_50 = FloatingReadiness::wrapper_measuring_style(Some("50"));
        assert!(measuring_50.contains(" z-index: 50;"));
    }

    #[test]
    fn serialize_css_custom_properties_formats_pairs_cleanly() {
        assert_eq!(serialize_css_custom_properties::<&str, &str>(&[]), "");
        assert_eq!(
            serialize_css_custom_properties(&[("--ui-a", "10px"), ("--ui-b", "20px 0px")]),
            "--ui-a: 10px; --ui-b: 20px 0px;"
        );
    }

    #[test]
    fn compute_arrow_wrapper_style_covers_all_four_sides_and_hidden() {
        assert_eq!(
            compute_arrow_wrapper_style(PlacementSide::Top, Some((Some(12.0), None)), false),
            "position: absolute; left: 12px; bottom: 0; transform: translateY(100%);"
        );
        assert_eq!(
            compute_arrow_wrapper_style(PlacementSide::Bottom, Some((Some(12.0), None)), false),
            "position: absolute; left: 12px; top: 0; transform-origin: center 0; transform: rotate(180deg);"
        );
        assert_eq!(
            compute_arrow_wrapper_style(PlacementSide::Right, Some((None, Some(8.0))), false),
            "position: absolute; top: 8px; left: 0; transform-origin: 0 0; transform: translateY(50%) rotate(90deg) translateX(-50%);"
        );
        assert_eq!(
            compute_arrow_wrapper_style(PlacementSide::Left, Some((None, Some(8.0))), false),
            "position: absolute; top: 8px; right: 0; transform-origin: 100% 0; transform: translateY(50%) rotate(-90deg) translateX(50%);"
        );
        assert_eq!(
            compute_arrow_wrapper_style(PlacementSide::Top, None, true),
            "position: absolute; bottom: 0; transform: translateY(100%); visibility: hidden;"
        );
    }

    #[test]
    fn compute_arrow_inline_style_unifies_edge_offset_to_outer_edge() {
        let with_false = compute_arrow_inline_style(
            PlacementSide::Top,
            Some((Some(12.0), None)),
            10.0,
            5.0,
            0.0,
            false,
        );
        let with_true = compute_arrow_inline_style(
            PlacementSide::Top,
            Some((Some(12.0), None)),
            10.0,
            5.0,
            4.0,
            true,
        );
        assert_eq!(with_false, with_true);
        assert_eq!(
            with_false,
            "position: absolute; left: 12px; bottom: 0; transform: translateY(100%);"
        );
    }

    #[test]
    fn logical_placement_sides_resolve_symmetrically_in_ltr_and_rtl() {
        assert_eq!(PlacementSide::InlineStart.as_str(), "inline-start");
        assert_eq!(PlacementSide::InlineEnd.as_str(), "inline-end");
        assert_eq!(PlacementSide::InlineStart.opposite(), PlacementSide::InlineEnd);
        assert_eq!(PlacementSide::InlineEnd.opposite(), PlacementSide::InlineStart);

        // LTR: InlineStart -> Left, InlineEnd -> Right
        assert_eq!(
            PlacementSide::InlineStart.resolve_physical(Direction::Ltr),
            PlacementSide::Left
        );
        assert_eq!(
            PlacementSide::InlineEnd.resolve_physical(Direction::Ltr),
            PlacementSide::Right
        );

        // RTL: InlineStart -> Right, InlineEnd -> Left
        assert_eq!(
            PlacementSide::InlineStart.resolve_physical(Direction::Rtl),
            PlacementSide::Right
        );
        assert_eq!(
            PlacementSide::InlineEnd.resolve_physical(Direction::Rtl),
            PlacementSide::Left
        );

        // Physical sides remain unchanged in both directions
        for side in [
            PlacementSide::Top,
            PlacementSide::Right,
            PlacementSide::Bottom,
            PlacementSide::Left,
        ] {
            assert_eq!(side.resolve_physical(Direction::Ltr), side);
            assert_eq!(side.resolve_physical(Direction::Rtl), side);
        }

        // Round-trip projection back to logical side when logical was requested
        assert_eq!(
            PlacementSide::Left.to_logical(PlacementSide::InlineStart, Direction::Ltr),
            PlacementSide::InlineStart
        );
        assert_eq!(
            PlacementSide::Right.to_logical(PlacementSide::InlineStart, Direction::Rtl),
            PlacementSide::InlineStart
        );
        assert_eq!(
            PlacementSide::Right.to_logical(PlacementSide::InlineEnd, Direction::Ltr),
            PlacementSide::InlineEnd
        );
        assert_eq!(
            PlacementSide::Left.to_logical(PlacementSide::InlineEnd, Direction::Rtl),
            PlacementSide::InlineEnd
        );
        assert_eq!(
            PlacementSide::Left.to_logical(PlacementSide::Left, Direction::Rtl),
            PlacementSide::Left
        );
    }

    #[test]
    fn inset_adaptive_origin_emits_left_top_for_bottom_right_and_right_bottom_for_top_left_without_translate() {
        let viewport = Size::new(1000.0, 800.0);
        let floating = Size::new(200.0, 100.0);
        let geom = GeometryVars::new("overlay", 120.0, 240.0, 0.0, 0.0, 800.0, 500.0, 80.0, 32.0, 200.0, 100.0);

        // Bottom -> left + top, no transform: translate
        let (mode, ix, iy) = compute_adaptive_origin_inset(
            PlacementSide::Bottom,
            Direction::Ltr,
            120.0,
            240.0,
            floating,
            viewport,
        );
        let bottom_placement = FloatingPlacement::new(
            PlacementSide::Bottom,
            PlacementAlign::Start,
            geom.clone(),
            FloatingArrowPosition::default(),
            false,
        )
        .with_position_method(FloatingPositionMethod::Absolute)
        .with_style_mode(mode)
        .with_inset_coords(ix, iy);
        let bottom_style = FloatingReadiness::Ready.position_style(Some(&bottom_placement));
        assert!(bottom_style.contains("position: absolute;"));
        assert!(bottom_style.contains("left: 120px; right: auto; top: 240px; bottom: auto;"));
        assert!(!bottom_style.contains("transform: translate"));

        // Right -> left + top, no transform: translate
        let (mode, ix, iy) = compute_adaptive_origin_inset(
            PlacementSide::Right,
            Direction::Ltr,
            120.0,
            240.0,
            floating,
            viewport,
        );
        let right_placement = FloatingPlacement::new(
            PlacementSide::Right,
            PlacementAlign::Start,
            geom.clone(),
            FloatingArrowPosition::default(),
            false,
        )
        .with_position_method(FloatingPositionMethod::Absolute)
        .with_style_mode(mode)
        .with_inset_coords(ix, iy);
        let right_style = FloatingReadiness::Ready.position_style(Some(&right_placement));
        assert!(right_style.contains("left: 120px; right: auto; top: 240px; bottom: auto;"));
        assert!(!right_style.contains("transform: translate"));

        // Top -> left + bottom (= 800 - (240 + 100) = 460), no transform: translate
        let (mode, ix, iy) = compute_adaptive_origin_inset(
            PlacementSide::Top,
            Direction::Ltr,
            120.0,
            240.0,
            floating,
            viewport,
        );
        let top_placement = FloatingPlacement::new(
            PlacementSide::Top,
            PlacementAlign::Start,
            geom.clone(),
            FloatingArrowPosition::default(),
            false,
        )
        .with_position_method(FloatingPositionMethod::Absolute)
        .with_style_mode(mode)
        .with_inset_coords(ix, iy);
        let top_style = FloatingReadiness::Ready.position_style(Some(&top_placement));
        assert!(top_style.contains("left: 120px; right: auto; bottom: 460px; top: auto;"));
        assert!(!top_style.contains("transform: translate"));

        // Left -> right (= 1000 - (120 + 200) = 680) + top, no transform: translate
        let (mode, ix, iy) = compute_adaptive_origin_inset(
            PlacementSide::Left,
            Direction::Ltr,
            120.0,
            240.0,
            floating,
            viewport,
        );
        let left_placement = FloatingPlacement::new(
            PlacementSide::Left,
            PlacementAlign::Start,
            geom,
            FloatingArrowPosition::default(),
            false,
        )
        .with_position_method(FloatingPositionMethod::Absolute)
        .with_style_mode(mode)
        .with_inset_coords(ix, iy);
        let left_style = FloatingReadiness::Ready.position_style(Some(&left_placement));
        assert!(left_style.contains("right: 680px; left: auto; top: 240px; bottom: auto;"));
        assert!(!left_style.contains("transform: translate"));
    }

    #[test]
    fn transform_translate_preserves_legacy_position_style_exactly() {
        let geom = GeometryVars::new("popover", 42.0, 96.0, 10.0, 0.0, 400.0, 300.0, 80.0, 32.0, 160.0, 80.0);
        let placement = FloatingPlacement::new(
            PlacementSide::Bottom,
            PlacementAlign::Start,
            geom,
            FloatingArrowPosition::default(),
            false,
        );
        assert_eq!(
            FloatingReadiness::Ready.position_style(Some(&placement)),
            "position: fixed; left: 0px; top: 0px; transform: translate(42px, 96px); visibility: visible; pointer-events: auto;"
        );
    }

    #[test]
    fn unprefixed_css_vars_seed_100vw_100vh_and_format_measured_values() {
        assert_eq!(
            format_unprefixed_floating_css_vars(None),
            "--available-width: 100vw; --available-height: 100vh;"
        );

        let geom = GeometryVars::new("overlay", 10.0, 20.0, 0.0, 0.0, 640.0, 420.0, 120.0, 36.0, 300.0, 200.0)
            .with_transform_origin_css("0% -8px");
        let formatted = format_unprefixed_floating_css_vars(Some(&geom));
        assert_eq!(
            formatted,
            "--available-width: 640px; --available-height: 420px; --anchor-width: 120px; --anchor-height: 36px; --transform-origin: 0% -8px;"
        );
        // Legacy compatibility alias format remains numeric px
        assert_eq!(geom.transform_origin_css_value(), "0px 0px");
    }

    #[test]
    fn floating_transform_origin_handles_aligned_rtl_shifted_and_arrow_cases() {
        // Arrowless bottom-start in LTR, unshifted -> "0% -8px"
        assert_eq!(
            compute_floating_transform_origin(
                PlacementSide::Bottom,
                PlacementAlign::Start,
                Direction::Ltr,
                8.0,
                0.0,
                0.0,
                false,
                false,
                None,
                0.0,
                0.0,
            ),
            "0% -8px"
        );
        // Arrowless bottom-start in RTL, unshifted -> "100% -8px"
        assert_eq!(
            compute_floating_transform_origin(
                PlacementSide::Bottom,
                PlacementAlign::Start,
                Direction::Rtl,
                8.0,
                0.0,
                0.0,
                false,
                false,
                None,
                0.0,
                0.0,
            ),
            "100% -8px"
        );
        // Arrowless top-end in LTR, unshifted -> "100% calc(100% + 6px)"
        assert_eq!(
            compute_floating_transform_origin(
                PlacementSide::Top,
                PlacementAlign::End,
                Direction::Ltr,
                6.0,
                0.0,
                0.0,
                false,
                false,
                None,
                0.0,
                0.0,
            ),
            "100% calc(100% + 6px)"
        );
        // With arrow on bottom side -> arrow_offset + arrow_size / 2
        assert_eq!(
            compute_floating_transform_origin(
                PlacementSide::Bottom,
                PlacementAlign::Start,
                Direction::Ltr,
                8.0,
                0.0,
                0.0,
                false,
                true,
                Some(36.0),
                12.0,
                0.0,
            ),
            "42px -8px"
        );
        // Shifted beyond 1px on bottom-start -> uses arrow/center offset instead of 0%
        assert_eq!(
            compute_floating_transform_origin(
                PlacementSide::Bottom,
                PlacementAlign::Start,
                Direction::Ltr,
                8.0,
                -24.0,
                0.0,
                false,
                false,
                Some(50.0),
                0.0,
                0.0,
            ),
            "50px -8px"
        );
    }

    #[test]
    fn floating_arrow_position_uncentered_defaults_round_trips_and_tracks_clamping() {
        let default_arrow = FloatingArrowPosition::default();
        assert!(!default_arrow.uncentered());

        let created = FloatingArrowPosition::new(Some(12.0), None, false);
        assert!(!created.uncentered());
        assert!(created.with_uncentered(true).uncentered());
        assert!(!created.with_uncentered(true).with_uncentered(false).uncentered());

        let anchor = Rect::new(100.0, 100.0, 40.0, 20.0);
        let content = Size::new(120.0, 40.0);

        // Centered horizontally over anchor: center_x = 120 - 60 = 60, within [5, 115]
        let centered_top = arrow_position(PlacementSide::Top, anchor, content, 60.0, 50.0, 5.0);
        assert_eq!(centered_top.x(), Some(60.0));
        assert!(!centered_top.hidden());
        assert!(!centered_top.uncentered());

        // Shifted far so anchor center falls outside [5, 115] -> uncentered
        let clamped_top = arrow_position(PlacementSide::Top, anchor, content, 118.0, 50.0, 5.0);
        assert_eq!(clamped_top.x(), None);
        assert!(clamped_top.hidden());
        assert!(clamped_top.uncentered());

        // Vertical axis: centered vs clamped
        let centered_right =
            arrow_position(PlacementSide::Right, anchor, content, 150.0, 90.0, 5.0);
        assert_eq!(centered_right.y(), Some(20.0));
        assert!(!centered_right.hidden());
        assert!(!centered_right.uncentered());

        let clamped_right =
            arrow_position(PlacementSide::Right, anchor, content, 150.0, 108.0, 5.0);
        assert_eq!(clamped_right.y(), None);
        assert!(clamped_right.hidden());
        assert!(clamped_right.uncentered());
    }

    #[test]
    fn wrapper_style_omits_min_width_max_content_only_for_inset_adaptive_origin() {
        let base_placement = FloatingLayer::new(PlacementSide::Bottom)
            .with_align(PlacementAlign::Start)
            .with_available_space(Size::new(640.0, 480.0))
            .position(Rect::new(20.0, 40.0, 80.0, 32.0), Size::new(200.0, 120.0));

        // TransformTranslate (Ready) preserves min-width: max-content;.
        let translate_ready = base_placement.wrapper_style(FloatingReadiness::Ready, Some("50"));
        assert!(translate_ready.contains("transform: translate("));
        assert!(translate_ready.contains("min-width: max-content;"));

        // TransformTranslate (Measuring) preserves min-width: max-content; and width: max-content;.
        let translate_measuring =
            base_placement.wrapper_style(FloatingReadiness::Measuring, Some("50"));
        assert!(translate_measuring.contains("min-width: max-content;"));
        assert!(translate_measuring.contains("width: max-content;"));

        // InsetAdaptiveOrigin (Ready, Left/Top) emits opposite auto resets and omits max-content sizing.
        let inset_placement = base_placement
            .clone()
            .with_style_mode(FloatingPositionStyleMode::InsetAdaptiveOrigin {
                side_x: FloatingInsetSideX::Left,
                side_y: FloatingInsetSideY::Top,
            })
            .with_inset_coords(20.0, 72.0);
        let inset_ready = inset_placement.wrapper_style(FloatingReadiness::Ready, Some("50"));
        assert!(inset_ready.contains("left: 20px; right: auto;"));
        assert!(inset_ready.contains("top: 72px; bottom: auto;"));
        assert!(!inset_ready.contains("min-width: max-content;"));
        assert!(!inset_ready.contains("width: max-content;"));

        // InsetAdaptiveOrigin (Ready, Right/Bottom flip) emits left: auto; and top: auto;.
        let flipped_placement = base_placement
            .with_style_mode(FloatingPositionStyleMode::InsetAdaptiveOrigin {
                side_x: FloatingInsetSideX::Right,
                side_y: FloatingInsetSideY::Bottom,
            })
            .with_inset_coords(30.0, 44.0);
        let flipped_ready = flipped_placement.wrapper_style(FloatingReadiness::Ready, Some("50"));
        assert!(flipped_ready.contains("right: 30px; left: auto;"));
        assert!(flipped_ready.contains("bottom: 44px; top: auto;"));
        assert!(!flipped_ready.contains("min-width: max-content;"));
        assert!(!flipped_ready.contains("width: max-content;"));

        // InsetAdaptiveOrigin (Measuring) uses unpositioned_style_adaptive() with no max-content sizing.
        let inset_measuring =
            inset_placement.wrapper_style(FloatingReadiness::Measuring, Some("50"));
        assert!(inset_measuring.contains("left: 0px; right: auto;"));
        assert!(inset_measuring.contains("top: 0px; bottom: auto;"));
        assert!(!inset_measuring.contains("min-width: max-content;"));
        assert!(!inset_measuring.contains("width: max-content;"));
        assert_eq!(
            inset_measuring,
            FloatingReadiness::wrapper_measuring_style_adaptive(Some("50"))
        );
    }
}
