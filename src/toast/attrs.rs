use alloc::{format, string::String, vec::Vec};

use crate::foundation::shared::{data_presence_attr, format_compact_f64};

use super::{
    layout::{TOAST_CSS_VAR_FRONTMOST_HEIGHT, ToastRootStyleVars},
    types::{
        SwipeDirection, ToastConfig, ToastPosition, ToastPriority, ToastTransitionStatus, ToastType,
    },
};

/// Pure attribute publisher for the landmark `ToastViewport` element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastViewportAttrs {
    pub role: &'static str,
    pub tabindex: &'static str,
    pub aria_live: &'static str,
    pub aria_atomic: &'static str,
    pub aria_relevant: &'static str,
    pub aria_label: String,
    pub dir: String,
    pub data_expanded: Option<&'static str>,
    pub data_position: &'static str,
    pub data_x_position: &'static str,
    pub data_y_position: &'static str,
    pub style: String,
}

impl ToastViewportAttrs {
    pub fn new(config: &ToastConfig, expanded: bool, dir: impl Into<String>) -> Self {
        Self::with_position(config, expanded, dir, config.position)
    }

    pub fn with_position(
        config: &ToastConfig,
        expanded: bool,
        dir: impl Into<String>,
        position: ToastPosition,
    ) -> Self {
        Self::with_position_and_front_height(config, expanded, dir, position, None)
    }

    pub fn with_position_and_front_height(
        config: &ToastConfig,
        expanded: bool,
        dir: impl Into<String>,
        position: ToastPosition,
        front_toast_height: Option<f64>,
    ) -> Self {
        let mut styles = Vec::new();
        if let Some(h) = front_toast_height.filter(|h| h.is_finite() && *h > 0.0) {
            styles.push(format!(
                "{TOAST_CSS_VAR_FRONTMOST_HEIGHT}: {}px;",
                format_compact_f64(h)
            ));
        }

        Self {
            role: "region",
            tabindex: "-1",
            aria_live: "polite",
            aria_atomic: "false",
            aria_relevant: "additions text",
            aria_label: config
                .container_aria_label
                .replace("{hotkey}", &config.hotkey),
            dir: dir.into(),
            data_expanded: data_presence_attr(expanded),
            data_position: position.as_str(),
            data_x_position: position.x_str(),
            data_y_position: position.y_str(),
            style: styles.join(" "),
        }
    }

    pub fn with_style(mut self, style: impl Into<String>) -> Self {
        self.style = style.into();
        self
    }
}

/// Pure attribute publisher for the `ToastContent` container element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastContentAttrs {
    pub data_expanded: Option<&'static str>,
    pub data_behind: Option<&'static str>,
}

impl ToastContentAttrs {
    #[inline]
    pub const fn new(expanded: bool, behind: bool) -> Self {
        Self {
            data_expanded: data_presence_attr(expanded),
            data_behind: data_presence_attr(behind),
        }
    }
}

/// Input parameters for constructing [`ToastRootAttrs`].
#[derive(Clone, Debug, PartialEq)]
pub struct ToastRootAttrsInput {
    pub toast_type: ToastType,
    pub priority: ToastPriority,
    pub transition_status: ToastTransitionStatus,
    pub dom_index: usize,
    pub visible_index: Option<usize>,
    pub offset_y: f64,
    pub height: Option<f64>,
    pub expanded: bool,
    pub focused: bool,
    pub limited: bool,
    pub swiping: bool,
    pub swipe_direction: Option<SwipeDirection>,
    pub swipe_movement_x: f64,
    pub swipe_movement_y: f64,
    pub aria_labelledby: Option<String>,
    pub aria_describedby: Option<String>,
    pub test_id: Option<String>,
}

impl Default for ToastRootAttrsInput {
    fn default() -> Self {
        Self {
            toast_type: ToastType::Default,
            priority: ToastPriority::Low,
            transition_status: ToastTransitionStatus::Active,
            dom_index: 0,
            visible_index: Some(0),
            offset_y: 0.0,
            height: None,
            expanded: false,
            focused: false,
            limited: false,
            swiping: false,
            swipe_direction: None,
            swipe_movement_x: 0.0,
            swipe_movement_y: 0.0,
            aria_labelledby: None,
            aria_describedby: None,
            test_id: None,
        }
    }
}

