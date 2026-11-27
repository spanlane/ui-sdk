use alloc::{borrow::ToOwned, format, string::String};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use crate::checkbox::CheckedState;
pub use crate::foundation::{
    overlay::{
        DismissBehavior, PlacementAlign, PlacementSide, Point2D, PortalHost, Rect2D, StickyStrategy,
    },
    shared::{Direction, Orientation},
    state::DataState,
};
use crate::kernel::change::{ChangeReason, ChangeSource, PreventableEvent};

/// Default brand-neutral CSS custom property prefix for menu geometry variables.
pub const MENU_DEFAULT_CSS_PREFIX: &str = "ui";

/// Default submenu hover open delay in milliseconds.
pub const MENU_DEFAULT_SUBMENU_OPEN_DELAY_MS: u64 = 100;

/// Default submenu hover close delay in milliseconds.
pub const MENU_DEFAULT_SUBMENU_CLOSE_DELAY_MS: u64 = 0;

/// Typeahead search buffer clear timeout in milliseconds.
pub const MENU_TYPEAHEAD_TIMEOUT_MS: u64 = 1000;

/// Default submenu hover corridor stall fallback timeout in milliseconds.
pub const MENU_SUBMENU_CORRIDOR_FALLBACK_MS: u64 = 100;

/// Default submenu return corridor disengage delay in milliseconds.
pub const MENU_SUBMENU_RETURN_DISENGAGE_MS: u64 = 100;

/// Default horizontal/vertical corridor polygon tolerance in pixels.
pub const MENU_SUBMENU_CORRIDOR_BUFFER_PX: f64 = 2.0;

/// Default edge safety padding for submenu hover corridors in pixels.
pub const MENU_SUBMENU_EDGE_BUFFER_PX: f64 = 8.0;

/// Minimum monotonic pointer movement in pixels to extend the hover corridor timeout.
pub const MENU_SUBMENU_MIN_PROGRESS_PX: f64 = 1.0;

/// Default inset applied to a submenu trigger rect when building a safe polygon.
pub const MENU_SUBMENU_TRIGGER_INSET_PX: f64 = 4.0;

/// Default padding for convex-hull grace polygons (`create_grace_area`).
pub const MENU_SUBMENU_GRACE_PADDING_PX: f64 = 5.0;

/// Maximum pointer delta in pixels before an item release cancels click selection (scroll-under-pointer guard).
pub const MENU_POINTER_SCROLL_GUARD_PX: f64 = 4.0;

/// Default keyboard roving wrap behavior.
pub const MENU_DEFAULT_LOOP_FOCUS: bool = true;

/// Default modal policy.
pub const MENU_DEFAULT_MODAL: bool = true;

/// Default policy determining whether Escape inside a submenu closes ancestor menus too.
pub const MENU_DEFAULT_CLOSE_PARENT_ON_ESC: bool = true;

/// Default policy determining whether pointer hover highlights menu items.
pub const MENU_DEFAULT_HIGHLIGHT_ITEM_ON_HOVER: bool = true;

/// Default floating side offset between trigger and menu content.
pub const MENU_DEFAULT_SIDE_OFFSET: f32 = 4.0;

/// Default floating collision padding around viewport edges.
pub const MENU_DEFAULT_COLLISION_PADDING: f32 = 0.0;

/// Context menu default pointer offset.
pub const MENU_CONTEXT_DEFAULT_SIDE_OFFSET: f32 = 2.0;

/// Default non-mouse long-press delay in milliseconds.
pub const MENU_CONTEXT_LONG_PRESS_MS: u64 = 700;

/// Cancelable event passed to escape-key and auto-focus interception hooks.
pub type MenuPreventableEvent = PreventableEvent<()>;

/// Cancelable selection event emitted by `Item`, `CheckboxItem`, `RadioItem`, and `SubTrigger`.
pub type MenuSelectEvent = PreventableEvent<()>;

