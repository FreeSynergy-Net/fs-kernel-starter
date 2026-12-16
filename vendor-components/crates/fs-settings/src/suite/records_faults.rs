//! The wrong keepers of the bench mutants, one object per mistake an adapter could make.
//!
//! Pattern: Strategy (each is one [`RecordsFault`]).

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::sync::atomic::{AtomicUsize, Ordering};

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::Node;

use super::records_bench::RecordsFault;
use crate::profiles::{MemoryRecords, ProfileRecords};

type Done = Result<(), Refusal>;

/// Keeps one level of children only.
pub(crate) struct TreeCut;

impl RecordsFault for TreeCut {
    fn put(&self, kept: &MemoryRecords, subject: &str, mut profile: Node) -> Done {
        profile.children.iter_mut().for_each(|c| c.children.clear());
        kept.put(subject, profile)
    }
}

/// Gives the values back sorted by path.
pub(crate) struct ValuesSorted;

impl RecordsFault for ValuesSorted {
    fn put(&self, kept: &MemoryRecords, subject: &str, mut profile: Node) -> Done {
        profile.values.sort_by(|a, b| a.path.cmp(&b.path));
        kept.put(subject, profile)
    }
}

/// One shelf for all subjects.
pub(crate) struct SubjectsShared;

const ONE: &str = "";

impl RecordsFault for SubjectsShared {
    fn list(&self, kept: &MemoryRecords, _: &str) -> Result<Vec<Node>, Refusal> {
        kept.list(ONE)
    }
    fn earlier(&self, kept: &MemoryRecords, _: &str, name: &str) -> Result<Option<Node>, Refusal> {
        kept.earlier(ONE, name)
    }
    fn put(&self, kept: &MemoryRecords, _: &str, profile: Node) -> Done {
        kept.put(ONE, profile)
    }
    fn remove(&self, kept: &MemoryRecords, _: &str, name: &str) -> Done {
        kept.remove(ONE, name)
    }
    fn lock_of(
        &self,
        kept: &MemoryRecords,
        _: &str,
        name: &str,
    ) -> Result<Option<String>, Refusal> {
        kept.lock_of(ONE, name)
    }
    fn set_lock(&self, kept: &MemoryRecords, _: &str, name: &str, reason: Option<&str>) -> Done {
        kept.set_lock(ONE, name, reason)
    }
}

/// A `put` replaces a record whose name differs in case only (a case-blind key).
pub(crate) struct NamesFolded;

impl RecordsFault for NamesFolded {
    fn put(&self, kept: &MemoryRecords, subject: &str, profile: Node) -> Done {
        let name = profile.id.to_lowercase();
        for other in kept.list(subject)? {
            if other.id != profile.id && other.id.to_lowercase() == name {
                kept.remove(subject, &other.id)?;
            }
        }
        kept.put(subject, profile)
    }
}

/// Without an earlier content it answers with the current one.
pub(crate) struct EarlierIsNow;

impl RecordsFault for EarlierIsNow {
    fn earlier(&self, kept: &MemoryRecords, s: &str, name: &str) -> Result<Option<Node>, Refusal> {
        let now = kept.list(s)?.into_iter().find(|n| n.id == name);
        Ok(kept.earlier(s, name)?.or(now))
    }
}

/// Keeps no earlier content.
pub(crate) struct EarlierLost;

impl RecordsFault for EarlierLost {
    fn earlier(&self, _: &MemoryRecords, _: &str, _: &str) -> Result<Option<Node>, Refusal> {
        Ok(None)
    }
}

/// The first earlier content stays for ever.
#[derive(Default)]
pub(crate) struct EarlierSticks(std::sync::Mutex<std::collections::BTreeMap<String, Node>>);

impl RecordsFault for EarlierSticks {
    fn earlier(&self, kept: &MemoryRecords, s: &str, name: &str) -> Result<Option<Node>, Refusal> {
        let Some(now) = kept.earlier(s, name)? else {
            return Ok(None);
        };
        let mut first = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(Some(
            first.entry(format!("{s}/{name}")).or_insert(now).clone(),
        ))
    }
    fn put(&self, kept: &MemoryRecords, subject: &str, profile: Node) -> Done {
        let name = profile.id.clone();
        kept.put(subject, profile)?;
        self.earlier(kept, subject, &name).map(drop)
    }
}

/// `remove` removes nothing.
pub(crate) struct RemoveIgnored;

impl RecordsFault for RemoveIgnored {
    fn remove(&self, _: &MemoryRecords, _: &str, _: &str) -> Done {
        Ok(())
    }
}

/// A second `remove` of a name overwrites its earlier content with an empty node.
pub(crate) struct AbsentRemoveWrites;

impl RecordsFault for AbsentRemoveWrites {
    fn remove(&self, kept: &MemoryRecords, subject: &str, name: &str) -> Done {
        if !kept.list(subject)?.iter().any(|n| n.id == name) {
            kept.put(subject, Node::new("Profile", name))?;
        }
        kept.remove(subject, name)
    }
}

/// `remove` takes the lock with it.
pub(crate) struct LockGoesWithRecord;

impl RecordsFault for LockGoesWithRecord {
    fn remove(&self, kept: &MemoryRecords, subject: &str, name: &str) -> Done {
        kept.set_lock(subject, name, None)?;
        kept.remove(subject, name)
    }
}

/// The reason comes back trimmed.
pub(crate) struct ReasonTrimmed;

impl RecordsFault for ReasonTrimmed {
    fn set_lock(&self, kept: &MemoryRecords, s: &str, name: &str, reason: Option<&str>) -> Done {
        kept.set_lock(s, name, reason.map(str::trim))
    }
}

/// A lock is never lifted.
pub(crate) struct UnlockIgnored;

impl RecordsFault for UnlockIgnored {
    fn set_lock(&self, kept: &MemoryRecords, s: &str, name: &str, reason: Option<&str>) -> Done {
        reason.map_or(Ok(()), |r| kept.set_lock(s, name, Some(r)))
    }
}

/// Reading the list changes what it gives (a read that is not pure).
#[derive(Default)]
pub(crate) struct ReadsChange(AtomicUsize);

impl RecordsFault for ReadsChange {
    fn list(&self, kept: &MemoryRecords, subject: &str) -> Result<Vec<Node>, Refusal> {
        let read = self.0.fetch_add(1, Ordering::SeqCst).to_string();
        let mut all = kept.list(subject)?;
        for node in &mut all {
            node.values.push(Value::new("budget.seconds", &read));
        }
        Ok(all)
    }
}

/// A keeper with a rule of its own: it silently keeps nothing under `sealed`.
pub(crate) struct KeeperJudges;

impl RecordsFault for KeeperJudges {
    fn put(&self, kept: &MemoryRecords, subject: &str, profile: Node) -> Done {
        if profile.id == "sealed" {
            return Ok(());
        }
        kept.put(subject, profile)
    }
}
