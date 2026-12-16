//! The editable table: columns, rows, the state of every cell, the events out.
//!
//! Pattern: Mediator over the cells (the table owns every [`CellState`] and editor; a cell never talks to the host itself) + Adapter
//! over `fs-components-widgets` (`Live` redraws, `Key` names Enter and Esc). The table classes (`fs-table*`) are the read-only table's.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_widgets::keys::Key;
use fs_components_widgets::live::Live;
use fs_types::{RecordIssue, Revision};

use super::{
    CellAt, CellEditor, CellState, CellValue, EditColumn, Phase, RowAddRequested, RowRef,
    TableEvents,
};
use crate::view::{Look, Say};

/// One row: who it is, the revision it has now, a value per column (`None`: empty).
#[derive(Clone, Debug)]
pub struct EditRow {
    /// The row.
    pub row: RowRef,
    /// Its revision now.
    pub revision: Revision,
    /// One value per column.
    pub cells: Vec<Option<CellValue>>,
}

struct Inner {
    columns: Vec<EditColumn>,
    rows: Vec<EditRow>,
    states: BTreeMap<(RowRef, usize), CellState>,
    editors: BTreeMap<(RowRef, usize), Arc<dyn CellEditor>>,
}

/// A table whose cells are edited in place.
#[derive(Clone)]
pub struct EditableTable {
    inner: Arc<Mutex<Inner>>,
    events: Arc<dyn TableEvents>,
    look: Look,
    say: Arc<dyn Say>,
    live: Live,
}