/// Cancelable outside-interaction event carrying the optional outside target identifier.
pub type MenuOutsideEvent = PreventableEvent<Option<String>>;

/// Host primitive variant owning a menu instance (`dropdown-menu`, `context-menu`, `menubar`, or `menu`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuVariant {
    #[default]
    Menu,
    DropdownMenu,
    ContextMenu,
    Menubar,
}

impl MenuVariant {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Menu => "menu",
            Self::DropdownMenu => "dropdown-menu",
            Self::ContextMenu => "context-menu",
            Self::Menubar => "menubar",
        }
    }

    pub const fn geometry_namespace(self) -> &'static str {
        self.as_str()
    }
}

/// Canonical parts exposed across `Menu` and its wrapper primitives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuPart {
    Root,
    Trigger,
    Anchor,
    Portal,
    Content,
    ContentStatic,
    Group,
    GroupHeading,
    Label,
    Item,
    CheckboxItem,
    CheckboxGroup,
    RadioGroup,
    RadioItem,
    ItemIndicator,
    Separator,
    Arrow,
    Sub,
    SubTrigger,
    SubContent,
    SubContentStatic,
}

impl MenuPart {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Trigger => "trigger",
            Self::Anchor => "anchor",
            Self::Portal => "portal",
            Self::Content => "content",
            Self::ContentStatic => "content-static",
            Self::Group => "group",
            Self::GroupHeading => "group-heading",
            Self::Label => "label",
            Self::Item => "item",
            Self::CheckboxItem => "checkbox-item",
            Self::CheckboxGroup => "checkbox-group",
            Self::RadioGroup => "radio-group",
            Self::RadioItem => "radio-item",
            Self::ItemIndicator => "item-indicator",
            Self::Separator => "separator",
            Self::Arrow => "arrow",
            Self::Sub => "sub",
            Self::SubTrigger => "sub-trigger",
            Self::SubContent => "sub-content",
            Self::SubContentStatic => "sub-content-static",
        }
    }

    pub const fn static_data_attr_name(self, variant: MenuVariant) -> &'static str {
        match (variant, self) {
            (MenuVariant::Menu, Self::Root) => "data-ui-menu-root",
            (MenuVariant::Menu, Self::Trigger) => "data-ui-menu-trigger",
            (MenuVariant::Menu, Self::Anchor) => "data-ui-menu-anchor",
            (MenuVariant::Menu, Self::Portal) => "data-ui-menu-portal",
            (MenuVariant::Menu, Self::Content) => "data-ui-menu-content",
            (MenuVariant::Menu, Self::ContentStatic) => "data-ui-menu-content-static",
            (MenuVariant::Menu, Self::Group) => "data-ui-menu-group",
            (MenuVariant::Menu, Self::GroupHeading) => "data-ui-menu-group-heading",
            (MenuVariant::Menu, Self::Label) => "data-ui-menu-label",
            (MenuVariant::Menu, Self::Item) => "data-ui-menu-item",
            (MenuVariant::Menu, Self::CheckboxItem) => "data-ui-menu-checkbox-item",
            (MenuVariant::Menu, Self::CheckboxGroup) => "data-ui-menu-checkbox-group",
            (MenuVariant::Menu, Self::RadioGroup) => "data-ui-menu-radio-group",
            (MenuVariant::Menu, Self::RadioItem) => "data-ui-menu-radio-item",
            (MenuVariant::Menu, Self::ItemIndicator) => "data-ui-menu-item-indicator",
            (MenuVariant::Menu, Self::Separator) => "data-ui-menu-separator",
            (MenuVariant::Menu, Self::Arrow) => "data-ui-menu-arrow",
            (MenuVariant::Menu, Self::Sub) => "data-ui-menu-sub",
            (MenuVariant::Menu, Self::SubTrigger) => "data-ui-menu-sub-trigger",
            (MenuVariant::Menu, Self::SubContent) => "data-ui-menu-sub-content",
            (MenuVariant::Menu, Self::SubContentStatic) => "data-ui-menu-sub-content-static",

            (MenuVariant::DropdownMenu, Self::Root) => "data-ui-dropdown-menu-root",
            (MenuVariant::DropdownMenu, Self::Trigger) => "data-ui-dropdown-menu-trigger",
            (MenuVariant::DropdownMenu, Self::Anchor) => "data-ui-dropdown-menu-anchor",
            (MenuVariant::DropdownMenu, Self::Portal) => "data-ui-dropdown-menu-portal",
            (MenuVariant::DropdownMenu, Self::Content) => "data-ui-dropdown-menu-content",
            (MenuVariant::DropdownMenu, Self::ContentStatic) => {
                "data-ui-dropdown-menu-content-static"
            }
            (MenuVariant::DropdownMenu, Self::Group) => "data-ui-dropdown-menu-group",
            (MenuVariant::DropdownMenu, Self::GroupHeading) => {
                "data-ui-dropdown-menu-group-heading"
            }
            (MenuVariant::DropdownMenu, Self::Label) => "data-ui-dropdown-menu-label",
            (MenuVariant::DropdownMenu, Self::Item) => "data-ui-dropdown-menu-item",
            (MenuVariant::DropdownMenu, Self::CheckboxItem) => {
                "data-ui-dropdown-menu-checkbox-item"
            }
            (MenuVariant::DropdownMenu, Self::CheckboxGroup) => {
                "data-ui-dropdown-menu-checkbox-group"
            }
            (MenuVariant::DropdownMenu, Self::RadioGroup) => "data-ui-dropdown-menu-radio-group",
            (MenuVariant::DropdownMenu, Self::RadioItem) => "data-ui-dropdown-menu-radio-item",
            (MenuVariant::DropdownMenu, Self::ItemIndicator) => {
                "data-ui-dropdown-menu-item-indicator"
            }
            (MenuVariant::DropdownMenu, Self::Separator) => "data-ui-dropdown-menu-separator",
            (MenuVariant::DropdownMenu, Self::Arrow) => "data-ui-dropdown-menu-arrow",
            (MenuVariant::DropdownMenu, Self::Sub) => "data-ui-dropdown-menu-sub",
            (MenuVariant::DropdownMenu, Self::SubTrigger) => "data-ui-dropdown-menu-sub-trigger",
            (MenuVariant::DropdownMenu, Self::SubContent) => "data-ui-dropdown-menu-sub-content",
            (MenuVariant::DropdownMenu, Self::SubContentStatic) => {
                "data-ui-dropdown-menu-sub-content-static"
            }

            (MenuVariant::ContextMenu, Self::Root) => "data-ui-context-menu-root",
            (MenuVariant::ContextMenu, Self::Trigger) => "data-ui-context-menu-trigger",
            (MenuVariant::ContextMenu, Self::Anchor) => "data-ui-context-menu-anchor",
            (MenuVariant::ContextMenu, Self::Portal) => "data-ui-context-menu-portal",
            (MenuVariant::ContextMenu, Self::Content) => "data-ui-context-menu-content",
            (MenuVariant::ContextMenu, Self::ContentStatic) => {
                "data-ui-context-menu-content-static"
            }
            (MenuVariant::ContextMenu, Self::Group) => "data-ui-context-menu-group",
            (MenuVariant::ContextMenu, Self::GroupHeading) => "data-ui-context-menu-group-heading",
            (MenuVariant::ContextMenu, Self::Label) => "data-ui-context-menu-label",
            (MenuVariant::ContextMenu, Self::Item) => "data-ui-context-menu-item",
            (MenuVariant::ContextMenu, Self::CheckboxItem) => "data-ui-context-menu-checkbox-item",
            (MenuVariant::ContextMenu, Self::CheckboxGroup) => {
                "data-ui-context-menu-checkbox-group"
            }
            (MenuVariant::ContextMenu, Self::RadioGroup) => "data-ui-context-menu-radio-group",
            (MenuVariant::ContextMenu, Self::RadioItem) => "data-ui-context-menu-radio-item",
            (MenuVariant::ContextMenu, Self::ItemIndicator) => {
                "data-ui-context-menu-item-indicator"
            }
            (MenuVariant::ContextMenu, Self::Separator) => "data-ui-context-menu-separator",
            (MenuVariant::ContextMenu, Self::Arrow) => "data-ui-context-menu-arrow",
            (MenuVariant::ContextMenu, Self::Sub) => "data-ui-context-menu-sub",
            (MenuVariant::ContextMenu, Self::SubTrigger) => "data-ui-context-menu-sub-trigger",
            (MenuVariant::ContextMenu, Self::SubContent) => "data-ui-context-menu-sub-content",
            (MenuVariant::ContextMenu, Self::SubContentStatic) => {
                "data-ui-context-menu-sub-content-static"
            }

            (MenuVariant::Menubar, Self::Root) => "data-ui-menubar-root",
            (MenuVariant::Menubar, Self::Trigger) => "data-ui-menubar-trigger",
            (MenuVariant::Menubar, Self::Anchor) => "data-ui-menubar-anchor",
            (MenuVariant::Menubar, Self::Portal) => "data-ui-menubar-portal",
            (MenuVariant::Menubar, Self::Content) => "data-ui-menubar-content",
            (MenuVariant::Menubar, Self::ContentStatic) => "data-ui-menubar-content-static",
            (MenuVariant::Menubar, Self::Group) => "data-ui-menubar-group",
            (MenuVariant::Menubar, Self::GroupHeading) => "data-ui-menubar-group-heading",
            (MenuVariant::Menubar, Self::Label) => "data-ui-menubar-label",
            (MenuVariant::Menubar, Self::Item) => "data-ui-menubar-item",
            (MenuVariant::Menubar, Self::CheckboxItem) => "data-ui-menubar-checkbox-item",
            (MenuVariant::Menubar, Self::CheckboxGroup) => "data-ui-menubar-checkbox-group",
            (MenuVariant::Menubar, Self::RadioGroup) => "data-ui-menubar-radio-group",
            (MenuVariant::Menubar, Self::RadioItem) => "data-ui-menubar-radio-item",
            (MenuVariant::Menubar, Self::ItemIndicator) => "data-ui-menubar-item-indicator",
            (MenuVariant::Menubar, Self::Separator) => "data-ui-menubar-separator",
            (MenuVariant::Menubar, Self::Arrow) => "data-ui-menubar-arrow",
            (MenuVariant::Menubar, Self::Sub) => "data-ui-menubar-sub",
            (MenuVariant::Menubar, Self::SubTrigger) => "data-ui-menubar-sub-trigger",
            (MenuVariant::Menubar, Self::SubContent) => "data-ui-menubar-sub-content",
            (MenuVariant::Menubar, Self::SubContentStatic) => "data-ui-menubar-sub-content-static",
        }
    }

    pub fn data_attr_name(self, variant: MenuVariant) -> String {
        self.static_data_attr_name(variant).to_owned()
    }

    pub fn data_attr_name_with_prefix(self, prefix: &str, variant: MenuVariant) -> String {
        format!("data-{prefix}-{}-{}", variant.as_str(), self.as_str())
    }
}

