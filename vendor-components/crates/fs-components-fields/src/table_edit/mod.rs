//! The editable cell of a table (first user: `fs-data` T1, a Books table): one cell goes to edit mode in place, a commit says ONE typed
//! event, the host may refuse one cell, and an add-row row at the end asks for a new row.
//!
//! Pattern: State (`CellState`) + Strategy (`CellKind`: how a column shows, edits and reads its value) + Observer (`TableEvents`).
//! It lives here and not in `fs-components-lists` because the cell draws with the field components of this crate, and this crate
//! already depends on the lists (through the widgets): the other way round would be a cycle.

mod column;
mod event;
mod row;
mod state;
#[cfg(test)]
mod tests;
mod value;
mod view;

pub use column::{CellEditor, CellKind, EditColumn, MeasureCell, ReadOnlyCell, TextCell};
pub use event::{CellEdited, RowAddRequested, TableEvents};
pub use row::RowRef;
pub use state::{CellAt, CellState, Phase, Refusal};
pub use value::{CellValue, KindValue};
pub use view::{EditRow, EditableTable};
