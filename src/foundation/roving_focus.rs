use alloc::{
    borrow::ToOwned,
    string::{String, ToString},
    vec::Vec,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::shared::CollectionRegistry;

pub use super::shared::{
    Direction, Orientation, RovingFocusController, RovingFocusIntent, RovingFocusKey,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RovingFocusConfig {
    pub orientation: Orientation,
    pub dir: Direction,
    pub loop_focus: bool,
    pub enabled: bool,
}

impl Default for RovingFocusConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl RovingFocusConfig {
    pub const fn new() -> Self {
        Self {
            orientation: Orientation::Horizontal,
            dir: Direction::Ltr,
            loop_focus: false,
            enabled: true,
        }
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub const fn with_direction(mut self, dir: Direction) -> Self {
        self.dir = dir;
        self
    }

    pub const fn with_dir(mut self, dir: Direction) -> Self {
        self.dir = dir;
        self
    }

    pub const fn with_loop_focus(mut self, loop_focus: bool) -> Self {
        self.loop_focus = loop_focus;
        self
    }

    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub const fn controller(&self) -> RovingFocusController {
        RovingFocusController::new(self.dir)
            .with_orientation(self.orientation)
            .with_looping(self.loop_focus)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RovingModifiers {
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
}

impl RovingModifiers {
    pub const fn none() -> Self {
        Self {
            alt: false,
            ctrl: false,
            meta: false,
            shift: false,
        }
    }

    pub const fn new(alt: bool, ctrl: bool, meta: bool, shift: bool) -> Self {
        Self {
            alt,
            ctrl,
            meta,
            shift,
        }
    }

    pub const fn any(&self) -> bool {
        self.alt || self.ctrl || self.meta || self.shift
    }
}

/// Additive modifier key allowlist for linear and 2D roving navigation.
///
/// By default (`ModifierPolicy::disallow_all()`), any held modifier blocks roving
/// navigation, preserving exact standard behavior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ModifierPolicy {
    pub allow_alt: bool,
    pub allow_ctrl: bool,
    pub allow_meta: bool,
    pub allow_shift: bool,
}

impl ModifierPolicy {
    #[inline]
    pub const fn disallow_all() -> Self {
        Self {
            allow_alt: false,
            allow_ctrl: false,
            allow_meta: false,
            allow_shift: false,
        }
    }

    #[inline]
    pub const fn with_allow_alt(mut self, allow: bool) -> Self {
        self.allow_alt = allow;
        self
    }

    #[inline]
    pub const fn with_allow_ctrl(mut self, allow: bool) -> Self {
        self.allow_ctrl = allow;
        self
    }

    #[inline]
    pub const fn with_allow_meta(mut self, allow: bool) -> Self {
        self.allow_meta = allow;
        self
    }

    #[inline]
    pub const fn with_allow_shift(mut self, allow: bool) -> Self {
        self.allow_shift = allow;
        self
    }

    /// Returns `true` when every held modifier in `modifiers` is permitted by this policy.
    #[inline]
    pub const fn permits(&self, modifiers: RovingModifiers) -> bool {
        (!modifiers.alt || self.allow_alt)
            && (!modifiers.ctrl || self.allow_ctrl)
            && (!modifiers.meta || self.allow_meta)
            && (!modifiers.shift || self.allow_shift)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RovingItemMeta {
    pub dom_id: String,
    pub focusable: bool,
    pub active: bool,
}

impl RovingItemMeta {
    pub fn new(dom_id: impl Into<String>, focusable: bool, active: bool) -> Self {
        Self {
            dom_id: dom_id.into(),
            focusable,
            active,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RovingCandidate {
    pub key: String,
    pub dom_id: String,
    pub focusable: bool,
    pub active: bool,
}

impl RovingCandidate {
    pub fn new(
        key: impl Into<String>,
        dom_id: impl Into<String>,
        focusable: bool,
        active: bool,
    ) -> Self {
        Self {
            key: key.into(),
            dom_id: dom_id.into(),
            focusable,
            active,
        }
    }
}

/// Candidate descriptor distinguishing `enabled` vs `focusable` (e.g. `focusableWhenDisabled`)
/// and `preferred` (e.g. selected/active) for 4-tier roving stop resolution and dynamic tab-stop repair.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RovingStopCandidate {
    pub key: String,
    pub enabled: bool,
    pub focusable: bool,
    pub preferred: bool,
}

impl RovingStopCandidate {
    pub fn new(key: impl Into<String>, enabled: bool, focusable: bool, preferred: bool) -> Self {
        Self {
            key: key.into(),
            enabled,
            focusable,
            preferred,
        }
    }
}

impl From<&RovingCandidate> for RovingStopCandidate {
    fn from(candidate: &RovingCandidate) -> Self {
        Self {
            key: candidate.key.clone(),
            enabled: candidate.focusable,
            focusable: candidate.focusable,
            preferred: candidate.active,
        }
    }
}

/// Resolves the roving tab-stop key using the 4-tier priority chain:
/// 1. `remembered` if present in `candidates` and both `enabled && focusable`.
/// 2. First candidate where `preferred && enabled && focusable`.
/// 3. First candidate where `enabled && focusable`.
/// 4. First candidate where `focusable` (including disabled-but-focusable items).
pub fn roving_stop(
    remembered: Option<&str>,
    candidates: &[RovingStopCandidate],
) -> Option<String> {
    if let Some(key) = remembered
        && candidates
            .iter()
            .any(|c| c.key == key && c.enabled && c.focusable)
    {
        return Some(key.to_string());
    }

    if let Some(preferred) = candidates
        .iter()
        .find(|c| c.preferred && c.enabled && c.focusable)
    {
        return Some(preferred.key.clone());
    }

    if let Some(enabled) = candidates.iter().find(|c| c.enabled && c.focusable) {
        return Some(enabled.key.clone());
    }

    candidates
        .iter()
        .find(|c| c.focusable)
        .map(|c| c.key.clone())
}

/// Repairs the active tab-stop key dynamically when items are added, removed, reordered, or disabled.
///
/// - If `current_key` remains present and `enabled && focusable` in `candidates`, it is preserved
///   even if its index shifted during a reorder.
/// - If `current_key` was removed or became disabled, searches `previous_keys` outward from its
///   prior position (forward siblings first, then backward siblings) for the nearest surviving
///   `enabled && focusable` candidate.
/// - Falls back to [`roving_stop`] (`preferred enabled -> first enabled -> first focusable`).
pub fn repair_tab_stop(
    current_key: Option<&str>,
    previous_keys: &[String],
    candidates: &[RovingStopCandidate],
) -> Option<String> {
    let is_enabled_focusable = |key: &str| {
        candidates
            .iter()
            .any(|c| c.key == key && c.enabled && c.focusable)
    };

    if let Some(curr) = current_key {
        if is_enabled_focusable(curr) {
            return Some(curr.to_string());
        }

        if let Some(prev_pos) = previous_keys.iter().position(|k| k == curr) {
            if let Some(next_key) = previous_keys[prev_pos + 1..]
                .iter()
                .find(|k| is_enabled_focusable(k))
            {
                return Some(next_key.clone());
            }
            if let Some(prev_key) = previous_keys[..prev_pos]
                .iter()
                .rev()
                .find(|k| is_enabled_focusable(k))
            {
                return Some(prev_key.clone());
            }
        }
    }

    roving_stop(None, candidates)
}

/// Configuration for 2D grid roving navigation (RTL inversion, axis looping, boundary escape,
/// and modifier allowlist).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct GridNavigationConfig {
    pub dir: Direction,
    pub loop_x: bool,
    pub loop_y: bool,
    pub allow_escape: bool,
    pub modifier_policy: ModifierPolicy,
}

impl Default for GridNavigationConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl GridNavigationConfig {
    pub const fn new() -> Self {
        Self {
            dir: Direction::Ltr,
            loop_x: false,
            loop_y: false,
            allow_escape: false,
            modifier_policy: ModifierPolicy::disallow_all(),
        }
    }

    pub const fn with_dir(mut self, dir: Direction) -> Self {
        self.dir = dir;
        self
    }

    pub const fn with_direction(mut self, dir: Direction) -> Self {
        self.dir = dir;
        self
    }

    pub const fn with_loop_x(mut self, loop_x: bool) -> Self {
        self.loop_x = loop_x;
        self
    }

    pub const fn with_loop_y(mut self, loop_y: bool) -> Self {
        self.loop_y = loop_y;
        self
    }

    pub const fn with_loop_both(mut self, loop_both: bool) -> Self {
        self.loop_x = loop_both;
        self.loop_y = loop_both;
        self
    }

    pub const fn with_allow_escape(mut self, allow_escape: bool) -> Self {
        self.allow_escape = allow_escape;
        self
    }

    pub const fn with_modifier_policy(mut self, modifier_policy: ModifierPolicy) -> Self {
        self.modifier_policy = modifier_policy;
        self
    }
}

/// Cell descriptor inside a 2D roving navigation grid (supports uneven and partial rows).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct GridCell<K> {
    pub key: K,
    pub focusable: bool,
}

impl<K> GridCell<K> {
    pub const fn new(key: K, focusable: bool) -> Self {
        Self { key, focusable }
    }
}

/// Outcome of a 2D grid navigation step.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum GridNavigationOutcome<K> {
    /// Focus moves to the resolved cell key.
    Moved(K),
    /// Focus hit a non-looping grid edge while `allow_escape == true`, allowing the host
    /// to transfer focus outside the grid.
    Escaped(RovingFocusKey),
    /// Navigation did not move (blocked by boundary, modifier policy, or absence of targets).
    Blocked,
}

impl<K> GridNavigationOutcome<K> {
    pub fn moved_key(self) -> Option<K> {
        match self {
            Self::Moved(k) => Some(k),
            Self::Escaped(_) | Self::Blocked => None,
        }
    }
}

/// Partitions a flat list of cells into row-major rows of width `cols` (final row may be partial).
pub fn build_grid_rows<K: Clone>(cells: &[GridCell<K>], cols: usize) -> Vec<Vec<GridCell<K>>> {
    let width = cols.max(1);
    cells.chunks(width).map(|chunk| chunk.to_vec()).collect()
}

/// Navigates a 2D grid (supporting uneven rows, partial last row leftward fallback past
/// disabled cells, RTL horizontal inversion, axis looping, `allow_escape`, and `ModifierPolicy`).
pub fn navigate_grid<K, R>(
    config: &GridNavigationConfig,
    rows: &[R],
    current: Option<&K>,
    key: RovingFocusKey,
    modifiers: RovingModifiers,
) -> GridNavigationOutcome<K>
where
    K: Clone + PartialEq,
    R: AsRef<[GridCell<K>]>,
{
    if !config.modifier_policy.permits(modifiers) || rows.is_empty() {
        return GridNavigationOutcome::Blocked;
    }

    let first_focusable = || {
        rows.iter()
            .flat_map(|row| row.as_ref().iter())
            .find(|cell| cell.focusable)
            .map(|cell| cell.key.clone())
    };
    let last_focusable = || {
        rows.iter()
            .rev()
            .flat_map(|row| row.as_ref().iter().rev())
            .find(|cell| cell.focusable)
            .map(|cell| cell.key.clone())
    };

    let current_pos = current.and_then(|target| {
        rows.iter().enumerate().find_map(|(r_idx, row)| {
            row.as_ref()
                .iter()
                .position(|cell| &cell.key == target)
                .map(|c_idx| (r_idx, c_idx))
        })
    });

    let Some((cur_row, cur_col)) = current_pos else {
        let fallback = match key {
            RovingFocusKey::Home | RovingFocusKey::ArrowDown => first_focusable(),
            RovingFocusKey::End | RovingFocusKey::ArrowUp => last_focusable(),
            RovingFocusKey::ArrowRight => match config.dir {
                Direction::Ltr => first_focusable(),
                Direction::Rtl => last_focusable(),
            },
            RovingFocusKey::ArrowLeft => match config.dir {
                Direction::Ltr => last_focusable(),
                Direction::Rtl => first_focusable(),
            },
        };
        return fallback
            .map(GridNavigationOutcome::Moved)
            .unwrap_or(GridNavigationOutcome::Blocked);
    };

    match key {
        RovingFocusKey::Home => rows[cur_row]
            .as_ref()
            .iter()
            .find(|cell| cell.focusable)
            .map(|cell| cell.key.clone())
            .or_else(first_focusable)
            .map(GridNavigationOutcome::Moved)
            .unwrap_or(GridNavigationOutcome::Blocked),
        RovingFocusKey::End => rows[cur_row]
            .as_ref()
            .iter()
            .rev()
            .find(|cell| cell.focusable)
            .map(|cell| cell.key.clone())
            .or_else(last_focusable)
            .map(GridNavigationOutcome::Moved)
            .unwrap_or(GridNavigationOutcome::Blocked),
        RovingFocusKey::ArrowLeft | RovingFocusKey::ArrowRight => {
            let row = rows[cur_row].as_ref();
            if row.is_empty() {
                return if !config.loop_x && config.allow_escape {
                    GridNavigationOutcome::Escaped(key)
                } else {
                    GridNavigationOutcome::Blocked
                };
            }
            let dx: isize = match (key, config.dir) {
                (RovingFocusKey::ArrowRight, Direction::Ltr)
                | (RovingFocusKey::ArrowLeft, Direction::Rtl) => 1,
                (RovingFocusKey::ArrowLeft, Direction::Ltr)
                | (RovingFocusKey::ArrowRight, Direction::Rtl) => -1,
                _ => 0,
            };

            if !config.loop_x {
                let mut col = cur_col as isize + dx;
                while col >= 0 && (col as usize) < row.len() {
                    let cell = &row[col as usize];
                    if cell.focusable {
                        return GridNavigationOutcome::Moved(cell.key.clone());
                    }
                    col += dx;
                }
                if config.allow_escape {
                    GridNavigationOutcome::Escaped(key)
                } else {
                    GridNavigationOutcome::Blocked
                }
            } else {
                let len = row.len() as isize;
                for step in 1..row.len() {
                    let col = (cur_col as isize + dx * step as isize).rem_euclid(len) as usize;
                    if row[col].focusable {
                        return GridNavigationOutcome::Moved(row[col].key.clone());
                    }
                }
                GridNavigationOutcome::Blocked
            }
        }
        RovingFocusKey::ArrowUp | RovingFocusKey::ArrowDown => {
            let dy: isize = match key {
                RovingFocusKey::ArrowDown => 1,
                RovingFocusKey::ArrowUp => -1,
                _ => 0,
            };

            let row_count = rows.len();
            let candidate_rows: Vec<usize> = if !config.loop_y {
                if dy > 0 {
                    ((cur_row + 1)..row_count).collect()
                } else {
                    (0..cur_row).rev().collect()
                }
            } else {
                (1..row_count)
                    .map(|step| {
                        (cur_row as isize + dy * step as isize).rem_euclid(row_count as isize)
                            as usize
                    })
                    .collect()
            };

            for r in candidate_rows {
                let row = rows[r].as_ref();
                if row.is_empty() {
                    continue;
                }
                if cur_col < row.len() {
                    if row[cur_col].focusable {
                        return GridNavigationOutcome::Moved(row[cur_col].key.clone());
                    }
                } else {
                    // Uneven or partial row shorter than `cur_col + 1`: fall back leftward
                    // from the rightmost cell in that row past any disabled cells.
                    if let Some(cell) = row.iter().rev().find(|c| c.focusable) {
                        return GridNavigationOutcome::Moved(cell.key.clone());
                    }
                }
            }

            if !config.loop_y && config.allow_escape {
                GridNavigationOutcome::Escaped(key)
            } else {
                GridNavigationOutcome::Blocked
            }
        }
    }
}

impl RovingFocusController {
    /// Navigates a 2D grid using this controller's `direction` and `looping` as defaults
    /// unless overridden in `grid_config`.
    pub fn navigate_grid<K, R>(
        &self,
        grid_config: &GridNavigationConfig,
        rows: &[R],
        current: Option<&K>,
        key: RovingFocusKey,
        modifiers: RovingModifiers,
    ) -> GridNavigationOutcome<K>
    where
        K: Clone + PartialEq,
        R: AsRef<[GridCell<K>]>,
    {
        navigate_grid(grid_config, rows, current, key, modifiers)
    }
}

pub fn candidates_from_registry(
    registry: &CollectionRegistry<String, RovingItemMeta>,
) -> Vec<RovingCandidate> {
    registry
        .iter()
        .map(|entry| {
            let meta = entry.value();
            RovingCandidate {
                key: entry.key().clone(),
                dom_id: meta.dom_id.clone(),
                focusable: meta.focusable,
                active: meta.active,
            }
        })
        .collect()
}

pub fn parse_roving_key(key: &str) -> Option<RovingFocusKey> {
    match key {
        "ArrowLeft" => Some(RovingFocusKey::ArrowLeft),
        "ArrowRight" => Some(RovingFocusKey::ArrowRight),
        "ArrowUp" => Some(RovingFocusKey::ArrowUp),
        "ArrowDown" => Some(RovingFocusKey::ArrowDown),
        "Home" | "PageUp" => Some(RovingFocusKey::Home),
        "End" | "PageDown" => Some(RovingFocusKey::End),
        _ => None,
    }
}

pub fn is_navigation_key(key: &str) -> bool {
    parse_roving_key(key).is_some()
}

pub fn is_navigation_key_for_orientation(orientation: Orientation, key: &str) -> bool {
    let Some(roving_key) = parse_roving_key(key) else {
        return false;
    };
    RovingFocusController::new(Direction::Ltr)
        .with_orientation(orientation)
        .intent_for_key(roving_key)
        .is_some()
}

/// Resolves the current roving tab-stop key using a 3-tier priority fallback:
/// 1. `current` if present in `candidates` and `focusable`.
/// 2. First candidate where `focusable && active`.
/// 3. First candidate where `focusable`.
pub fn resolve_tab_stop(current: Option<&str>, candidates: &[RovingCandidate]) -> Option<String> {
    if let Some(curr) = current
        && candidates.iter().any(|c| c.key == curr && c.focusable)
    {
        return Some(curr.to_string());
    }

    if let Some(active) = candidates.iter().find(|c| c.focusable && c.active) {
        return Some(active.key.clone());
    }

    candidates
        .iter()
        .find(|c| c.focusable)
        .map(|c| c.key.clone())
}

/// Computes `tabindex` for an item given roving configuration and resolved tab-stop.
/// - Non-focusable (disabled) items always receive `-1`.
/// - When roving focus is disabled (`!config.enabled`), focusable items receive `0`.
/// - Otherwise, the resolved tab-stop receives `0` and all other items receive `-1`.
pub fn compute_tab_index(
    config: &RovingFocusConfig,
    key: &str,
    focusable: bool,
    resolved_tab_stop: Option<&str>,
) -> i32 {
    if !focusable {
        return -1;
    }
    if !config.enabled {
        return 0;
    }
    if resolved_tab_stop == Some(key) {
        0
    } else {
        -1
    }
}

pub fn resolve_next_stop_in_registry<V>(
    config: &RovingFocusConfig,
    registry: &CollectionRegistry<String, V>,
    current: Option<&str>,
    key: &str,
    modifiers: RovingModifiers,
    is_focusable: impl Fn(&V) -> bool,
) -> Option<String> {
    resolve_next_stop_in_registry_with_policy(
        config,
        registry,
        current,
        key,
        modifiers,
        ModifierPolicy::disallow_all(),
        is_focusable,
    )
}

pub fn resolve_next_stop_in_registry_with_policy<V>(
    config: &RovingFocusConfig,
    registry: &CollectionRegistry<String, V>,
    current: Option<&str>,
    key: &str,
    modifiers: RovingModifiers,
    modifier_policy: ModifierPolicy,
    is_focusable: impl Fn(&V) -> bool,
) -> Option<String> {
    if !config.enabled || !modifier_policy.permits(modifiers) {
        return None;
    }

    let roving_key = parse_roving_key(key)?;
    let current_owned = current.map(ToOwned::to_owned);
    config
        .controller()
        .navigate_by_key(registry, current_owned.as_ref(), roving_key, is_focusable)
}

pub fn resolve_next_stop(
    config: &RovingFocusConfig,
    candidates: &[RovingCandidate],
    current: Option<&str>,
    key: &str,
    modifiers: RovingModifiers,
) -> Option<String> {
    resolve_next_stop_with_policy(
        config,
        candidates,
        current,
        key,
        modifiers,
        ModifierPolicy::disallow_all(),
    )
}

pub fn resolve_next_stop_with_policy(
    config: &RovingFocusConfig,
    candidates: &[RovingCandidate],
    current: Option<&str>,
    key: &str,
    modifiers: RovingModifiers,
    modifier_policy: ModifierPolicy,
) -> Option<String> {
    if !config.enabled || !modifier_policy.permits(modifiers) {
        return None;
    }

    let roving_key = parse_roving_key(key)?;
    let mut registry = CollectionRegistry::new();
    for candidate in candidates {
        registry.register(candidate.key.clone(), candidate.focusable);
    }

    let current_owned = current.map(ToOwned::to_owned);
    config.controller().navigate_by_key(
        &registry,
        current_owned.as_ref(),
        roving_key,
        |focusable| *focusable,
    )
}

#[cfg(test)]
mod tests {
    use alloc::{
        string::{String, ToString},
        vec,
        vec::Vec,
    };

    use super::{
        CollectionRegistry, Direction, GridCell, GridNavigationConfig, GridNavigationOutcome,
        ModifierPolicy, Orientation, RovingCandidate, RovingFocusConfig, RovingFocusController,
        RovingFocusKey, RovingItemMeta, RovingModifiers, RovingStopCandidate, build_grid_rows,
        candidates_from_registry, compute_tab_index, is_navigation_key,
        is_navigation_key_for_orientation, navigate_grid, repair_tab_stop, resolve_next_stop,
        resolve_next_stop_in_registry, resolve_next_stop_with_policy, resolve_tab_stop,
        roving_stop,
    };

    fn sample_candidates() -> Vec<RovingCandidate> {
        vec![
            RovingCandidate::new("a", "dom-a", false, false),
            RovingCandidate::new("b", "dom-b", true, false),
            RovingCandidate::new("c", "dom-c", true, true),
            RovingCandidate::new("d", "dom-d", true, false),
        ]
    }

    #[test]
    fn resolve_tab_stop_follows_three_tier_priority_and_recovers_from_disabled_or_missing() {
        let candidates = sample_candidates();

        assert_eq!(
            resolve_tab_stop(Some("b"), &candidates),
            Some("b".to_string())
        );
        assert_eq!(resolve_tab_stop(None, &candidates), Some("c".to_string()));
        assert_eq!(
            resolve_tab_stop(Some("a"), &candidates),
            Some("c".to_string())
        );
        assert_eq!(
            resolve_tab_stop(Some("missing"), &candidates),
            Some("c".to_string())
        );

        let inactive_candidates = vec![
            RovingCandidate::new("a", "dom-a", false, true),
            RovingCandidate::new("b", "dom-b", true, false),
            RovingCandidate::new("d", "dom-d", true, false),
        ];
        assert_eq!(
            resolve_tab_stop(None, &inactive_candidates),
            Some("b".to_string())
        );

        let all_disabled = vec![RovingCandidate::new("a", "dom-a", false, true)];
        assert_eq!(resolve_tab_stop(Some("a"), &all_disabled), None);
        assert_eq!(resolve_tab_stop(None, &[]), None);
    }

    #[test]
    fn compute_tab_index_respects_focusable_and_enabled_opt_out() {
        let roving_on = RovingFocusConfig::new().with_enabled(true);
        assert_eq!(compute_tab_index(&roving_on, "b", true, Some("b")), 0);
        assert_eq!(compute_tab_index(&roving_on, "c", true, Some("b")), -1);
        assert_eq!(compute_tab_index(&roving_on, "b", false, Some("b")), -1);

        let roving_off = RovingFocusConfig::new().with_enabled(false);
        assert_eq!(compute_tab_index(&roving_off, "b", true, Some("c")), 0);
        assert_eq!(compute_tab_index(&roving_off, "c", true, Some("c")), 0);
        assert_eq!(compute_tab_index(&roving_off, "a", false, Some("c")), -1);
    }

    #[test]
    fn resolve_next_stop_supports_orientations_rtl_looping_clamping_and_boundaries() {
        let candidates = vec![
            RovingCandidate::new("1", "id-1", true, false),
            RovingCandidate::new("2", "id-2", false, false),
            RovingCandidate::new("3", "id-3", true, false),
            RovingCandidate::new("4", "id-4", true, false),
        ];

        let h_ltr = RovingFocusConfig::new()
            .with_orientation(Orientation::Horizontal)
            .with_direction(Direction::Ltr)
            .with_loop_focus(true);
        assert_eq!(
            resolve_next_stop(
                &h_ltr,
                &candidates,
                Some("1"),
                "ArrowRight",
                RovingModifiers::none()
            ),
            Some("3".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &h_ltr,
                &candidates,
                Some("1"),
                "ArrowLeft",
                RovingModifiers::none()
            ),
            Some("4".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &h_ltr,
                &candidates,
                Some("1"),
                "ArrowDown",
                RovingModifiers::none()
            ),
            None
        );

        let h_rtl = h_ltr.with_direction(Direction::Rtl);
        assert_eq!(
            resolve_next_stop(
                &h_rtl,
                &candidates,
                Some("1"),
                "ArrowLeft",
                RovingModifiers::none()
            ),
            Some("3".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &h_rtl,
                &candidates,
                Some("1"),
                "ArrowRight",
                RovingModifiers::none()
            ),
            Some("4".to_string())
        );

        let v_clamp = RovingFocusConfig::new()
            .with_orientation(Orientation::Vertical)
            .with_loop_focus(false);
        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("1"),
                "ArrowDown",
                RovingModifiers::none()
            ),
            Some("3".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("1"),
                "ArrowUp",
                RovingModifiers::none()
            ),
            None
        );
        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("4"),
                "ArrowDown",
                RovingModifiers::none()
            ),
            None
        );
        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("1"),
                "ArrowRight",
                RovingModifiers::none()
            ),
            None
        );

        let both_rtl = RovingFocusConfig::new()
            .with_orientation(Orientation::Both)
            .with_direction(Direction::Rtl)
            .with_loop_focus(true);
        assert_eq!(
            resolve_next_stop(
                &both_rtl,
                &candidates,
                Some("1"),
                "ArrowLeft",
                RovingModifiers::none()
            ),
            Some("3".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &both_rtl,
                &candidates,
                Some("1"),
                "ArrowDown",
                RovingModifiers::none()
            ),
            Some("3".to_string())
        );

        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("4"),
                "Home",
                RovingModifiers::none()
            ),
            Some("1".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("4"),
                "PageUp",
                RovingModifiers::none()
            ),
            Some("1".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("1"),
                "End",
                RovingModifiers::none()
            ),
            Some("4".to_string())
        );
        assert_eq!(
            resolve_next_stop(
                &v_clamp,
                &candidates,
                Some("1"),
                "PageDown",
                RovingModifiers::none()
            ),
            Some("4".to_string())
        );
    }

    #[test]
    fn resolve_next_stop_guards_modifiers_and_supports_modifier_policy_allowlist() {
        let candidates = sample_candidates();
        let config = RovingFocusConfig::new().with_loop_focus(true);

        for mods in [
            RovingModifiers::new(true, false, false, false),
            RovingModifiers::new(false, true, false, false),
            RovingModifiers::new(false, false, true, false),
            RovingModifiers::new(false, false, false, true),
        ] {
            assert_eq!(
                resolve_next_stop(&config, &candidates, Some("b"), "ArrowRight", mods),
                None
            );
        }

        let shift_allowed = ModifierPolicy::disallow_all().with_allow_shift(true);
        assert_eq!(
            resolve_next_stop_with_policy(
                &config,
                &candidates,
                Some("b"),
                "ArrowRight",
                RovingModifiers::new(false, false, false, true),
                shift_allowed,
            ),
            Some("c".to_string())
        );
        assert_eq!(
            resolve_next_stop_with_policy(
                &config,
                &candidates,
                Some("b"),
                "ArrowRight",
                RovingModifiers::new(false, true, false, true),
                shift_allowed,
            ),
            None
        );

        let disabled_cfg = config.with_enabled(false);
        assert_eq!(
            resolve_next_stop(
                &disabled_cfg,
                &candidates,
                Some("b"),
                "ArrowRight",
                RovingModifiers::none()
            ),
            None
        );

        assert!(is_navigation_key("PageUp"));
        assert!(is_navigation_key("PageDown"));
        assert!(!is_navigation_key("Enter"));
        assert!(is_navigation_key_for_orientation(
            Orientation::Both,
            "ArrowUp"
        ));
        assert!(is_navigation_key_for_orientation(
            Orientation::Both,
            "ArrowLeft"
        ));
    }

    #[test]
    fn candidates_from_registry_and_in_registry_navigation_stay_aligned() {
        let mut registry = CollectionRegistry::new();
        registry.register("a".to_string(), RovingItemMeta::new("dom-a", true, false));
        registry.register("b".to_string(), RovingItemMeta::new("dom-b", false, false));
        registry.register("c".to_string(), RovingItemMeta::new("dom-c", true, true));

        let candidates = candidates_from_registry(&registry);
        assert_eq!(candidates.len(), 3);
        assert_eq!(resolve_tab_stop(None, &candidates), Some("c".to_string()));

        let config = RovingFocusConfig::new().with_loop_focus(true);
        assert_eq!(
            resolve_next_stop_in_registry(
                &config,
                &registry,
                Some("a"),
                "ArrowRight",
                RovingModifiers::none(),
                |meta| meta.focusable,
            ),
            Some("c".to_string())
        );
    }

    #[test]
    fn roving_stop_priority_and_dynamic_tab_stop_repair_by_item_key() {
        let items = vec![
            RovingStopCandidate::new("a", false, true, true), // disabled but focusable + preferred
            RovingStopCandidate::new("b", true, true, false), // first enabled
            RovingStopCandidate::new("c", true, true, true),  // preferred enabled
            RovingStopCandidate::new("d", true, true, false),
        ];

        // 1. remembered (enabled & focusable) wins over preferred enabled.
        assert_eq!(roving_stop(Some("d"), &items), Some("d".to_string()));
        // 2. disabled remembered falls back to preferred enabled.
        assert_eq!(roving_stop(Some("a"), &items), Some("c".to_string()));
        // 3. missing remembered falls back to preferred enabled.
        assert_eq!(roving_stop(None, &items), Some("c".to_string()));

        // 4. without preferred enabled, picks first enabled.
        let no_preferred_enabled = vec![
            RovingStopCandidate::new("a", false, true, true),
            RovingStopCandidate::new("b", true, true, false),
            RovingStopCandidate::new("d", true, true, false),
        ];
        assert_eq!(
            roving_stop(None, &no_preferred_enabled),
            Some("b".to_string())
        );

        // 5. when all items are disabled, falls back to first focusable.
        let all_disabled_one_focusable = vec![
            RovingStopCandidate::new("a", false, false, false),
            RovingStopCandidate::new("b", false, true, false),
        ];
        assert_eq!(
            roving_stop(None, &all_disabled_one_focusable),
            Some("b".to_string())
        );

        // Dynamic tab-stop repair when active item is removed or disabled:
        let prev_keys: Vec<String> = ["k0", "k1", "k2", "k3"]
            .into_iter()
            .map(String::from)
            .collect();

        // Removing active "k1" repairs to next sibling "k2".
        let after_remove_mid = vec![
            RovingStopCandidate::new("k0", true, true, false),
            RovingStopCandidate::new("k2", true, true, false),
            RovingStopCandidate::new("k3", true, true, false),
        ];
        assert_eq!(
            repair_tab_stop(Some("k1"), &prev_keys, &after_remove_mid),
            Some("k2".to_string())
        );

        // Disabling active "k3" (last item) repairs backward to nearest enabled "k2".
        let after_disable_last = vec![
            RovingStopCandidate::new("k0", true, true, false),
            RovingStopCandidate::new("k1", true, true, false),
            RovingStopCandidate::new("k2", true, true, false),
            RovingStopCandidate::new("k3", false, true, false),
        ];
        assert_eq!(
            repair_tab_stop(Some("k3"), &prev_keys, &after_disable_last),
            Some("k2".to_string())
        );

        // Reordering keeps current item by key even when its index changes.
        let reordered = vec![
            RovingStopCandidate::new("k3", true, true, false),
            RovingStopCandidate::new("k1", true, true, false),
            RovingStopCandidate::new("k0", true, true, false),
        ];
        assert_eq!(
            repair_tab_stop(Some("k1"), &prev_keys, &reordered),
            Some("k1".to_string())
        );
    }

    #[test]
    fn grid_navigation_handles_rtl_uneven_rows_partial_last_row_leftward_fallback_and_escape() {
        // 4-column row 0, uneven 3-column row 1, partial last row 2 with trailing disabled cell:
        // Row 0: [a0, a1, a2, a3]
        // Row 1: [b0, b1(disabled), b2]
        // Row 2: [c0(enabled), c1(disabled)]
        let rows = vec![
            vec![
                GridCell::new("a0", true),
                GridCell::new("a1", true),
                GridCell::new("a2", true),
                GridCell::new("a3", true),
            ],
            vec![
                GridCell::new("b0", true),
                GridCell::new("b1", false),
                GridCell::new("b2", true),
            ],
            vec![GridCell::new("c0", true), GridCell::new("c1", false)],
        ];

        // LTR horizontal movement skips disabled b1.
        let ltr = GridNavigationConfig::new().with_dir(Direction::Ltr);
        assert_eq!(
            navigate_grid(&ltr, &rows, Some(&"b0"), RovingFocusKey::ArrowRight, RovingModifiers::none()),
            GridNavigationOutcome::Moved("b2")
        );

        // RTL horizontal inversion: ArrowLeft moves forward (a0 -> a1), ArrowRight moves backward (a1 -> a0).
        let rtl = GridNavigationConfig::new().with_dir(Direction::Rtl);
        let controller = RovingFocusController::new(Direction::Rtl);
        assert_eq!(
            controller.navigate_grid(&rtl, &rows, Some(&"a0"), RovingFocusKey::ArrowLeft, RovingModifiers::none()),
            GridNavigationOutcome::Moved("a1")
        );
        assert_eq!(
            controller.navigate_grid(&rtl, &rows, Some(&"a1"), RovingFocusKey::ArrowRight, RovingModifiers::none()),
            GridNavigationOutcome::Moved("a0")
        );

        // Uneven row: ArrowDown from a3 (col 3) into row 1 (len 3) clamps leftward to b2.
        assert_eq!(
            navigate_grid(&ltr, &rows, Some(&"a3"), RovingFocusKey::ArrowDown, RovingModifiers::none()),
            GridNavigationOutcome::Moved("b2")
        );

        // Partial last row leftward fallback past disabled cell:
        // ArrowDown from b2 (col 2) into row 2 ([c0(enabled), c1(disabled)]) skips disabled c1 -> lands on c0!
        assert_eq!(
            navigate_grid(&ltr, &rows, Some(&"b2"), RovingFocusKey::ArrowDown, RovingModifiers::none()),
            GridNavigationOutcome::Moved("c0")
        );

        // Flat helper builds partial last row cleanly and proves same leftward fallback.
        let flat_cells = vec![
            GridCell::new(0, true),
            GridCell::new(1, true),
            GridCell::new(2, true),
            GridCell::new(3, true),
            GridCell::new(4, true),
            GridCell::new(5, false),
            GridCell::new(6, false),
        ];
        let flat_rows = build_grid_rows(&flat_cells, 4);
        assert_eq!(flat_rows.len(), 2);
        assert_eq!(flat_rows[1].len(), 3);
        assert_eq!(
            navigate_grid(&ltr, &flat_rows, Some(&3), RovingFocusKey::ArrowDown, RovingModifiers::none()),
            GridNavigationOutcome::Moved(4)
        );

        // Boundary escape when allow_escape = true vs Blocked when false.
        let escape_cfg = GridNavigationConfig::new().with_allow_escape(true);
        assert_eq!(
            navigate_grid(&escape_cfg, &rows, Some(&"a0"), RovingFocusKey::ArrowUp, RovingModifiers::none()),
            GridNavigationOutcome::Escaped(RovingFocusKey::ArrowUp)
        );
        assert_eq!(
            navigate_grid(&ltr, &rows, Some(&"a0"), RovingFocusKey::ArrowUp, RovingModifiers::none()),
            GridNavigationOutcome::Blocked
        );
        assert_eq!(
            navigate_grid(&escape_cfg, &rows, Some(&"a3"), RovingFocusKey::ArrowRight, RovingModifiers::none()),
            GridNavigationOutcome::Escaped(RovingFocusKey::ArrowRight)
        );

        // Looping axes wrap cleanly without escaping.
        let looping_cfg = GridNavigationConfig::new()
            .with_loop_both(true)
            .with_allow_escape(true);
        assert_eq!(
            navigate_grid(&looping_cfg, &rows, Some(&"a0"), RovingFocusKey::ArrowUp, RovingModifiers::none()),
            GridNavigationOutcome::Moved("c0")
        );
        assert_eq!(
            navigate_grid(&looping_cfg, &rows, Some(&"a3"), RovingFocusKey::ArrowRight, RovingModifiers::none()),
            GridNavigationOutcome::Moved("a0")
        );
    }
}
