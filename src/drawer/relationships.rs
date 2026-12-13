use alloc::string::String;

use crate::foundation::shared::ScopeHandle;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerRelationships {
    scope: ScopeHandle,
    root_id: String,
    trigger_id: String,
    backdrop_id: String,
    overlay_id: String,
    viewport_id: String,
    popup_id: String,
    content_id: String,
    title_id: String,
    description_id: String,
    close_id: String,
    handle_id: String,
    swipe_area_id: String,
    swipe_handle_id: String,
    indent_id: String,
    indent_background_id: String,
    outlet_id: String,
    focus_guard_before_id: String,
    focus_guard_after_id: String,
}

impl DrawerRelationships {
    pub fn new(scope: ScopeHandle) -> Self {
        Self {
            root_id: scope.token(),
            trigger_id: scope.qualify("trigger"),
            backdrop_id: scope.qualify("backdrop"),
            overlay_id: scope.qualify("overlay"),
            viewport_id: scope.qualify("viewport"),
            popup_id: scope.qualify("popup"),
            content_id: scope.qualify("content"),
            title_id: scope.qualify("title"),
            description_id: scope.qualify("description"),
            close_id: scope.qualify("close"),
            handle_id: scope.qualify("handle"),
            swipe_area_id: scope.qualify("swipe-area"),
            swipe_handle_id: scope.qualify("swipe-handle"),
            indent_id: scope.qualify("indent"),
            indent_background_id: scope.qualify("indent-background"),
            outlet_id: scope.qualify("outlet"),
            focus_guard_before_id: scope.qualify("focus-guard-before"),
            focus_guard_after_id: scope.qualify("focus-guard-after"),
            scope,
        }
    }

    pub fn with_trigger_id(mut self, trigger_id: impl Into<String>) -> Self {
        self.trigger_id = trigger_id.into();
        self
    }

    pub fn set_trigger_id(&mut self, trigger_id: impl Into<String>) {
        self.trigger_id = trigger_id.into();
    }

    pub fn with_content_id(mut self, content_id: impl Into<String>) -> Self {
        self.content_id = content_id.into();
        self
    }

    pub fn set_content_id(&mut self, content_id: impl Into<String>) {
        self.content_id = content_id.into();
    }

    pub fn with_popup_id(mut self, popup_id: impl Into<String>) -> Self {
        self.popup_id = popup_id.into();
        self
    }

    pub fn set_popup_id(&mut self, popup_id: impl Into<String>) {
        self.popup_id = popup_id.into();
    }

    pub fn with_outlet_id(mut self, outlet_id: impl Into<String>) -> Self {
        self.outlet_id = outlet_id.into();
        self
    }

    pub fn set_outlet_id(&mut self, outlet_id: impl Into<String>) {
        self.outlet_id = outlet_id.into();
    }

    pub fn with_swipe_area_id(mut self, swipe_area_id: impl Into<String>) -> Self {
        self.swipe_area_id = swipe_area_id.into();
        self
    }

    pub fn set_swipe_area_id(&mut self, swipe_area_id: impl Into<String>) {
        self.swipe_area_id = swipe_area_id.into();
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

    pub fn backdrop_id(&self) -> &str {
        &self.backdrop_id
    }

    pub fn overlay_id(&self) -> &str {
        &self.overlay_id
    }

    pub fn viewport_id(&self) -> &str {
        &self.viewport_id
    }

    pub fn popup_id(&self) -> &str {
        &self.popup_id
    }

    pub fn content_id(&self) -> &str {
        &self.content_id
    }

    pub fn title_id(&self) -> &str {
        &self.title_id
    }

    pub fn description_id(&self) -> &str {
        &self.description_id
    }

    pub fn close_id(&self) -> &str {
        &self.close_id
    }

    pub fn handle_id(&self) -> &str {
        &self.handle_id
    }

    pub fn swipe_area_id(&self) -> &str {
        &self.swipe_area_id
    }

    pub fn swipe_handle_id(&self) -> &str {
        &self.swipe_handle_id
    }

    pub fn indent_id(&self) -> &str {
        &self.indent_id
    }

    pub fn indent_background_id(&self) -> &str {
        &self.indent_background_id
    }

    pub fn outlet_id(&self) -> &str {
        &self.outlet_id
    }

    pub fn focus_guard_before_id(&self) -> &str {
        &self.focus_guard_before_id
    }

    pub fn focus_guard_after_id(&self) -> &str {
        &self.focus_guard_after_id
    }
}
