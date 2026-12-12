use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::foundation::shared::format_compact_f64;

pub const TOAST_CSS_VAR_INDEX: &str = "--toast-index";
pub const TOAST_CSS_VAR_OFFSET_Y: &str = "--toast-offset-y";
pub const TOAST_CSS_VAR_HEIGHT: &str = "--toast-height";
pub const TOAST_CSS_VAR_FRONTMOST_HEIGHT: &str = "--toast-frontmost-height";
pub const TOAST_CSS_VAR_SWIPE_MOVEMENT_X: &str = "--toast-swipe-movement-x";
pub const TOAST_CSS_VAR_SWIPE_MOVEMENT_Y: &str = "--toast-swipe-movement-y";

/// CSS custom properties emitted for an individual toast root card.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastRootStyleVars {
    pub index: usize,
    pub offset_y: f64,
    pub height: Option<f64>,
    pub swipe_movement_x: f64,
    pub swipe_movement_y: f64,
}

impl ToastRootStyleVars {
    pub fn to_style_string(&self) -> String {
        let mut parts = Vec::with_capacity(5);
        parts.push(format!("{TOAST_CSS_VAR_INDEX}: {};", self.index));
        parts.push(format!(
            "{TOAST_CSS_VAR_OFFSET_Y}: {}px;",
            format_compact_f64(self.offset_y)
        ));
        if let Some(height) = self.height.filter(|h| h.is_finite() && *h > 0.0) {
            parts.push(format!(
                "{TOAST_CSS_VAR_HEIGHT}: {}px;",
                format_compact_f64(height)
            ));
        }
        parts.push(format!(
            "{TOAST_CSS_VAR_SWIPE_MOVEMENT_X}: {}px;",
            format_compact_f64(self.swipe_movement_x)
        ));
        parts.push(format!(
            "{TOAST_CSS_VAR_SWIPE_MOVEMENT_Y}: {}px;",
            format_compact_f64(self.swipe_movement_y)
        ));
        parts.join(" ")
    }
}

/// Raw zero-gap vertical offset entry for a toast in DOM order.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastRawOffsetEntry {
    pub dom_index: usize,
    pub visible_index: Option<usize>,
    pub offset_y: f64,
    pub height: f64,
}

impl ToastRawOffsetEntry {
    #[inline]
    pub const fn visible_index_isize(&self) -> isize {
        match self.visible_index {
            Some(idx) => idx as isize,
            None => -1,
        }
    }
}

/// Layout coordinates and transform properties published to CSS custom variables for each toast card.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastComputedStyle {
    pub height: f64,
    pub offset: f64,
    pub scale: f64,
    pub z_index: usize,
    pub index: usize,
}

impl ToastComputedStyle {
    /// Formats the layout properties into CSS custom properties string.
    pub fn to_style_string(&self) -> String {
        let height_str = if self.height > 0.0 {
            format!("--height: {}px; ", self.height)
        } else {
            "--height: auto; ".to_string()
        };
        format!(
            "{height_str}--offset: {}px; --scale: {:.3}; --z-index: {}; --index: {}; --toasts-before: {};",
            self.offset, self.scale, self.z_index, self.index, self.index
        )
    }
}

/// Pure Rust stacking geometry calculation engine for declarative toast layout.
pub struct ToastStackLayout;

impl ToastStackLayout {
    /// Computes raw preceding height sums with zero gap baked in.
    ///
    /// Each input tuple is `(height, is_ending)`. Ending toasts contribute `0.0` height
    /// and receive `visible_index = None` (`-1`).
    pub fn compute_raw_offsets(items: &[(f64, bool)]) -> Vec<ToastRawOffsetEntry> {
        let mut out = Vec::with_capacity(items.len());
        let mut visible_index = 0usize;
        let mut offset_y = 0.0_f64;

        for (dom_index, &(raw_height, is_ending)) in items.iter().enumerate() {
            let height = if is_ending || !raw_height.is_finite() || raw_height < 0.0 {
                0.0
            } else {
                raw_height
            };
            out.push(ToastRawOffsetEntry {
                dom_index,
                visible_index: if is_ending { None } else { Some(visible_index) },
                offset_y,
                height,
            });
            offset_y += height;
            if !is_ending {
                visible_index += 1;
            }
        }
        out
    }

