//! The services a one-time run (`--check-system`) started and keeps up until the run is done. A module that needs another one (`requires` of
//! its `commands.json`) finds it running because the run started it first (see [`super::order`]); each is ended when the run says so, in the reverse
//! of the order they were started in. A service that was up before is never in the list.
//!
//! Pattern: RAII / Guard collection – the guards of [`super::end`], held together instead of dropped one by one.

use std::sync::{Arc, Mutex};

use fs_forms_run::{Coded, FormRecords};

use super::end::EndOnDrop;
use super::entries::Wire;
use super::known::Known;
use super::part::{Again, Opened, Part};
use super::process_way::{Opening, Wish};
use super::starter::StarterSources;
use super::ways::open_part;

/// The guards of the services this run started (shared by the clones of the sources).
#[derive(Clone, Debug, Default)]
pub(super) struct Kept(Arc<Mutex<Vec<EndOnDrop>>>);

impl Kept {
    fn push(&self, guard: EndOnDrop) {
        if let Ok(mut list) = self.0.lock() {
            list.push(guard);
        }
    }

    /// End every kept service, the one started last first.
    pub(super) fn end_all(&self) {
        let list: Vec<EndOnDrop> = self
            .0
            .lock()
            .map(|mut l| l.drain(..).collect())
            .unwrap_or_default();
        for guard in list.into_iter().rev() {
            drop(guard);
        }
    }
}

impl StarterSources {
    /// Read the forms of `known` for a probe, over a handle of its own. A one-time run keeps the service it started (ended by
    /// [`Self::end_kept`]), so the modules started after it can find it.
    pub(super) fn read_probe(&self, known: &Known, wires: &[Wire]) -> Result<FormRecords, Coded> {
        let opening = Arc::new(Opening::default());
        let ways = self.ways(&opening);
        let opened = open_part(&self.link, &known.name, &ways, &opening);
        // kept even when the opening or the read fails: the service it started is up
        if let Some(guard) = opening.end(&known.name) {
            self.kept.push(guard);
        }
        let part = Part::open(
            Opened::of(*opened?, &opening, &known.name),
            Again {
                sources: self.clone(),
                part: known.name.clone(),
                wish: Wish::default(),
            },
        );
        self.read_level(&part, known, wires)
            .map(|(records, _)| records)
    }

    /// End the services this one-time run started and kept (last started first).
    pub fn end_kept(&self) {
        self.kept.end_all();
    }
}
