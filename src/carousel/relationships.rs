use alloc::{format, string::String};

use crate::foundation::shared::ScopeHandle;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselRelationships {
    scope: ScopeHandle,
    root_id: String,
    viewport_id: String,
    content_id: String,
    previous_id: String,
    next_id: String,
    indicator_group_id: String,
    play_toggle_id: String,
}

impl CarouselRelationships {
    pub fn new(scope: ScopeHandle) -> Self {
        Self {
            root_id: scope.token(),
            viewport_id: scope.qualify("viewport"),
            content_id: scope.qualify("content"),
            previous_id: scope.qualify("previous"),
            next_id: scope.qualify("next"),
            indicator_group_id: scope.qualify("indicator-group"),
            play_toggle_id: scope.qualify("play-toggle"),
            scope,
        }
    }

    pub fn scope(&self) -> &ScopeHandle {
        &self.scope
    }

    pub fn root_id(&self) -> &str {
        &self.root_id
    }

    pub fn viewport_id(&self) -> &str {
        &self.viewport_id
    }

    pub fn content_id(&self) -> &str {
        &self.content_id
    }

    pub fn previous_id(&self) -> &str {
        &self.previous_id
    }

    pub fn next_id(&self) -> &str {
        &self.next_id
    }

    pub fn indicator_group_id(&self) -> &str {
        &self.indicator_group_id
    }

    pub fn play_toggle_id(&self) -> &str {
        &self.play_toggle_id
    }

    pub fn slide_id(&self, index: usize) -> String {
        self.scope.qualify(format!("slide-{index}"))
    }

    pub fn indicator_id(&self, index: usize) -> String {
        self.scope.qualify(format!("indicator-{index}"))
    }
}
