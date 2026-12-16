//! The wrong keepers at the edges of the port: a `put` after a `remove`, a blank lock reason, a node that is not whole.
//!
//! Pattern: Strategy (each is one [`RecordsFault`]).

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;

use super::records_bench::RecordsFault;
use crate::profiles::{MemoryRecords, ProfileRecords};

type Done = Result<(), Refusal>;

/// A `put` of a name that has no current record forgets its earlier content.
#[derive(Default)]
pub(crate) struct PutAbsentClearsEarlier(Mutex<BTreeSet<String>>);

impl PutAbsentClearsEarlier {
    fn cleared(&self) -> MutexGuard<'_, BTreeSet<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl RecordsFault for PutAbsentClearsEarlier {
    fn earlier(&self, kept: &MemoryRecords, s: &str, name: &str) -> Result<Option<Node>, Refusal> {
        let gone = self.cleared().contains(&format!("{s}/{name}"));
        Ok(kept.earlier(s, name)?.filter(|_| !gone))
    }

    fn put(&self, kept: &MemoryRecords, subject: &str, profile: Node) -> Done {
        let at = format!("{subject}/{}", profile.id);
        if kept.list(subject)?.iter().any(|n| n.id == profile.id) {
            self.cleared().remove(&at);
        } else {
            self.cleared().insert(at);
        }
        kept.put(subject, profile)
    }

    fn remove(&self, kept: &MemoryRecords, subject: &str, name: &str) -> Done {
        if kept.list(subject)?.iter().any(|n| n.id == name) {
            self.cleared().remove(&format!("{subject}/{name}"));
        }
        kept.remove(subject, name)
    }
}

/// A blank reason is answered with "done" instead of being refused.
pub(crate) struct BlankReasonAccepted;

impl RecordsFault for BlankReasonAccepted {
    fn set_lock(&self, kept: &MemoryRecords, s: &str, name: &str, reason: Option<&str>) -> Done {
        if reason.is_some_and(|r| r.trim().is_empty()) {
            return Ok(());
        }
        kept.set_lock(s, name, reason)
    }
}

/// Keeps a node without its `hidden` and `more`, and says "done".
pub(crate) struct PartStripped;

impl RecordsFault for PartStripped {
    fn put(&self, kept: &MemoryRecords, subject: &str, mut profile: Node) -> Done {
        profile.hidden.clear();
        profile.more.clear();
        kept.put(subject, profile)
    }
}
