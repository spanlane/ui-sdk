use alloc::{collections::BTreeSet, string::String, vec::Vec};

use super::{
    attrs::{
        MessageScrollerButtonAttrs, MessageScrollerContentAttrs, MessageScrollerItemAttrs,
        MessageScrollerRootAttrs, MessageScrollerViewportAttrs,
    },
    geometry::{
        compute_scrollable, compute_visibility_state, content_bottom, element_scroll_top,
        element_top, element_viewport_top, first_visible_message_item,
        has_multiple_new_scroll_anchors, last_scroll_anchor, max_scroll_top, new_scroll_anchor,
        prepend_restore_delta, tail_spacer_height, unanchored_scroll_anchor,
    },
    types::{
        BlockPadding, ButtonDirection, DEFAULT_SCROLL_EDGE_THRESHOLD, DEFAULT_SCROLL_MARGIN,
        DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK, DefaultScrollPosition, ItemGeometry,
        MessageScrollerCommand, MessageScrollerMode, MessageScrollerScrollable,
        MessageScrollerVisibilityState, PendingScrollToMessage, PrependAnchor,
        SCROLL_POSITION_EPSILON, ScrollAlign, ScrollOptions, UserScrollKey,
        ViewportMetrics,
    },
};

/// Pure headless state machine for a chat/transcript message scroller.
#[derive(Clone, Debug, PartialEq)]
pub struct MessageScrollerState {
    auto_scroll: bool,
    default_scroll_position: Option<DefaultScrollPosition>,
    scroll_edge_threshold: f64,
    scroll_previous_item_peek: f64,
    scroll_margin: f64,
    preserve_scroll_on_prepend: bool,
    mode: MessageScrollerMode,
    autoscrolling: bool,
    pending_default_scroll: bool,
    default_scroll_position_applied: bool,
    last_scroll_top: f64,
    spacer_height: f64,
    anchored_message_id: Option<String>,
    previous_item_count: usize,
    previous_first_message_id: Option<String>,
    prepend_anchor: Option<PrependAnchor>,
    pending_scroll_to_message: Option<PendingScrollToMessage>,
    handled_scroll_anchors: BTreeSet<String>,
    scrollable: MessageScrollerScrollable,
    visibility: MessageScrollerVisibilityState,
}

impl Default for MessageScrollerState {
    fn default() -> Self {
        Self::new()
    }
}

impl MessageScrollerState {
    pub fn new() -> Self {
        Self {
            auto_scroll: false,
            default_scroll_position: Some(DefaultScrollPosition::End),
            scroll_edge_threshold: DEFAULT_SCROLL_EDGE_THRESHOLD,
            scroll_previous_item_peek: DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK,
            scroll_margin: DEFAULT_SCROLL_MARGIN,
            preserve_scroll_on_prepend: true,
            mode: MessageScrollerMode::FreeScrolling,
            autoscrolling: false,
            pending_default_scroll: true,
            default_scroll_position_applied: false,
            last_scroll_top: 0.0,
            spacer_height: 0.0,
            anchored_message_id: None,
            previous_item_count: 0,
            previous_first_message_id: None,
            prepend_anchor: None,
            pending_scroll_to_message: None,
            handled_scroll_anchors: BTreeSet::new(),
            scrollable: MessageScrollerScrollable::EMPTY,
            visibility: MessageScrollerVisibilityState::empty(),
        }
    }

    pub fn with_auto_scroll(mut self, auto_scroll: bool) -> Self {
        self.auto_scroll = auto_scroll;
        if auto_scroll && self.mode == MessageScrollerMode::FreeScrolling {
            self.mode = MessageScrollerMode::FollowingBottom;
        } else if !auto_scroll && self.mode == MessageScrollerMode::FollowingBottom {
            self.mode = MessageScrollerMode::FreeScrolling;
        }
        self
    }

    pub fn with_default_scroll_position(
        mut self,
        default_scroll_position: Option<DefaultScrollPosition>,
    ) -> Self {
        self.default_scroll_position = default_scroll_position;
        self.pending_default_scroll = default_scroll_position.is_some();
        self.default_scroll_position_applied = false;
        self
    }

