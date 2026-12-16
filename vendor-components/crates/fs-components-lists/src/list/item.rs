//! One item of a list.
//!
//! Pattern: Value Object – the key and the value of one item.

use fs_components_form::component::{ItemKey, ShownValue};

/// Pattern: Value Object – one item of a list: its key and its value (a whole; its parts are drawn by the primitives the catalog
/// chooses, never by the list).
#[derive(Clone, Debug)]
pub struct ListItem {
    key: ItemKey,
    value: ShownValue,
}

impl ListItem {
    /// The item `key` showing `value`.
    #[must_use]
    pub fn new(key: ItemKey, value: ShownValue) -> Self {
        Self { key, value }
    }

    /// Its identity.
    #[must_use]
    pub fn key(&self) -> &ItemKey {
        &self.key
    }

    /// What it shows.
    #[must_use]
    pub fn value(&self) -> &ShownValue {
        &self.value
    }
}
