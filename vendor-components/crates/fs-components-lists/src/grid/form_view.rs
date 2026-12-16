//! The grid as a [`FormView`] of the form `rows`: the same columns and cells as the table (read through the list binding, `ListBinding::legacy_rows`), walked cell by cell with the keys.
//!
//! A row is a record: it reports the choice to the page scope and sends `activate` and `menu` ([`ChoosingRows`]).
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, a [`Grid`] out); the keys of the host go on to [`Grid::press`].

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::{Key, KeyEvent};
use fs_components_core::row_commands::ChoosingRows;

use super::{Grid, Row};
use crate::list::ListBinding;
use crate::marked::Marked;
use crate::rows_form::rows_room;

/// The widget this view is (`widget` of the block `grid`).
pub const WIDGET: &str = "Grid";

unit_view! {
    /// The view of the block `grid`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let grid = make(&input, &ctx);
        Box::new(MountedGrid(Mutex::new((ctx, grid, input.rows))))
    }
}

/// The grid over `input`.
fn make(input: &FormInput, ctx: &DrawCtx) -> Grid {
    let legacy = ListBinding::legacy_rows(input, ctx);
    let cols = legacy.columns;
    let rows: Vec<Row> = legacy
        .rows
        .into_iter()
        .map(|(k, c)| Row::new(k, c))
        .collect();
    let marks = Marked::of(input, ctx);
    Grid::new(cols, &rows)
        .id("rows")
        .lead_room(marks.lead())
        .cells(Arc::new(marks))
        .rows_of(Arc::new(ChoosingRows::in_window(ctx)))
}

/// The grid `fresh` with the cursor of `old` on the same cell when that cell is still there (`Mounted::refresh`: a state the reader
/// made stays where it still makes sense); else the cursor starts at the top.
pub(crate) fn keep_cursor(old: &Grid, fresh: Grid) -> Grid {
    if let Some((row, col)) = old.cursor() {
        fresh.go_to(&row, &col);
    }
    fresh
}

/// The context, the grid and the records it shows; a rebuild shares the state of the grid, so the cursor stays.
struct MountedGrid(Mutex<(DrawCtx, Grid, Vec<FormRow>)>);

impl BlincMounted for MountedGrid {
    fn build(&self, width: f32, _height: f32) -> Div {
        let grid = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone();
        let count = grid.column_count();
        div()
            .w(width)
            .child(grid.fitted_to(rows_room(width, count)).build())
    }
}

impl Mounted for MountedGrid {
    fn refresh(&self, input: FormInput) {
        let (choosing, before) = {
            let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let fresh = make(&input, &held.0);
            held.1 = keep_cursor(&held.1, fresh);
            let before = std::mem::replace(&mut held.2, input.rows.clone());
            (ChoosingRows::in_window(&held.0), before)
        };
        // told outside the lock: whoever hears the choice may draw this grid at once
        choosing.drop_removed(&before, &input);
    }

    fn key(&self, key: Key) -> bool {
        let grid = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone();
        grid.press(KeyEvent::new(key))
    }
}
