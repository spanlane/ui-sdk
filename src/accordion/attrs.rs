use alloc::{format, string::String};

#[cfg(feature = "serde")]
use serde::Serialize;

use crate::foundation::{
    shared::{DisclosureSizeValue, ElementSize, data_disabled_attr},
    state::DataState,
};

pub use crate::collapsible::attrs::{format_disclosure_dimension, merge_disclosure_styles};

#[cfg(feature = "serde")]
fn serialize_data_state<S: serde::Serializer>(
    state: &DataState,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(state.as_str())
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct AccordionRootAttributes {
    pub id: String,
    pub data_orientation: &'static str,
    pub disabled: bool,
}

impl AccordionRootAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct AccordionItemAttributes {
    pub id: String,
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_data_state"))]
    pub data_state: DataState,
    pub data_orientation: &'static str,
    pub data_value: String,
    pub disabled: bool,
}

impl AccordionItemAttributes {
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

    pub fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub fn data_value(&self) -> &str {
        &self.data_value
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct AccordionHeaderAttributes {
    pub id: String,
    pub role: &'static str,
    pub aria_level: u32,
    pub data_heading_level: u32,
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_data_state"))]
    pub data_state: DataState,
    pub data_orientation: &'static str,
    pub data_value: String,
    pub disabled: bool,
}

impl AccordionHeaderAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn role(&self) -> &'static str {
        self.role
    }

    pub fn aria_level(&self) -> u32 {
        self.aria_level
    }

    pub fn data_heading_level(&self) -> u32 {
        self.data_heading_level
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

    pub fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub fn data_value(&self) -> &str {
        &self.data_value
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct AccordionTriggerAttributes {
    pub id: String,
    pub role: &'static str,
    pub is_open: bool,
    pub aria_expanded: &'static str,
    pub content_id: String,
    pub aria_controls: Option<String>,
    pub aria_disabled: Option<&'static str>,
    pub tabindex: i32,
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_data_state"))]
    pub data_state: DataState,
    pub data_orientation: &'static str,
    pub data_value: String,
    pub disabled: bool,
}

impl AccordionTriggerAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn role(&self) -> &'static str {
        self.role
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn aria_expanded(&self) -> &'static str {
        self.aria_expanded
    }

    pub fn target_content_id(&self) -> &str {
        &self.content_id
    }

    pub fn aria_controls(&self) -> Option<&str> {
        self.aria_controls.as_deref()
    }

    pub fn aria_disabled(&self) -> Option<&'static str> {
        self.aria_disabled
    }

    pub fn tabindex(&self) -> i32 {
        self.tabindex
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

    pub fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub fn data_value(&self) -> &str {
        &self.data_value
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct AccordionContentAttributes {
    pub id: String,
    pub role: &'static str,
    pub aria_labelledby: String,
    pub hidden: bool,
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_data_state"))]
    pub data_state: DataState,
    pub data_orientation: &'static str,
    pub data_value: String,
    pub disabled: bool,
}

impl AccordionContentAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn role(&self) -> &'static str {
        self.role
    }

    pub fn aria_labelledby(&self) -> &str {
        &self.aria_labelledby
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

    pub fn data_orientation(&self) -> &'static str {
        self.data_orientation
    }

    pub fn data_value(&self) -> &str {
        &self.data_value
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        data_disabled_attr(self.disabled)
    }
}

/// Formats an accordion content dimension value in pixels (e.g. "120px" or "120.5px").
///
/// Exposed as a reusable helper for downstream frameworks that emit custom
/// CSS custom-property prefixes.
pub fn format_accordion_dimension(px: f64) -> String {
    format_disclosure_dimension(px)
}

/// Formats accordion content dimension CSS custom properties with a custom prefix.
///
/// Leading `--` and trailing `-` are normalized so `"acme"`, `"--acme"`, and `"--acme-"`
/// all emit `--acme-accordion-content-height: {h}; --acme-accordion-content-width: {w};`.
pub fn format_accordion_css_vars_with_prefix(size: ElementSize, prefix: &str) -> String {
    let h = format_accordion_dimension(size.height);
    let w = format_accordion_dimension(size.width);
    let normalized = prefix.trim().trim_start_matches('-').trim_end_matches('-');
    if normalized.is_empty() {
        format!("--accordion-content-height: {h}; --accordion-content-width: {w};")
    } else {
        format!(
            "--{normalized}-accordion-content-height: {h}; --{normalized}-accordion-content-width: {w};"
        )
    }
}

/// Formats the neutral accordion content dimension CSS custom properties.
pub fn format_accordion_css_vars(size: ElementSize) -> String {
    format_accordion_css_vars_with_prefix(size, "ui")
}

/// Formats accordion content dimension CSS custom properties (`auto` or `<N>px`) with a custom prefix.
pub fn format_accordion_css_vars_value_with_prefix(
    size: DisclosureSizeValue,
    prefix: &str,
) -> String {
    let (h, w) = match size {
        DisclosureSizeValue::Auto => (String::from("auto"), String::from("auto")),
        DisclosureSizeValue::Measured(measured) => (
            format_accordion_dimension(measured.height),
            format_accordion_dimension(measured.width),
        ),
    };
    let normalized = prefix.trim().trim_start_matches('-').trim_end_matches('-');
    if normalized.is_empty() {
        format!("--accordion-content-height: {h}; --accordion-content-width: {w};")
    } else {
        format!(
            "--{normalized}-accordion-content-height: {h}; --{normalized}-accordion-content-width: {w};"
        )
    }
}

/// Formats the neutral accordion content dimension CSS custom properties (`auto` or `<N>px`).
pub fn format_accordion_css_vars_value(size: DisclosureSizeValue) -> String {
    format_accordion_css_vars_value_with_prefix(size, "ui")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_accordion_dimensions_and_neutral_css_vars() {
        assert_eq!(format_accordion_dimension(0.0), "0px");
        assert_eq!(format_accordion_dimension(-5.0), "0px");
        assert_eq!(format_accordion_dimension(f64::NAN), "0px");
        assert_eq!(format_accordion_dimension(f64::INFINITY), "0px");
        assert_eq!(format_accordion_dimension(120.0), "120px");
        assert_eq!(format_accordion_dimension(120.5), "120.5px");

        let size = ElementSize {
            width: 320.0,
            height: 145.5,
        };
        assert_eq!(
            format_accordion_css_vars(size),
            "--ui-accordion-content-height: 145.5px; --ui-accordion-content-width: 320px;"
        );
    }

    #[test]
    fn format_accordion_css_vars_with_prefix_normalizes_prefixes() {
        let size = ElementSize {
            width: 240.0,
            height: 96.25,
        };
        assert_eq!(
            format_accordion_css_vars_with_prefix(size, "acme"),
            "--acme-accordion-content-height: 96.25px; --acme-accordion-content-width: 240px;"
        );
        assert_eq!(
            format_accordion_css_vars_with_prefix(size, "--app-"),
            "--app-accordion-content-height: 96.25px; --app-accordion-content-width: 240px;"
        );
        assert_eq!(
            format_accordion_css_vars_with_prefix(size, ""),
            "--accordion-content-height: 96.25px; --accordion-content-width: 240px;"
        );
        assert_eq!(
            format_accordion_css_vars_value(DisclosureSizeValue::Auto),
            "--ui-accordion-content-height: auto; --ui-accordion-content-width: auto;"
        );
        assert_eq!(
            format_accordion_css_vars_value_with_prefix(
                DisclosureSizeValue::Measured(size),
                "acme"
            ),
            "--acme-accordion-content-height: 96.25px; --acme-accordion-content-width: 240px;"
        );
    }
}
