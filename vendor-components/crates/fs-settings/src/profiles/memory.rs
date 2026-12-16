//! Profile records in memory (tests, and a program before its database).
//!
//! Pattern: Repository (in-memory adapter of [`ProfileRecords`]).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;

use super::name::bad;
use super::records::ProfileRecords;

type Key = (String, String);

#[derive(Default)]
struct Held {
    now: BTreeMap<Key, Node>,
    before: BTreeMap<Key, Node>,
    locks: BTreeMap<Key, String>,
}

/// Records that live as long as the value.
#[derive(Default)]
pub struct MemoryRecords {
    held: Mutex<Held>,
}

impl MemoryRecords {
    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn key(subject: &str, name: &str) -> Key {
    (subject.to_owned(), name.to_owned())
}

impl ProfileRecords for MemoryRecords {
    fn list(&self, subject: &str) -> Result<Vec<Node>, Refusal> {
        let held = self.held();
        let of_subject = held.now.iter().filter(|((s, _), _)| s == subject);
        Ok(of_subject.map(|(_, n)| n.clone()).collect())
    }

    fn earlier(&self, subject: &str, name: &str) -> Result<Option<Node>, Refusal> {
        Ok(self.held().before.get(&key(subject, name)).cloned())
    }

    fn put(&self, subject: &str, profile: Node) -> Result<(), Refusal> {
        let mut held = self.held();
        let at = key(subject, &profile.id);
        if let Some(old) = held.now.insert(at.clone(), profile) {
            held.before.insert(at, old);
        }
        Ok(())
    }

    fn remove(&self, subject: &str, name: &str) -> Result<(), Refusal> {
        let mut held = self.held();
        let at = key(subject, name);
        if let Some(old) = held.now.remove(&at) {
            held.before.insert(at, old);
        }
        Ok(())
    }

    fn lock_of(&self, subject: &str, name: &str) -> Result<Option<String>, Refusal> {
        Ok(self.held().locks.get(&key(subject, name)).cloned())
    }

    fn set_lock(&self, subject: &str, name: &str, reason: Option<&str>) -> Result<(), Refusal> {
        if reason.is_some_and(|r| r.trim().is_empty()) {
            return Err(bad("a lock says why"));
        }
        let mut held = self.held();
        let at = key(subject, name);
        match reason {
            Some(r) => held.locks.insert(at, r.to_owned()),
            None => held.locks.remove(&at),
        };
        Ok(())
    }
}
