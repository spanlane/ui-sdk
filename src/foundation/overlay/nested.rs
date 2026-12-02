/// Nested overlay hierarchy tracking state for stacked dialogs and drawers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NestedOverlayState {
    pub nested: bool,
    pub nested_open_dialog_count: usize,
    pub nested_open_drawer_count: usize,
}

impl NestedOverlayState {
    pub const fn new(nested: bool) -> Self {
        Self {
            nested,
            nested_open_dialog_count: 0,
            nested_open_drawer_count: 0,
        }
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.nested = nested;
        self
    }

    pub fn set_nested(&mut self, nested: bool) {
        self.nested = nested;
    }

    pub const fn is_nested(&self) -> bool {
        self.nested
    }

    pub const fn is_topmost(&self) -> bool {
        !self.has_nested_open()
    }

    pub const fn has_nested_open(&self) -> bool {
        self.nested_open_dialog_count > 0 || self.nested_open_drawer_count > 0
    }

    pub const fn has_nested_open_dialog(&self) -> bool {
        self.nested_open_dialog_count > 0
    }

    pub const fn has_nested_open_drawer(&self) -> bool {
        self.nested_open_drawer_count > 0
    }

    pub const fn nested_open_dialog_count(&self) -> usize {
        self.nested_open_dialog_count
    }

    pub const fn nested_open_drawer_count(&self) -> usize {
        self.nested_open_drawer_count
    }

    /// Updates descendant open counts from a child dialog notification.
    ///
    /// Notifications received while this overlay is neither open nor mounted are ignored so
    /// dormant handle-backed roots do not carry stale descendant counts into a future open session.
    pub fn on_nested_dialog_open(
        &mut self,
        dialogs: usize,
        drawers: usize,
        is_open_or_mounted: bool,
    ) -> bool {
        if !is_open_or_mounted {
            return false;
        }
        self.nested_open_dialog_count = dialogs;
        self.nested_open_drawer_count = drawers;
        true
    }

    /// Decrements descendant open dialog count when a child dialog closes.
    pub fn on_nested_dialog_close(&mut self) {
        self.nested_open_dialog_count = self.nested_open_dialog_count.saturating_sub(1);
    }

    /// Updates descendant open drawer count from a child drawer notification.
    ///
    /// Notifications received while this overlay is neither open nor mounted are ignored so
    /// dormant handle-backed roots do not carry stale descendant counts into a future open session.
    pub fn on_nested_drawer_open(&mut self, drawers: usize, is_open_or_mounted: bool) -> bool {
        if !is_open_or_mounted {
            return false;
        }
        self.nested_open_drawer_count = drawers;
        true
    }

    /// Decrements descendant open drawer count when a child drawer closes.
    pub fn on_nested_drawer_close(&mut self) {
        self.nested_open_drawer_count = self.nested_open_drawer_count.saturating_sub(1);
    }

    pub fn reset_nested_counts(&mut self) {
        self.nested_open_dialog_count = 0;
        self.nested_open_drawer_count = 0;
    }

    /// Computes `(dialog_count, drawer_count)` to report upward to an enclosing parent overlay.
    pub const fn parent_counts_to_report(&self, open: bool, is_drawer: bool) -> (usize, usize) {
        if open {
            (
                self.nested_open_dialog_count.saturating_add(1),
                self.nested_open_drawer_count
                    .saturating_add(if is_drawer { 1 } else { 0 }),
            )
        } else {
            (0, 0)
        }
    }

    /// Whether a backdrop should render given nesting and explicit `force_render` override.
    pub const fn should_render_backdrop(&self, force_render: bool) -> bool {
        force_render || !self.nested
    }
}
