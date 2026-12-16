//! The sources that follow a choice of the page (`scope = "selected-list"`): the window tells the records at every choice
//! (`Records::rescope`, port of fs-forms-run), and the records read the forms of THOSE sources again in the chosen scope.
//!
//! [`Wires`] is the list of reads the window and its writer share (the scope of a read can change); [`Followed`] is the wrapped
//! `FormRecords` that answers `rescope` itself and passes everything else on (it dereferences to the records, so the macro
//! `delegate_gestures!` of the holder reaches `rescope` here and every other gesture at the `FormRecords`).
//!
//! Pattern: Decorator (`Followed` over `FormRecords`, by `Deref`) + Observer (the choice tells the records); shared state behind one lock.

use std::collections::BTreeSet;
use std::ops::Deref;
use std::sync::{Arc, PoisonError, RwLock};

use fs_components_form::page_scope::{MemoryScope, NoScope, PageScope};
use fs_forms_run::{Coded, FormData, FormRecords, Want};

use super::entries::Wire;
use super::refusal::UnknownScope;

/// What the reads of a window stand on: the reads and the sources that read NOTHING now (`Want::reads_nothing`).
#[derive(Debug, Default)]
struct State {
    wires: Vec<Wire>,
    idle: BTreeSet<u32>,
}

/// The reads of one window (a source, its form, its scope), shared by the writer (reads again after a write) and the records (a choice).
#[derive(Clone, Debug, Default)]
pub(super) struct Wires(Arc<RwLock<State>>);

impl Wires {
    /// `idle` = the sources that must not be read (a template without a choice, a slip): their scope `""` would mean "all".
    pub(super) fn new(wires: Vec<Wire>, idle: BTreeSet<u32>) -> Self {
        Self(Arc::new(RwLock::new(State { wires, idle })))
    }

    /// Mark the reads of the sources that follow a choice of the page (`Want::follows`).
    pub(super) fn following(self, wants: &[Want]) -> Self {
        {
            let mut state = self.0.write().unwrap_or_else(PoisonError::into_inner);
            for w in &mut state.wires {
                w.follows = wants.iter().any(|x| x.n == w.source && x.follows.is_some());
            }
        }
        self
    }

    /// The reads as they stand now, without those of an idle source.
    pub(super) fn snapshot(&self) -> Vec<Wire> {
        let state = self.0.read().unwrap_or_else(PoisonError::into_inner);
        let reading = |w: &&Wire| !state.idle.contains(&w.source);
        state.wires.iter().filter(reading).cloned().collect()
    }

    /// The sources of `problems` that follow a choice and were refused for the record that is gone are put to rest (nothing is read for
    /// them, as with `Want::reads_nothing`) until the next choice (`retarget`) gives them a scope again.
    pub(super) fn rest_gone(&self, problems: &[(u32, Coded)]) {
        let mut state = self.0.write().unwrap_or_else(PoisonError::into_inner);
        let State { wires, idle } = &mut *state;
        for (source, code) in problems {
            if UnknownScope::is(code) && wires.iter().any(|w| w.source == *source && w.follows) {
                idle.insert(*source);
            }
        }
    }

    /// The reads as they would be with `source` read in `scope`; nothing changes yet. `None` = no read of that source now.
    pub(super) fn entering(&self, source: u32, scope: &str) -> Option<Vec<Wire>> {
        let mut wires = self.snapshot();
        let mut any = false;
        for w in wires.iter_mut().filter(|w| w.source == source) {
            scope.clone_into(&mut w.scope);
            any = true;
        }
        any.then_some(wires)
    }

    /// From now on `source` is read in `scope` (after [`Self::entering`] was read without a refusal).
    pub(super) fn enter(&self, source: u32, scope: &str) {
        let mut state = self.0.write().unwrap_or_else(PoisonError::into_inner);
        for w in state.wires.iter_mut().filter(|w| w.source == source) {
            scope.clone_into(&mut w.scope);
        }
    }

    /// Take `now` (the want as the choice makes it, `Want::scoped`) into every read of its source: its scope, and whether it reads at all.
    fn retarget(&self, now: &Want) {
        let mut state = self.0.write().unwrap_or_else(PoisonError::into_inner);
        for w in state.wires.iter_mut().filter(|w| w.source == now.n) {
            w.scope.clone_from(&now.scope);
        }
        if now.reads_nothing() {
            state.idle.insert(now.n);
        } else {
            state.idle.remove(&now.n);
        }
    }
}

/// The records of a window with the sources that follow a choice.
#[derive(Debug)]
pub(super) struct Followed {
    records: FormRecords,
    /// The sources with `scope = "selected-list"` as the layout wants them (`Want::follows` set); empty = none follows.
    follows: Vec<Want>,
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

    pub(super) fn following(mut self, wants: Vec<Want>, wires: Wires) -> Self {
        self.follows = wants.into_iter().filter(|w| w.follows.is_some()).collect();
        self.wires = wires;
        self
    }

    /// `Records::rescope`: the reader chose `chosen` (`None` = cleared) in `scope`; every source that follows it is put in the scope the
    /// choice makes of it (`Want::scoped`, the template filled) and read again, EXCEPT a source that then reads nothing (`reads_nothing`:
    /// nothing chosen under a template; its scope `""` would read everything). `true` = read again (the window draws again);
    /// `false` = no source follows `scope`, or the read failed (the notice `stale` is set and said).
    pub(super) fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
        let choice = MemoryScope::default();
        choice.choose(scope, chosen);
        let mut any = false;
        for want in self
            .follows
            .iter()
            .filter(|w| w.follows.as_deref() == Some(scope))
        {
            self.wires.retarget(&want.scoped(&choice));
            any = true;
        }
        any && reload(&self.records)
    }
}

/// The start of a window: nothing is chosen yet. The sources that read nothing then (a template, a slip) are the ones left idle.
pub(super) fn idle_at_start(wants: &[Want]) -> BTreeSet<u32> {
    let nothing = NoScope;
    wants
        .iter()
        .map(|w| w.scoped(&nothing))
        .filter(Want::reads_nothing)
        .map(|w| w.n)
        .collect()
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
    reload_into(records.writer.as_deref(), &records.fresh, &records.stale)
}

/// [`reload`] over the parts of the records (the shared cells), for a thread that holds no `FormRecords` (the task that waits for a module).
pub(super) fn reload_into(
    writer: Option<&dyn fs_forms_run::Writer>,
    fresh_cell: &RwLock<Option<Arc<Vec<FormData>>>>,
    stale_cell: &RwLock<Option<String>>,
) -> bool {
    let again = writer.map(fs_forms_run::Writer::reload);
    let (fresh, stale) = match again {
        Some(Ok(all)) => (Some(Arc::new(all)), None),
        _ => (None, Some("host-notice-data-reload".to_owned())),
    };
    let ok = fresh.is_some();
    if ok {
        *fresh_cell.write().unwrap_or_else(PoisonError::into_inner) = fresh;
    } else {
        eprintln!("fs-starter: forms read again failed: host-notice-data-reload");
    }
    *stale_cell.write().unwrap_or_else(PoisonError::into_inner) = stale;
    ok
}

#[cfg(test)]
#[path = "follow_tests.rs"]
mod tests;
