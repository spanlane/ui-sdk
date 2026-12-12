use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::foundation::{
    shared::{DisclosureSizeValue, ElementSize, data_disabled_attr},
    state::DataState,
};
use crate::math::{fract_f64, round_f64};

use super::types::CollapsibleStateRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollapsibleRootAttributes {
    pub id: String,
    pub data_state: DataState,
    pub disabled: bool,
}

impl CollapsibleRootAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> DataState {
        self.data_state.clone()
    }

    pub fn data_state_str(&self) -> &'static str {
        match self.data_state {
            DataState::Open => "open",
            _ => "closed",
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollapsibleTriggerAttributes {
    pub id: String,
    pub content_id: String,
    pub aria_controls: Option<String>,
    pub aria_expanded: &'static str,
    pub data_state: DataState,
    pub disabled: bool,
    pub state_request: CollapsibleStateRequest,
}

impl CollapsibleTriggerAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn target_content_id(&self) -> &str {
        &self.content_id
    }

    pub fn aria_controls(&self) -> Option<&str> {
        self.aria_controls.as_deref()
    }

    pub fn aria_expanded(&self) -> &'static str {
        self.aria_expanded
    }

    pub fn data_state(&self) -> DataState {
        self.data_state.clone()
    }

    pub fn data_state_str(&self) -> &'static str {
        match self.data_state {
            DataState::Open => "open",
            _ => "closed",
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }

    pub const fn state_request(&self) -> CollapsibleStateRequest {
        self.state_request
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollapsibleContentAttributes {
    pub id: String,
    pub hidden: bool,
    pub data_state: DataState,
    pub disabled: bool,
}

impl CollapsibleContentAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    pub fn data_state(&self) -> DataState {
        self.data_state.clone()
    }

    pub fn data_state_str(&self) -> &'static str {
        match self.data_state {
            DataState::Open => "open",
            _ => "closed",
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }
}

/// Resolves whether collapsible content should be rendered in the DOM and what
/// `hidden` attribute value (if any) it should carry.
///
/// - Renders when `is_open`, `is_presence_mounted`, `force_mount`, or
///   `hidden_until_found` is `true`.
/// - Emits `None` for `hidden` whenever `is_open || is_presence_mounted`.
/// - Emits `Some("until-found")` when closed and `hidden_until_found` is `true`.
/// - Emits `None` when closed with `force_mount && !hidden_until_found`, so
///   CSS-controlled previews (e.g. `data-[state=closed]:max-h-64`) stay visible.
pub const fn resolve_collapsible_content_mount(
    is_open: bool,
    is_presence_mounted: bool,
    force_mount: bool,
    hidden_until_found: bool,
) -> (bool, Option<&'static str>) {
    let should_render = is_open || is_presence_mounted || force_mount || hidden_until_found;
    let hidden_attr = if is_open || is_presence_mounted {
        None
    } else if hidden_until_found {
        Some("until-found")
    } else {
        None
    };
    (should_render, hidden_attr)
}

/// Formats a disclosure dimension value cleanly in pixels (e.g. "120px" or "120.5px").
pub fn format_disclosure_dimension(val: f64) -> String {
    if val.is_nan() || val.is_infinite() || val <= 0.0 {
        return "0px".to_string();
    }
    if fract_f64(val).abs() < 1e-4 {
        format!("{:.0}px", val)
    } else {
        let rounded = round_f64(val * 100.0) / 100.0;
        let s = format!("{:.2}", rounded);
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        format!("{trimmed}px")
    }
}

/// Formats a collapsible content dimension value in pixels (e.g. "120px" or "120.5px").
///
/// Exposed as a reusable helper for downstream frameworks that emit custom
/// CSS custom-property prefixes.
pub fn format_collapsible_dimension(px: f64) -> String {
    format_disclosure_dimension(px)
}

/// Formats the neutral collapsible content dimension CSS custom properties.
pub fn format_collapsible_css_vars(size: ElementSize) -> String {
    let h = format_collapsible_dimension(size.height);
    let w = format_collapsible_dimension(size.width);
    format!("--ui-collapsible-content-height: {h}; --ui-collapsible-content-width: {w}")
}

/// Formats collapsible content dimension CSS custom properties (`auto` or `<N>px`) with a custom prefix.
///
/// Leading `--` and trailing `-` are normalized so `"acme"`, `"--acme"`, and `"--acme-"`
/// all emit `--acme-collapsible-content-height: {h}; --acme-collapsible-content-width: {w};`.
pub fn format_collapsible_css_vars_value_with_prefix(
    size: DisclosureSizeValue,
    prefix: &str,
) -> String {
    let (h, w) = match size {
        DisclosureSizeValue::Auto => ("auto".to_string(), "auto".to_string()),
        DisclosureSizeValue::Measured(measured) => (
            format_collapsible_dimension(measured.height),
            format_collapsible_dimension(measured.width),
        ),
    };
    let normalized = prefix.trim().trim_start_matches('-').trim_end_matches('-');
    if normalized.is_empty() {
        format!("--collapsible-content-height: {h}; --collapsible-content-width: {w};")
    } else {
        format!(
            "--{normalized}-collapsible-content-height: {h}; --{normalized}-collapsible-content-width: {w};"
        )
    }
}

