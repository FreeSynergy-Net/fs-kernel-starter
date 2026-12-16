//! The label of a record with the mark of its actor beside it, for every list of the form `rows`.
//!
//! Pattern: Strategy (a [`CellView`] that answers only for the label cells of marked records; every other cell stays text).

use std::collections::HashMap;

use blinc_layout::div::Div;
use fs_components_core::actor_mark::{Mark, beside};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;

use crate::grid::{CellAt, CellView};
use crate::list_view::FIRST_CELL_MARK_ROOM;

/// The key of the column of the channel `label`.
pub(crate) const LABEL: &str = "label";

/// The marks of the records of an input, by row key.
pub(crate) struct Marked(HashMap<String, (String, Mark)>);

impl Marked {
    /// The marked records of `input`.
    pub(crate) fn of(input: &FormInput, ctx: &DrawCtx) -> Self {
        Self(
            input
                .rows
                .iter()
                .filter_map(|r| {
                    let label = r.label_in(LABEL, &*ctx.say);
                    Mark::of(r, ctx).map(|mark| (r.key.clone(), (label, mark)))
                })
                .collect(),
        )
    }

    /// What the label column keeps free for the marks (`0` where no record has one).
    pub(crate) fn lead(&self) -> f32 {
        if self.0.is_empty() {
            0.0
        } else {
            FIRST_CELL_MARK_ROOM
        }
    }

    /// The mark of the record `row`.
    pub(crate) fn mark(&self, row: &str) -> Option<&Mark> {
        self.0.get(row).map(|(_, mark)| mark)
    }
}

impl CellView for Marked {
    fn cell(&self, at: &CellAt<'_>) -> Option<Div> {
        let (label, mark) = self.0.get(at.row).filter(|_| at.col == LABEL)?;
        Some(beside(at.shown.unwrap_or(label), "fs-grid-cell-text", mark))
    }

    fn beside_words(&self, at: &CellAt<'_>) -> bool {
        at.col == LABEL && self.0.contains_key(at.row)
    }
}