/// Pure attribute publisher for an individual `ToastRoot` card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastRootAttrs {
    pub role: &'static str,
    pub tabindex: &'static str,
    pub aria_modal: &'static str,
    pub aria_labelledby: Option<String>,
    pub aria_describedby: Option<String>,
    pub aria_hidden: Option<&'static str>,
    pub inert: Option<&'static str>,
    pub data_type: &'static str,
    pub data_expanded: Option<&'static str>,
    pub data_limited: Option<&'static str>,
    pub data_swiping: Option<&'static str>,
    pub data_starting_style: Option<&'static str>,
    pub data_ending_style: Option<&'static str>,
    pub data_swipe_direction: Option<&'static str>,
    pub data_testid: Option<String>,
    pub style: String,
}

impl ToastRootAttrs {
    pub fn from_input(input: &ToastRootAttrsInput) -> Self {
        let is_high_priority = input.priority == ToastPriority::High;
        let is_starting = input.transition_status == ToastTransitionStatus::Starting;
        let is_ending = input.transition_status == ToastTransitionStatus::Ending;
        let toast_index = if is_ending {
            input.dom_index
        } else {
            input.visible_index.unwrap_or(input.dom_index)
        };

        let style_vars = ToastRootStyleVars {
            index: toast_index,
            offset_y: input.offset_y,
            height: input.height,
            swipe_movement_x: input.swipe_movement_x,
            swipe_movement_y: input.swipe_movement_y,
        };

        Self {
            role: if is_high_priority {
                "alertdialog"
            } else {
                "dialog"
            },
            tabindex: "0",
            aria_modal: "false",
            aria_labelledby: input.aria_labelledby.clone(),
            aria_describedby: input.aria_describedby.clone(),
            aria_hidden: (is_high_priority && !input.focused).then_some("true"),
            inert: data_presence_attr(input.limited),
            data_type: input.toast_type.as_str(),
            data_expanded: data_presence_attr(input.expanded),
            data_limited: data_presence_attr(input.limited),
            data_swiping: data_presence_attr(input.swiping),
            data_starting_style: data_presence_attr(is_starting),
            data_ending_style: data_presence_attr(is_ending),
            data_swipe_direction: input.swipe_direction.map(|d| d.as_base_str()),
            data_testid: input.test_id.clone(),
            style: style_vars.to_style_string(),
        }
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.data_expanded = data_presence_attr(expanded);
        self
    }

    pub fn with_limited(mut self, limited: bool) -> Self {
        self.data_limited = data_presence_attr(limited);
        self.inert = data_presence_attr(limited);
        self
    }

    pub fn with_swiping(mut self, swiping: bool, direction: Option<SwipeDirection>) -> Self {
        self.data_swiping = data_presence_attr(swiping);
        self.data_swipe_direction = direction.map(|d| d.as_base_str());
        self
    }
}

/// Pure attribute publisher for action buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastActionAttrs {
    pub r#type: &'static str,
    pub aria_label: Option<String>,
    pub data_type: &'static str,
}

impl ToastActionAttrs {
    pub fn new(alt_text: Option<String>) -> Self {
        Self::with_type(alt_text, ToastType::Default)
    }

    pub fn with_type(alt_text: Option<String>, toast_type: ToastType) -> Self {
        Self {
            r#type: "button",
            aria_label: alt_text.filter(|s| !s.is_empty()),
            data_type: toast_type.as_str(),
        }
    }
}

/// Pure attribute publisher for close/dismiss buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastCloseAttrs {
    pub r#type: &'static str,
    pub aria_label: String,
    pub aria_hidden: Option<&'static str>,
    pub data_type: &'static str,
}

impl ToastCloseAttrs {
    pub fn new(config: &ToastConfig) -> Self {
        Self::with_state(config, ToastType::Default, false, false)
    }

    pub fn with_state(
        config: &ToastConfig,
        toast_type: ToastType,
        expanded: bool,
        has_focus: bool,
    ) -> Self {
        Self {
            r#type: "button",
            aria_label: config.close_button_aria_label.clone(),
            aria_hidden: (!expanded && !has_focus).then_some("true"),
            data_type: toast_type.as_str(),
        }
    }
}
