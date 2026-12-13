use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::{fmt, ops::Deref, time::Duration};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{
    foundation::overlay::{
        FloatingCollisionAvoidance, FloatingPositionMethod, PlacementAlign, PlacementSide,
    },
    kernel::PreventableEvent,
};

pub const TOAST_PARTS: [ToastPart; 11] = [
    ToastPart::Provider,
    ToastPart::Portal,
    ToastPart::Viewport,
    ToastPart::Positioner,
    ToastPart::Root,
    ToastPart::Content,
    ToastPart::Title,
    ToastPart::Description,
    ToastPart::Action,
    ToastPart::Close,
    ToastPart::Arrow,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToastPart {
    Provider,
    Portal,
    Viewport,
    Positioner,
    Root,
    Content,
    Title,
    Description,
    Action,
    Close,
    Arrow,
}

impl ToastPart {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Portal => "portal",
            Self::Viewport => "viewport",
            Self::Positioner => "positioner",
            Self::Root => "root",
            Self::Content => "content",
            Self::Title => "title",
            Self::Description => "description",
            Self::Action => "action",
            Self::Close => "close",
            Self::Arrow => "arrow",
        }
    }
}

/// Monotonic unique identifier for an individual toast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastId(pub u64);

impl fmt::Display for ToastId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Semantic type of toast influencing default live region announcements and icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToastType {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

impl ToastType {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Loading => "loading",
        }
    }
}

/// Announcement priority level for a toast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToastPriority {
    #[default]
    Low,
    High,
}

impl ToastPriority {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::High => "high",
        }
    }
}

/// Transition lifecycle status of a toast card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToastTransitionStatus {
    #[default]
    Starting,
    Active,
    Ending,
}

impl ToastTransitionStatus {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Active => "active",
            Self::Ending => "ending",
        }
    }
}

/// Lifecycle phase of a toast in the reactive store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToastPhase {
    /// Toast is visible and its auto-dismiss countdown is active.
    #[default]
    Active,
    /// Toast has been dismissed (`data-state="closed"`) and is awaiting unmount delay.
    Dismissing,
    /// Toast has completed exit animation and is evicted from store.
    Removed,
}

impl ToastPhase {
    pub const fn as_state_str(&self) -> &'static str {
        match self {
            Self::Active => "open",
            Self::Dismissing | Self::Removed => "closed",
        }
    }
}

/// Viewport corner placement on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl ToastPosition {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::TopLeft => "top-left",
            Self::TopCenter => "top-center",
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::BottomCenter => "bottom-center",
            Self::BottomRight => "bottom-right",
        }
    }

    /// Horizontal position alignment (`left`, `center`, or `right`).
    pub const fn x_str(&self) -> &'static str {
        match self {
            Self::TopLeft | Self::BottomLeft => "left",
            Self::TopCenter | Self::BottomCenter => "center",
            Self::TopRight | Self::BottomRight => "right",
        }
    }

    /// Vertical placement anchor (`top` or `bottom`).
    pub const fn y_str(&self) -> &'static str {
        match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => "top",
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight => "bottom",
        }
    }

    pub const fn is_top(&self) -> bool {
        matches!(self, Self::TopLeft | Self::TopCenter | Self::TopRight)
    }

    pub const fn lift_sign(&self) -> f64 {
        if self.is_top() { 1.0 } else { -1.0 }
    }

    /// Derives the default allowed pointer swipe directions from the viewport corner position.
    pub fn default_swipe_directions(&self) -> Vec<SwipeDirection> {
        match self {
            Self::TopLeft => vec![SwipeDirection::Top, SwipeDirection::Left],
            Self::TopCenter => vec![SwipeDirection::Top],
            Self::TopRight => vec![SwipeDirection::Top, SwipeDirection::Right],
            Self::BottomLeft => vec![SwipeDirection::Bottom, SwipeDirection::Left],
            Self::BottomCenter => vec![SwipeDirection::Bottom],
            Self::BottomRight => vec![SwipeDirection::Bottom, SwipeDirection::Right],
        }
    }
}