/// Origin modality for a menu or submenu interaction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuInteractionOrigin {
    #[default]
    Pointer,
    Keyboard,
    Hover,
    Programmatic,
}

/// Reason an item inside a menu became highlighted or unhighlighted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuHighlightReason {
    Keyboard,
    Pointer,
    #[default]
    None,
}

impl MenuHighlightReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Keyboard => "keyboard",
            Self::Pointer => "pointer",
            Self::None => "none",
        }
    }

    pub const fn to_change_reason(self) -> ChangeReason {
        match self {
            Self::Keyboard => ChangeReason::Navigation,
            Self::Pointer => ChangeReason::Hover,
            Self::None => ChangeReason::Programmatic,
        }
    }

    pub const fn to_change_source(self) -> ChangeSource {
        match self {
            Self::Keyboard => ChangeSource::Keyboard,
            Self::Pointer => ChangeSource::Mouse,
            Self::None => ChangeSource::Programmatic,
        }
    }
}

impl From<MenuHighlightReason> for ChangeReason {
    #[inline]
    fn from(reason: MenuHighlightReason) -> Self {
        reason.to_change_reason()
    }
}

impl From<MenuHighlightReason> for ChangeSource {
    #[inline]
    fn from(reason: MenuHighlightReason) -> Self {
        reason.to_change_source()
    }
}

