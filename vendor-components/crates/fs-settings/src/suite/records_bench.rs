//! The provider of the suite `profile-records` for [`MemoryRecords`], with a place for one fault (the mutants).
//!
//! Pattern: Decorator (a keeper whose every call goes through a [`RecordsFault`]) + Strategy (the fault; the sound one
//! passes everything on).

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::sync::Arc;

use fs_interfaces::module::{Context, Refusal};
use fs_interfaces::object::Node;

use super::records_fixture::ProfileRecordsFixture;
use crate::profiles::{MemoryRecords, ProfileRecords};

/// Strategy: how a keeper goes wrong. Every method passes on unless a fault overrides it.
pub(crate) trait RecordsFault: Send + Sync {
    fn list(&self, kept: &MemoryRecords, subject: &str) -> Result<Vec<Node>, Refusal> {
        kept.list(subject)
    }

    fn earlier(&self, kept: &MemoryRecords, s: &str, name: &str) -> Result<Option<Node>, Refusal> {
        kept.earlier(s, name)
    }

    fn put(&self, kept: &MemoryRecords, subject: &str, profile: Node) -> Result<(), Refusal> {
        kept.put(subject, profile)
    }

    fn remove(&self, kept: &MemoryRecords, subject: &str, name: &str) -> Result<(), Refusal> {
        kept.remove(subject, name)
    }

    fn lock_of(
        &self,
        kept: &MemoryRecords,
        s: &str,
        name: &str,
    ) -> Result<Option<String>, Refusal> {
        kept.lock_of(s, name)
    }

    fn set_lock(
        &self,
        kept: &MemoryRecords,
        subject: &str,
        name: &str,
        reason: Option<&str>,
    ) -> Result<(), Refusal> {
        kept.set_lock(subject, name, reason)
    }
}

struct Sound;

impl RecordsFault for Sound {}

struct Faulty {
    kept: MemoryRecords,
    fault: Arc<dyn RecordsFault>,
}

impl ProfileRecords for Faulty {
    fn list(&self, subject: &str) -> Result<Vec<Node>, Refusal> {
        self.fault.list(&self.kept, subject)
    }

    fn earlier(&self, subject: &str, name: &str) -> Result<Option<Node>, Refusal> {
        self.fault.earlier(&self.kept, subject, name)
    }

    fn put(&self, subject: &str, profile: Node) -> Result<(), Refusal> {
        self.fault.put(&self.kept, subject, profile)
    }

    fn remove(&self, subject: &str, name: &str) -> Result<(), Refusal> {
        self.fault.remove(&self.kept, subject, name)
    }

    fn lock_of(&self, subject: &str, name: &str) -> Result<Option<String>, Refusal> {
        self.fault.lock_of(&self.kept, subject, name)
    }

    fn set_lock(&self, subject: &str, name: &str, reason: Option<&str>) -> Result<(), Refusal> {
        self.fault.set_lock(&self.kept, subject, name, reason)
    }
}

/// The reference run of [`super::ProfileRecordsSuite`]: [`MemoryRecords`].
pub struct RecordsBench {
    person: Context,
    fault: Arc<dyn RecordsFault>,
}

impl RecordsBench {
    /// A sound bench writing as `person` (see [`ProfileRecordsFixture::person`]).
    #[must_use]
    pub fn new(person: Context) -> Self {
        Self {
            person,
            fault: Arc::new(Sound),
        }
    }

    pub(crate) fn set_fault(&mut self, fault: Arc<dyn RecordsFault>) {
        self.fault = fault;
    }
}

impl ProfileRecordsFixture for RecordsBench {
    fn person(&self) -> Context {
        self.person.clone()
    }

    fn fresh(&mut self) -> Arc<dyn ProfileRecords> {
        Arc::new(Faulty {
            kept: MemoryRecords::default(),
            fault: self.fault.clone(),
        })
    }
}
