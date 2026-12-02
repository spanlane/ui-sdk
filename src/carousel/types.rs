use alloc::vec::Vec;

use crate::{
    foundation::shared::{Direction, Orientation},
    kernel::{KeyModifiers, NavKey},
};

pub const CAROUSEL_PARTS: [CarouselPart; 9] = [
    CarouselPart::Root,
    CarouselPart::Viewport,
    CarouselPart::Content,
    CarouselPart::Item,
    CarouselPart::Previous,
    CarouselPart::Next,
    CarouselPart::IndicatorGroup,
    CarouselPart::Indicator,
    CarouselPart::PlayToggle,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselPart {
    Root,
    Viewport,
    Content,
    Item,
    Previous,
    Next,
    IndicatorGroup,
    Indicator,
    PlayToggle,
}

impl CarouselPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Viewport => "viewport",
            Self::Content => "content",
            Self::Item => "item",
            Self::Previous => "previous",
            Self::Next => "next",
            Self::IndicatorGroup => "indicator-group",
            Self::Indicator => "indicator",
            Self::PlayToggle => "play-toggle",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl CarouselOrientation {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    pub const fn is_horizontal(&self) -> bool {
        matches!(self, Self::Horizontal)
    }

    pub const fn is_vertical(&self) -> bool {
        matches!(self, Self::Vertical)
    }
}

impl From<CarouselOrientation> for Orientation {
    fn from(orientation: CarouselOrientation) -> Self {
        match orientation {
            CarouselOrientation::Horizontal => Orientation::Horizontal,
            CarouselOrientation::Vertical => Orientation::Vertical,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselAlign {
    #[default]
    Start,
    Center,
    End,
}

impl CarouselAlign {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselSlidesPerMove {
    Count(usize),
    Auto,
}

impl Default for CarouselSlidesPerMove {
    fn default() -> Self {
        Self::Count(1)
    }
}

impl CarouselSlidesPerMove {
    pub const fn fixed_step(self) -> Option<usize> {
        match self {
            Self::Count(n) => Some(if n == 0 { 1 } else { n }),
            Self::Auto => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CarouselOptions {
    pub orientation: CarouselOrientation,
    pub direction: Direction,
    pub align: CarouselAlign,
    pub slides_per_move: CarouselSlidesPerMove,
    pub loop_slides: bool,
    pub start_index: usize,
    pub drag_free: bool,
    pub drag: bool,
    pub skip_snaps: bool,
    pub autoplay: bool,
    pub interval_ms: u32,
    pub disabled: bool,
}

impl Default for CarouselOptions {
    fn default() -> Self {
        Self {
            orientation: CarouselOrientation::Horizontal,
            direction: Direction::Ltr,
            align: CarouselAlign::Start,
            slides_per_move: CarouselSlidesPerMove::Count(1),
            loop_slides: false,
            start_index: 0,
            drag_free: false,
            drag: true,
            skip_snaps: false,
            autoplay: false,
            interval_ms: 5000,
            disabled: false,
        }
    }
}

impl CarouselOptions {
    pub const fn new() -> Self {
        Self {
            orientation: CarouselOrientation::Horizontal,
            direction: Direction::Ltr,
            align: CarouselAlign::Start,
            slides_per_move: CarouselSlidesPerMove::Count(1),
            loop_slides: false,
            start_index: 0,
            drag_free: false,
            drag: true,
            skip_snaps: false,
            autoplay: false,
            interval_ms: 5000,
            disabled: false,
        }
    }

    pub const fn with_orientation(mut self, orientation: CarouselOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub const fn with_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    pub const fn with_align(mut self, align: CarouselAlign) -> Self {
        self.align = align;
        self
    }

    pub const fn with_slides_per_move(mut self, slides_per_move: CarouselSlidesPerMove) -> Self {
        self.slides_per_move = slides_per_move;
        self
    }

    pub const fn with_loop(mut self, loop_slides: bool) -> Self {
        self.loop_slides = loop_slides;
        self
    }

    pub const fn with_start_index(mut self, start_index: usize) -> Self {
        self.start_index = start_index;
        self
    }

    pub const fn with_drag_free(mut self, drag_free: bool) -> Self {
        self.drag_free = drag_free;
        self
    }

    pub const fn with_drag(mut self, drag: bool) -> Self {
        self.drag = drag;
        self
    }

    pub const fn with_skip_snaps(mut self, skip_snaps: bool) -> Self {
        self.skip_snaps = skip_snaps;
        self
    }

    pub const fn with_autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    pub const fn with_interval_ms(mut self, interval_ms: u32) -> Self {
        self.interval_ms = interval_ms;
        self
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselKeyIntent {
    Previous,
    Next,
    First,
    Last,
}

impl CarouselKeyIntent {
    /// Translates a host-neutral [`NavKey`] and [`KeyModifiers`] into a carousel
    /// viewport navigation intent. Any active modifier key rejects the shortcut.
    pub fn from_nav_key(
        key: NavKey,
        modifiers: KeyModifiers,
        orientation: CarouselOrientation,
        direction: Direction,
    ) -> Option<Self> {
        if !modifiers.is_empty() {
            return None;
        }
        match key {
            NavKey::Home => Some(Self::First),
            NavKey::End => Some(Self::Last),
            NavKey::ArrowLeft => match orientation {
                CarouselOrientation::Horizontal => Some(match direction {
                    Direction::Ltr => Self::Previous,
                    Direction::Rtl => Self::Next,
                }),
                CarouselOrientation::Vertical => None,
            },
            NavKey::ArrowRight => match orientation {
                CarouselOrientation::Horizontal => Some(match direction {
                    Direction::Ltr => Self::Next,
                    Direction::Rtl => Self::Previous,
                }),
                CarouselOrientation::Vertical => None,
            },
            NavKey::ArrowUp => match orientation {
                CarouselOrientation::Vertical => Some(Self::Previous),
                CarouselOrientation::Horizontal => None,
            },
            NavKey::ArrowDown => match orientation {
                CarouselOrientation::Vertical => Some(Self::Next),
                CarouselOrientation::Horizontal => None,
            },
            _ => None,
        }
    }

    /// Translates a host-neutral [`NavKey`] and [`KeyModifiers`] on an indicator
    /// tablist into a navigation intent. Both arrow axes move between indicators
    /// so horizontal dot strips under a vertical carousel remain keyboard-navigable.
    /// Any active modifier key rejects the shortcut.
    pub fn from_indicator_nav_key(
        key: NavKey,
        modifiers: KeyModifiers,
        direction: Direction,
    ) -> Option<Self> {
        if !modifiers.is_empty() {
            return None;
        }
        match key {
            NavKey::Home => Some(Self::First),
            NavKey::End => Some(Self::Last),
            NavKey::ArrowUp => Some(Self::Previous),
            NavKey::ArrowDown => Some(Self::Next),
            NavKey::ArrowLeft => Some(match direction {
                Direction::Ltr => Self::Previous,
                Direction::Rtl => Self::Next,
            }),
            NavKey::ArrowRight => Some(match direction {
                Direction::Ltr => Self::Next,
                Direction::Rtl => Self::Previous,
            }),
            _ => None,
        }
    }

    /// Translates a host-neutral DOM key name into a carousel navigation intent
    /// for the viewport axis and text direction.
    pub fn from_key(
        key: &str,
        orientation: CarouselOrientation,
        direction: Direction,
    ) -> Option<Self> {
        let nav_key = NavKey::from_key_str(key)?;
        Self::from_nav_key(nav_key, KeyModifiers::none(), orientation, direction)
    }

    /// Translates a key on an indicator tablist into a navigation intent.
    /// Both arrow axes move between indicators so horizontal dot strips under
    /// a vertical carousel remain keyboard-navigable.
    pub fn from_indicator_key(key: &str, direction: Direction) -> Option<Self> {
        let nav_key = NavKey::from_key_str(key)?;
        Self::from_indicator_nav_key(nav_key, KeyModifiers::none(), direction)
    }
}

/// Independent causes that temporarily pause autoplay without turning `playing`
/// off. Autoplay remains paused until every active cause clears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselPauseCause {
    Hover,
    Hidden,
    Offscreen,
    Touch,
    Drag,
}

impl CarouselPauseCause {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Hover => "hover",
            Self::Hidden => "hidden",
            Self::Offscreen => "offscreen",
            Self::Touch => "touch",
            Self::Drag => "drag",
        }
    }

    pub(crate) const fn bit(self) -> u8 {
        match self {
            Self::Hover => 1 << 0,
            Self::Hidden => 1 << 1,
            Self::Offscreen => 1 << 2,
            Self::Touch => 1 << 3,
            Self::Drag => 1 << 4,
        }
    }
}

/// Why carousel autoplay (`playing`) started or stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselPlayingChangeReason {
    TogglePress,
    FocusIn,
    UserNavigation,
    Imperative,
}

impl CarouselPlayingChangeReason {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::TogglePress => "toggle-press",
            Self::FocusIn => "focus-in",
            Self::UserNavigation => "user-navigation",
            Self::Imperative => "imperative",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CarouselChangeReason {
    PreviousPress,
    NextPress,
    ItemPress,
    ListNavigation,
    Swipe,
    Scroll,
    Timeout,
    ContentResize,
    Imperative,
}

impl CarouselChangeReason {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::PreviousPress => "previous-press",
            Self::NextPress => "next-press",
            Self::ItemPress => "item-press",
            Self::ListNavigation => "list-navigation",
            Self::Swipe => "swipe",
            Self::Scroll => "scroll",
            Self::Timeout => "timeout",
            Self::ContentResize => "content-resize",
            Self::Imperative => "imperative",
        }
    }

    /// Whether this change reason represents a direct user interaction that
    /// should stop active autoplay per WAI-ARIA carousel guidance.
    pub const fn stops_autoplay(&self) -> bool {
        matches!(
            self,
            Self::PreviousPress
                | Self::NextPress
                | Self::ItemPress
                | Self::ListNavigation
                | Self::Swipe
                | Self::Scroll
        )
    }
}

/// A slide's measured position and extent along the carousel axis, counted
/// from the start edge of the scrollable track.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CarouselSlideBox {
    pub start: f64,
    pub size: f64,
}

impl CarouselSlideBox {
    pub const fn new(start: f64, size: f64) -> Self {
        Self { start, size }
    }

    pub fn end(&self) -> f64 {
        self.start + self.size
    }
}

/// One resolved page of slides and its resting scroll position along the axis.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CarouselPage {
    /// Zero-based indices of the slides belonging to this page, in order.
    pub slides: Vec<usize>,
    /// Resting scroll offset along the axis.
    pub position: f64,
    /// Leading slide index snapped for this page.
    pub leader: usize,
    /// Start-edge alignment margin applied to the leading slide.
    pub margin: f64,
}
