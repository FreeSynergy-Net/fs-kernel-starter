//! The services a one-time run (`--check-system`) started and keeps up until the run is done. A module that needs another one (`requires` of
//! its `commands.json`) finds it running because the run started it first (see [`super::order`]); each is ended when the run says so, in the reverse
//! of the order they were started in. A service that was up before is never in the list.
//!
//! Pattern: RAII / Guard collection – the guards of [`super::end`], held together instead of dropped one by one.

use std::sync::{Arc, Mutex, PoisonError};

use fs_forms_run::{Coded, FormRecords};

use super::declared::commands_in;
use super::entries::Wire;
use super::known::Known;
use super::opening::{Opening, Wish};
use super::part::{Again, Opened, Part};
use super::probe::DeclaredScopes;
use super::refusal::UnknownScope;
use super::starter::StarterSources;
use super::ways::open_part;
use crate::registered::Keeper;

/// The guards of the services this run started (shared by the clones of the sources, which share what is registered).
#[derive(Default)]
pub struct KeptServices(Mutex<Vec<Box<dyn Send>>>);

impl Keeper for KeptServices {
    fn keep(&self, guard: Box<dyn Send>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(guard);
    }

    /// End every kept service, the one started last first.
    fn end_all(&self) {
        let list: Vec<Box<dyn Send>> = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .drain(..)
            .collect();
        for guard in list.into_iter().rev() {
            drop(guard);
        }
    }
}

impl StarterSources {
    /// Read the forms of `known` for a probe, over a handle of its own. A one-time run keeps the service it started (ended by
    /// [`Self::end_kept`]), so the modules started after it can find it.
    pub(super) fn read_probe(
        &self,
        known: &Known,
        wires: &[Wire],
    ) -> Result<(FormRecords, Vec<Wire>), Coded> {
        let opening = Arc::new(Opening::default());
        let ways = self.ways_for(&known.name, &opening);
        let opened = open_part(&self.link, &known.name, &ways, &opening);
        // kept even when the opening or the read fails: the service it started is up
        if let Some(guard) = opening.end(&known.name) {
            self.registered.keeper.keep(Box::new(guard));
        }
        let part = Part::open(
            Opened::of(*opened?, &opening, &known.name),
            Again {
                sources: self.clone(),
                part: known.name.clone(),
                wish: Wish::default(),
            },
        );
        let read = |wires: &[Wire]| {
            self.read_level(&part, known, wires).map(|read| {
                // a module that waits for its owner: ask again later (no window to tell yet; the first window that reads it joins)
                if read.standing.is_waiting() {
                    self.until_ready(known, wires, None);
                }
                read.records
            })
        };
        match read(wires) {
            // a form served only in a scope of its own: take the word the module declares, then read again; a form no declared
            // scope answers is left out (the module ANSWERED, so it is alive: the 404 is its correct word) and named by the caller
            Err(code) if UnknownScope::is(&code) => {
                let declared = commands_in(known.catalog().as_ref()).unwrap_or_default();
                let refused =
                    |w: &Wire| read(std::slice::from_ref(w)).is_err_and(|c| UnknownScope::is(&c));
                let (left, readable): (Vec<Wire>, Vec<Wire>) = DeclaredScopes(declared)
                    .place(wires, refused)
                    .into_iter()
                    .partition(refused);
                read(&readable).map(|records| (records, left))
            }
            other => other.map(|records| (records, Vec::new())),
        }
    }

    /// End the services this one-time run started and kept (last started first).
    pub fn end_kept(&self) {
        self.registered.keeper.end_all();
    }
}