/// Semantic reason a menu or submenu opened or closed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuOpenChangeReason {
    TriggerHover,
    TriggerFocus,
    TriggerPress,
    OutsidePress,
    FocusOut,
    ListNavigation,
    EscapeKey,
    ItemPress,
    ClosePress,
    SiblingOpen,
    CancelOpen,
    ImperativeAction,
    #[default]
    None,
}

impl MenuOpenChangeReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TriggerHover => "trigger-hover",
            Self::TriggerFocus => "trigger-focus",
            Self::TriggerPress => "trigger-press",
            Self::OutsidePress => "outside-press",
            Self::FocusOut => "focus-out",
            Self::ListNavigation => "list-navigation",
            Self::EscapeKey => "escape-key",
            Self::ItemPress => "item-press",
            Self::ClosePress => "close-press",
            Self::SiblingOpen => "sibling-open",
            Self::CancelOpen => "cancel-open",
            Self::ImperativeAction => "imperative-action",
            Self::None => "none",
        }
    }

    pub const fn is_dismissal(self) -> bool {
        matches!(
            self,
            Self::OutsidePress | Self::FocusOut | Self::EscapeKey | Self::CancelOpen
        )
    }

    pub const fn to_change_reason(self) -> ChangeReason {
        match self {
            Self::TriggerHover => ChangeReason::Hover,
            Self::TriggerFocus => ChangeReason::Focus,
            Self::TriggerPress | Self::ClosePress => ChangeReason::Activation,
            Self::OutsidePress => ChangeReason::OutsidePress,
            Self::FocusOut => ChangeReason::FocusOut,
            Self::ListNavigation => ChangeReason::Navigation,
            Self::EscapeKey => ChangeReason::EscapeKey,
            Self::ItemPress => ChangeReason::Selection,
            Self::SiblingOpen | Self::CancelOpen => ChangeReason::Close,
            Self::ImperativeAction | Self::None => ChangeReason::Programmatic,
        }
    }

    pub const fn to_change_source(self) -> ChangeSource {
        match self {
            Self::TriggerHover
            | Self::TriggerPress
            | Self::OutsidePress
            | Self::ItemPress
            | Self::ClosePress
            | Self::CancelOpen => ChangeSource::Mouse,
            Self::TriggerFocus | Self::FocusOut | Self::ListNavigation | Self::EscapeKey => {
                ChangeSource::Keyboard
            }
            Self::SiblingOpen | Self::ImperativeAction | Self::None => ChangeSource::Programmatic,
        }
    }
}