impl EditableTable {
    /// A table of these columns and rows; `events` is told what happens.
    pub fn new(
        columns: Vec<EditColumn>,
        rows: Vec<EditRow>,
        events: Arc<dyn TableEvents>,
        look: Look,
        say: Arc<dyn Say>,
    ) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                columns,
                rows,
                states: BTreeMap::new(),
                editors: BTreeMap::new(),
            })),
            events,
            look,
            say,
            live: Live::new(),
        }
    }

    fn with<R>(&self, f: impl FnOnce(&mut Inner) -> R) -> R {
        f(&mut self.inner.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The phase of a cell.
    pub fn phase(&self, row: RowRef, column: usize) -> Phase {
        self.with(|i| {
            i.states
                .get(&(row, column))
                .map_or(Phase::Display, CellState::phase)
        })
    }

    /// The text object key of the refusal a cell shows.
    pub fn refusal_key(&self, row: RowRef, column: usize) -> Option<String> {
        self.with(|i| {
            i.states
                .get(&(row, column))
                .and_then(|s| s.refusal().map(super::Refusal::key))
        })
    }

    /// The cell goes to edit (`Mode::Input`); `false` for a read-only or unknown cell.
    pub fn begin_edit(&self, row: RowRef, column: usize) -> bool {
        let began = self.with(|i| {
            let Some(col) = i.columns.get(column) else {
                return false;
            };
            let Some(r) = i.rows.iter().find(|r| r.row == row) else {
                return false;
            };
            let state = i
                .states
                .entry((row, column))
                .or_insert_with(|| CellState::new(col.kind.editable()));
            if !state.begin_edit() {
                return false;
            }
            let editor = col.kind.editor(
                r.cells.get(column).and_then(Option::as_ref),
                self.look,
                Arc::clone(&self.say),
            );
            i.editors.insert((row, column), editor);
            true
        });
        self.live.refresh_now();
        began
    }

    /// Enter: read the input; a good value is told as ONE `CellEdited`. A cell with nothing typed or a wrong part stays in edit.
    pub fn commit(&self, row: RowRef, column: usize) -> bool {
        let sent = self.with(|i| {
            let editor = i.editors.get(&(row, column))?;
            let Ok(Some(value)) = editor.read() else {
                return None;
            };
            let revision = i.rows.iter().find(|r| r.row == row)?.revision;
            let field = i.columns.get(column)?.field.clone();
            let event = i.states.get_mut(&(row, column))?.commit(
                &CellAt {
                    row,
                    field,
                    revision,
                },
                value,
            )?;
            i.editors.remove(&(row, column));
            Some(event)
        });
        let done = sent.is_some();
        if let Some(event) = sent {
            self.events.cell_edited(event);
        }
        self.live.refresh_now();
        done
    }

    /// Esc: back to display, nothing told.
    pub fn cancel(&self, row: RowRef, column: usize) {
        self.with(|i| {
            if let Some(s) = i.states.get_mut(&(row, column)) {
                s.cancel();
            }
            i.editors.remove(&(row, column));
        });
        self.live.refresh_now();
    }

    /// The host refused a cell of `row`: it shows the refusal until the next edit. `false` when no column has that field.
    pub fn refuse(&self, row: RowRef, issue: &RecordIssue) -> bool {
        let shown = self.with(|i| {
            let Some(column) = i
                .columns
                .iter()
                .position(|c| c.field.to_string() == issue.field)
            else {
                return false;
            };
            let col = &i.columns[column];
            i.states
                .entry((row, column))
                .or_insert_with(|| CellState::new(col.kind.editable()))
                .refuse(&col.field, issue.clone())
        });
        self.live.refresh_now();
        shown
    }

    /// The add-row row was used.
    pub fn add_row(&self) {
        self.events.row_add_requested(RowAddRequested);
    }

    /// The new rows from the host (after an edit or an add); open edits of rows that are gone are dropped.
    pub fn set_rows(&self, rows: Vec<EditRow>) {
        self.with(|i| {
            i.states
                .retain(|(r, _), _| rows.iter().any(|x| x.row == *r));
            i.editors
                .retain(|(r, _), _| rows.iter().any(|x| x.row == *r));
            i.rows = rows;
        });
        self.live.refresh_now();
    }

    /// The table, to place in a layout.
    pub fn build(&self) -> Div {
        let table = self.clone();
        self.live.view("editable-table", move || table.draw())
    }

    fn draw(&self) -> Div {
        let (s, pal) = (self.look.style, self.look.palette());
        let mut root = div().class("fs-table").attr("role", "table");
        let (columns, rows) = self.with(|i| (i.columns.clone(), i.rows.clone()));
        let mut head = div().class("fs-table-head").attr("role", "row");
        for col in &columns {
            head = head.child(
                div()
                    .class("fs-table-cell")
                    .attr("role", "columnheader")
                    .child(
                        self.look
                            .text(self.say.say(&col.label), s.text.caption, pal.text_weak),
                    ),
            );
        }
        root = root.child(div().attr("role", "rowgroup").child(head));
        let mut body = div().attr("role", "rowgroup").flex_col();
        for row in &rows {
            let mut line = div().class("fs-table-row").attr("role", "row");
            for (c, col) in columns.iter().enumerate() {
                line = line.child(self.cell(row, c, col));
            }
            body = body.child(line);
        }
        let add = self.clone();
        body = body.child(
            div()
                .class("fs-table-row")
                .attr("role", "row")
                .on_click(move |_| add.add_row())
                .child(
                    self.look
                        .text(self.say.say("table.add-row"), s.text.body, pal.text_weak),
                ),
        );
        root.child(body)
    }

    fn cell(&self, row: &EditRow, c: usize, col: &EditColumn) -> Div {
        let (s, pal) = (self.look.style, self.look.palette());
        let value = row.cells.get(c).and_then(Option::as_ref);
        let (phase, refusal) = (self.phase(row.row, c), self.refusal_key(row.row, c));
        let mut frame = div().class("fs-table-cell").attr("role", "cell");
        let editor = self.with(|i| i.editors.get(&(row.row, c)).cloned());
        if let (Phase::Edit, Some(editor)) = (phase, editor) {
            let (on_key, at) = (self.clone(), row.row);
            return frame
                .on_key_down(move |ctx| match Key::from_code(ctx.key_code) {
                    Key::Enter => {
                        on_key.commit(at, c);
                    }
                    Key::Escape => on_key.cancel(at, c),
                    _ => {}
                })
                .child(editor.build());
        }
        let (open, at) = (self.clone(), row.row);
        frame = frame
            .on_click(move |_| {
                open.begin_edit(at, c);
            })
            .child(col.kind.show(value, &self.look, self.say.as_ref()));
        if let Some(key) = refusal {
            frame = frame.child(
                self.look
                    .text(self.say.say(&key), s.text.caption, pal.text_weak),
            );
        }
        frame
    }
}
