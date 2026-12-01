use alloc::{string::String, vec::Vec};

/// Default sub-pixel tolerance for detecting top/bottom scroll edges.
pub const DEFAULT_SCROLL_EDGE_THRESHOLD: f64 = 8.0;

/// Default pixels of the previous item kept visible above a newly anchored row.
pub const DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK: f64 = 64.0;

/// Default margin on the aligned edge for scroll commands and visibility.
pub const DEFAULT_SCROLL_MARGIN: f64 = 0.0;

/// Two fractional `scrollTop` values within this epsilon are treated as equal
/// to absorb zoom and HiDPI rounding drift.
pub const SCROLL_POSITION_EPSILON: f64 = 0.5;

/// Default duration (ms) `data-autoscrolling` stays active during a smooth
/// programmatic scroll before clearing.
pub const AUTOSCROLLING_CLEAR_DELAY_MS: u64 = 180;

pub const MESSAGE_SCROLLER_PARTS: [MessageScrollerPart; 5] = [
    MessageScrollerPart::Root,
    MessageScrollerPart::Viewport,
    MessageScrollerPart::Content,
    MessageScrollerPart::Item,
    MessageScrollerPart::Button,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MessageScrollerPart {
    Root,
    Viewport,
    Content,
    Item,
    Button,
}

impl MessageScrollerPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Viewport => "viewport",
            Self::Content => "content",
            Self::Item => "item",
            Self::Button => "button",
        }
    }
}

/// Internal scroll mode derived from user intent and imperative commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MessageScrollerMode {
    /// Auto-scroll engaged and pinned to the live end of the transcript.
    FollowingBottom,
    /// Reader scrolled away; position is left alone (prepends are still preserved).
    #[default]
    FreeScrolling,
    /// Holding a newly anchored turn at the reading line while its reply streams.
    AnchoredToMessage,
    /// A programmatic jump is animating; intent detection is suppressed until it settles.
    SettlingJump,
}

impl MessageScrollerMode {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::FollowingBottom => "following-bottom",
            Self::FreeScrolling => "free-scrolling",
            Self::AnchoredToMessage => "anchored-to-message",
            Self::SettlingJump => "settling-jump",
        }
    }
}

/// Opening scroll position applied once on the first non-empty render.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DefaultScrollPosition {
    Start,
    #[default]
    End,
    LastAnchor,
}

impl DefaultScrollPosition {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
            Self::LastAnchor => "last-anchor",
        }
    }
}

/// Which transcript edge a scroll button targets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ButtonDirection {
    Start,
    #[default]
    End,
}

impl ButtonDirection {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Viewport alignment for programmatic message jumps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollAlign {
    #[default]
    Start,
    Center,
    End,
    Nearest,
}

impl ScrollAlign {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::Nearest => "nearest",
        }
    }
}

/// Scroll animation behavior for programmatic scroll commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollBehavior {
    #[default]
    Auto,
    Instant,
    Smooth,
}

impl ScrollBehavior {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Instant => "instant",
            Self::Smooth => "smooth",
        }
    }
}

/// Options for `scroll_to_start`, `scroll_to_end`, and `scroll_to_message`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScrollOptions {
    pub align: ScrollAlign,
    pub behavior: ScrollBehavior,
    pub scroll_margin: Option<f64>,
}

impl ScrollOptions {
    pub const fn new() -> Self {
        Self {
            align: ScrollAlign::Start,
            behavior: ScrollBehavior::Auto,
            scroll_margin: None,
        }
    }

    pub const fn with_align(mut self, align: ScrollAlign) -> Self {
        self.align = align;
        self
    }

    pub const fn with_behavior(mut self, behavior: ScrollBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    pub const fn with_scroll_margin(mut self, scroll_margin: f64) -> Self {
        self.scroll_margin = Some(scroll_margin);
        self
    }
}

/// Snapshot indicating which edges the viewport can still scroll toward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MessageScrollerScrollable {
    /// Content is hidden above the viewport (can scroll toward start).
    pub start: bool,
    /// Content is hidden below the viewport (can scroll toward end).
    pub end: bool,
}

impl MessageScrollerScrollable {
    pub const EMPTY: Self = Self {
        start: false,
        end: false,
    };

    pub const fn new(start: bool, end: bool) -> Self {
        Self { start, end }
    }

    pub const fn is_scrollable(&self) -> bool {
        self.start || self.end
    }

