//! The visible window over the known items.
//!
//! Pattern: Value Object (state) – which items are drawn; it follows the keyboard and never jumps to an item that is not known.

use std::ops::Range;
use std::sync::{Mutex, PoisonError};

use fs_components_form::component::Room;

use crate::list_view::DEFAULT_ROW_HEIGHT;

/// Pattern: State – the first drawn item; the window keeps the current item in view.
#[derive(Default)]
pub(super) struct Window {
    first: Mutex<usize>,
}

impl Window {
    /// The positions to draw for `room`, out of `count` known items, with `current` (a position) in view.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub(super) fn range(&self, room: Room, count: usize, current: Option<usize>) -> Range<usize> {
        let rows = ((room.height.max(0.0) / DEFAULT_ROW_HEIGHT) as usize).max(1);
        let mut first = self.first.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = current {
            if at < *first {
                *first = at;
            } else if at >= *first + rows {
                *first = at + 1 - rows;
            }
        }
        *first = (*first).min(count.saturating_sub(rows));
        *first..(*first + rows).min(count)
    }
}