/// Formats the neutral collapsible content dimension CSS custom properties (`auto` or `<N>px`).
pub fn format_collapsible_css_vars_value(size: DisclosureSizeValue) -> String {
    format_collapsible_css_vars_value_with_prefix(size, "ui")
}

/// Safely merges user style, mount animation guard style, and dimension CSS custom properties.
pub fn merge_disclosure_styles(
    user_style: Option<&str>,
    guard_style: Option<&str>,
    css_vars: Option<&str>,
) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(s) = user_style {
        let s = s.trim();
        if !s.is_empty() {
            parts.push(s.trim_end_matches(';'));
        }
    }
    if let Some(s) = guard_style {
        let s = s.trim();
        if !s.is_empty() {
            parts.push(s.trim_end_matches(';'));
        }
    }
    if let Some(s) = css_vars {
        let s = s.trim();
        if !s.is_empty() {
            parts.push(s.trim_end_matches(';'));
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_dimensions_and_neutral_css_vars() {
        assert_eq!(format_collapsible_dimension(0.0), "0px");
        assert_eq!(format_collapsible_dimension(-10.0), "0px");
        assert_eq!(format_collapsible_dimension(f64::NAN), "0px");
        assert_eq!(format_collapsible_dimension(f64::INFINITY), "0px");
        assert_eq!(format_collapsible_dimension(120.0), "120px");
        assert_eq!(format_collapsible_dimension(120.5), "120.5px");
        assert_eq!(format_disclosure_dimension(42.256), "42.26px");

        let css = format_collapsible_css_vars(ElementSize {
            width: 320.0,
            height: 145.5,
        });
        assert_eq!(
            css,
            "--ui-collapsible-content-height: 145.5px; --ui-collapsible-content-width: 320px"
        );

        assert_eq!(
            format_collapsible_css_vars_value(DisclosureSizeValue::Auto),
            "--ui-collapsible-content-height: auto; --ui-collapsible-content-width: auto;"
        );
        assert_eq!(
            format_collapsible_css_vars_value_with_prefix(
                DisclosureSizeValue::Measured(ElementSize {
                    width: 240.0,
                    height: 96.5,
                }),
                "--acme-"
            ),
            "--acme-collapsible-content-height: 96.5px; --acme-collapsible-content-width: 240px;"
        );
    }

    #[test]
    fn merge_styles_trims_and_joins_non_empty_segments() {
        assert_eq!(merge_disclosure_styles(None, None, None), None);
        assert_eq!(
            merge_disclosure_styles(
                Some(" color: red; "),
                Some("   "),
                Some("--ui-collapsible-content-height: 10px;")
            ),
            Some("color: red; --ui-collapsible-content-height: 10px".to_string())
        );
    }

    #[test]
    fn resolve_collapsible_content_mount_all_16_combinations() {
        type MountCase = (bool, bool, bool, bool, bool, Option<&'static str>);
        let cases: [MountCase; 16] = [
            // (is_open, is_presence_mounted, force_mount, hidden_until_found, expected_render, expected_hidden)
            (false, false, false, false, false, None),
            (false, false, false, true, true, Some("until-found")),
            (false, false, true, false, true, None),
            (false, false, true, true, true, Some("until-found")),
            (false, true, false, false, true, None),
            (false, true, false, true, true, None),
            (false, true, true, false, true, None),
            (false, true, true, true, true, None),
            (true, false, false, false, true, None),
            (true, false, false, true, true, None),
            (true, false, true, false, true, None),
            (true, false, true, true, true, None),
            (true, true, false, false, true, None),
            (true, true, false, true, true, None),
            (true, true, true, false, true, None),
            (true, true, true, true, true, None),
        ];

        for (
            is_open,
            is_presence_mounted,
            force_mount,
            hidden_until_found,
            expected_render,
            expected_hidden,
        ) in cases
        {
            assert_eq!(
                resolve_collapsible_content_mount(
                    is_open,
                    is_presence_mounted,
                    force_mount,
                    hidden_until_found,
                ),
                (expected_render, expected_hidden),
                "mismatch for is_open={is_open}, is_presence_mounted={is_presence_mounted}, force_mount={force_mount}, hidden_until_found={hidden_until_found}",
            );
        }
    }
}
