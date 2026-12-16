//! The store around the keeper under test for rules 8 to 10: the subject `run` ships one profile, `sealed`; the person may
//! lock, so a refusal never comes from a missing right.
//!
//! Pattern: Object Mother (the store and the profiles of the rules; the person comes from the fixture).

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::sync::Arc;

use fs_interfaces::module::{Context, Refusal, Value};
use fs_interfaces::object::{Node, ProfileSubject, Registry};

use crate::profiles::{
    KIND, LockProfiles, ProfileRecords, ProfileStore, RunSubject, ShippedProfiles,
};

pub(crate) const RUN: &str = RunSubject::KEY;

struct Sealed;

impl ShippedProfiles for Sealed {
    fn read(&self) -> Result<Vec<Node>, Refusal> {
        Ok(vec![sealed()])
    }
}

struct MayLock;

impl LockProfiles for MayLock {
    fn may_lock(&self, _who: &Context) -> bool {
        true
    }
}

/// A valid profile of the subject `run`.
pub(crate) fn profile(name: &str) -> Node {
    let mut node = Node::new(KIND, name);
    node.values = vec![
        Value::new("command", "task.claim"),
        Value::new("budget.steps", "3"),
    ];
    node
}

/// The shipped profile.
pub(crate) fn sealed() -> Node {
    let mut node = profile("sealed");
    node.values[0] = Value::new("command", "capture.read");
    node
}

/// A store over `records`. A subject that cannot be registered leaves the registry empty, and the rules fail.
pub(crate) fn store(records: Arc<dyn ProfileRecords>) -> ProfileStore {
    let mut subjects: Registry<dyn ProfileSubject> = Registry::default();
    let _first_of_an_empty_registry =
        subjects.register(Box::new(RunSubject::new(Arc::new(Sealed))));
    ProfileStore::new(subjects, records).with_locks(Arc::new(MayLock))
}
