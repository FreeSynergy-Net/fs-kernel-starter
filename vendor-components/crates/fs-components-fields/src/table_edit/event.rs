//! The two events of an editable table.
//!
//! Pattern: Observer — the table tells, the host decides; nothing is stored here.

use fs_types::{PartName, Revision};

use super::{CellValue, RowRef};

/// One cell was edited and committed (Enter). `expect` is the revision of the row the edit started from, so the host can compare and set.
#[derive(Clone, Debug, PartialEq)]
pub struct CellEdited {
    /// The row.
    pub row: RowRef,
    /// The column's field.
    pub field: PartName,
    /// The new value, typed as the column.
    pub value: CellValue,
    /// The row's revision when the edit began.
    pub expect: Revision,
}

/// The add-row row was used. It carries no values: the host adds an empty or default record and refuses per field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowAddRequested;

/// Who is told.
pub trait TableEvents: Send + Sync {
    /// A cell was committed.
    fn cell_edited(&self, event: CellEdited);
    /// A new row is asked for.
    fn row_add_requested(&self, event: RowAddRequested);
}