    /// Computes declarative stacking geometry for an array of toast heights.
    ///
    /// In collapsed mode:
    /// - Offset uses fixed gap increment (`i * gap`).
    /// - Scale attenuates progressively (`1.0 - i * 0.05`), clamped to `0.7`.
    /// - Z-index descends from front to back (`total - i`).
    ///
    /// In expanded mode:
    /// - Offset accumulates cumulative heights plus gap spacing.
    /// - Scale is locked at `1.0`.
    /// - Z-index descends from front to back (`total - i`).
    pub fn compute(heights: &[f64], gap: f64, is_expanded: bool) -> Vec<ToastComputedStyle> {
        let total = heights.len();
        let mut results = Vec::with_capacity(total);
        let mut accumulated_h = 0.0;
        for (i, &h) in heights.iter().enumerate() {
            let (offset, scale) = if is_expanded {
                let current_offset = accumulated_h + (i as f64) * gap;
                accumulated_h += h;
                (current_offset, 1.0)
            } else {
                ((i as f64) * gap, (1.0 - (i as f64) * 0.05).max(0.7))
            };
            let z_index = total.saturating_sub(i);
            results.push(ToastComputedStyle {
                height: h,
                offset,
                scale,
                z_index,
                index: i,
            });
        }
        results
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    #[test]
    fn test_compute_empty() {
        let collapsed = ToastStackLayout::compute(&[], 14.0, false);
        assert!(collapsed.is_empty());

        let expanded = ToastStackLayout::compute(&[], 14.0, true);
        assert!(expanded.is_empty());
    }

    #[test]
    fn test_compute_single_item() {
        let collapsed = ToastStackLayout::compute(&[60.0], 14.0, false);
        assert_eq!(collapsed.len(), 1);
        assert_eq!(
            collapsed[0],
            ToastComputedStyle {
                height: 60.0,
                offset: 0.0,
                scale: 1.0,
                z_index: 1,
                index: 0,
            }
        );

        let expanded = ToastStackLayout::compute(&[60.0], 14.0, true);
        assert_eq!(expanded.len(), 1);
        assert_eq!(
            expanded[0],
            ToastComputedStyle {
                height: 60.0,
                offset: 0.0,
                scale: 1.0,
                z_index: 1,
                index: 0,
            }
        );
    }

    #[test]
    fn test_compute_collapsed_mode() {
        let heights = vec![50.0, 60.0, 70.0, 80.0, 50.0, 50.0, 50.0, 50.0];
        let gap = 14.0;
        let results = ToastStackLayout::compute(&heights, gap, false);

        assert_eq!(results.len(), 8);

        assert_eq!(results[0].offset, 0.0);
        assert_eq!(results[0].scale, 1.0);
        assert_eq!(results[0].z_index, 8);
        assert_eq!(results[0].index, 0);

        assert_eq!(results[1].offset, 14.0);
        assert!((results[1].scale - 0.95).abs() < 1e-6);
        assert_eq!(results[1].z_index, 7);
        assert_eq!(results[1].index, 1);

        assert_eq!(results[2].offset, 28.0);
        assert!((results[2].scale - 0.90).abs() < 1e-6);
        assert_eq!(results[2].z_index, 6);
        assert_eq!(results[2].index, 2);

        assert_eq!(results[5].offset, 5.0 * 14.0);
        assert!((results[5].scale - 0.75).abs() < 1e-6);
        assert_eq!(results[5].z_index, 3);

        assert_eq!(results[6].offset, 6.0 * 14.0);
        assert!((results[6].scale - 0.70).abs() < 1e-6);
        assert_eq!(results[6].z_index, 2);

        assert_eq!(results[7].offset, 7.0 * 14.0);
        assert!((results[7].scale - 0.70).abs() < 1e-6);
        assert_eq!(results[7].z_index, 1);

        for i in 0..results.len() {
            assert_eq!(results[i].z_index, 8 - i);
            assert_eq!(results[i].offset, (i as f64) * gap);
            assert_eq!(results[i].height, heights[i]);
            assert!(results[i].scale >= 0.7);
        }
    }

    #[test]
    fn test_compute_expanded_mode() {
        let heights = vec![50.0, 60.0, 70.0];
        let gap = 10.0;
        let results = ToastStackLayout::compute(&heights, gap, true);

        assert_eq!(results.len(), 3);

        assert_eq!(
            results[0],
            ToastComputedStyle {
                height: 50.0,
                offset: 0.0,
                scale: 1.0,
                z_index: 3,
                index: 0,
            }
        );

        assert_eq!(
            results[1],
            ToastComputedStyle {
                height: 60.0,
                offset: 60.0,
                scale: 1.0,
                z_index: 2,
                index: 1,
            }
        );

        assert_eq!(
            results[2],
            ToastComputedStyle {
                height: 70.0,
                offset: 130.0,
                scale: 1.0,
                z_index: 1,
                index: 2,
            }
        );

        for item in &results {
            assert_eq!(item.scale, 1.0);
        }
    }

    #[test]
    fn test_to_style_string() {
        let cs = ToastComputedStyle {
            height: 50.0,
            offset: 60.0,
            scale: 0.95,
            z_index: 3,
            index: 1,
        };
        let style_str = cs.to_style_string();
        assert_eq!(
            style_str,
            "--height: 50px; --offset: 60px; --scale: 0.950; --z-index: 3; --index: 1; --toasts-before: 1;"
        );
    }
}
