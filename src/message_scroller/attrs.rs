use alloc::string::String;

use crate::foundation::shared::data_presence_attr;

use super::types::{ButtonDirection, MessageScrollerScrollable};

/// Attributes for the message scroller root container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageScrollerRootAttrs {
    pub data_scrollable: Option<&'static str>,
    pub data_autoscrolling: Option<&'static str>,
    pub data_pending_scroll: Option<&'static str>,
}

impl MessageScrollerRootAttrs {
    pub const fn new(
        scrollable: MessageScrollerScrollable,
        autoscrolling: bool,
        pending_scroll: bool,
    ) -> Self {
        Self {
            data_scrollable: scrollable.to_data_attr(),
            data_autoscrolling: data_presence_attr(autoscrolling),
            data_pending_scroll: data_presence_attr(pending_scroll),
        }
    }

    pub const fn data_scrollable(&self) -> Option<&'static str> {
        self.data_scrollable
    }

    pub const fn data_autoscrolling(&self) -> Option<&'static str> {
        self.data_autoscrolling
    }

    pub const fn data_pending_scroll(&self) -> Option<&'static str> {
        self.data_pending_scroll
    }
}

/// Attributes for the scrollable message viewport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageScrollerViewportAttrs {
    pub role: &'static str,
    pub aria_label: &'static str,
    pub tabindex: i32,
    pub data_scrollable: Option<&'static str>,
    pub data_autoscrolling: Option<&'static str>,
    pub data_pending_scroll: Option<&'static str>,
}

impl MessageScrollerViewportAttrs {
    pub const fn new(
        scrollable: MessageScrollerScrollable,
        autoscrolling: bool,
        pending_scroll: bool,
    ) -> Self {
        Self {
            role: "region",
            aria_label: "Messages",
            tabindex: 0,
            data_scrollable: scrollable.to_data_attr(),
            data_autoscrolling: data_presence_attr(autoscrolling),
            data_pending_scroll: data_presence_attr(pending_scroll),
        }
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn aria_label(&self) -> &'static str {
        self.aria_label
    }

    pub const fn tabindex(&self) -> i32 {
        self.tabindex
    }

    pub const fn data_scrollable(&self) -> Option<&'static str> {
        self.data_scrollable
    }

    pub const fn data_autoscrolling(&self) -> Option<&'static str> {
        self.data_autoscrolling
    }

    pub const fn data_pending_scroll(&self) -> Option<&'static str> {
        self.data_pending_scroll
    }
}

/// Attributes for the transcript content container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageScrollerContentAttrs {
    pub role: &'static str,
    pub aria_relevant: &'static str,
}

impl MessageScrollerContentAttrs {
    pub const fn new() -> Self {
        Self {
            role: "log",
            aria_relevant: "additions",
        }
    }

    pub const fn role(&self) -> &'static str {
        self.role
    }

    pub const fn aria_relevant(&self) -> &'static str {
        self.aria_relevant
    }
}

impl Default for MessageScrollerContentAttrs {
    fn default() -> Self {
        Self::new()
    }
}

/// Attributes for a single transcript item row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageScrollerItemAttrs {
    pub data_message_id: Option<String>,
    pub data_scroll_anchor: &'static str,
}

impl MessageScrollerItemAttrs {
    pub fn new(message_id: Option<String>, scroll_anchor: bool) -> Self {
        Self {
            data_message_id: message_id,
            data_scroll_anchor: if scroll_anchor { "true" } else { "false" },
        }
    }

    pub fn data_message_id(&self) -> Option<&str> {
        self.data_message_id.as_deref()
    }

    pub const fn data_scroll_anchor(&self) -> &'static str {
        self.data_scroll_anchor
    }
}

/// Attributes for a start/end jump button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageScrollerButtonAttrs {
    pub button_type: &'static str,
    pub inert: bool,
    pub tabindex: Option<i32>,
    pub data_active: &'static str,
    pub data_direction: &'static str,
}

impl MessageScrollerButtonAttrs {
    pub const fn new(direction: ButtonDirection, active: bool) -> Self {
        Self {
            button_type: "button",
            inert: !active,
            tabindex: if active { None } else { Some(-1) },
            data_active: if active { "true" } else { "false" },
            data_direction: direction.as_str(),
        }
    }

    pub const fn button_type(&self) -> &'static str {
        self.button_type
    }

    pub const fn is_inert(&self) -> bool {
        self.inert
    }

    pub const fn tabindex(&self) -> Option<i32> {
        self.tabindex
    }

    pub const fn data_active(&self) -> &'static str {
        self.data_active
    }

    pub const fn data_direction(&self) -> &'static str {
        self.data_direction
    }
}
