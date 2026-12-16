//! The old row source as a source of pages.
//!
//! Pattern: Adapter – a [`RowSource`] (index and count, as the list view asks it) behind [`PageSource`] (cursor and next, as
//! `Paging` asks it). Only the KEYS of the rows are carried over: the values reach the list through the host's model.

use fs_components_form::capability::PageSource;
use fs_components_form::component::ItemKey;
use fs_types::{Page, PageCursor};

use super::keys::item_key;
use crate::list_view::RowSource;
use std::sync::Arc;

/// Pattern: Adapter – pages of keys out of a [`RowSource`]. The cursor is the index of the first row of the next page, written
/// as text and read only here. A row whose key is neither an IRI nor a word is not an item and is left out.
pub struct RowPages {
    source: Arc<dyn RowSource>,
    length: usize,
}

impl RowPages {
    /// Pages of `length` rows (a page is never empty-sized: at least one row).
    #[must_use]
    pub fn new(source: Arc<dyn RowSource>, length: usize) -> Self {
        Self {
            source,
            length: length.max(1),
        }
    }
}

impl PageSource for RowPages {
    fn page(&self, from: Option<&PageCursor>) -> Page<ItemKey> {
        let first = from.and_then(|c| c.0.parse::<usize>().ok()).unwrap_or(0);
        let rows = self.source.rows(first, self.length).unwrap_or_default();
        let end = first + rows.len();
        let more = !rows.is_empty() && end < self.source.count();
        Page {
            items: rows.iter().filter_map(|row| item_key(&row.key)).collect(),
            next: more.then(|| PageCursor(end.to_string())),
        }
    }
}

/// Pattern: Null Object – no source: one empty last page.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPages;

impl PageSource for NoPages {
    fn page(&self, _from: Option<&PageCursor>) -> Page<ItemKey> {
        Page {
            items: Vec::new(),
            next: None,
        }
    }
}