    pub const fn with_scroll_edge_threshold(mut self, threshold: f64) -> Self {
        self.scroll_edge_threshold = threshold;
        self
    }

    pub const fn with_scroll_previous_item_peek(mut self, peek: f64) -> Self {
        self.scroll_previous_item_peek = peek;
        self
    }

    pub const fn with_scroll_margin(mut self, margin: f64) -> Self {
        self.scroll_margin = margin;
        self
    }

    pub const fn with_preserve_scroll_on_prepend(mut self, preserve: bool) -> Self {
        self.preserve_scroll_on_prepend = preserve;
        self
    }

    pub const fn auto_scroll(&self) -> bool {
        self.auto_scroll
    }

    pub fn set_auto_scroll(&mut self, auto_scroll: bool) {
        self.auto_scroll = auto_scroll;
        if !auto_scroll && self.mode == MessageScrollerMode::FollowingBottom {
            self.mode = MessageScrollerMode::FreeScrolling;
        }
    }

    pub const fn default_scroll_position(&self) -> Option<DefaultScrollPosition> {
        self.default_scroll_position
    }

    /// Updates `default_scroll_position` live; re-arms application without
    /// re-enabling the mount-only `pending_default_scroll` hold.
    pub fn set_default_scroll_position(&mut self, position: Option<DefaultScrollPosition>) {
        if self.default_scroll_position != position {
            self.default_scroll_position = position;
            self.default_scroll_position_applied = false;
        }
    }

    pub const fn scroll_edge_threshold(&self) -> f64 {
        self.scroll_edge_threshold
    }

    pub const fn scroll_previous_item_peek(&self) -> f64 {
        self.scroll_previous_item_peek
    }

    pub const fn scroll_margin(&self) -> f64 {
        self.scroll_margin
    }

    pub const fn preserve_scroll_on_prepend(&self) -> bool {
        self.preserve_scroll_on_prepend
    }

    pub const fn mode(&self) -> MessageScrollerMode {
        self.mode
    }

    pub const fn is_autoscrolling(&self) -> bool {
        self.autoscrolling
    }

    pub fn set_autoscrolling(&mut self, autoscrolling: bool) {
        self.autoscrolling = autoscrolling;
    }

    pub const fn is_pending_default_scroll(&self) -> bool {
        self.pending_default_scroll
    }

    pub fn clear_pending_default_scroll(&mut self) {
        self.pending_default_scroll = false;
    }

    pub const fn is_default_scroll_position_applied(&self) -> bool {
        self.default_scroll_position_applied
    }

    pub const fn spacer_height(&self) -> f64 {
        self.spacer_height
    }

    pub fn anchored_message_id(&self) -> Option<&str> {
        self.anchored_message_id.as_deref()
    }

    pub const fn scrollable(&self) -> MessageScrollerScrollable {
        self.scrollable
    }

    pub fn visibility(&self) -> &MessageScrollerVisibilityState {
        &self.visibility
    }

    pub fn pending_scroll_to_message(&self) -> Option<&PendingScrollToMessage> {
        self.pending_scroll_to_message.as_ref()
    }

    /// Reconciles `FollowingBottom` vs `FreeScrolling` from raw scrollable
    /// geometry and the latest `scroll_top`.
    ///
    /// Arming skips `SettlingJump` and `AnchoredToMessage` so a tail spacer or
    /// in-flight jump cannot prematurely yank the reader back to follow mode.
    /// Releasing requires an upward `scroll_top` move (not merely content growth)
    /// while `autoscrolling` is false.
    pub fn reconcile_follow_mode(
        &mut self,
        raw_scrollable: MessageScrollerScrollable,
        scroll_top: f64,
    ) {
        let scrolled_up = scroll_top < self.last_scroll_top - SCROLL_POSITION_EPSILON;
        self.last_scroll_top = scroll_top;

        if self.auto_scroll
            && !raw_scrollable.end
            && self.mode != MessageScrollerMode::SettlingJump
            && self.mode != MessageScrollerMode::AnchoredToMessage
        {
            self.mode = MessageScrollerMode::FollowingBottom;
        } else if self.mode == MessageScrollerMode::FollowingBottom
            && raw_scrollable.end
            && scrolled_up
            && !self.autoscrolling
        {
            self.mode = MessageScrollerMode::FreeScrolling;
        }
    }

