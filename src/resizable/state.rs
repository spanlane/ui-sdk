use alloc::{
    borrow::ToOwned,
    collections::BTreeMap,
    string::String,
    vec,
    vec::Vec,
};

use crate::{
    foundation::shared::{ScopeHandle, data_disabled_attr, data_presence_attr},
    math::round_f64,
};

use super::{
    attrs::{ResizableGroupAttributes, ResizableHandleAttributes, ResizablePanelAttributes},
    layout::{
        all_handle_bounds, carry_layout, end_delta, fit_layout, handle_bounds, home_delta,
        initial_layout, is_collapsed, key_delta, resize_at, resize_panel, same_layout, same_size,
        toggle_target,
    },
    relationships::ResizableRelationships,
    types::{
        HandleBounds, PanelConstraints, RESIZABLE_PARTS, ResizableDirection,
        ResizableHandleInteractionState, ResizableKeyIntent, ResizableLayoutChangeReason,
        ResizableOrientation, ResizablePart,
    },
};

/// Snapshot captured when a handle pointer drag begins, enabling drift-free
/// relative updates and full Escape cancellation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResizableDragSnapshot {
    pub handle_index: usize,
    pub base_layout: Vec<f64>,
}

/// Pure headless state machine for a resizable panel group.
#[derive(Clone, Debug, PartialEq)]
pub struct ResizableState {
    relationships: ResizableRelationships,
    orientation: ResizableOrientation,
    direction: ResizableDirection,
    disabled: bool,
    step: f64,
    large_step: f64,
    panel_ids: Vec<String>,
    constraints: Vec<PanelConstraints>,
    layout: Vec<f64>,
    expanded_sizes: BTreeMap<String, f64>,
    locked_handles: Vec<bool>,
    hovering_handle: Option<usize>,
    active_drag: Option<ResizableDragSnapshot>,
    last_reason: Option<ResizableLayoutChangeReason>,
}

impl ResizableState {
    pub fn new(
        scope: ScopeHandle,
        panel_ids: Vec<String>,
        constraints: Vec<PanelConstraints>,
    ) -> Self {
        let relationships = ResizableRelationships::new(scope);
        let handle_count = panel_ids.len().saturating_sub(1);
        let layout = initial_layout(&constraints);
        Self {
            relationships,
            orientation: ResizableOrientation::Horizontal,
            direction: ResizableDirection::Ltr,
            disabled: false,
            step: 1.0,
            large_step: 10.0,
            panel_ids,
            constraints,
            layout,
            expanded_sizes: BTreeMap::new(),
            locked_handles: vec![false; handle_count],
            hovering_handle: None,
            active_drag: None,
            last_reason: None,
        }
    }

