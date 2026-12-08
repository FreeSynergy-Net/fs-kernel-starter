//! The parts a one-time run opened. The run is over when the host says so, not when the last holder of the records lets go: a drawn
//! window may keep them alive until the process ends, and then no guard would ever end its service.
//!
//! Not the registered `Keeper`: its Null Object drops a guard at once, and these parts are still read.
//!
//! Pattern: Registry (the parts, held weakly: a part that was dropped has ended its service itself).

use std::sync::{Arc, Mutex, PoisonError, Weak};

use super::part::Part;
use super::starter::StarterSources;

/// The list, shared by every clone of the sources.
#[derive(Clone, Debug, Default)]
pub(super) struct Once(Arc<Mutex<Vec<Weak<Part>>>>);

impl Once {
    /// Remember `part`, in the order it was opened.
    pub(super) fn note(&self, part: &Arc<Part>) {
        let mut parts = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        parts.push(Arc::downgrade(part));
    }

    /// Close what still stands, the last opened first.
    pub(super) fn close(&self) {
        let parts = std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner));
        for part in parts.iter().rev().filter_map(Weak::upgrade) {
            part.close();
        }
    }
}

impl StarterSources {
    /// The run of a one-time command is over: end the services it started that still stand. Nothing for a window
    /// ([`Self::ending_what_it_started`] was not asked).
    pub(crate) fn end_what_it_started(&self) {
        if self.end_started {
            self.once.close();
        }
    }
}
