use alloc::{
    borrow::ToOwned,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use crate::foundation::{
    overlay::{DismissLayer, PlacementAlign, PlacementSide, Presence, Rect},
    roving_focus::{RovingFocusConfig, RovingModifiers, resolve_next_stop_in_registry},
    shared::{
        CollectionRegistry, Direction, Orientation, ScopeHandle, data_disabled_attr,
        data_presence_attr,
    },
    state::DataState,
};

use super::{
    attrs::{
        NavigationMenuAriaOwnsAttributes, NavigationMenuArrowAttributes,
        NavigationMenuBackdropAttributes, NavigationMenuContentAttributes,
        NavigationMenuFocusProxyAttributes, NavigationMenuIconAttributes,
        NavigationMenuIndicatorAttributes, NavigationMenuItemAttributes,
        NavigationMenuLinkAttributes, NavigationMenuListAttributes,
        NavigationMenuListTrackAttributes, NavigationMenuPopupAttributes,
        NavigationMenuPositionerAttributes, NavigationMenuRootAttributes,
        NavigationMenuSubAttributes, NavigationMenuTriggerAttributes,
        NavigationMenuViewportAttributes,
    },
    relationships::NavigationMenuRelationships,
    types::{
        NAVIGATION_MENU_CLOSE_GRACE_MS, NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS,
        NAVIGATION_MENU_DEFAULT_DELAY_MS, NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS,
        NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK, NAVIGATION_MENU_PARTS,
        NavigationMenuActivationDirection, NavigationMenuActivationMode,
        NavigationMenuFocusProxySide, NavigationMenuGeometryVars, NavigationMenuIndicatorPosition,
        NavigationMenuIndicatorState, NavigationMenuMotion, NavigationMenuOpenChangeReason,
        NavigationMenuPart, NavigationMenuPopupSize, NavigationMenuPopupSizeMode,
        NavigationMenuTransitionStatus, NavigationMenuViewportSize, PATIENT_CLICK_THRESHOLD_MS,
    },
};

/// Normalizes `Orientation::Both` to `Orientation::Horizontal` for root/sub navigation menus.
pub const fn normalize_navigation_menu_orientation(orientation: Orientation) -> Orientation {
    match orientation {
        Orientation::Vertical => Orientation::Vertical,
        Orientation::Horizontal | Orientation::Both => Orientation::Horizontal,
    }
}

pub const fn orientation_str(orientation: Orientation) -> &'static str {
    match normalize_navigation_menu_orientation(orientation) {
        Orientation::Vertical => "vertical",
        Orientation::Horizontal | Orientation::Both => "horizontal",
    }
}

/// Resolves whether hover interactions are enabled for an item given menu activation mode and
/// optional per-item `open_on_hover` override.
pub const fn is_item_hover_enabled(
    activation_mode: NavigationMenuActivationMode,
    item_open_on_hover: Option<bool>,
) -> bool {
    match item_open_on_hover {
        Some(open_on_hover) => open_on_hover,
        None => activation_mode.is_automatic(),
    }
}

/// Pure immutable definition for `NavigationMenuRoot` (and `NavigationMenuSub` via `is_root_menu = false`).
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationMenuDef {
    scope: ScopeHandle,
    relationships: NavigationMenuRelationships,
    is_root_menu: bool,
    value: String,
    previous_value: String,
    orientation: Orientation,
    dir: Direction,
    activation_mode: NavigationMenuActivationMode,
    delay_duration_ms: u64,
    skip_delay_duration_ms: u64,
    close_grace_ms: u64,
    link_close_on_click: bool,
    aria_label: Option<String>,
    disable_toggle: bool,
    presence: Presence,
    dismiss_layer: DismissLayer<String>,
}

impl NavigationMenuDef {
    pub fn new(scope: ScopeHandle) -> Self {
        let relationships = NavigationMenuRelationships::new(scope.clone());
        let dismiss_layer = DismissLayer::new(relationships.root_id().to_owned())
            .with_modal(false)
            .with_focus_outside_dismiss(true);

        Self {
            scope,
            relationships,
            is_root_menu: true,
            value: String::new(),
            previous_value: String::new(),
            orientation: Orientation::Horizontal,
            dir: Direction::Ltr,
            activation_mode: NavigationMenuActivationMode::Automatic,
            delay_duration_ms: NAVIGATION_MENU_DEFAULT_DELAY_MS,
            skip_delay_duration_ms: NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS,
            close_grace_ms: NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS,
            link_close_on_click: NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK,
            aria_label: Some("Main".to_string()),
            disable_toggle: false,
            presence: Presence::new(false).with_retained_mount(true),
            dismiss_layer,
        }
    }

