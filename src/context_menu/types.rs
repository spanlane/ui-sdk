#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::foundation::overlay::Rect;
use crate::menu::{MENU_CONTEXT_LONG_PRESS_MS, MenuPart};

pub const CONTEXT_MENU_GEOMETRY_NAMESPACE: &str = "context-menu";
pub const CONTEXT_MENU_DEFAULT_MODAL: bool = true;
pub const CONTEXT_MENU_DEFAULT_LOOP_FOCUS: bool = true;
pub const CONTEXT_MENU_LONG_PRESS_DELAY_MS: u64 = MENU_CONTEXT_LONG_PRESS_MS;
pub const CONTEXT_MENU_LONG_PRESS_MOVE_THRESHOLD_PX: f64 = 10.0;
pub const CONTEXT_MENU_TOUCH_ANCHOR_SIZE_PX: f32 = 10.0;

pub const CONTEXT_MENU_PARTS: [MenuPart; 20] = [
    MenuPart::Root,
    MenuPart::Trigger,
    MenuPart::Portal,
    MenuPart::Content,
    MenuPart::ContentStatic,
    MenuPart::Group,
    MenuPart::GroupHeading,
    MenuPart::Label,
    MenuPart::Item,
    MenuPart::CheckboxItem,
    MenuPart::CheckboxGroup,
    MenuPart::RadioGroup,
    MenuPart::RadioItem,
    MenuPart::ItemIndicator,
    MenuPart::Separator,
    MenuPart::Arrow,
    MenuPart::Sub,
    MenuPart::SubTrigger,
    MenuPart::SubContent,
    MenuPart::SubContentStatic,
];

/// Screen-space virtual anchor coordinate recorded on `contextmenu` / long-press open.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VirtualAnchorPoint {
    pub x: f64,
    pub y: f64,
}

impl VirtualAnchorPoint {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Converts this virtual anchor point into a floating anchor [`Rect`].
    ///
    /// Mouse interactions produce a `0x0` point rect; touch interactions expand to a `10x10`
    /// virtual anchor box so the menu clears the user's finger.
    pub const fn to_rect(&self, is_touch: bool) -> Rect {
        let size = if is_touch {
            CONTEXT_MENU_TOUCH_ANCHOR_SIZE_PX
        } else {
            0.0
        };
        Rect::new(self.x as f32, self.y as f32, size, size)
    }

    /// Returns `true` when pointer coordinates `(x, y)` moved strictly beyond `threshold_px`
    /// along either axis from this long-press origin.
    pub fn exceeded_long_press_slop(&self, x: f64, y: f64, threshold_px: f64) -> bool {
        (x - self.x).abs() > threshold_px || (y - self.y).abs() > threshold_px
    }
}

/// Outcome of evaluating a context-menu trigger gesture (`contextmenu` or long-press).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ContextMenuTriggerAction {
    OpenAtPoint { point: VirtualAnchorPoint },
    Ignore,
}