    /// Masks `end = false` while `FollowingBottom` is active so streamed chunks
    /// do not strobe the scroll-to-end button.
    pub const fn published_scrollable(
        &self,
        raw_scrollable: MessageScrollerScrollable,
    ) -> MessageScrollerScrollable {
        if matches!(self.mode, MessageScrollerMode::FollowingBottom) {
            MessageScrollerScrollable {
                start: raw_scrollable.start,
                end: false,
            }
        } else {
            raw_scrollable
        }
    }

    /// Recomputes raw scrollability, reconciles follow mode, updates the
    /// published snapshot, and returns it.
    pub fn commit_scroll_state(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
    ) -> MessageScrollerScrollable {
        let raw = compute_scrollable(items, viewport, padding, self.scroll_edge_threshold);
        self.reconcile_follow_mode(raw, viewport.scroll_top);
        let published = self.published_scrollable(raw);
        self.scrollable = published;
        published
    }

    /// Releases auto-follow, turn-anchoring, or an in-flight programmatic jump
    /// when the reader performs a deliberate scroll gesture.
    pub fn user_scroll_intent(&mut self) {
        if matches!(
            self.mode,
            MessageScrollerMode::FollowingBottom
                | MessageScrollerMode::AnchoredToMessage
                | MessageScrollerMode::SettlingJump
        ) {
            self.anchored_message_id = None;
            self.mode = MessageScrollerMode::FreeScrolling;
        }
    }

    /// Processes a viewport key press; calls `user_scroll_intent` and returns
    /// `true` if `key` is a deliberate scroll key.
    pub fn handle_key_down(&mut self, key: &str) -> bool {
        if UserScrollKey::is_user_scroll_key(key) {
            self.user_scroll_intent();
            true
        } else {
            false
        }
    }

    /// Scrolls to the top of the transcript, clearing any tail spacer and
    /// transitioning to `FreeScrolling`.
    pub fn scroll_to_start(&mut self, options: ScrollOptions) -> Vec<MessageScrollerCommand> {
        let mut commands = Vec::new();
        self.set_spacer_height(0.0, &mut commands);
        self.anchored_message_id = None;
        self.mode = MessageScrollerMode::FreeScrolling;
        commands.push(MessageScrollerCommand::ScrollTo {
            top: 0.0,
            behavior: options.behavior,
            autoscrolling: false,
        });
        commands.push(MessageScrollerCommand::ScheduleVisibilitySync);
        commands
    }

    /// Scrolls to the bottom of the transcript, clearing any tail spacer and
    /// engaging `FollowingBottom` when `auto_scroll` is enabled.
    pub fn scroll_to_end(
        &mut self,
        viewport: &ViewportMetrics,
        options: ScrollOptions,
    ) -> Vec<MessageScrollerCommand> {
        let mut commands = Vec::new();
        self.set_spacer_height(0.0, &mut commands);
        self.anchored_message_id = None;
        self.mode = if self.auto_scroll {
            MessageScrollerMode::FollowingBottom
        } else {
            MessageScrollerMode::FreeScrolling
        };
        let target = max_scroll_top(viewport);
        if (viewport.scroll_top - target).abs() > SCROLL_POSITION_EPSILON {
            self.autoscrolling = true;
        }
        commands.push(MessageScrollerCommand::ScrollTo {
            top: target,
            behavior: options.behavior,
            autoscrolling: true,
        });
        commands.push(MessageScrollerCommand::ScheduleVisibilitySync);
        commands
    }