    pub const fn parts() -> &'static [NavigationMenuPart] {
        &NAVIGATION_MENU_PARTS
    }

    pub fn scope(&self) -> &ScopeHandle {
        &self.scope
    }

    pub fn relationships(&self) -> &NavigationMenuRelationships {
        &self.relationships
    }

    pub const fn is_root_menu(&self) -> bool {
        self.is_root_menu
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn previous_value(&self) -> &str {
        &self.previous_value
    }

    pub fn is_open(&self) -> bool {
        !self.value.is_empty()
    }

    pub const fn orientation(&self) -> Orientation {
        self.orientation
    }

    pub const fn dir(&self) -> Direction {
        self.dir
    }

    pub const fn activation_mode(&self) -> NavigationMenuActivationMode {
        self.activation_mode
    }

    pub const fn delay_duration_ms(&self) -> u64 {
        self.delay_duration_ms
    }

    pub const fn delay_ms(&self) -> u64 {
        self.delay_duration_ms
    }

    pub const fn skip_delay_duration_ms(&self) -> u64 {
        self.skip_delay_duration_ms
    }

    pub const fn close_grace_ms(&self) -> u64 {
        self.close_grace_ms
    }

    pub const fn close_delay_ms(&self) -> u64 {
        self.close_grace_ms
    }

    pub const fn link_close_on_click(&self) -> bool {
        self.link_close_on_click
    }

    pub fn aria_label(&self) -> Option<&str> {
        self.aria_label.as_deref()
    }

    pub const fn disable_toggle(&self) -> bool {
        self.disable_toggle
    }

    pub fn presence(&self) -> &Presence {
        &self.presence
    }

    pub fn dismiss_layer(&self) -> &DismissLayer<String> {
        &self.dismiss_layer
    }

    pub fn with_is_root_menu(mut self, is_root_menu: bool) -> Self {
        self.is_root_menu = is_root_menu;
        self
    }

    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        let next = value.into();
        self.presence.sync(!next.is_empty());
        self.value = next;
        self
    }

    pub fn with_previous_value(mut self, previous_value: impl Into<String>) -> Self {
        self.previous_value = previous_value.into();
        self
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = normalize_navigation_menu_orientation(orientation);
        self
    }

    pub const fn with_dir(mut self, dir: Direction) -> Self {
        self.dir = dir;
        self
    }

    pub const fn with_activation_mode(mut self, mode: NavigationMenuActivationMode) -> Self {
        self.activation_mode = mode;
        self
    }

    pub const fn with_delay_duration_ms(mut self, delay_duration_ms: u64) -> Self {
        self.delay_duration_ms = delay_duration_ms;
        self
    }

    pub const fn with_delay_ms(mut self, delay_ms: u64) -> Self {
        self.delay_duration_ms = delay_ms;
        self
    }

    pub const fn with_skip_delay_duration_ms(mut self, skip_delay_duration_ms: u64) -> Self {
        self.skip_delay_duration_ms = skip_delay_duration_ms;
        self
    }

    pub const fn with_close_grace_ms(mut self, close_grace_ms: u64) -> Self {
        self.close_grace_ms = close_grace_ms;
        self
    }

    pub const fn with_close_delay_ms(mut self, close_delay_ms: u64) -> Self {
        self.close_grace_ms = close_delay_ms;
        self
    }

    pub const fn with_link_close_on_click(mut self, close_on_click: bool) -> Self {
        self.link_close_on_click = close_on_click;
        self
    }

    pub fn with_aria_label(mut self, aria_label: Option<String>) -> Self {
        self.aria_label = aria_label;
        self
    }

    pub const fn with_disable_toggle(mut self, disable_toggle: bool) -> Self {
        self.disable_toggle = disable_toggle;
        self
    }

    pub const fn list_roving_config(&self) -> RovingFocusConfig {
        RovingFocusConfig::new()
            .with_orientation(self.orientation)
            .with_direction(self.dir)
            .with_loop_focus(false)
            .with_enabled(true)
    }

    pub const fn content_roving_config(&self) -> RovingFocusConfig {
        RovingFocusConfig::new()
            .with_orientation(Orientation::Both)
            .with_direction(self.dir)
            .with_loop_focus(false)
            .with_enabled(true)
    }

    pub fn toggle_value(&self, item_value: &str) -> String {
        if self.is_root_menu {
            if self.value == item_value {
                String::new()
            } else {
                item_value.to_string()
            }
        } else if self.disable_toggle || self.value != item_value {
            item_value.to_string()
        } else {
            String::new()
        }
    }

    pub fn root_attributes(&self, id_override: Option<String>) -> NavigationMenuRootAttributes {
        NavigationMenuRootAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.root_id().to_owned()),
            aria_label: self.aria_label.clone(),
            dir: self.dir.as_str(),
            data_orientation: orientation_str(self.orientation),
        }
    }

    pub fn sub_attributes(&self, id_override: Option<String>) -> NavigationMenuSubAttributes {
        NavigationMenuSubAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.root_id().to_owned()),
            data_orientation: orientation_str(self.orientation),
        }
    }

    pub fn list_track_attributes(
        &self,
        id_override: Option<String>,
    ) -> NavigationMenuListTrackAttributes {
        NavigationMenuListTrackAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.track_id().to_owned()),
            style: "position: relative;".to_string(),
        }
    }

    pub fn list_attributes(&self, id_override: Option<String>) -> NavigationMenuListAttributes {
        NavigationMenuListAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.list_id().to_owned()),
            data_orientation: orientation_str(self.orientation),
        }
    }

    pub fn item_attributes(
        &self,
        value: &str,
        id_override: Option<String>,
    ) -> NavigationMenuItemAttributes {
        NavigationMenuItemAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.item_id(value)),
        }
    }

    pub fn trigger_attributes(
        &self,
        value: &str,
        disabled: bool,
        id_override: Option<String>,
        content_id_override: Option<String>,
    ) -> NavigationMenuTriggerAttributes {
        let open = self.value == value;
        self.trigger_attributes_with_pressed(
            value,
            disabled,
            open,
            id_override,
            content_id_override,
        )
    }

    pub fn trigger_attributes_with_pressed(
        &self,
        value: &str,
        disabled: bool,
        pressed: bool,
        id_override: Option<String>,
        controls_id_override: Option<String>,
    ) -> NavigationMenuTriggerAttributes {
        let open = self.value == value;
        let controls_id =
            controls_id_override.unwrap_or_else(|| self.relationships.content_id(value));
        NavigationMenuTriggerAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.trigger_id(value)),
            r#type: "button",
            disabled,
            aria_expanded: if open { "true" } else { "false" },
            aria_controls: open.then_some(controls_id),
            data_state: if open {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_popup_open: data_presence_attr(open),
            data_pressed: data_presence_attr(pressed),
            data_disabled: data_disabled_attr(disabled),
            data_navigation_menu_trigger: "",
            data_value: value.to_string(),
        }
    }

    pub fn icon_attributes(
        &self,
        value: &str,
        id_override: Option<String>,
    ) -> NavigationMenuIconAttributes {
        let open = self.value == value;
        NavigationMenuIconAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.icon_id(value)),
            aria_hidden: "true",
            data_popup_open: data_presence_attr(open),
        }
    }

    pub fn focus_proxy_attributes(&self, value: &str) -> NavigationMenuFocusProxyAttributes {
        NavigationMenuFocusProxyAttributes {
            id: self.relationships.focus_proxy_id(value),
            aria_hidden: "true",
            tabindex: 0,
        }
    }

    pub fn aria_owns_attributes(
        &self,
        value: &str,
        content_id_override: Option<String>,
    ) -> NavigationMenuAriaOwnsAttributes {
        let content_id =
            content_id_override.unwrap_or_else(|| self.relationships.content_id(value));
        NavigationMenuAriaOwnsAttributes {
            id: self.relationships.aria_owns_id(value),
            aria_owns: content_id,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn content_attributes(
        &self,
        value: &str,
        open: bool,
        motion: Option<NavigationMenuMotion>,
        inline_mode: bool,
        id_override: Option<String>,
        trigger_id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuContentAttributes {
        let trigger_id =
            trigger_id_override.unwrap_or_else(|| self.relationships.trigger_id(value));
        let style = if inline_mode && !open && self.is_root_menu {
            append_inline_style(user_style, "pointer-events: none;")
        } else {
            user_style.unwrap_or_default().to_string()
        };
        NavigationMenuContentAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.content_id(value)),
            aria_labelledby: trigger_id,
            data_state: if open {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_starting_style: None,
            data_ending_style: None,
            data_activation_direction: None,
            data_orientation: orientation_str(self.orientation),
            data_motion: motion.map(|m| m.as_str()),
            inert: false,
            style,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn content_attributes_with_transition(
        &self,
        value: &str,
        open: bool,
        mounted: bool,
        focus_inside: bool,
        transition_status: NavigationMenuTransitionStatus,
        activation_direction: Option<NavigationMenuActivationDirection>,
        motion: Option<NavigationMenuMotion>,
        inline_mode: bool,
        id_override: Option<String>,
        trigger_id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuContentAttributes {
        let trigger_id =
            trigger_id_override.unwrap_or_else(|| self.relationships.trigger_id(value));
        let exiting = !open && mounted;
        let base_style = if exiting {
            if inline_mode && self.is_root_menu {
                append_inline_style(
                    Some("position: absolute; top: 0; left: 0; pointer-events: none;"),
                    user_style.unwrap_or_default(),
                )
            } else {
                append_inline_style(
                    Some("position: absolute; top: 0; left: 0;"),
                    user_style.unwrap_or_default(),
                )
            }
        } else if inline_mode && !open && self.is_root_menu {
            append_inline_style(user_style, "pointer-events: none;")
        } else {
            user_style.unwrap_or_default().to_string()
        };
        NavigationMenuContentAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.content_id(value)),
            aria_labelledby: trigger_id,
            data_state: if open {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_starting_style: transition_status.data_starting_style(),
            data_ending_style: transition_status.data_ending_style(),
            data_activation_direction: activation_direction.map(|d| d.as_str()),
            data_orientation: orientation_str(self.orientation),
            data_motion: motion.map(|m| m.as_str()),
            inert: exiting && !focus_inside,
            style: base_style,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn positioner_attributes(
        &self,
        open: bool,
        mounted: bool,
        side: PlacementSide,
        align: PlacementAlign,
        anchor_hidden: bool,
        instant: bool,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuPositionerAttributes {
        NavigationMenuPositionerAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.positioner_id().to_owned()),
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_side: side.as_str(),
            data_align: align.as_str(),
            data_anchor_hidden: data_presence_attr(anchor_hidden),
            data_instant: data_presence_attr(instant),
            hidden: !mounted,
            inert: !open,
            style: user_style.unwrap_or_default().to_string(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn popup_attributes(
        &self,
        open: bool,
        transition_status: NavigationMenuTransitionStatus,
        reopened_from_exit: bool,
        side: PlacementSide,
        align: PlacementAlign,
        anchor_hidden: bool,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuPopupAttributes {
        let origin_style = popup_origin_side_style(side, self.dir);
        let style = append_inline_style(origin_style, user_style.unwrap_or_default());
        let data_starting_style = if reopened_from_exit {
            None
        } else {
            transition_status.data_starting_style()
        };
        NavigationMenuPopupAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.popup_id().to_owned()),
            tabindex: -1,
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_starting_style,
            data_ending_style: transition_status.data_ending_style(),
            data_side: side.as_str(),
            data_align: align.as_str(),
            data_anchor_hidden: data_presence_attr(anchor_hidden),
            style,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn arrow_attributes(
        &self,
        open: bool,
        side: PlacementSide,
        align: PlacementAlign,
        uncentered: bool,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuArrowAttributes {
        NavigationMenuArrowAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.arrow_id().to_owned()),
            aria_hidden: "true",
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_side: side.as_str(),
            data_align: align.as_str(),
            data_uncentered: data_presence_attr(uncentered),
            style: user_style.unwrap_or_default().to_string(),
        }
    }

    pub fn backdrop_attributes(
        &self,
        open: bool,
        mounted: bool,
        transition_status: NavigationMenuTransitionStatus,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuBackdropAttributes {
        let style = append_inline_style(
            Some("user-select: none; -webkit-user-select: none;"),
            user_style.unwrap_or_default(),
        );
        NavigationMenuBackdropAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.backdrop_id().to_owned()),
            role: "presentation",
            hidden: !mounted,
            data_open: data_presence_attr(open),
            data_closed: data_presence_attr(!open),
            data_starting_style: transition_status.data_starting_style(),
            data_ending_style: transition_status.data_ending_style(),
            style,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn link_attributes(
        &self,
        key: &str,
        href: Option<String>,
        target: Option<String>,
        rel: Option<String>,
        active: bool,
        focused: bool,
        id_override: Option<String>,
    ) -> NavigationMenuLinkAttributes {
        NavigationMenuLinkAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.link_id(key)),
            href,
            target,
            rel,
            tabindex: 0,
            aria_current: active.then_some("page"),
            data_active: active.then_some(""),
            data_focused: focused.then_some(""),
        }
    }

    pub fn indicator_attributes(
        &self,
        is_visible: bool,
        position: NavigationMenuIndicatorPosition,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuIndicatorAttributes {
        let style = build_indicator_style(self.orientation, position, user_style);
        NavigationMenuIndicatorAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.indicator_id().to_owned()),
            aria_hidden: "true",
            data_state: if is_visible {
                NavigationMenuIndicatorState::Visible.as_str()
            } else {
                NavigationMenuIndicatorState::Hidden.as_str()
            },
            data_orientation: orientation_str(self.orientation),
            style,
        }
    }

    pub fn viewport_attributes(
        &self,
        open: bool,
        size: Option<NavigationMenuViewportSize>,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuViewportAttributes {
        let style = build_viewport_style(open, self.is_root_menu, size, user_style);
        NavigationMenuViewportAttributes {
            id: id_override.unwrap_or_else(|| self.relationships.viewport_id().to_owned()),
            data_state: if open {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_orientation: orientation_str(self.orientation),
            style,
        }
    }
}

/// Sub-menu builder wrapper inheriting parent direction and activation mode.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationMenuSubDef {
    inner: NavigationMenuDef,
}

impl NavigationMenuSubDef {
    pub fn new(
        scope: ScopeHandle,
        inherited_dir: Direction,
        inherited_activation_mode: NavigationMenuActivationMode,
    ) -> Self {
        Self {
            inner: NavigationMenuDef::new(scope)
                .with_is_root_menu(false)
                .with_dir(inherited_dir)
                .with_activation_mode(inherited_activation_mode)
                .with_aria_label(None)
                .with_disable_toggle(true),
        }
    }

    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.inner = self.inner.with_value(value);
        self
    }

    pub fn with_previous_value(mut self, previous_value: impl Into<String>) -> Self {
        self.inner = self.inner.with_previous_value(previous_value);
        self
    }

    pub fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.inner = self.inner.with_orientation(orientation);
        self
    }

    pub fn with_activation_mode(mut self, mode: Option<NavigationMenuActivationMode>) -> Self {
        if let Some(m) = mode {
            self.inner = self.inner.with_activation_mode(m);
        }
        self
    }

    pub fn with_disable_toggle(mut self, disable_toggle: bool) -> Self {
        self.inner = self.inner.with_disable_toggle(disable_toggle);
        self
    }

    pub fn as_def(&self) -> &NavigationMenuDef {
        &self.inner
    }

    pub fn into_def(self) -> NavigationMenuDef {
        self.inner
    }
}

/// Formats inline CSS for `NavigationMenuIndicator`, emitting `--ui-*` translation variables
/// plus `position: absolute`, `left`/`top`, `width`/`height`, and `transform`.
pub fn build_indicator_style(
    orientation: Orientation,
    position: NavigationMenuIndicatorPosition,
    user_style: Option<&str>,
) -> String {
    build_indicator_style_with_prefix(
        orientation,
        position,
        NavigationMenuGeometryVars::DEFAULT_CSS_PREFIX,
        user_style,
    )
}

/// Formats inline CSS for `NavigationMenuIndicator` using the provided CSS variable prefix.
pub fn build_indicator_style_with_prefix(
    orientation: Orientation,
    position: NavigationMenuIndicatorPosition,
    css_prefix: &str,
    user_style: Option<&str>,
) -> String {
    let vars =
        NavigationMenuGeometryVars::new(orientation).with_indicator_position(Some(position));
    let mut base = match normalize_navigation_menu_orientation(orientation) {
        Orientation::Vertical => format!(
            "position: absolute; top: 0; height: {}px; transform: translateY({}px);",
            position.size, position.offset
        ),
        Orientation::Horizontal | Orientation::Both => format!(
            "position: absolute; left: 0; width: {}px; transform: translateX({}px);",
            position.size, position.offset
        ),
    };
    for (name, val) in vars.indicator_css_variables_with_prefix(css_prefix) {
        base.push(' ');
        base.push_str(&name);
        base.push_str(": ");
        base.push_str(&val);
        base.push(';');
    }
    append_inline_style(Some(&base), user_style.unwrap_or_default())
}

/// Formats inline CSS for `NavigationMenuViewport`, emitting `--ui-*` viewport dimension
/// variables and `pointer-events: none;` when closing in a root menu.
pub fn build_viewport_style(
    open: bool,
    is_root_menu: bool,
    size: Option<NavigationMenuViewportSize>,
    user_style: Option<&str>,
) -> String {
    build_viewport_style_with_prefix(
        open,
        is_root_menu,
        size,
        NavigationMenuGeometryVars::DEFAULT_CSS_PREFIX,
        user_style,
    )
}

/// Formats inline CSS for `NavigationMenuViewport` using the provided CSS variable prefix.
pub fn build_viewport_style_with_prefix(
    open: bool,
    is_root_menu: bool,
    size: Option<NavigationMenuViewportSize>,
    css_prefix: &str,
    user_style: Option<&str>,
) -> String {
    let vars = NavigationMenuGeometryVars::new(Orientation::Horizontal).with_viewport_size(size);
    let mut base = String::new();
    if !open && is_root_menu {
        base.push_str("pointer-events: none;");
    }
    for (name, val) in vars.viewport_css_variables_with_prefix(css_prefix) {
        if !base.is_empty() {
            base.push(' ');
        }
        base.push_str(&name);
        base.push_str(": ");
        base.push_str(&val);
        base.push(';');
    }
    if base.is_empty() {
        user_style.unwrap_or_default().to_string()
    } else {
        append_inline_style(Some(&base), user_style.unwrap_or_default())
    }
}

fn append_inline_style(first: Option<&str>, second: &str) -> String {
    let first = first.map(str::trim).unwrap_or_default();
    let second = second.trim();
    match (first.is_empty(), second.is_empty()) {
        (true, true) => String::new(),
        (false, true) => first.to_string(),
        (true, false) => second.to_string(),
        (false, false) => {
            let mut out = first.to_string();
            if !out.ends_with(';') {
                out.push(';');
            }
            out.push(' ');
            out.push_str(second);
            out
        }
    }
}

/// Timer side-effect commands emitted by [`NavigationMenuHoverMachine`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavigationMenuTimerCommand {
    CancelOpenTimer,
    StartOpenTimer {
        item_value: String,
        delay_ms: u64,
        generation: u64,
    },
    CancelCloseTimer,
    StartCloseTimer {
        delay_ms: u64,
        generation: u64,
    },
    CancelSkipDelayTimer,
    StartSkipDelayTimer {
        delay_ms: u64,
        generation: u64,
    },
}

/// Actions accepted by [`NavigationMenuHoverMachine`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavigationMenuHoverAction {
    TriggerEnter {
        item_value: String,
        activation_mode: NavigationMenuActivationMode,
        item_open_on_hover: Option<bool>,
    },
    TriggerLeave {
        activation_mode: NavigationMenuActivationMode,
        item_open_on_hover: Option<bool>,
    },
    ContentEnter {
        activation_mode: NavigationMenuActivationMode,
    },
    ContentLeave {
        activation_mode: NavigationMenuActivationMode,
        item_open_on_hover: Option<bool>,
    },
    OpenTimerFired {
        item_value: String,
        generation: u64,
    },
    CloseTimerFired {
        generation: u64,
    },
    SkipDelayTimerFired {
        generation: u64,
    },
    ValueCommitted {
        next_value: String,
    },
}

/// Result of a [`NavigationMenuHoverMachine::dispatch`] step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NavigationMenuHoverTransition {
    pub next_value: Option<String>,
    pub commands: Vec<NavigationMenuTimerCommand>,
}

/// Pure 3-timer hover state machine (`openTimer`, `closeTimer`, `skipDelayTimer`)
/// with `Manual` and `open_on_hover` gating.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationMenuHoverMachine {
    delay_duration_ms: u64,
    skip_delay_duration_ms: u64,
    close_grace_ms: u64,
    is_open_delayed: bool,
    current_value: String,
    open_timer_target: Option<String>,
    open_timer_gen: u64,
    close_timer_gen: u64,
    skip_delay_timer_gen: u64,
    close_timer_active: bool,
    skip_delay_timer_active: bool,
}

