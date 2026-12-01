use alloc::{format, string::String};

use crate::foundation::shared::ScopeHandle;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResizableRelationships {
    scope: ScopeHandle,
    group_id: String,
}

impl ResizableRelationships {
    pub fn new(scope: ScopeHandle) -> Self {
        Self {
            group_id: scope.token(),
            scope,
        }
    }

    pub fn scope(&self) -> &ScopeHandle {
        &self.scope
    }

    pub fn group_id(&self) -> &str {
        &self.group_id
    }

    pub fn panel_id(&self, panel_key: &str) -> String {
        self.scope.qualify(format!("panel-{panel_key}"))
    }

    pub fn panel_id_at(&self, index: usize) -> String {
        self.scope.qualify(format!("panel-{index}"))
    }

    pub fn handle_id(&self, handle_key: &str) -> String {
        self.scope.qualify(format!("handle-{handle_key}"))
    }

    pub fn handle_id_at(&self, index: usize) -> String {
        self.scope.qualify(format!("handle-{index}"))
    }
}
