//! The model every list kind starts from.
//!
//! Pattern: Value Object – the parts that are shown and the items that are known, in order. How many there are in all is NOT
//! said here: [`Paging::total`](fs_components_form::capability::Paging::total) is the one truth (advisor R2).

use fs_components_form::capability::{Listed, Listing};
use fs_components_form::component::ItemKey;

use super::{ListItem, ListProblem, ListShaped, PartSpec};

/// Pattern: Value Object – the model of every list kind: which parts are shown (`parts`) and the items the host has told so far
/// (`items`, with their values). The keys of the items are what the list KNOWS (they feed the `Listing`, so `Selection`); which
/// of them are drawn is the window of the list kind, not a property of the model (D3).
#[derive(Clone, Debug, Default)]
pub struct ListModel {
    parts: Vec<PartSpec>,
    items: Vec<ListItem>,
}

impl ListModel {
    /// A model of `items`, in order, showing `parts`.
    ///
    /// # Errors
    /// [`ListProblem::DuplicateKey`] when two items carry one key: a key names ONE item, the selection and the window go by it.
    pub fn new(parts: Vec<PartSpec>, items: Vec<ListItem>) -> Result<Self, ListProblem> {
        let mut seen = std::collections::HashSet::new();
        if let Some(twice) = items.iter().find(|item| !seen.insert(item.key())) {
            return Err(ListProblem::DuplicateKey(twice.key().clone()));
        }
        Ok(Self { parts, items })
    }

    /// The parts that are shown, in order.
    #[must_use]
    pub fn parts(&self) -> &[PartSpec] {
        &self.parts
    }

    /// The known items, in order.
    #[must_use]
    pub fn items(&self) -> &[ListItem] {
        &self.items
    }

    /// The keys of the known items, in order.
    #[must_use]
    pub fn keys(&self) -> Vec<ItemKey> {
        self.items.iter().map(|item| item.key().clone()).collect()
    }

    /// The item with this key, if it is known (a linear search: an index for big windows is card N1).
    #[must_use]
    pub fn item(&self, key: &ItemKey) -> Option<&ListItem> {
        self.items.iter().find(|item| item.key() == key)
    }
}

impl Listed for ListModel {
    fn listing(&self) -> Listing {
        Listing::new(self.keys())
    }
}

impl ListShaped for ListModel {
    fn list(&self) -> &ListModel {
        self
    }
}
