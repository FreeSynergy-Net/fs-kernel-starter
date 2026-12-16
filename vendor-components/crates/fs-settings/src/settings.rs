//! The handle a program holds: effective values, problems, the two ways to save, and live changes.
//!
//! Live: [`Settings::refresh`] reads again only when a stamp changed, compares, and tells every observer each changed
//! key once. Own saves refresh at once; changes by other programs (or by hand in a file) arrive when the shell calls
//! `refresh` on its timer (draft O7: every 1 s by default, changeable). No restart, ever.
//!
//! Pattern: Facade (over store, system source, catalog and [`Stack`]) + Observer ([`OnChange`]). Observers are called
//! outside the lock, after the new state is in place: an observer that calls `get` sees the new value.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use fs_types::coded::Coded;

use crate::codes::{SettingCode, keys};
use crate::declare::{Catalog, Place};
use crate::layer::{Layer, Scope};
use crate::names::{ProgramName, SettingKey};
use crate::profile::ProfileSet;
use crate::profile_name::ProfileRef;
use crate::resolve::{Effective, Sources};
use crate::stack::Stack;
use crate::store::{SettingsStore, Snapshot, Stamp, SystemSource};

/// One key whose effective value (or its layer or lock) changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The key.
    pub key: SettingKey,
    /// Before.
    pub before: Effective,
    /// After.
    pub after: Effective,
}

/// Told of every change, live (the shell: words in the new language, the new style, light/dark).
pub trait OnChange: Send + Sync {
    /// `change` happened; [`Settings::get`] already returns the new value.
    fn changed(&self, change: &Change);
}

#[derive(Default)]
struct State {
    seen: Option<(Stamp, Stamp)>,
    effective: BTreeMap<SettingKey, Effective>,
    problems: Vec<Coded<SettingCode>>,
}

/// The settings of one program.
pub struct Settings {
    pub(crate) program: ProgramName,
    catalog: Catalog,
    pub(crate) store: Arc<dyn SettingsStore>,
    system: Arc<dyn SystemSource>,
    state: Mutex<State>,
    observers: Mutex<Vec<Arc<dyn OnChange>>>,
    /// What ties a [`crate::Writable`] to the handle that granted it.
    pub(crate) seal: Arc<()>,
}

impl Settings {
    /// The settings of `program` with `catalog` (its own and its blocks'), read once.
    #[must_use]
    pub fn open(
        program: ProgramName,
        catalog: Catalog,
        store: Arc<dyn SettingsStore>,
        system: Arc<dyn SystemSource>,
    ) -> Self {
        let s = Self {
            program,
            catalog,
            store,
            system,
            state: Mutex::default(),
            observers: Mutex::default(),
            seal: Arc::default(),
        };
        let _first = s.refresh();
        s
    }

    /// Whose settings these are.
    #[must_use]
    pub fn program(&self) -> &ProgramName {
        &self.program
    }

    /// What can be set.
    #[must_use]
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The effective value of `key`; `None` when no block declared it.
    #[must_use]
    pub fn get(&self, key: &SettingKey) -> Option<Effective> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .effective
            .get(key)
            .cloned()
    }

    /// What went wrong at the last read (shown by the settings window, never dropped).
    #[must_use]
    pub fn problems(&self) -> Vec<Coded<SettingCode>> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .problems
            .clone()
    }

    /// Adds an observer.
    pub fn observe(&self, o: Arc<dyn OnChange>) {
        self.observers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(o);
    }

    /// Reads again if a stamp changed; returns the changes and tells the observers.
    pub fn refresh(&self) -> Vec<Change> {
        let stamps = (self.store.stamp(), self.system.stamp());
        if self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .seen
            == Some(stamps)
        {
            return Vec::new();
        }
        let (effective, problems) = self.read_all();
        let changes: Vec<Change> = {
            let mut st = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let changes = effective
                .iter()
                .filter_map(|(k, after)| {
                    let before = st.effective.get(k)?;
                    (before != after).then(|| Change {
                        key: k.clone(),
                        before: before.clone(),
                        after: after.clone(),
                    })
                })
                .collect();
            *st = State {
                seen: Some(stamps),
                effective,
                problems,
            };
            changes
        };
        let observers = self
            .observers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        for c in &changes {
            for o in &observers {
                o.changed(c);
            }
        }
        changes
    }

    fn read_all(&self) -> (BTreeMap<SettingKey, Effective>, Vec<Coded<SettingCode>>) {
        let instance = self.store.instance();
        let rules = self.store.program_rules();
        let (index, mut problems) = self.store.index();
        // a store that serves only the defaults says why, here too: never silent
        if let crate::store::Health::Defaults(why) = self.store.health() {
            problems.extend(why);
        }
        let id = active_id(&index);
        let own = Scope::Program(self.program.clone());
        let read = |scope: &Scope, place: Place, p: u64| self.store.profile(scope, place, p);
        let both = |p: u64| -> [(Snapshot, Snapshot); 2] {
            [Place::Profile, Place::Device]
                .map(|place| (read(&Scope::General, place, p), read(&own, place, p)))
        };
        let profiles = both(0);
        let named = if id == 0 { None } else { Some(both(id)) };
        problems.extend(instance.values.problems.iter().cloned());
        for (general, program) in profiles.iter().chain(named.iter().flatten()) {
            problems.extend(general.problems.iter().cloned());
            problems.extend(program.problems.iter().cloned());
            problems.extend(
                program
                    .values
                    .keys()
                    .filter(|k| self.catalog.get(k).is_none())
                    .map(|k| {
                        Coded::new(SettingCode::UnknownKey)
                            .with_text(keys::KEY, k.as_str())
                            .with_text(keys::LAYER, Layer::Program.as_str())
                    }),
            );
        }
        let mut effective = BTreeMap::new();
        for d in self.catalog.iter() {
            let at = usize::from(d.place == Place::Device);
            let (general, program) = &profiles[at];
            let system = self.system.value(&d.key);
            let named = named.as_ref().map(|n| (&n[at].0, &n[at].1));
            let sources = Sources {
                instance: &instance,
                system: system.as_ref(),
                person: general,
                program,
                named,
            };
            let (e, p) = Stack::new(sources, &rules).effective(d);
            problems.extend(p.iter().cloned());
            effective.insert(d.key.clone(), e);
        }
        (effective, problems)
    }
}

/// The id of the active profile in `index` (0 = base).
pub(crate) fn active_id(index: &ProfileSet<u64>) -> u64 {
    index
        .get(index.active())
        .copied()
        .filter(|_| *index.active() != ProfileRef::Base)
        .unwrap_or(0)
}
