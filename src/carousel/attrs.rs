use alloc::{borrow::ToOwned, format, string::String, vec::Vec};

use crate::foundation::shared::{data_disabled_attr, data_presence_attr};

use super::{relationships::CarouselRelationships, state::CarouselState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselRootAttrs {
    pub id: String,
    pub role: Option<&'static str>,
    pub aria_roledescription: Option<&'static str>,
    pub dir: &'static str,
    pub data_orientation: &'static str,
    pub data_playing: Option<&'static str>,
    pub data_paused: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
}

impl CarouselRootAttrs {
    pub fn from_state(state: &CarouselState, relationships: &CarouselRelationships) -> Self {
        let disabled = state.is_disabled();
        Self {
            id: relationships.root_id().to_owned(),
            role: (!disabled).then_some("region"),
            aria_roledescription: (!disabled).then_some("carousel"),
            dir: state.direction().as_str(),
            data_orientation: state.orientation().as_str(),
            data_playing: data_presence_attr(state.is_playing()),
            data_paused: data_presence_attr(state.is_playing() && state.is_paused()),
            data_disabled: data_disabled_attr(disabled),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselViewportAttrs {
    pub id: String,
    pub data_orientation: &'static str,
    pub data_dragging: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
}

impl CarouselViewportAttrs {
    pub fn from_state(state: &CarouselState, relationships: &CarouselRelationships) -> Self {
        Self {
            id: relationships.viewport_id().to_owned(),
            data_orientation: state.orientation().as_str(),
            data_dragging: data_presence_attr(state.is_dragging()),
            data_disabled: data_disabled_attr(state.is_disabled()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselContentAttrs {
    pub id: String,
    pub aria_live: Option<&'static str>,
    pub aria_atomic: Option<&'static str>,
    pub data_orientation: &'static str,
}

impl CarouselContentAttrs {
    pub fn from_state(state: &CarouselState, relationships: &CarouselRelationships) -> Self {
        let disabled = state.is_disabled();
        Self {
            id: relationships.content_id().to_owned(),
            aria_live: if disabled {
                None
            } else if state.is_playing() {
                Some("off")
            } else {
                Some("polite")
            },
            aria_atomic: (!disabled).then_some("false"),
            data_orientation: state.orientation().as_str(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselItemAttrs {
    pub id: String,
    pub index: usize,
    pub role: Option<&'static str>,
    pub aria_roledescription: Option<&'static str>,
    pub aria_label: Option<String>,
    pub aria_hidden: Option<&'static str>,
    pub inert: bool,
    pub data_orientation: &'static str,
    pub data_active: Option<&'static str>,
    pub data_in_view: Option<&'static str>,
}

impl CarouselItemAttrs {
    pub fn from_state(
        state: &CarouselState,
        relationships: &CarouselRelationships,
        index: usize,
        in_view: bool,
    ) -> Self {
        let disabled = state.is_disabled();
        let active = !disabled && state.is_slide_active(index);
        let focused = state.focused_slide() == Some(index);
        let hidden = !disabled && !in_view && !focused;
        let total = state.slide_count().max(index + 1);
        Self {
            id: relationships.slide_id(index),
            index,
            role: (!disabled).then_some("group"),
            aria_roledescription: (!disabled).then_some("slide"),
            aria_label: (!disabled).then(|| format!("{} of {}", index + 1, total)),
            aria_hidden: hidden.then_some("true"),
            inert: hidden,
            data_orientation: state.orientation().as_str(),
            data_active: data_presence_attr(active),
            data_in_view: data_presence_attr(!disabled && in_view),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselStepAttrs {
    pub id: String,
    pub button_type: &'static str,
    pub aria_controls: String,
    pub aria_label: &'static str,
    pub aria_disabled: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub hidden: bool,
}

impl CarouselStepAttrs {
    pub const fn is_disabled(&self) -> bool {
        self.aria_disabled.is_some()
    }

    pub fn previous(state: &CarouselState, relationships: &CarouselRelationships) -> Self {
        let step_disabled = !state.can_scroll_prev();
        Self {
            id: relationships.previous_id().to_owned(),
            button_type: "button",
            aria_controls: relationships.content_id().to_owned(),
            aria_label: "Previous slide",
            aria_disabled: step_disabled.then_some("true"),
            data_disabled: data_disabled_attr(step_disabled),
            hidden: state.is_disabled(),
        }
    }

    pub fn next(state: &CarouselState, relationships: &CarouselRelationships) -> Self {
        let step_disabled = !state.can_scroll_next();
        Self {
            id: relationships.next_id().to_owned(),
            button_type: "button",
            aria_controls: relationships.content_id().to_owned(),
            aria_label: "Next slide",
            aria_disabled: step_disabled.then_some("true"),
            data_disabled: data_disabled_attr(step_disabled),
            hidden: state.is_disabled(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselIndicatorGroupAttrs {
    pub id: String,
    pub role: &'static str,
    pub aria_label: &'static str,
    pub data_orientation: &'static str,
    pub hidden: bool,
}

impl CarouselIndicatorGroupAttrs {
    pub fn from_state(state: &CarouselState, relationships: &CarouselRelationships) -> Self {
        Self {
            id: relationships.indicator_group_id().to_owned(),
            role: "tablist",
            aria_label: "Slides",
            data_orientation: state.orientation().as_str(),
            hidden: state.is_disabled(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselIndicatorAttrs {
    pub id: String,
    pub index: usize,
    pub role: &'static str,
    pub button_type: &'static str,
    pub tabindex: i32,
    pub aria_selected: &'static str,
    pub aria_controls: String,
    pub aria_label: String,
    pub data_selected: Option<&'static str>,
    pub hidden: bool,
}

impl CarouselIndicatorAttrs {
    pub fn from_state(
        state: &CarouselState,
        relationships: &CarouselRelationships,
        index: usize,
    ) -> Self {
        let count = state.snap_count();
        let selected = count > 0 && index == state.active_index();
        let slides = state.page_slides(index);
        let aria_controls = slides
            .iter()
            .map(|&slide_idx| relationships.slide_id(slide_idx))
            .collect::<Vec<String>>()
            .join(" ");
        Self {
            id: relationships.indicator_id(index),
            index,
            role: "tab",
            button_type: "button",
            tabindex: if selected { 0 } else { -1 },
            aria_selected: if selected { "true" } else { "false" },
            aria_controls,
            aria_label: format!("Go to slide {}", index + 1),
            data_selected: data_presence_attr(selected),
            hidden: state.is_disabled() || index >= count,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselPlayToggleAttrs {
    pub id: String,
    pub button_type: &'static str,
    pub aria_controls: String,
    pub data_playing: Option<&'static str>,
    pub data_paused: Option<&'static str>,
    pub hidden: bool,
}

impl CarouselPlayToggleAttrs {
    pub fn from_state(state: &CarouselState, relationships: &CarouselRelationships) -> Self {
        Self {
            id: relationships.play_toggle_id().to_owned(),
            button_type: "button",
            aria_controls: relationships.content_id().to_owned(),
            data_playing: data_presence_attr(state.is_playing()),
            data_paused: data_presence_attr(state.is_playing() && state.is_paused()),
            hidden: state.is_disabled(),
        }
    }
}