impl Default for NavigationMenuHoverMachine {
    fn default() -> Self {
        Self::new(
            NAVIGATION_MENU_DEFAULT_DELAY_MS,
            NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS,
            NAVIGATION_MENU_CLOSE_GRACE_MS,
        )
    }
}

impl NavigationMenuHoverMachine {
    pub const fn new(
        delay_duration_ms: u64,
        skip_delay_duration_ms: u64,
        close_grace_ms: u64,
    ) -> Self {
        Self {
            delay_duration_ms,
            skip_delay_duration_ms,
            close_grace_ms,
            is_open_delayed: true,
            current_value: String::new(),
            open_timer_target: None,
            open_timer_gen: 0,
            close_timer_gen: 0,
            skip_delay_timer_gen: 0,
            close_timer_active: false,
            skip_delay_timer_active: false,
        }
    }

    pub const fn is_open_delayed(&self) -> bool {
        self.is_open_delayed
    }

    pub fn current_value(&self) -> &str {
        &self.current_value
    }

    pub const fn open_timer_gen(&self) -> u64 {
        self.open_timer_gen
    }

    pub const fn close_timer_gen(&self) -> u64 {
        self.close_timer_gen
    }

    pub const fn skip_delay_timer_gen(&self) -> u64 {
        self.skip_delay_timer_gen
    }

