//! What one read of a module gave: the records, the levels the service said, and whether it said it waits for its owner.
//!
//! Pattern: Value Object (the three answers of one read, handed on together).

use fs_forms_run::FormRecords;

use super::level::Levels;
use super::standing::Standing;

/// The result of one read over the handle of a part.
pub(super) struct Fetched {
    pub records: FormRecords,
    pub levels: Levels,
    /// `WaitingForOwner` when a page carried the notice `not-set-up-yet`; the records are then the empty ones the door sent.
    pub standing: Standing,
}
