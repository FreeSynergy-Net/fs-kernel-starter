//! What the ways of one start share with the host that opens: the wishes going in, the codes, end guards and upkeeps coming out.
//! `open` of the contract takes only the part and answers a `Refusal`; what the host's own words need besides stands here.
//!
//! Pattern: Collecting Parameter (one value the ways of a start write into and the host reads).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use fs_forms_run::Coded;

use super::end::EndOnDrop;
use super::part::{NoUpkeep, Upkeep};
use super::watch::Attach;

/// Where the lines of a hold go.
pub(super) type Say = Arc<dyn Fn(String) + Send + Sync>;

/// What ONE part wants besides a held connection (the window's own module at level 2: introduce and watch; its lines).
#[derive(Clone, Default)]
pub(super) struct Wish {
    pub attach: Option<Attach>,
    pub say: Option<Say>,
}

/// What the ways of one start share with the host that opens: the wishes going in, the codes, end guards and upkeeps coming out.
#[derive(Default)]
pub(super) struct Opening {
    pub(super) wishes: Mutex<BTreeMap<String, Wish>>,
    pub(super) failed: Mutex<BTreeMap<String, Coded>>,
    pub(super) ends: Mutex<BTreeMap<String, EndOnDrop>>,
    pub(super) upkeeps: Mutex<BTreeMap<String, Arc<dyn Upkeep>>>,
}

pub(super) fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Opening {
    pub(super) fn wish(&self, part: &str, wish: Wish) {
        locked(&self.wishes).insert(part.to_owned(), wish);
    }

    /// The code of the way that could not open `part`.
    pub(super) fn failed(&self, part: &str) -> Option<Coded> {
        locked(&self.failed).remove(part)
    }

    /// The guard of a service the opening of `part` started in a one-time run.
    pub(super) fn end(&self, part: &str) -> Option<EndOnDrop> {
        locked(&self.ends).remove(part)
    }

    /// The upkeep the way left for `part`; nothing to keep when it left none.
    pub(super) fn upkeep(&self, part: &str) -> Arc<dyn Upkeep> {
        locked(&self.upkeeps)
            .remove(part)
            .unwrap_or_else(|| Arc::new(NoUpkeep))
    }
}