    pub fn update_durations(&mut self, delay_duration_ms: u64, skip_delay_duration_ms: u64) {
        self.delay_duration_ms = delay_duration_ms;
        self.skip_delay_duration_ms = skip_delay_duration_ms;
    }

    pub fn cancel_all_timers(&mut self) -> Vec<NavigationMenuTimerCommand> {
        let mut commands = Vec::new();
        self.cancel_open_timer(&mut commands);
        self.cancel_close_timer(&mut commands);
        self.cancel_skip_delay_timer(&mut commands);
        commands
    }

    pub fn dispatch(&mut self, action: NavigationMenuHoverAction) -> NavigationMenuHoverTransition {
        let mut out = NavigationMenuHoverTransition::default();

        match action {
            NavigationMenuHoverAction::TriggerEnter {
                item_value,
                activation_mode,
                item_open_on_hover,
            } => {
                if !is_item_hover_enabled(activation_mode, item_open_on_hover) {
                    return out;
                }
                self.cancel_open_timer(&mut out.commands);

                if !self.is_open_delayed {
                    self.cancel_close_timer(&mut out.commands);
                    if self.current_value != item_value {
                        out.next_value = Some(item_value);
                    }
                } else if self.current_value == item_value {
                    self.cancel_close_timer(&mut out.commands);
                } else if self.delay_duration_ms == 0 {
                    self.cancel_close_timer(&mut out.commands);
                    out.next_value = Some(item_value);
                } else {
                    self.open_timer_gen = self.open_timer_gen.saturating_add(1);
                    self.open_timer_target = Some(item_value.clone());
                    out.commands.push(NavigationMenuTimerCommand::StartOpenTimer {
                        item_value,
                        delay_ms: self.delay_duration_ms,
                        generation: self.open_timer_gen,
                    });
                }
            }
            NavigationMenuHoverAction::TriggerLeave {
                activation_mode,
                item_open_on_hover,
            } => {
                if !is_item_hover_enabled(activation_mode, item_open_on_hover) {
                    return out;
                }
                self.cancel_open_timer(&mut out.commands);
                self.start_close_timer(&mut out.commands);
            }
            NavigationMenuHoverAction::ContentEnter { activation_mode } => {
                if activation_mode.is_automatic() {
                    self.cancel_close_timer(&mut out.commands);
                }
            }
            NavigationMenuHoverAction::ContentLeave {
                activation_mode,
                item_open_on_hover,
            } => {
                if !is_item_hover_enabled(activation_mode, item_open_on_hover) {
                    return out;
                }
                self.start_close_timer(&mut out.commands);
            }
            NavigationMenuHoverAction::OpenTimerFired {
                item_value,
                generation,
            } => {
                if generation == self.open_timer_gen
                    && self.open_timer_target.as_deref() == Some(item_value.as_str())
                {
                    self.open_timer_target = None;
                    self.cancel_close_timer(&mut out.commands);
                    if self.current_value != item_value {
                        out.next_value = Some(item_value);
                    }
                }
            }
            NavigationMenuHoverAction::CloseTimerFired { generation } => {
                if self.close_timer_active && generation == self.close_timer_gen {
                    self.close_timer_active = false;
                    if !self.current_value.is_empty() {
                        out.next_value = Some(String::new());
                    }
                }
            }
            NavigationMenuHoverAction::SkipDelayTimerFired { generation } => {
                if self.skip_delay_timer_active && generation == self.skip_delay_timer_gen {
                    self.skip_delay_timer_active = false;
                    self.is_open_delayed = true;
                }
            }
            NavigationMenuHoverAction::ValueCommitted { next_value } => {
                if self.current_value == next_value {
                    return out;
                }
                self.current_value = next_value.clone();
                self.cancel_skip_delay_timer(&mut out.commands);

                if !next_value.is_empty() {
                    if self.skip_delay_duration_ms > 0 {
                        self.is_open_delayed = false;
                    }
                } else if self.skip_delay_duration_ms == 0 {
                    self.is_open_delayed = true;
                } else {
                    self.skip_delay_timer_gen = self.skip_delay_timer_gen.saturating_add(1);
                    self.skip_delay_timer_active = true;
                    out.commands
                        .push(NavigationMenuTimerCommand::StartSkipDelayTimer {
                            delay_ms: self.skip_delay_duration_ms,
                            generation: self.skip_delay_timer_gen,
                        });
                }
            }
        }

        out
    }

