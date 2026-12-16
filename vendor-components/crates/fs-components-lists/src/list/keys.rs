//! The key of an item, read once at the edge.
//!
//! Pattern: Factory (parse, don't validate) – the one place that turns the text key of a row into an [`ItemKey`].

use fs_components_form::component::ItemKey;
use fs_types::{BasicValue, Choice, Reference};

/// The key of a row as an item: an IRI is a record, a word is a choice; anything else is no item.
pub(super) fn item_key(text: &str) -> Option<ItemKey> {
    Reference::parse(text)
        .ok()
        .map(ItemKey::Record)
        .or_else(|| {
            Choice::pick(text, &[text.to_owned()])
                .ok()
                .map(ItemKey::Choice)
        })
}