/// Reading and writing direction for layout and gesture alignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToastDirection {
    #[default]
    Auto,
    Ltr,
    Rtl,
}

impl ToastDirection {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

/// Allowed pointer swipe directions for dismissing toasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SwipeDirection {
    Top,
    Right,
    Bottom,
    Left,
}

impl SwipeDirection {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }

    pub const fn as_base_str(&self) -> &'static str {
        match self {
            Self::Top => "up",
            Self::Right => "right",
            Self::Bottom => "down",
            Self::Left => "left",
        }
    }
}

/// Viewport edge offsets applied to landmark positioning and responsive mobile margins.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastOffset {
    pub top: Option<String>,
    pub right: Option<String>,
    pub bottom: Option<String>,
    pub left: Option<String>,
}

impl ToastOffset {
    pub fn new() -> Self {
        Self {
            top: None,
            right: None,
            bottom: None,
            left: None,
        }
    }

    pub fn uniform(value: impl Into<String>) -> Self {
        let v = value.into();
        Self {
            top: Some(v.clone()),
            right: Some(v.clone()),
            bottom: Some(v.clone()),
            left: Some(v),
        }
    }

    pub fn with_top(mut self, val: impl Into<String>) -> Self {
        self.top = Some(val.into());
        self
    }

    pub fn with_right(mut self, val: impl Into<String>) -> Self {
        self.right = Some(val.into());
        self
    }

    pub fn with_bottom(mut self, val: impl Into<String>) -> Self {
        self.bottom = Some(val.into());
        self
    }

    pub fn with_left(mut self, val: impl Into<String>) -> Self {
        self.left = Some(val.into());
        self
    }
}

impl Default for ToastOffset {
    fn default() -> Self {
        Self::uniform("32px")
    }
}

/// Event contract passed to action button callbacks allowing dismissal cancellation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToastActionEvent(PreventableEvent<()>);

impl ToastActionEvent {
    #[inline]
    pub fn new() -> Self {
        Self(PreventableEvent::empty())
    }

    /// Prevents the default automatic dismissal of the toast on action click.
    #[inline]
    pub fn prevent_default(&self) {
        self.0.prevent_default();
    }

    /// Checks whether the action callback suppressed toast dismissal.
    #[inline]
    pub fn is_default_prevented(&self) -> bool {
        self.0.is_default_prevented()
    }
}

impl Deref for ToastActionEvent {
    type Target = PreventableEvent<()>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<PreventableEvent<()>> for ToastActionEvent {
    #[inline]
    fn from(event: PreventableEvent<()>) -> Self {
        Self(event)
    }
}

impl From<ToastActionEvent> for PreventableEvent<()> {
    #[inline]
    fn from(event: ToastActionEvent) -> Self {
        event.0
    }
}

/// Optional class name overrides for toast parts.
///
/// Defaults to unstyled empty strings in headless `ui-sdk`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastClassNames {
    pub toast: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub action_button: Option<String>,
    pub cancel_button: Option<String>,
    pub close_button: Option<String>,
    pub default: Option<String>,
    pub success: Option<String>,
    pub info: Option<String>,
    pub warning: Option<String>,
    pub error: Option<String>,
    pub loading: Option<String>,
    pub expanded: Option<String>,
    pub collapsed_behind: Option<String>,
}

impl Default for ToastClassNames {
    fn default() -> Self {
        Self {
            toast: Some(String::new()),
            title: Some(String::new()),
            description: Some(String::new()),
            action_button: Some(String::new()),
            cancel_button: Some(String::new()),
            close_button: Some(String::new()),
            default: Some(String::new()),
            success: Some(String::new()),
            info: Some(String::new()),
            warning: Some(String::new()),
            error: Some(String::new()),
            loading: Some(String::new()),
            expanded: None,
            collapsed_behind: None,
        }
    }
}

