use alloc::format;
use alloc::string::String;

use crate::foundation::shared::ScopeHandle;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollapsibleRelationships {
    scope: ScopeHandle,
    root_id: String,
    trigger_id: String,
    content_id: String,
}

impl CollapsibleRelationships {
    pub fn new(scope: ScopeHandle) -> Self {
        Self {
            root_id: scope.token(),
            trigger_id: scope.qualify("trigger"),
            content_id: scope.qualify("content"),
            scope,
        }
    }

    pub fn scope(&self) -> &ScopeHandle {
        &self.scope
    }

    pub fn root_id(&self) -> &str {
        &self.root_id
    }

    pub fn trigger_id(&self) -> &str {
        &self.trigger_id
    }

    pub fn trigger_id_for_ordinal(&self, ordinal: usize) -> String {
        match ordinal {
            0 => self.trigger_id.clone(),
            n => self.scope.qualify(&format!("trigger-{n}")),
        }
    }

    pub fn content_id(&self) -> &str {
        &self.content_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigger_id_for_ordinal_matches_default_and_numbered_suffixes() {
        let scope = ScopeHandle::root("collapsible").child("faq");
        let rel = CollapsibleRelationships::new(scope.clone());

        assert_eq!(rel.trigger_id(), scope.qualify("trigger"));
        assert_eq!(rel.trigger_id_for_ordinal(0), rel.trigger_id());
        assert_eq!(rel.trigger_id_for_ordinal(1), scope.qualify("trigger-1"));
        assert_eq!(rel.trigger_id_for_ordinal(2), scope.qualify("trigger-2"));
    }

    #[test]
    fn trigger_id_for_ordinal_respects_custom_scope() {
        let scope = ScopeHandle::root("docs").child("code-snippet");
        let rel = CollapsibleRelationships::new(scope.clone());

        let id0 = rel.trigger_id_for_ordinal(0);
        let id1 = rel.trigger_id_for_ordinal(1);
        let id2 = rel.trigger_id_for_ordinal(2);

        assert_eq!(id0, scope.qualify("trigger"));
        assert_eq!(id1, scope.qualify("trigger-1"));
        assert_eq!(id2, scope.qualify("trigger-2"));
        assert_ne!(id0, id1);
        assert_ne!(id1, id2);
        assert_ne!(id0, id2);
        assert!(id0.contains("code-snippet"));
        assert!(id1.contains("code-snippet"));
        assert!(id2.contains("code-snippet"));
    }
}