    pub const fn is_active_for(&self, direction: ButtonDirection) -> bool {
        match direction {
            ButtonDirection::Start => self.start,
            ButtonDirection::End => self.end,
        }
    }

    pub const fn to_data_attr(&self) -> Option<&'static str> {
        match (self.start, self.end) {
            (false, false) => None,
            (true, false) => Some("start"),
            (false, true) => Some("end"),
            (true, true) => Some("start end"),
        }
    }
}

/// Visibility snapshot for tracked transcript items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MessageScrollerVisibilityState {
    /// The anchored turn the reader is currently in, or `None`.
    pub current_anchor_id: Option<String>,
    /// Message IDs intersecting the reading viewport in document order.
    pub visible_message_ids: Vec<String>,
}

impl MessageScrollerVisibilityState {
    pub const fn empty() -> Self {
        Self {
            current_anchor_id: None,
            visible_message_ids: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.current_anchor_id.is_none() && self.visible_message_ids.is_empty()
    }
}

/// Viewport keys that represent deliberate scroll intent and release follow-bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UserScrollKey {
    ArrowDown,
    ArrowUp,
    End,
    Home,
    PageDown,
    PageUp,
    Space,
}

impl UserScrollKey {
    pub fn from_key_str(key: &str) -> Option<Self> {
        match key {
            "ArrowDown" => Some(Self::ArrowDown),
            "ArrowUp" => Some(Self::ArrowUp),
            "End" => Some(Self::End),
            "Home" => Some(Self::Home),
            "PageDown" => Some(Self::PageDown),
            "PageUp" => Some(Self::PageUp),
            " " => Some(Self::Space),
            _ => None,
        }
    }

    pub fn is_user_scroll_key(key: &str) -> bool {
        Self::from_key_str(key).is_some()
    }
}

/// Measured geometry of the scrollable viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewportMetrics {
    pub top: f64,
    pub bottom: f64,
    pub client_height: f64,
    pub scroll_height: f64,
    pub scroll_top: f64,
}

impl ViewportMetrics {
    pub const fn new(
        top: f64,
        bottom: f64,
        client_height: f64,
        scroll_height: f64,
        scroll_top: f64,
    ) -> Self {
        Self {
            top,
            bottom,
            client_height,
            scroll_height,
            scroll_top,
        }
    }
}

/// Block-axis padding (`padding-block-start` / `padding-block-end`) of the content element.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BlockPadding {
    pub start: f64,
    pub end: f64,
}

impl BlockPadding {
    pub const ZERO: Self = Self {
        start: 0.0,
        end: 0.0,
    };

    pub const fn new(start: f64, end: f64) -> Self {
        Self { start, end }
    }

    pub const fn total(&self) -> f64 {
        self.start + self.end
    }
}

/// Measured geometry and metadata for a single transcript row.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ItemGeometry {
    pub message_id: Option<String>,
    pub scroll_anchor: bool,
    pub top: f64,
    pub bottom: f64,
    pub height: f64,
}

impl ItemGeometry {
    pub fn new(top: f64, height: f64) -> Self {
        Self {
            message_id: None,
            scroll_anchor: false,
            top,
            bottom: top + height,
            height,
        }
    }

    pub fn with_message_id(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = Some(message_id.into());
        self
    }

    pub const fn with_scroll_anchor(mut self, scroll_anchor: bool) -> Self {
        self.scroll_anchor = scroll_anchor;
        self
    }
}

/// Saved reference row used to preserve viewport scroll position on prepend.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PrependAnchor {
    pub message_id: String,
    pub viewport_top: f64,
}

/// Queued `scroll_to_message` request awaiting mount of an async transcript row.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PendingScrollToMessage {
    pub message_id: String,
    pub options: ScrollOptions,
}

/// Imperative side-effect commands emitted by `MessageScrollerState` for the host runtime.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MessageScrollerCommand {
    /// Scroll the viewport to `top` with `behavior`, optionally setting `data-autoscrolling`.
    ScrollTo {
        top: f64,
        behavior: ScrollBehavior,
        autoscrolling: bool,
    },
    /// Update the internal tail spacer height (in pixels, >= 0).
    SetTailSpacerHeight { height: f64 },
    /// Apply a relative scrollTop correction to preserve the viewport after prepending items.
    AdjustScrollTop { delta: f64 },
    /// Re-measure and commit scroll state attributes.
    CommitState,
    /// Schedule a visibility snapshot recomputation.
    ScheduleVisibilitySync,
}