    fn cancel_open_timer(&mut self, commands: &mut Vec<NavigationMenuTimerCommand>) {
        if self.open_timer_target.take().is_some() {
            self.open_timer_gen = self.open_timer_gen.saturating_add(1);
            commands.push(NavigationMenuTimerCommand::CancelOpenTimer);
        }
    }

    fn cancel_close_timer(&mut self, commands: &mut Vec<NavigationMenuTimerCommand>) {
        if self.close_timer_active {
            self.close_timer_active = false;
            self.close_timer_gen = self.close_timer_gen.saturating_add(1);
            commands.push(NavigationMenuTimerCommand::CancelCloseTimer);
        }
    }

    fn start_close_timer(&mut self, commands: &mut Vec<NavigationMenuTimerCommand>) {
        self.close_timer_gen = self.close_timer_gen.saturating_add(1);
        self.close_timer_active = true;
        commands.push(NavigationMenuTimerCommand::StartCloseTimer {
            delay_ms: self.close_grace_ms,
            generation: self.close_timer_gen,
        });
    }

    fn cancel_skip_delay_timer(&mut self, commands: &mut Vec<NavigationMenuTimerCommand>) {
        if self.skip_delay_timer_active {
            self.skip_delay_timer_active = false;
            self.skip_delay_timer_gen = self.skip_delay_timer_gen.saturating_add(1);
            commands.push(NavigationMenuTimerCommand::CancelSkipDelayTimer);
        }
    }
}

