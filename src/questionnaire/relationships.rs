use alloc::{format, string::String};

use crate::foundation::shared::ScopeHandle;

/// Deterministic ARIA and DOM ID generator for questionnaire parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireRelationships {
    scope: ScopeHandle,
    root_id: String,
    progress_id: String,
}

impl QuestionnaireRelationships {
    pub fn new(scope: ScopeHandle) -> Self {
        Self {
            root_id: scope.token(),
            progress_id: scope.qualify("progress"),
            scope,
        }
    }

    pub fn scope(&self) -> &ScopeHandle {
        &self.scope
    }

    pub fn root_id(&self) -> &str {
        &self.root_id
    }

    pub fn progress_id(&self) -> &str {
        &self.progress_id
    }

    pub fn item_id(&self, item_name: &str) -> String {
        self.scope.qualify(format!("item-{item_name}"))
    }

    pub fn title_id(&self, item_name: &str) -> String {
        self.scope.qualify(format!("title-{item_name}"))
    }

    pub fn description_id(&self, item_name: &str) -> String {
        self.scope.qualify(format!("description-{item_name}"))
    }

    pub fn error_id(&self, item_name: &str) -> String {
        self.scope.qualify(format!("error-{item_name}"))
    }

    pub fn choice_input_id(&self, item_name: &str, choice_value: &str) -> String {
        self.scope
            .qualify(format!("choice-{item_name}-{choice_value}"))
    }

    pub fn text_input_id(&self, item_name: &str) -> String {
        self.scope.qualify(format!("input-{item_name}"))
    }
}
