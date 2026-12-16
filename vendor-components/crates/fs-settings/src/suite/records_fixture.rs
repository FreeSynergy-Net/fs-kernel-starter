//! What the rules of the suite `profile-records` need: a fresh implementation of the port, and a person who writes.
//!
//! Pattern: Strategy (supplied by the provider under test: [`super::RecordsBench`] for [`crate::MemoryRecords`], the database
//! adapter of the module `fs-setting`).

use std::sync::Arc;

use fs_interfaces::module::Context;

use crate::profiles::ProfileRecords;

/// A provider of record keepers for the rules of [`super::ProfileRecordsSuite`].
pub trait ProfileRecordsFixture {
    /// A fresh, empty keeper (each rule starts here).
    fn fresh(&mut self) -> Arc<dyn ProfileRecords>;

    /// The context of a person at a connection, without a run (rules 8 to 10 write as them). Made by the provider's test
    /// code: only the owner of a connection builds a context, never this library.
    fn person(&self) -> Context;
}