/// Global toaster and viewport configuration defaults.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastConfig {
    pub duration: Duration,
    pub position: ToastPosition,
    pub hotkey: String,
    pub swipe_threshold: f64,
    pub visible_toasts: usize,
    pub gap: f64,
    pub width: f64,
    pub pause_when_page_is_hidden: bool,
    pub close_button: bool,
    pub expand: bool,
    pub container_aria_label: String,
    pub close_button_aria_label: String,
    pub dir: ToastDirection,
    pub offset: ToastOffset,
    pub mobile_offset: ToastOffset,
    pub swipe_directions: Option<Vec<SwipeDirection>>,
    pub class_names: ToastClassNames,
}

impl ToastConfig {
    pub fn effective_swipe_directions(&self) -> Vec<SwipeDirection> {
        self.swipe_directions
            .clone()
            .unwrap_or_else(|| self.position.default_swipe_directions())
    }
}

impl Default for ToastConfig {
    fn default() -> Self {
        Self {
            duration: Duration::from_millis(5000),
            position: ToastPosition::BottomRight,
            hotkey: "F6".to_string(),
            swipe_threshold: 40.0,
            visible_toasts: 3,
            gap: 14.0,
            width: 356.0,
            pause_when_page_is_hidden: true,
            close_button: true,
            expand: false,
            container_aria_label: "Notifications".to_string(),
            close_button_aria_label: "Close notification".to_string(),
            dir: ToastDirection::Auto,
            offset: ToastOffset::default(),
            mobile_offset: ToastOffset::uniform("16px"),
            swipe_directions: Some(vec![SwipeDirection::Bottom, SwipeDirection::Right]),
            class_names: ToastClassNames::default(),
        }
    }
}

/// Optional per-toast or per-positioner floating placement configuration.
///
/// Unset (`None`) fields inherit from a lower-precedence config or fall back to
/// concrete defaults via [`ToastPositionerConfig::resolve_with_override`].
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastPositionerConfig {
    pub anchor: Option<String>,
    pub position_method: Option<FloatingPositionMethod>,
    pub side: Option<PlacementSide>,
    pub align: Option<PlacementAlign>,
    pub side_offset: Option<f32>,
    pub align_offset: Option<f32>,
    pub collision_boundary: Option<String>,
    pub collision_padding: Option<f32>,
    pub arrow_padding: Option<f32>,
    pub sticky: Option<bool>,
    pub disable_anchor_tracking: Option<bool>,
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
}

/// Concrete resolved floating positioner configuration after applying
/// `explicit_prop > toast_config > defaults` precedence.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ToastPositionerResolved {
    pub anchor: Option<String>,
    pub position_method: FloatingPositionMethod,
    pub side: PlacementSide,
    pub align: PlacementAlign,
    pub side_offset: f32,
    pub align_offset: f32,
    pub collision_boundary: Option<String>,
    pub collision_padding: f32,
    pub arrow_padding: f32,
    pub sticky: bool,
    pub disable_anchor_tracking: bool,
    pub collision_avoidance: FloatingCollisionAvoidance,
}

impl Default for ToastPositionerResolved {
    fn default() -> Self {
        Self {
            anchor: None,
            position_method: FloatingPositionMethod::Absolute,
            side: PlacementSide::Top,
            align: PlacementAlign::Center,
            side_offset: 0.0,
            align_offset: 0.0,
            collision_boundary: None,
            collision_padding: 5.0,
            arrow_padding: 5.0,
            sticky: false,
            disable_anchor_tracking: false,
            collision_avoidance: FloatingCollisionAvoidance::popup(),
        }
    }
}