/// Computes `data-motion` for `NavigationMenuContent` using DOM-ordered trigger values and RTL awareness.
pub fn compute_motion_direction(
    ordered_trigger_values: &[String],
    dir: Direction,
    current_value: &str,
    previous_value: &str,
    item_value: &str,
    prev_motion: Option<NavigationMenuMotion>,
) -> Option<NavigationMenuMotion> {
    if current_value.is_empty() && previous_value.is_empty() {
        return None;
    }

    let mut values = ordered_trigger_values.to_vec();
    if dir == Direction::Rtl {
        values.reverse();
    }

    let index = (!current_value.is_empty())
        .then(|| values.iter().position(|v| v == current_value))
        .flatten();
    let prev_index = (!previous_value.is_empty())
        .then(|| values.iter().position(|v| v == previous_value))
        .flatten();
    let is_selected = !current_value.is_empty() && item_value == current_value;
    let was_selected = prev_index.is_some()
        && values.iter().position(|v| v == item_value) == prev_index;

    if !is_selected && !was_selected {
        return prev_motion;
    }

    if index != prev_index {
        if is_selected {
            if let (Some(p_idx), Some(idx)) = (prev_index, index) {
                return Some(if idx > p_idx {
                    NavigationMenuMotion::FromEnd
                } else {
                    NavigationMenuMotion::FromStart
                });
            }
        }
        if was_selected {
            if let (Some(idx), Some(p_idx)) = (index, prev_index) {
                return Some(if idx > p_idx {
                    NavigationMenuMotion::ToStart
                } else {
                    NavigationMenuMotion::ToEnd
                });
            }
        }
    }

    None
}