    /// Jumps to a specific message by `message_id`.
    ///
    /// If the message is not yet mounted and the transcript is currently empty
    /// (`previous_item_count == 0`), queues a `PendingScrollToMessage` request
    /// and returns `Some(Vec::new())`. Returns `None` if the transcript is
    /// non-empty and `message_id` is not found.
    pub fn scroll_to_message(
        &mut self,
        message_id: &str,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
        options: ScrollOptions,
    ) -> Option<Vec<MessageScrollerCommand>> {
        let target = items
            .iter()
            .find(|item| item.message_id.as_deref() == Some(message_id));

        let Some(item) = target else {
            if self.previous_item_count == 0 {
                self.pending_scroll_to_message = Some(PendingScrollToMessage {
                    message_id: String::from(message_id),
                    options,
                });
                self.mark_default_scroll_position_applied();
                return Some(Vec::new());
            }
            return None;
        };

        self.mark_default_scroll_position_applied();
        self.pending_scroll_to_message = None;
        Some(self.scroll_to_item(item, items, viewport, padding, options, false))
    }

    /// Reconciles scroll position after transcript items are added, prepended,
    /// or updated.
    pub fn handle_content_change(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
    ) -> Vec<MessageScrollerCommand> {
        let previous_item_count = self.previous_item_count;
        let previous_first_id = self.previous_first_message_id.clone();

        self.previous_item_count = items.len();
        self.previous_first_message_id = items.first().and_then(|item| item.message_id.clone());

        let commands = self.reconcile_content_change(
            items,
            viewport,
            padding,
            previous_item_count,
            previous_first_id.as_deref(),
        );

        self.capture_prepend_anchor(items, viewport);
        commands
    }

    /// Handles viewport or content size changes: keeps following bottom if
    /// engaged, or re-anchors a streaming turn and hands off to follow mode
    /// once the tail spacer shrinks from `> 0` to `0`.
    pub fn handle_resize(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
    ) -> Vec<MessageScrollerCommand> {
        if self.mode == MessageScrollerMode::FollowingBottom && self.auto_scroll {
            return self.scroll_to_end(viewport, ScrollOptions::new());
        }

        let previous_spacer_height = self.spacer_height;

        if self.mode == MessageScrollerMode::AnchoredToMessage {
            if let Some(anchor_id) = self.anchored_message_id.clone() {
                if let Some(anchor_item) = items
                    .iter()
                    .find(|item| item.message_id.as_deref() == Some(anchor_id.as_str()))
                {
                    let mut commands = self.scroll_to_item(
                        anchor_item,
                        items,
                        viewport,
                        padding,
                        ScrollOptions::new().with_align(ScrollAlign::Start),
                        true,
                    );

                    if self.auto_scroll
                        && previous_spacer_height > 0.0
                        && self.spacer_height == 0.0
                    {
                        commands.extend(self.scroll_to_end(viewport, ScrollOptions::new()));
                    }

                    return commands;
                }
            }
        }

        alloc::vec![
            MessageScrollerCommand::CommitState,
            MessageScrollerCommand::ScheduleVisibilitySync,
        ]
    }

    /// Recomputes and stores the visibility snapshot; returns `true` if it changed.
    pub fn sync_visibility(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        observed_visible_ids: Option<&BTreeSet<String>>,
    ) -> bool {
        let next = compute_visibility_state(
            items,
            viewport,
            self.scroll_margin,
            self.scroll_previous_item_peek,
            observed_visible_ids,
        );
        if self.visibility == next {
            return false;
        }
        self.visibility = next;
        true
    }

    /// Captures the first visible message row as the reference anchor for
    /// subsequent prepend restoration.
    pub fn capture_prepend_anchor(&mut self, items: &[ItemGeometry], viewport: &ViewportMetrics) {
        self.prepend_anchor = first_visible_message_item(items, viewport).and_then(|item| {
            item.message_id.as_ref().map(|id| PrependAnchor {
                message_id: id.clone(),
                viewport_top: element_viewport_top(item, viewport),
            })
        });
    }

    pub fn root_attrs(&self) -> MessageScrollerRootAttrs {
        MessageScrollerRootAttrs::new(
            self.scrollable,
            self.autoscrolling,
            self.pending_default_scroll,
        )
    }

