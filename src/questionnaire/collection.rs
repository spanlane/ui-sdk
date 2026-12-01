use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};

use super::types::{QuestionnaireItemDefinition, QuestionnaireShortcutMode};

/// Indexed collection of questionnaire item definitions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireCollection {
    items: Vec<QuestionnaireItemDefinition>,
    enabled_indices: Vec<usize>,
    index_by_name: BTreeMap<String, usize>,
}

impl QuestionnaireCollection {
    pub fn new(items: Vec<QuestionnaireItemDefinition>) -> Self {
        let mut enabled_indices = Vec::new();
        let mut index_by_name = BTreeMap::new();

        for (index, item) in items.iter().enumerate() {
            index_by_name.insert(item.name.clone(), index);
            if !item.disabled {
                enabled_indices.push(index);
            }
        }

        Self {
            items,
            enabled_indices,
            index_by_name,
        }
    }

    pub fn items(&self) -> &[QuestionnaireItemDefinition] {
        &self.items
    }

    pub fn enabled_items(&self) -> Vec<&QuestionnaireItemDefinition> {
        self.enabled_indices
            .iter()
            .filter_map(|&idx| self.items.get(idx))
            .collect()
    }

    pub fn enabled_item_names(&self) -> Vec<&str> {
        self.enabled_indices
            .iter()
            .filter_map(|&idx| self.items.get(idx).map(|item| item.name.as_str()))
            .collect()
    }

    pub fn item_by_name(&self, name: &str) -> Option<&QuestionnaireItemDefinition> {
        let &index = self.index_by_name.get(name)?;
        self.items.get(index)
    }

    pub fn enabled_index_of(&self, name: &str) -> Option<usize> {
        self.enabled_indices
            .iter()
            .position(|&idx| self.items[idx].name == name)
    }

    pub fn enabled_item_at(&self, enabled_index: usize) -> Option<&QuestionnaireItemDefinition> {
        let &item_idx = self.enabled_indices.get(enabled_index)?;
        self.items.get(item_idx)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn enabled_len(&self) -> usize {
        self.enabled_indices.len()
    }
}

/// Resolves the initial active item name: uses `default_item` if it identifies
/// an enabled item in `collection`, otherwise falls back to the first enabled
/// item's name.
pub fn initial_item_name(
    collection: &QuestionnaireCollection,
    default_item: Option<&str>,
) -> Option<String> {
    if let Some(default_name) = default_item {
        if let Some(item) = collection.item_by_name(default_name) {
            if !item.disabled {
                return Some(item.name.clone());
            }
        }
    }

    collection
        .enabled_item_at(0)
        .map(|item| item.name.clone())
}

/// Returns the ordered list of shortcut labels for `mode` (`A..=Z` or `1..=9`).
pub fn shortcut_keys(mode: QuestionnaireShortcutMode) -> Vec<String> {
    match mode {
        QuestionnaireShortcutMode::Letters => (b'A'..=b'Z')
            .map(|byte| (byte as char).to_string())
            .collect(),
        QuestionnaireShortcutMode::Numbers => (b'1'..=b'9')
            .map(|byte| (byte as char).to_string())
            .collect(),
    }
}

/// Normalizes a pressed character to a valid shortcut label for `mode`, or
/// returns `None` if it is not a valid shortcut key in that mode.
pub fn shortcut_from_char(ch: char, mode: QuestionnaireShortcutMode) -> Option<String> {
    match mode {
        QuestionnaireShortcutMode::Letters => {
            if ch.is_ascii_alphabetic() {
                Some(ch.to_ascii_uppercase().to_string())
            } else {
                None
            }
        }
        QuestionnaireShortcutMode::Numbers => {
            if ('1'..='9').contains(&ch) {
                Some(ch.to_string())
            } else {
                None
            }
        }
    }
}

/// Deterministically maps enabled choice values to shortcut keys (`A..=Z` or
/// `1..=9`), skipping disabled choices.
pub fn shortcut_by_choice_value(
    item: &QuestionnaireItemDefinition,
    shortcuts: Option<QuestionnaireShortcutMode>,
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Some(mode) = shortcuts else {
        return map;
    };

    let keys = shortcut_keys(mode);
    let mut shortcut_index = 0usize;

    for choice in &item.choices {
        if choice.disabled {
            continue;
        }
        let Some(key) = keys.get(shortcut_index) else {
            break;
        };
        map.insert(choice.value.clone(), key.clone());
        shortcut_index += 1;
    }

    map
}

/// Formats the `aria-keyshortcuts` value for an answer control from its optional
/// shortcut label and whether confirming with `Enter` is currently active.
pub fn answer_key_shortcuts(shortcut: Option<&str>, filled: bool) -> Option<String> {
    match (shortcut.filter(|s| !s.is_empty()), filled) {
        (Some(key), true) => {
            let mut out = String::with_capacity(key.len() + 6);
            out.push_str(key);
            out.push_str(" Enter");
            Some(out)
        }
        (Some(key), false) => Some(String::from(key)),
        (None, true) => Some(String::from("Enter")),
        (None, false) => None,
    }
}