impl From<MenuOpenChangeReason> for ChangeReason {
    #[inline]
    fn from(reason: MenuOpenChangeReason) -> Self {
        reason.to_change_reason()
    }
}

impl From<MenuOpenChangeReason> for ChangeSource {
    #[inline]
    fn from(reason: MenuOpenChangeReason) -> Self {
        reason.to_change_source()
    }
}

/// Host-neutral keyboard intents accepted by menu content, items, and triggers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuKey {
    ArrowDown,
    ArrowUp,
    ArrowRight,
    ArrowLeft,
    Home,
    End,
    PageUp,
    PageDown,
    Enter,
    Space,
    Escape,
    Tab,
    Backspace,
    Char(char),
}

impl MenuKey {
    pub const fn is_selection_key(self) -> bool {
        matches!(self, Self::Enter | Self::Space)
    }

    pub const fn is_vertical_nav_key(self) -> bool {
        matches!(
            self,
            Self::ArrowDown | Self::ArrowUp | Self::Home | Self::End | Self::PageUp | Self::PageDown
        )
    }

    pub const fn is_horizontal_nav_key(self) -> bool {
        matches!(
            self,
            Self::ArrowLeft
                | Self::ArrowRight
                | Self::Home
                | Self::End
                | Self::PageUp
                | Self::PageDown
        )
    }