    pub fn viewport_attrs(&self) -> MessageScrollerViewportAttrs {
        MessageScrollerViewportAttrs::new(
            self.scrollable,
            self.autoscrolling,
            self.pending_default_scroll,
        )
    }

    pub fn content_attrs(&self) -> MessageScrollerContentAttrs {
        MessageScrollerContentAttrs::new()
    }

    pub fn item_attrs(
        &self,
        message_id: Option<String>,
        scroll_anchor: bool,
    ) -> MessageScrollerItemAttrs {
        MessageScrollerItemAttrs::new(message_id, scroll_anchor)
    }

    pub fn button_attrs(&self, direction: ButtonDirection) -> MessageScrollerButtonAttrs {
        MessageScrollerButtonAttrs::new(direction, self.scrollable.is_active_for(direction))
    }

    fn mark_default_scroll_position_applied(&mut self) {
        self.default_scroll_position_applied = true;
        self.pending_default_scroll = false;
    }

    fn set_spacer_height(&mut self, height: f64, commands: &mut Vec<MessageScrollerCommand>) {
        let next_height = height.max(0.0);
        if (self.spacer_height - next_height).abs() <= f64::EPSILON {
            return;
        }
        self.spacer_height = next_height;
        commands.push(MessageScrollerCommand::SetTailSpacerHeight {
            height: next_height,
        });
    }

    fn scroll_to_item(
        &mut self,
        item: &ItemGeometry,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
        options: ScrollOptions,
        keep_previous_peek: bool,
    ) -> Vec<MessageScrollerCommand> {
        let base_margin = options.scroll_margin.unwrap_or(self.scroll_margin);
        let effective_margin = if keep_previous_peek {
            base_margin + self.scroll_previous_item_peek
        } else {
            base_margin
        };

        let target_top = element_scroll_top(item, viewport, padding, options.align, effective_margin)
            .max(0.0);
        let next_spacer = tail_spacer_height(items, viewport, padding, target_top);

        let mut commands = Vec::new();
        self.set_spacer_height(next_spacer, &mut commands);

        if let Some(id) = item.message_id.as_ref() {
            self.prepend_anchor = Some(PrependAnchor {
                message_id: id.clone(),
                viewport_top: element_viewport_top(item, viewport),
            });
        }

        if keep_previous_peek {
            self.mode = MessageScrollerMode::AnchoredToMessage;
            self.anchored_message_id = item.message_id.clone();
        } else {
            self.mode = MessageScrollerMode::SettlingJump;
            self.anchored_message_id = None;
        }

        commands.push(MessageScrollerCommand::ScrollTo {
            top: target_top,
            behavior: options.behavior,
            autoscrolling: false,
        });
        commands.push(MessageScrollerCommand::ScheduleVisibilitySync);
        commands
    }

    fn flush_pending_scroll_to_message(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
    ) -> Option<Vec<MessageScrollerCommand>> {
        let pending = self.pending_scroll_to_message.as_ref()?;
        let target = items
            .iter()
            .find(|item| item.message_id.as_deref() == Some(pending.message_id.as_str()))?;
        let options = pending.options;
        self.pending_scroll_to_message = None;
        self.mark_default_scroll_position_applied();
        Some(self.scroll_to_item(target, items, viewport, padding, options, false))
    }

    fn apply_default_scroll_position(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
    ) -> Option<Vec<MessageScrollerCommand>> {
        let position = self.default_scroll_position?;
        if self.default_scroll_position_applied || items.is_empty() {
            return None;
        }

        let commands = match position {
            DefaultScrollPosition::Start => self.scroll_to_start(ScrollOptions::new()),
            DefaultScrollPosition::End => self.scroll_to_end(viewport, ScrollOptions::new()),
            DefaultScrollPosition::LastAnchor => {
                if let Some(anchor) = last_scroll_anchor(items) {
                    let anchor_top = element_top(anchor, viewport);
                    let bottom = content_bottom(items, viewport, padding);
                    let last_turn_fits = bottom - anchor_top <= viewport.client_height;
                    if last_turn_fits {
                        self.scroll_to_end(viewport, ScrollOptions::new())
                    } else {
                        self.scroll_to_item(
                            anchor,
                            items,
                            viewport,
                            padding,
                            ScrollOptions::new().with_align(ScrollAlign::Start),
                            true,
                        )
                    }
                } else {
                    self.scroll_to_end(viewport, ScrollOptions::new())
                }
            }
        };

        self.mark_default_scroll_position_applied();
        Some(commands)
    }

