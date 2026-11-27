use crate::foundation::{overlay::DismissBehavior, state::DataState};

pub const HOVER_CARD_GEOMETRY_NAMESPACE: &str = "hover-card";
pub const HOVER_CARD_DEFAULT_OPEN_DELAY_MS: u64 = 700;
pub const HOVER_CARD_DEFAULT_CLOSE_DELAY_MS: u64 = 300;
pub const HOVER_CARD_DEFAULT_SIDE_OFFSET: f32 = 4.0;

pub const HOVER_CARD_PARTS: [HoverCardPart; 6] = [
    HoverCardPart::Root,
    HoverCardPart::Trigger,
    HoverCardPart::Portal,
    HoverCardPart::Content,
    HoverCardPart::ContentStatic,
    HoverCardPart::Arrow,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HoverCardPart {
    Root,
    Trigger,
    Portal,
    Content,
    ContentStatic,
    Arrow,
}

impl HoverCardPart {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Trigger => "trigger",
            Self::Portal => "portal",
            Self::Content => "content",
            Self::ContentStatic => "content-static",
            Self::Arrow => "arrow",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HoverCardOutsideBehavior {
    #[default]
    Close,
    Ignore,
}

impl HoverCardOutsideBehavior {
    pub const fn should_close(self) -> bool {
        matches!(self, Self::Close)
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Ignore => "ignore",
        }
    }
}

impl From<HoverCardOutsideBehavior> for DismissBehavior {
    fn from(behavior: HoverCardOutsideBehavior) -> Self {
        match behavior {
            HoverCardOutsideBehavior::Close => Self::Close,
            HoverCardOutsideBehavior::Ignore => Self::Ignore,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HoverCardStateRequest {
    Open,
    Close,
}

impl HoverCardStateRequest {
    pub const fn next_open(self) -> bool {
        matches!(self, Self::Open)
    }

    pub fn data_state(self) -> DataState {
        if self.next_open() {
            DataState::Open
        } else {
            DataState::Closed
        }
    }
}

/// Reason a hover card transition should skip CSS enter/exit animations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HoverCardInstantTransition {
    Dismiss,
    Focus,
}

impl HoverCardInstantTransition {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dismiss => "dismiss",
            Self::Focus => "focus",
        }
    }
}

/// Resolves whether a hover card open/close change should skip animations.
///
/// Focus-driven opens resolve to `Focus`, Escape or trigger-press closes resolve to `Dismiss`,
/// and hover-driven changes animate normally (`None`).
pub const fn resolve_hover_card_instant_type(
    next_open: bool,
    opened_via_focus: bool,
    dismissed_by_escape_or_press: bool,
) -> Option<HoverCardInstantTransition> {
    if next_open && opened_via_focus {
        return Some(HoverCardInstantTransition::Focus);
    }
    if !next_open && dismissed_by_escape_or_press {
        return Some(HoverCardInstantTransition::Dismiss);
    }
    None
}