    pub const fn parts() -> &'static [ResizablePart] {
        &RESIZABLE_PARTS
    }

    pub const fn with_orientation(mut self, orientation: ResizableOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn set_orientation(&mut self, orientation: ResizableOrientation) {
        self.orientation = orientation;
    }

    pub const fn with_direction(mut self, direction: ResizableDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn set_direction(&mut self, direction: ResizableDirection) {
        self.direction = direction;
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled && self.active_drag.is_some() {
            let _ = self.end_drag();
        }
    }

    pub const fn with_step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub const fn with_large_step(mut self, large_step: f64) -> Self {
        self.large_step = large_step;
        self
    }

    pub fn with_default_layout(mut self, default_layout: &[f64]) -> Self {
        if default_layout.len() == self.constraints.len() {
            self.layout = fit_layout(default_layout, &self.constraints);
        }
        self
    }

    pub fn with_locked_handles(mut self, locked: Vec<bool>) -> Self {
        let handle_count = self.panel_ids.len().saturating_sub(1);
        self.locked_handles = locked;
        self.locked_handles.resize(handle_count, false);
        self
    }

    pub const fn relationships(&self) -> &ResizableRelationships {
        &self.relationships
    }

    pub const fn orientation(&self) -> ResizableOrientation {
        self.orientation
    }

    pub const fn direction(&self) -> ResizableDirection {
        self.direction
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub const fn step(&self) -> f64 {
        self.step
    }

    pub const fn large_step(&self) -> f64 {
        self.large_step
    }

    pub fn panel_ids(&self) -> &[String] {
        &self.panel_ids
    }

    pub fn constraints(&self) -> &[PanelConstraints] {
        &self.constraints
    }

    pub fn layout(&self) -> &[f64] {
        &self.layout
    }

    pub fn expanded_sizes(&self) -> &BTreeMap<String, f64> {
        &self.expanded_sizes
    }

    pub fn locked_handles(&self) -> &[bool] {
        &self.locked_handles
    }

    pub const fn hovering_handle(&self) -> Option<usize> {
        self.hovering_handle
    }

    pub const fn active_drag(&self) -> Option<&ResizableDragSnapshot> {
        self.active_drag.as_ref()
    }

    pub const fn is_dragging(&self) -> bool {
        self.active_drag.is_some()
    }

    pub const fn last_reason(&self) -> Option<ResizableLayoutChangeReason> {
        self.last_reason
    }

    pub fn handle_count(&self) -> usize {
        self.panel_ids.len().saturating_sub(1)
    }

    pub fn panel_index(&self, id: &str) -> Option<usize> {
        self.panel_ids.iter().position(|entry| entry == id)
    }

    pub fn is_handle_disabled(&self, handle_index: usize) -> bool {
        self.disabled
            || self
                .locked_handles
                .get(handle_index)
                .copied()
                .unwrap_or(true)
    }

    pub fn set_handle_disabled(&mut self, handle_index: usize, disabled: bool) {
        if let Some(slot) = self.locked_handles.get_mut(handle_index) {
            *slot = disabled;
        }
        if disabled
            && self
                .active_drag
                .as_ref()
                .is_some_and(|drag| drag.handle_index == handle_index)
        {
            let _ = self.end_drag();
        }
    }

    pub fn set_hovering_handle(&mut self, handle_index: Option<usize>) {
        self.hovering_handle = match handle_index {
            Some(index) if index < self.handle_count() && !self.is_handle_disabled(index) => {
                Some(index)
            }
            _ => None,
        };
    }

    pub fn handle_interaction_state(
        &self,
        handle_index: usize,
    ) -> ResizableHandleInteractionState {
        if self
            .active_drag
            .as_ref()
            .is_some_and(|drag| drag.handle_index == handle_index)
        {
            ResizableHandleInteractionState::Drag
        } else if self.hovering_handle == Some(handle_index) {
            ResizableHandleInteractionState::Hover
        } else {
            ResizableHandleInteractionState::Inactive
        }
    }

    /// Updates registered panels and constraints, carrying over existing panel
    /// proportions when any panel IDs persist.
    pub fn set_panels(&mut self, panel_ids: Vec<String>, constraints: Vec<PanelConstraints>) {
        let next_layout = if panel_ids == self.panel_ids {
            fit_layout(&self.layout, &constraints)
        } else {
            carry_layout(&self.panel_ids, &self.layout, &panel_ids, &constraints)
        };
        let handle_count = panel_ids.len().saturating_sub(1);
        self.panel_ids = panel_ids;
        self.constraints = constraints;
        self.layout = next_layout;
        self.locked_handles.resize(handle_count, false);
        if self
            .hovering_handle
            .is_some_and(|index| index >= handle_count)
        {
            self.hovering_handle = None;
        }
        if self
            .active_drag
            .as_ref()
            .is_some_and(|drag| drag.handle_index >= handle_count)
        {
            self.active_drag = None;
        }
    }

    /// Replaces the current layout after fitting it to panel constraints.
    pub fn set_layout(&mut self, layout: &[f64], reason: ResizableLayoutChangeReason) -> bool {
        if layout.len() != self.constraints.len() {
            return false;
        }
        let fitted = fit_layout(layout, &self.constraints);
        self.apply_layout(fitted, reason)
    }

    /// Starts dragging `handle_index`, snapshotting the current layout as the base.
    pub fn start_drag(&mut self, handle_index: usize) -> bool {
        if self.active_drag.is_some()
            || handle_index >= self.handle_count()
            || self.is_handle_disabled(handle_index)
        {
            return false;
        }
        self.active_drag = Some(ResizableDragSnapshot {
            handle_index,
            base_layout: self.layout.clone(),
        });
        true
    }

    /// Applies a cumulative percentage delta from the drag's starting layout.
    pub fn drag_by(&mut self, delta_percent: f64) -> bool {
        let Some(drag) = self.active_drag.clone() else {
            return false;
        };
        let next = resize_at(
            &drag.base_layout,
            &self.constraints,
            drag.handle_index,
            delta_percent,
            0.5,
            &self.locked_handles,
        );
        self.apply_layout(next, ResizableLayoutChangeReason::Drag)
    }

    /// Ends the active drag and returns the committed layout.
    pub fn end_drag(&mut self) -> Option<Vec<f64>> {
        let _ended = self.active_drag.take()?;
        let fitted = fit_layout(&self.layout, &self.constraints);
        let _ = self.apply_layout(fitted, ResizableLayoutChangeReason::Drag);
        Some(self.layout.clone())
    }

    /// Cancels the active drag (e.g. on `Escape`) and restores the pre-drag base layout.
    pub fn cancel_drag(&mut self) -> Option<Vec<f64>> {
        let ended = self.active_drag.take()?;
        let restored = fit_layout(&ended.base_layout, &self.constraints);
        let _ = self.apply_layout(restored, ResizableLayoutChangeReason::Drag);
        Some(self.layout.clone())
    }

    pub fn is_panel_collapsed(&self, index: usize) -> bool {
        match (self.constraints.get(index), self.layout.get(index)) {
            (Some(panel), Some(&size)) => is_collapsed(panel, size),
            _ => false,
        }
    }

    /// Collapses a collapsible panel at `index` to its `collapsed` size.
    pub fn collapse_panel(&mut self, index: usize, reason: ResizableLayoutChangeReason) -> bool {
        self.collapse_panel_with_locks(index, reason, &[])
    }

    pub fn collapse_panel_by_id(
        &mut self,
        id: &str,
        reason: ResizableLayoutChangeReason,
    ) -> bool {
        let Some(index) = self.panel_index(id) else {
            return false;
        };
        self.collapse_panel(index, reason)
    }

    fn collapse_panel_with_locks(
        &mut self,
        index: usize,
        reason: ResizableLayoutChangeReason,
        locked: &[bool],
    ) -> bool {
        let Some(&panel) = self.constraints.get(index) else {
            return false;
        };
        if !panel.collapsible || self.is_panel_collapsed(index) {
            return false;
        }
        let next = resize_panel(
            &self.layout,
            &self.constraints,
            index,
            panel.collapsed,
            1.0,
            locked,
        );
        if !is_collapsed(&panel, next[index]) {
            return false;
        }
        self.apply_layout(next, reason)
    }

    /// Expands a collapsed panel at `index` back to its remembered expanded size
    /// (or its `initial` / `min` size).
    pub fn expand_panel(&mut self, index: usize, reason: ResizableLayoutChangeReason) -> bool {
        self.expand_panel_with_locks(index, reason, &[])
    }

    pub fn expand_panel_by_id(&mut self, id: &str, reason: ResizableLayoutChangeReason) -> bool {
        let Some(index) = self.panel_index(id) else {
            return false;
        };
        self.expand_panel(index, reason)
    }

    fn expand_panel_with_locks(
        &mut self,
        index: usize,
        reason: ResizableLayoutChangeReason,
        locked: &[bool],
    ) -> bool {
        let Some(&panel) = self.constraints.get(index) else {
            return false;
        };
        if !self.is_panel_collapsed(index) {
            return false;
        }
        let remembered = self
            .panel_ids
            .get(index)
            .and_then(|id| self.expanded_sizes.get(id).copied());
        let target = remembered
            .or(panel.initial)
            .unwrap_or(panel.min)
            .max(panel.min);
        let next = resize_panel(&self.layout, &self.constraints, index, target, 1.0, locked);
        if is_collapsed(&panel, next[index]) {
            return false;
        }
        self.apply_layout(next, reason)
    }

    /// Toggles collapse/expand on the collapsible panel associated with `handle_index`.
    pub fn toggle_handle(&mut self, handle_index: usize) -> bool {
        if handle_index >= self.handle_count() || self.is_handle_disabled(handle_index) {
            return false;
        }
        let Some(target) = toggle_target(&self.constraints, handle_index) else {
            return false;
        };
        let locked = self.locked_handles.clone();
        if self.is_panel_collapsed(target) {
            self.expand_panel_with_locks(target, ResizableLayoutChangeReason::Collapse, &locked)
        } else {
            self.collapse_panel_with_locks(target, ResizableLayoutChangeReason::Collapse, &locked)
        }
    }

    /// Imperatively resizes panel `index` to `target_percent`.
    pub fn resize_panel_to(
        &mut self,
        index: usize,
        target_percent: f64,
        reason: ResizableLayoutChangeReason,
    ) -> bool {
        if index >= self.layout.len() {
            return false;
        }
        let next = resize_panel(
            &self.layout,
            &self.constraints,
            index,
            target_percent,
            0.5,
            &[],
        );
        self.apply_layout(next, reason)
    }

    /// Processes a keyboard intent on `handle_index`.
    ///
    /// - `Escape` cancels an active drag and restores the pre-drag base layout.
    /// - `Enter` toggles collapse/expand on the handle's primary collapsible panel.
    /// - `Home`/`End` move the handle to its minimum/maximum reachable bounds.
    /// - Arrow keys step by `step` (or `large_step` with `shift_key`), respecting orientation and RTL.
    pub fn handle_key(
        &mut self,
        handle_index: usize,
        intent: ResizableKeyIntent,
        shift_key: bool,
    ) -> Option<ResizableLayoutChangeReason> {
        if intent == ResizableKeyIntent::Escape {
            if self.active_drag.is_some() {
                let _ = self.cancel_drag();
                return Some(ResizableLayoutChangeReason::Drag);
            }
            return None;
        }

        if handle_index >= self.handle_count() || self.is_handle_disabled(handle_index) {
            return None;
        }

        if intent == ResizableKeyIntent::Enter {
            return self
                .toggle_handle(handle_index)
                .then_some(ResizableLayoutChangeReason::Collapse);
        }

        let delta = match intent {
            ResizableKeyIntent::Home => home_delta(&self.layout, &self.constraints, handle_index),
            ResizableKeyIntent::End => end_delta(&self.layout, &self.constraints, handle_index),
            _ => key_delta(
                intent,
                self.orientation,
                self.direction,
                self.step,
                self.large_step,
                shift_key,
            )?,
        };

        let next = resize_at(
            &self.layout,
            &self.constraints,
            handle_index,
            delta,
            1.0,
            &self.locked_handles,
        );
        self.apply_layout(next, ResizableLayoutChangeReason::StepKey)
            .then_some(ResizableLayoutChangeReason::StepKey)
    }

    pub fn handle_bounds(&self, handle_index: usize) -> Option<HandleBounds> {
        if handle_index >= self.handle_count() {
            return None;
        }
        Some(handle_bounds(
            &self.layout,
            &self.constraints,
            handle_index,
            &self.locked_handles,
        ))
    }

    pub fn all_handle_bounds(&self) -> Vec<HandleBounds> {
        all_handle_bounds(&self.layout, &self.constraints, &self.locked_handles)
    }

    pub fn group_attrs(&self) -> ResizableGroupAttributes {
        let orientation = self.orientation.as_str();
        ResizableGroupAttributes {
            id: self.relationships.group_id().to_owned(),
            aria_orientation: orientation,
            data_orientation: orientation,
            data_panel_group_direction: orientation,
            data_disabled: data_disabled_attr(self.disabled),
            data_dragging: data_presence_attr(self.active_drag.is_some()),
        }
    }

    pub fn panel_attrs(&self, index: usize) -> Option<ResizablePanelAttributes> {
        let id = self.panel_ids.get(index)?;
        let size = *self.layout.get(index)?;
        let collapsed = self.is_panel_collapsed(index);
        Some(ResizablePanelAttributes {
            id: id.clone(),
            data_orientation: self.orientation.as_str(),
            data_panel_size: size,
            data_collapsed: data_presence_attr(collapsed),
            inert: collapsed && same_size(size, 0.0),
        })
    }

    pub fn handle_attrs(&self, handle_index: usize) -> Option<ResizableHandleAttributes> {
        if handle_index >= self.handle_count() {
            return None;
        }
        let panel_id = self.panel_ids.get(handle_index)?;
        let bounds = handle_bounds(
            &self.layout,
            &self.constraints,
            handle_index,
            &self.locked_handles,
        );
        let now = self.layout[handle_index];
        let disabled = self.is_handle_disabled(handle_index);
        let interaction = self.handle_interaction_state(handle_index);
        let dragging = interaction == ResizableHandleInteractionState::Drag;
        let hovering = interaction == ResizableHandleInteractionState::Hover;

        Some(ResizableHandleAttributes {
            id: self.relationships.handle_id_at(handle_index),
            role: "separator",
            tabindex: (!disabled).then_some(0),
            aria_orientation: self.orientation.separator_aria_orientation(),
            data_orientation: self.orientation.as_str(),
            aria_valuenow: round_f64(now) as i32,
            aria_valuemin: round_f64(bounds.min) as i32,
            aria_valuemax: round_f64(bounds.max) as i32,
            aria_controls: panel_id.clone(),
            aria_disabled: disabled.then_some("true"),
            data_disabled: data_disabled_attr(disabled),
            data_resize_handle_state: interaction.as_str(),
            data_dragging: data_presence_attr(dragging),
            data_hovering: data_presence_attr(hovering),
        })
    }

    fn apply_layout(&mut self, next: Vec<f64>, reason: ResizableLayoutChangeReason) -> bool {
        if same_layout(&self.layout, &next) {
            return false;
        }
        self.remember_collapsed(&self.layout.clone(), &next);
        self.layout = next;
        self.last_reason = Some(reason);
        true
    }

    fn remember_collapsed(&mut self, previous: &[f64], next: &[f64]) {
        for (index, &size) in next.iter().enumerate() {
            let Some(panel) = self.constraints.get(index) else {
                continue;
            };
            let prev_size = previous.get(index).copied().unwrap_or(0.0);
            if !is_collapsed(panel, size) || is_collapsed(panel, prev_size) {
                continue;
            }
            let remembered = match &self.active_drag {
                Some(drag)
                    if drag
                        .base_layout
                        .get(index)
                        .is_some_and(|&base| !is_collapsed(panel, base)) =>
                {
                    drag.base_layout[index]
                }
                _ => prev_size,
            };
            if let Some(id) = self.panel_ids.get(index) {
                self.expanded_sizes.insert(id.clone(), remembered);
            }
        }
    }
}