    fn restore_prepended_anchor(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
    ) -> Vec<MessageScrollerCommand> {
        let Some(anchor) = self.prepend_anchor.as_ref() else {
            return Vec::new();
        };
        let Some(item) = items
            .iter()
            .find(|item| item.message_id.as_deref() == Some(anchor.message_id.as_str()))
        else {
            return Vec::new();
        };

        let next_viewport_top = element_viewport_top(item, viewport);
        let Some(delta) = prepend_restore_delta(anchor.viewport_top, next_viewport_top) else {
            return Vec::new();
        };

        alloc::vec![
            MessageScrollerCommand::AdjustScrollTop { delta },
            MessageScrollerCommand::CommitState,
            MessageScrollerCommand::ScheduleVisibilitySync,
        ]
    }

    fn reconcile_content_change(
        &mut self,
        items: &[ItemGeometry],
        viewport: &ViewportMetrics,
        padding: BlockPadding,
        previous_item_count: usize,
        previous_first_id: Option<&str>,
    ) -> Vec<MessageScrollerCommand> {
        if let Some(commands) = self.flush_pending_scroll_to_message(items, viewport, padding) {
            return commands;
        }

        if previous_item_count == 0 {
            if let Some(commands) = self.apply_default_scroll_position(items, viewport, padding) {
                return commands;
            }
            if !items.is_empty() && self.auto_scroll {
                return self.scroll_to_end(viewport, ScrollOptions::new());
            }
            if items.is_empty() {
                self.pending_default_scroll = false;
            }
            self.commit_scroll_state(items, viewport, padding);
            return alloc::vec![
                MessageScrollerCommand::CommitState,
                MessageScrollerCommand::ScheduleVisibilitySync,
            ];
        }

        let previous_first_index = previous_first_id.and_then(|first_id| {
            items
                .iter()
                .position(|item| item.message_id.as_deref() == Some(first_id))
        });
        let did_prepend =
            self.preserve_scroll_on_prepend && previous_first_index.is_some_and(|idx| idx > 0);

        if did_prepend {
            return self.restore_prepended_anchor(items, viewport);
        }

        if items.len() > previous_item_count {
            if let Some(anchor) = new_scroll_anchor(items, previous_item_count) {
                if self.auto_scroll
                    && self.mode == MessageScrollerMode::FollowingBottom
                    && has_multiple_new_scroll_anchors(items, previous_item_count)
                {
                    return self.scroll_to_end(viewport, ScrollOptions::new());
                }

                if let Some(id) = anchor.message_id.as_ref() {
                    self.handled_scroll_anchors.insert(id.clone());
                }
                return self.scroll_to_item(
                    anchor,
                    items,
                    viewport,
                    padding,
                    ScrollOptions::new().with_align(ScrollAlign::Start),
                    true,
                );
            }
        }

        if items.len() == previous_item_count {
            if let Some(anchor) = unanchored_scroll_anchor(items, &self.handled_scroll_anchors) {
                if let Some(id) = anchor.message_id.as_ref() {
                    self.handled_scroll_anchors.insert(id.clone());
                }
                return self.scroll_to_item(
                    anchor,
                    items,
                    viewport,
                    padding,
                    ScrollOptions::new().with_align(ScrollAlign::Start),
                    true,
                );
            }
        }

        if self.mode == MessageScrollerMode::FollowingBottom && self.auto_scroll {
            return self.scroll_to_end(viewport, ScrollOptions::new());
        }

        self.commit_scroll_state(items, viewport, padding);
        alloc::vec![
            MessageScrollerCommand::CommitState,
            MessageScrollerCommand::ScheduleVisibilitySync,
        ]
    }
}