/// Returns `true` when `key` opens/enters the currently open trigger's content.
pub fn is_content_entry_key(orientation: Orientation, dir: Direction, key: &str) -> bool {
    match normalize_navigation_menu_orientation(orientation) {
        Orientation::Horizontal | Orientation::Both => key == "ArrowDown",
        Orientation::Vertical => match dir {
            Direction::Ltr => key == "ArrowRight",
            Direction::Rtl => key == "ArrowLeft",
        },
    }
}

/// Resolves the next tabbable element ID inside `NavigationMenuContent` for 4-way arrow + Home/End
/// navigation.
pub fn resolve_content_arrow_target(
    candidates: &[String],
    current_id: Option<&str>,
    key: &str,
    dir: Direction,
) -> Option<String> {
    if candidates.is_empty() {
        return None;
    }
    let mut registry = CollectionRegistry::new();
    for id in candidates {
        registry.register(id.clone(), true);
    }
    let config = RovingFocusConfig::new()
        .with_orientation(Orientation::Both)
        .with_direction(dir)
        .with_loop_focus(false)
        .with_enabled(true);
    resolve_next_stop_in_registry(
        &config,
        &registry,
        current_id,
        key,
        RovingModifiers::none(),
        |focusable| *focusable,
    )
}

/// Decision for `FocusProxy` focus-entry when `FocusEvent.relatedTarget` is tracked at runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationMenuFocusProxyDecision {
    Enter(NavigationMenuFocusProxySide),
    Ignore,
}

pub fn resolve_focus_proxy_decision(
    last_focused_id: Option<&str>,
    trigger_id: &str,
    was_focus_from_content: bool,
) -> NavigationMenuFocusProxyDecision {
    if last_focused_id == Some(trigger_id) {
        NavigationMenuFocusProxyDecision::Enter(NavigationMenuFocusProxySide::Start)
    } else if !was_focus_from_content {
        NavigationMenuFocusProxyDecision::Enter(NavigationMenuFocusProxySide::End)
    } else {
        NavigationMenuFocusProxyDecision::Ignore
    }
}

/// Focus-outside guard: only dismiss when focus actually leaves the menu after
/// originating from inside the menu.
pub const fn should_dismiss_on_focus_outside(
    focus_moved_into_menu: bool,
    focus_came_from_menu: bool,
) -> bool {
    !focus_moved_into_menu && focus_came_from_menu
}

/// Computes physical `data-activation-direction` from consecutive trigger rects.
///
/// Uses physical coordinate deltas (`next.left` vs `prev.left` for horizontal;
/// `next.top` vs `prev.top` for vertical) so RTL layouts produce accurate visual
/// directions without double negation.
pub fn compute_activation_direction(
    orientation: Orientation,
    prev_rect: Rect,
    next_rect: Rect,
) -> Option<NavigationMenuActivationDirection> {
    match normalize_navigation_menu_orientation(orientation) {
        Orientation::Horizontal | Orientation::Both => {
            if next_rect.x() > prev_rect.x() {
                Some(NavigationMenuActivationDirection::Right)
            } else if next_rect.x() < prev_rect.x() {
                Some(NavigationMenuActivationDirection::Left)
            } else {
                None
            }
        }
        Orientation::Vertical => {
            if next_rect.y() > prev_rect.y() {
                Some(NavigationMenuActivationDirection::Down)
            } else if next_rect.y() < prev_rect.y() {
                Some(NavigationMenuActivationDirection::Up)
            } else {
                None
            }
        }
    }
}

/// Returns whether focus should be restored to the previously active trigger when
/// the navigation menu finishes closing.
///
/// Returns `false` for `TriggerHover`, `OutsidePress`, and `FocusOut`; returns
/// `true` for keyboard/click/programmatic close reasons (`EscapeKey`,
/// `TriggerPress`, `LinkPress`, `ImperativeAction`, `ListNavigation`, `None`).
pub const fn should_restore_focus_on_close(reason: NavigationMenuOpenChangeReason) -> bool {
    reason.should_restore_focus()
}

/// Returns `true` when a trigger click occurs within the patient-click window
/// (`0..PATIENT_CLICK_THRESHOLD_MS`) after hover-open and should keep the popup open.
pub const fn should_stick_open_on_trigger_click(elapsed_since_hover_open_ms: u64) -> bool {
    elapsed_since_hover_open_ms < PATIENT_CLICK_THRESHOLD_MS
}

/// Pure state guard implementing the 500ms patient-click stick-if-open rule on triggers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NavigationMenuPatientClickGuard {
    opened_via_hover_at_ms: Option<u64>,
    stick_if_open: bool,
}

impl NavigationMenuPatientClickGuard {
    pub const fn new() -> Self {
        Self {
            opened_via_hover_at_ms: None,
            stick_if_open: false,
        }
    }

    pub const fn is_sticking_open(&self) -> bool {
        self.stick_if_open
    }

    pub fn on_hover_open(&mut self, now_ms: u64) {
        self.opened_via_hover_at_ms = Some(now_ms);
        self.stick_if_open = true;
    }

    pub fn on_threshold_elapsed(&mut self) {
        self.stick_if_open = false;
    }

    pub fn on_close(&mut self) {
        self.opened_via_hover_at_ms = None;
        self.stick_if_open = false;
    }

    /// Returns `true` when clicking the trigger at `now_ms` should close the active menu,
    /// or `false` when the menu should remain open (either inactive trigger or within the
    /// `0..500ms` patient-click window after hover-open).
    pub const fn should_close_on_trigger_click(&self, is_active_item: bool, now_ms: u64) -> bool {
        if !is_active_item {
            return false;
        }
        if !self.stick_if_open {
            return true;
        }
        match self.opened_via_hover_at_ms {
            Some(opened_at) => !should_stick_open_on_trigger_click(now_ms.saturating_sub(opened_at)),
            None => false,
        }
    }
}

/// Returns `true` when the popup's resolved physical placement side is `Top` or `Left`,
/// requiring absolute corner anchoring so width/height transitions grow away from the anchor.
pub const fn is_origin_side(side: PlacementSide, dir: Direction) -> bool {
    matches!(
        side.resolve_physical(dir),
        PlacementSide::Top | PlacementSide::Left
    )
}