impl ToastPositionerConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_anchor(mut self, anchor: impl Into<String>) -> Self {
        self.anchor = Some(anchor.into());
        self
    }

    pub const fn with_position_method(mut self, position_method: FloatingPositionMethod) -> Self {
        self.position_method = Some(position_method);
        self
    }

    pub const fn with_side(mut self, side: PlacementSide) -> Self {
        self.side = Some(side);
        self
    }

    pub const fn with_align(mut self, align: PlacementAlign) -> Self {
        self.align = Some(align);
        self
    }

    pub const fn with_side_offset(mut self, side_offset: f32) -> Self {
        self.side_offset = Some(side_offset);
        self
    }

    pub const fn with_align_offset(mut self, align_offset: f32) -> Self {
        self.align_offset = Some(align_offset);
        self
    }

    pub fn with_collision_boundary(mut self, collision_boundary: impl Into<String>) -> Self {
        self.collision_boundary = Some(collision_boundary.into());
        self
    }

    pub const fn with_collision_padding(mut self, collision_padding: f32) -> Self {
        self.collision_padding = Some(collision_padding);
        self
    }

    pub const fn with_arrow_padding(mut self, arrow_padding: f32) -> Self {
        self.arrow_padding = Some(arrow_padding);
        self
    }

    pub const fn with_sticky(mut self, sticky: bool) -> Self {
        self.sticky = Some(sticky);
        self
    }

    pub const fn with_disable_anchor_tracking(mut self, disable_anchor_tracking: bool) -> Self {
        self.disable_anchor_tracking = Some(disable_anchor_tracking);
        self
    }

    pub const fn with_collision_avoidance(
        mut self,
        collision_avoidance: FloatingCollisionAvoidance,
    ) -> Self {
        self.collision_avoidance = Some(collision_avoidance);
        self
    }

    /// Resolves configuration with 3-tier precedence:
    /// `props_override` > `toast_cfg` > concrete defaults.
    pub fn resolve_with_override(
        props_override: &Self,
        toast_cfg: Option<&Self>,
    ) -> ToastPositionerResolved {
        ToastPositionerResolved {
            anchor: props_override
                .anchor
                .clone()
                .or_else(|| toast_cfg.and_then(|cfg| cfg.anchor.clone())),
            position_method: props_override
                .position_method
                .or_else(|| toast_cfg.and_then(|cfg| cfg.position_method))
                .unwrap_or(FloatingPositionMethod::Absolute),
            side: props_override
                .side
                .or_else(|| toast_cfg.and_then(|cfg| cfg.side))
                .unwrap_or(PlacementSide::Top),
            align: props_override
                .align
                .or_else(|| toast_cfg.and_then(|cfg| cfg.align))
                .unwrap_or(PlacementAlign::Center),
            side_offset: props_override
                .side_offset
                .or_else(|| toast_cfg.and_then(|cfg| cfg.side_offset))
                .unwrap_or(0.0),
            align_offset: props_override
                .align_offset
                .or_else(|| toast_cfg.and_then(|cfg| cfg.align_offset))
                .unwrap_or(0.0),
            collision_boundary: props_override
                .collision_boundary
                .clone()
                .or_else(|| toast_cfg.and_then(|cfg| cfg.collision_boundary.clone())),
            collision_padding: props_override
                .collision_padding
                .or_else(|| toast_cfg.and_then(|cfg| cfg.collision_padding))
                .unwrap_or(5.0),
            arrow_padding: props_override
                .arrow_padding
                .or_else(|| toast_cfg.and_then(|cfg| cfg.arrow_padding))
                .unwrap_or(5.0),
            sticky: props_override
                .sticky
                .or_else(|| toast_cfg.and_then(|cfg| cfg.sticky))
                .unwrap_or(false),
            disable_anchor_tracking: props_override
                .disable_anchor_tracking
                .or_else(|| toast_cfg.and_then(|cfg| cfg.disable_anchor_tracking))
                .unwrap_or(false),
            collision_avoidance: props_override
                .collision_avoidance
                .or_else(|| toast_cfg.and_then(|cfg| cfg.collision_avoidance))
                .unwrap_or_else(FloatingCollisionAvoidance::popup),
        }
    }

    /// Resolves `self` (as base toast config) with `override_cfg` taking precedence.
    pub fn resolve_with(&self, override_cfg: &Self) -> ToastPositionerResolved {
        Self::resolve_with_override(override_cfg, Some(self))
    }

    /// Resolves `self` directly against defaults.
    pub fn resolve(&self) -> ToastPositionerResolved {
        Self::resolve_with_override(self, None)
    }
}