    pub const fn is_submenu_open_key(self, direction: Direction) -> bool {
        match direction {
            Direction::Ltr => matches!(self, Self::ArrowRight),
            Direction::Rtl => matches!(self, Self::ArrowLeft),
        }
    }

    pub const fn is_submenu_close_key(self, direction: Direction) -> bool {
        match direction {
            Direction::Ltr => matches!(self, Self::ArrowLeft),
            Direction::Rtl => matches!(self, Self::ArrowRight),
        }
    }
}

/// Kind of selectable/navigable item registered inside a menu surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuItemKind {
    Item,
    CheckboxItem,
    RadioItem,
    SubTrigger,
}

impl MenuItemKind {
    /// Whether activating an item of this kind closes the menu tree by default.
    ///
    /// Regular action items close on click (`true`); toggleable checkbox/radio items and
    /// submenu triggers keep the menu open by default (`false`).
    pub const fn default_close_on_click(self) -> bool {
        matches!(self, Self::Item)
    }
}

/// Registered item metadata used for WAI-ARIA roving navigation and typeahead search.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MenuItemEntry {
    pub id: String,
    pub text_value: String,
    pub disabled: bool,
    pub kind: MenuItemKind,
    pub dom_order: usize,
}

impl MenuItemEntry {
    pub fn new(
        id: impl Into<String>,
        text_value: impl Into<String>,
        disabled: bool,
        kind: MenuItemKind,
        dom_order: usize,
    ) -> Self {
        Self {
            id: id.into(),
            text_value: text_value.into(),
            disabled,
            kind,
            dom_order,
        }
    }
}

/// Pointer press snapshot used to prevent accidental clicks when a menu scrolls under the pointer.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PressedItemSnapshot {
    pub item_id: String,
    pub client_x: f64,
    pub client_y: f64,
}

impl PressedItemSnapshot {
    pub fn new(item_id: impl Into<String>, client_x: f64, client_y: f64) -> Self {
        Self {
            item_id: item_id.into(),
            client_x,
            client_y,
        }
    }

    pub fn moved_beyond(&self, client_x: f64, client_y: f64, threshold_px: f64) -> bool {
        (client_x - self.client_x).abs() >= threshold_px
            || (client_y - self.client_y).abs() >= threshold_px
    }
}

/// Configurable timeouts for menu typeahead search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TypeaheadConfig {
    pub timeout_ms: u64,
}

impl Default for TypeaheadConfig {
    fn default() -> Self {
        Self {
            timeout_ms: MENU_TYPEAHEAD_TIMEOUT_MS,
        }
    }
}

/// Hover activation and delay configuration for a submenu trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SubmenuHoverConfig {
    pub open_on_hover: bool,
    pub open_delay_ms: u64,
    pub close_delay_ms: u64,
}

impl SubmenuHoverConfig {
    pub const fn new(open_on_hover: bool, open_delay_ms: u64, close_delay_ms: u64) -> Self {
        Self {
            open_on_hover,
            open_delay_ms,
            close_delay_ms,
        }
    }