/// Inline corner-anchoring CSS for `NavigationMenuPopup` when `is_origin_side(side, dir)` holds.
pub const fn popup_origin_side_style(side: PlacementSide, dir: Direction) -> Option<&'static str> {
    match side.resolve_physical(dir) {
        PlacementSide::Top => Some("position: absolute; bottom: 0; left: 0;"),
        PlacementSide::Left => Some("position: absolute; top: 0; right: 0;"),
        _ => None,
    }
}

/// Pure state machine for two-frame fixed/auto popup & positioner sizing,
/// controlled-close size freeze, and mid-exit re-entry tracking.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavigationMenuPopupSizingState {
    popup_size: NavigationMenuPopupSizeMode,
    positioner_size: Option<NavigationMenuPopupSize>,
    last_measured_size: Option<NavigationMenuPopupSize>,
    auto_size_reset_gen: u64,
    reopened_from_exit: bool,
}

impl NavigationMenuPopupSizingState {
    pub const fn new() -> Self {
        Self {
            popup_size: NavigationMenuPopupSizeMode::Auto,
            positioner_size: None,
            last_measured_size: None,
            auto_size_reset_gen: 0,
            reopened_from_exit: false,
        }
    }

    pub const fn popup_size(&self) -> NavigationMenuPopupSizeMode {
        self.popup_size
    }

    pub const fn positioner_size(&self) -> Option<NavigationMenuPopupSize> {
        self.positioner_size
    }

    pub const fn last_measured_size(&self) -> Option<NavigationMenuPopupSize> {
        self.last_measured_size
    }

    pub const fn auto_size_reset_gen(&self) -> u64 {
        self.auto_size_reset_gen
    }

    pub const fn reopened_from_exit(&self) -> bool {
        self.reopened_from_exit
    }

    /// Begins Frame 1 of an open or active-item switch: locks `--popup-*` to the starting
    /// dimensions and `--positioner-*` to the measured target dimensions, returning a fresh
    /// cancellation token generation for Frame 2 and the post-animation auto-size reset.
    pub fn begin_open_or_switch(
        &mut self,
        current_size: Option<NavigationMenuPopupSize>,
        measured_size: NavigationMenuPopupSize,
        was_exiting: bool,
    ) -> u64 {
        self.auto_size_reset_gen = self.auto_size_reset_gen.saturating_add(1);
        self.reopened_from_exit = was_exiting;

        let target = if measured_size.is_positive() {
            Some(measured_size)
        } else {
            self.last_measured_size
        };

        if let Some(target_size) = target {
            self.last_measured_size = Some(target_size);
            let start_size = current_size
                .filter(|s| s.is_positive())
                .unwrap_or(target_size);
            self.popup_size = NavigationMenuPopupSizeMode::Fixed(start_size);
            self.positioner_size = Some(target_size);
        }

        self.auto_size_reset_gen
    }

    /// Commits Frame 2 of an open/switch transition: sets `--popup-*` to the target
    /// dimensions when `generation` is still current.
    pub fn commit_target_size(
        &mut self,
        measured_size: NavigationMenuPopupSize,
        generation: u64,
    ) -> bool {
        if generation != self.auto_size_reset_gen {
            return false;
        }
        if measured_size.is_positive() {
            self.last_measured_size = Some(measured_size);
            self.popup_size = NavigationMenuPopupSizeMode::Fixed(measured_size);
            self.positioner_size = Some(measured_size);
        }
        true
    }

    /// Resets `--popup-width` / `--popup-height` back to `auto` once transitions finish,
    /// while preserving `--positioner-*` for controlled-close freeze.
    pub fn finish_size_transition_to_auto(&mut self, generation: u64) -> bool {
        if generation != self.auto_size_reset_gen {
            return false;
        }
        self.popup_size = NavigationMenuPopupSizeMode::Auto;
        true
    }

    /// Freezes both `--popup-*` and `--positioner-*` to the last known positive positioner
    /// size during a controlled close so closing transitions animate from a stable box.
    pub fn freeze_for_controlled_close(&mut self) -> Option<NavigationMenuPopupSize> {
        let size = self
            .positioner_size
            .filter(|s| s.is_positive())
            .or_else(|| self.last_measured_size.filter(|s| s.is_positive()))?;
        self.auto_size_reset_gen = self.auto_size_reset_gen.saturating_add(1);
        self.popup_size = NavigationMenuPopupSizeMode::Fixed(size);
        self.positioner_size = Some(size);
        Some(size)
    }

    /// Clears `reopened_from_exit` once the re-entry frame has been consumed.
    pub fn clear_reopened_from_exit(&mut self) {
        self.reopened_from_exit = false;
    }

    /// Resets sizing and re-entry state when the popup fully unmounts.
    pub fn on_unmount(&mut self) {
        self.auto_size_reset_gen = self.auto_size_reset_gen.saturating_add(1);
        self.popup_size = NavigationMenuPopupSizeMode::Auto;
        self.positioner_size = None;
        self.reopened_from_exit = false;
    }

    /// Unprefixed `--popup-width` / `--popup-height` CSS variables.
    pub fn popup_css_variables(&self) -> Vec<(&'static str, String)> {
        vec![
            ("--popup-width", self.popup_size.css_width()),
            ("--popup-height", self.popup_size.css_height()),
        ]
    }

    /// Unprefixed `--positioner-width` / `--positioner-height` CSS variables.
    pub fn positioner_css_variables(&self) -> Vec<(&'static str, String)> {
        let Some(size) = self.positioner_size.filter(|s| s.is_positive()) else {
            return Vec::new();
        };
        vec![
            ("--positioner-width", format!("{}px", size.width)),
            ("--positioner-height", format!("{}px", size.height)),
        ]
    }
}
