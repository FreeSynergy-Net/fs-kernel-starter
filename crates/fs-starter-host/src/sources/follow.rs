//! The sources that follow a choice of the page (`scope = "selected-list"`): the window tells the records at every choice
//! (`Records::rescope`, port of fs-forms-run), and the records read the forms of THOSE sources again in the chosen scope.
//!
//! [`Wires`] is the list of reads the window and its writer share (the scope of a read can change); [`Followed`] is the wrapped
//! `FormRecords` that answers `rescope` itself and passes everything else on (it dereferences to the records, so the macro
//! `delegate_gestures!` of the holder reaches `rescope` here and every other gesture at the `FormRecords`).
//!
//! Pattern: Decorator (`Followed` over `FormRecords`, by `Deref`) + Observer (the choice tells the records); shared state behind one lock.

use std::ops::Deref;
use std::sync::{Arc, PoisonError, RwLock};

use fs_forms_run::FormRecords;

use super::entries::Wire;

/// The reads of one window (a source, its form, its scope), shared by the writer (reads again after a write) and the records (a choice).
#[derive(Clone, Debug, Default)]
pub(super) struct Wires(Arc<RwLock<Vec<Wire>>>);

impl Wires {
    pub(super) fn new(wires: Vec<Wire>) -> Self {
        Self(Arc::new(RwLock::new(wires)))
    }

    /// The reads as they stand now.
    pub(super) fn snapshot(&self) -> Vec<Wire> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Put the choice (`None` = cleared: `""`, the source reads everything) into the scope of every read whose source follows `scope`.
    /// `true` when there was such a read.
    fn follow(&self, follows: &[(u32, String)], scope: &str, chosen: Option<&str>) -> bool {
        let mut wires = self.0.write().unwrap_or_else(PoisonError::into_inner);
        let mut any = false;
        for w in wires.iter_mut() {
            if follows.iter().any(|(n, s)| *n == w.source && s == scope) {
                chosen.unwrap_or_default().clone_into(&mut w.scope);
                any = true;
            }
        }
        any
    }
}

/// The records of a window with the sources that follow a choice.
#[derive(Debug)]
pub(super) struct Followed {
    records: FormRecords,
    /// `(source number, scope name of the choice)` of every source with `scope = "selected-list"`; empty = none follows.
    follows: Vec<(u32, String)>,
    wires: Wires,
}

impl Followed {
    pub(super) fn new(records: FormRecords) -> Self {
        Self {
            records,
            follows: Vec::new(),
            wires: Wires::default(),
        }
    }

    pub(super) fn following(mut self, follows: Vec<(u32, String)>, wires: Wires) -> Self {
        self.follows = follows;
        self.wires = wires;
        self
    }

    /// `Records::rescope`: the reader chose `chosen` (`None` = cleared) in `scope`; read the sources that follow it again. `true` = read
    /// again (the window draws again); `false` = no source follows `scope`, or the read failed (the notice `stale` is set and said).
    pub(super) fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
        self.wires.follow(&self.follows, scope, chosen) && reload(&self.records)
    }
}

impl Deref for Followed {
    type Target = FormRecords;
    fn deref(&self) -> &FormRecords {
        &self.records
    }
}

#[cfg(test)]
impl Followed {
    /// The wrapped records, for a test that sets up values (the decorator itself never writes through).
    pub(super) fn records_mut(&mut self) -> &mut FormRecords {
        &mut self.records
    }
}

/// Read the forms of the module again through the writer and keep them (`fresh`); a failed read leaves the notice `stale`, never silent.
/// `true` = read.
pub(super) fn reload(records: &FormRecords) -> bool {
    let again = records.writer.as_ref().map(|w| w.reload());
    let (fresh, stale) = match again {
        Some(Ok(all)) => (Some(Arc::new(all)), None),
        _ => (None, Some("host-notice-data-reload".to_owned())),
    };
    let ok = fresh.is_some();
    if ok {
        *records
            .fresh
            .write()
            .unwrap_or_else(PoisonError::into_inner) = fresh;
    } else {
        eprintln!("fs-starter: forms read again failed: host-notice-data-reload");
    }
    *records
        .stale
        .write()
        .unwrap_or_else(PoisonError::into_inner) = stale;
    ok
}

#[cfg(test)]
#[path = "follow_tests.rs"]
mod tests;
