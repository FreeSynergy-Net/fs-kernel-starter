//! The identity of a row.
//!
//! Pattern: Value Object — opaque; the table never looks inside, it hands it back with every event.

use fs_types::ObjectId;

/// Which row: the id of the record the row shows (an `ObjectId` of `fs-types`), never a position or a bare string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RowRef(ObjectId);

impl RowRef {
    /// The row of this record.
    pub fn of(record: ObjectId) -> Self {
        Self(record)
    }

    /// The record it is.
    pub fn record(&self) -> ObjectId {
        self.0
    }
}
