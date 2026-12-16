//! The state of one cell.
//!
//! Pattern: State — display, edit; a refusal rides along until the next edit begins.

use fs_types::{PartName, RecordIssue, RecordProblem, Revision};

use super::{CellEdited, CellValue, RowRef};

/// Where a cell is: its row, its field and the revision the row has now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellAt {
    /// The row.
    pub row: RowRef,
    /// The field of the column.
    pub field: PartName,
    /// The revision of the row now.
    pub revision: Revision,
}

/// Display or edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Read (`Mode::Display`).
    Display,
    /// Typed into (`Mode::Input`).
    Edit,
}

/// The host's refusal of one cell, shown as a text object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal(RecordIssue);

impl Refusal {
    /// The text object key the cell shows: `table.refusal.<problem>`; the host's catalog says the sentence (the field is its parameter).
    pub fn key(&self) -> String {
        let code = match self.0.problem {
            RecordProblem::UnknownField => "unknown-field",
            RecordProblem::Missing => "missing",
            RecordProblem::NotMultiple => "not-multiple",
            RecordProblem::Value(_) => "value",
            RecordProblem::WrongType => "wrong-type",
            RecordProblem::NestedPath => "nested-path",
            RecordProblem::ReadOnly => "read-only",
            RecordProblem::DuplicatePath => "duplicate-path",
            _ => "other",
        };
        format!("table.refusal.{code}")
    }

    /// The finding.
    pub fn issue(&self) -> &RecordIssue {
        &self.0
    }
}

/// One cell: its phase and the refusal it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellState {
    phase: Phase,
    refusal: Option<Refusal>,
    editable: bool,
}

impl CellState {
    /// A cell in display; a read-only one never goes to edit.
    pub fn new(editable: bool) -> Self {
        Self {
            phase: Phase::Display,
            refusal: None,
            editable,
        }
    }

    /// Where it is.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The refusal shown now.
    pub fn refusal(&self) -> Option<&Refusal> {
        self.refusal.as_ref()
    }

    /// Go to edit; the old refusal goes. `false` for a read-only cell.
    pub fn begin_edit(&mut self) -> bool {
        if !self.editable {
            return false;
        }
        self.phase = Phase::Edit;
        self.refusal = None;
        true
    }

    /// Enter: back to display and the event; `None` when the cell was not in edit.
    pub fn commit(&mut self, at: &CellAt, value: CellValue) -> Option<CellEdited> {
        if self.phase != Phase::Edit {
            return None;
        }
        self.phase = Phase::Display;
        Some(CellEdited {
            row: at.row,
            field: at.field.clone(),
            value,
            expect: at.revision,
        })
    }

    /// Esc: back to display, nothing said.
    pub fn cancel(&mut self) {
        self.phase = Phase::Display;
    }

    /// The host refused this cell: show it (until the next edit). A finding for another field is not this cell's.
    pub fn refuse(&mut self, field: &PartName, issue: RecordIssue) -> bool {
        if issue.field != field.to_string() {
            return false;
        }
        self.refusal = Some(Refusal(issue));
        true
    }
}