    pub const fn with_open_on_hover(mut self, open_on_hover: bool) -> Self {
        self.open_on_hover = open_on_hover;
        self
    }

    pub const fn with_open_delay_ms(mut self, open_delay_ms: u64) -> Self {
        self.open_delay_ms = open_delay_ms;
        self
    }

    pub const fn with_close_delay_ms(mut self, close_delay_ms: u64) -> Self {
        self.close_delay_ms = close_delay_ms;
        self
    }
}

impl Default for SubmenuHoverConfig {
    fn default() -> Self {
        Self {
            open_on_hover: true,
            open_delay_ms: MENU_DEFAULT_SUBMENU_OPEN_DELAY_MS,
            close_delay_ms: MENU_DEFAULT_SUBMENU_CLOSE_DELAY_MS,
        }
    }
}

/// Parameters governing the bidirectional submenu hover grace corridor.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SubmenuIntentConfig {
    pub corridor_buffer_px: f64,
    pub edge_buffer_px: f64,
    pub min_progress_px: f64,
    pub trigger_inset_px: f64,
    pub grace_padding_px: f64,
    pub fallback_timeout_ms: u64,
    pub return_disengage_ms: u64,
}

impl Default for SubmenuIntentConfig {
    fn default() -> Self {
        Self {
            corridor_buffer_px: MENU_SUBMENU_CORRIDOR_BUFFER_PX,
            edge_buffer_px: MENU_SUBMENU_EDGE_BUFFER_PX,
            min_progress_px: MENU_SUBMENU_MIN_PROGRESS_PX,
            trigger_inset_px: MENU_SUBMENU_TRIGGER_INSET_PX,
            grace_padding_px: MENU_SUBMENU_GRACE_PADDING_PX,
            fallback_timeout_ms: MENU_SUBMENU_CORRIDOR_FALLBACK_MS,
            return_disengage_ms: MENU_SUBMENU_RETURN_DISENGAGE_MS,
        }
    }
}

/// Active direction of a bidirectional submenu intent corridor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SubmenuCorridorDirection {
    #[default]
    Idle,
    TriggerToContent,
    ContentToTrigger,
}

/// Evaluation output from processing a pointer move inside a submenu corridor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SubmenuPointerEvaluation {
    Idle,
    ReachedTarget,
    InCorridor,
    ExitedCorridor,
    Stalled,
}

/// Navigation step resolved inside a single menu surface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuNavigationStep {
    None,
    HighlightItem { id: String },
    OpenSubmenuAndFocusFirst { sub_trigger_id: String },
    CloseSubmenuAndFocusTrigger,
    CloseRootMenu,
    FocusContentContainer,
    TabTrap,
    TabOut { forward: bool },
}

/// Policy describing how outside interactions dismiss a menu tree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuOutsideAction {
    #[default]
    Close,
    Ignore,
}

impl MenuOutsideAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Ignore => "ignore",
        }
    }

    pub const fn should_close(self) -> bool {
        matches!(self, Self::Close)
    }
}

impl From<MenuOutsideAction> for DismissBehavior {
    #[inline]
    fn from(action: MenuOutsideAction) -> Self {
        match action {
            MenuOutsideAction::Close => Self::Close,
            MenuOutsideAction::Ignore => Self::Ignore,
        }
    }
}

/// Focus target selected upon opening a menu surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuOpenFocusTarget {
    #[default]
    ContentContainer,
    FirstItem,
    LastItem,
    None,
}

/// Semantic request to change open state of a menu or submenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenuOpenRequest {
    Open,
    Close,
}

impl MenuOpenRequest {
    pub const fn next_open(self) -> bool {
        matches!(self, Self::Open)
    }

    pub const fn data_state(self) -> DataState {
        if self.next_open() {
            DataState::Open
        } else {
            DataState::Closed
        }
    }
}
