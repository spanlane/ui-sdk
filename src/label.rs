use alloc::string::String;

/// CSS selector matching interactive controls that should not have their text selection
/// or native activation suppressed when nested inside a `<label>`.
pub const LABEL_INTERACTIVE_TARGET_SELECTOR: &str = "button, input, select, textarea";

/// Pure state definition and attribute projector for `Label`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Label {
    pub id: Option<String>,
    pub html_for: Option<String>,
}

impl Label {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn with_html_for(mut self, html_for: impl Into<String>) -> Self {
        self.html_for = Some(html_for.into());
        self
    }

    /// Evaluates HTML attributes for `<label>`.
    pub fn attributes(&self) -> LabelAttributes {
        LabelAttributes {
            id: self.id.clone(),
            r#for: self.html_for.clone(),
            data_label_root: "",
        }
    }
}

/// Computed HTML and data attributes published by `Label`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LabelAttributes {
    pub id: Option<String>,
    pub r#for: Option<String>,
    pub data_label_root: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::compose::{Slottable, project_attrs_as_child};

    #[test]
    fn label_attributes_projection() {
        let l1 = Label::new()
            .with_id("lbl-1")
            .with_html_for("target-input");
        let a1 = l1.attributes();
        assert_eq!(a1.id.as_deref(), Some("lbl-1"));
        assert_eq!(a1.r#for.as_deref(), Some("target-input"));
        assert_eq!(a1.data_label_root, "");

        let l2 = Label::new();
        let a2 = l2.attributes();
        assert_eq!(a2.id, None);
        assert_eq!(a2.r#for, None);
        assert_eq!(a2.data_label_root, "");
    }

    #[test]
    fn label_as_child_slot_projection() {
        let state = Label::new().with_id("slot-lbl").with_html_for("slot-input");
        let (target, attrs, content) = project_attrs_as_child(
            &state.attributes(),
            "span-wrapper",
            Slottable::new("First Name"),
        );
        assert_eq!(target, "span-wrapper");
        assert_eq!(attrs.id.as_deref(), Some("slot-lbl"));
        assert_eq!(attrs.r#for.as_deref(), Some("slot-input"));
        assert_eq!(attrs.data_label_root, "");
        assert_eq!(content, "First Name");
    }

    #[test]
    fn label_interactive_selector_constant() {
        assert_eq!(
            LABEL_INTERACTIVE_TARGET_SELECTOR,
            "button, input, select, textarea"
        );
    }
}
