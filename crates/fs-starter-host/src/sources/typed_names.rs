//! The names of referred records: the module a `[[type]]` row names answers them with the `label` of its single record, read on the
//! person's own connection, off the drawing thread, by one worker per module ([`NameQueue`]).
//!
//! Pattern: Proxy (`Names` over one module; `Pending` until read, then held for this window) + Null Object (a `Records` that only
//! brings the names port, one part of the window per owning module).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use fs_forms_run::{
    BlincRepaint, Candidates, Coded, Names, Records, Referred, Repaint, SideItem, Sought,
};
use fs_kernel_interfaces::module::{Named, RecordId, TargetType};

use super::admission::ModuleName;
use super::name_queue::{NamePatience, NameQueue, Wanted};
use super::referenced::RecordDoor;
use super::starter::StarterSources;

/// What was read so far.
type Held = Arc<Mutex<HashMap<Wanted, Referred>>>;

struct TypedNames {
    sources: StarterSources,
    module: ModuleName,
    held: Held,
    /// Started by the first name asked.
    queue: OnceLock<NameQueue>,
}

impl TypedNames {
    /// The worker of this module: reads in turn, keeps the answers and wakes the window.
    fn queue(&self) -> &NameQueue {
        self.queue.get_or_init(|| {
            let (sources, module, held) = (
                self.sources.clone(),
                self.module.clone(),
                Arc::clone(&self.held),
            );
            NameQueue::start(
                NamePatience::of(&self.sources.limits),
                move |(of, id)| {
                    let record = sources.read(&module, of, id)?;
                    Ok(record
                        .as_ref()
                        .and_then(|r| r.label())
                        .map_or(Named::NotShown, Named::shown))
                },
                move |name, answer| {
                    held.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(name, answer);
                    BlincRepaint.wake();
                },
            )
        })
    }
}

impl Names for TypedNames {
    fn owns(&self, target: &TargetType) -> bool {
        self.sources.types.module_of(target) == Some(&self.module)
    }

    fn names(&self, target: &TargetType, ids: &[RecordId]) -> Vec<Referred> {
        if !self.owns(target) {
            return vec![Referred::NoOwner; ids.len()];
        }
        ids.iter()
            .map(|id| {
                let key = (target.clone(), id.clone());
                let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(known) = held.get(&key) {
                    return known.clone();
                }
                held.insert(key, Referred::Pending);
                drop(held);
                self.queue().ask((target.clone(), id.clone()));
                Referred::Pending
            })
            .collect()
    }

    /// No search over another module's records here.
    fn candidates(&self, _: &TargetType, _: &Sought) -> Result<Candidates, Coded> {
        Err(Coded::new("ref-search-absent"))
    }
}

/// The part of a window that only names.
struct NamesOnly(Arc<TypedNames>);

impl Records for NamesOnly {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }

    fn names_port(&self) -> Arc<dyn Names> {
        Arc::clone(&self.0) as Arc<dyn Names>
    }
}

impl StarterSources {
    /// One naming part per module that owns a type of the program, only for a module the window may reach.
    pub(super) fn typed_names(&self) -> Vec<Arc<dyn Records>> {
        self.types
            .modules()
            .into_iter()
            .filter(|m| self.admits(m, m).is_some())
            .map(|module| {
                Arc::new(NamesOnly(Arc::new(TypedNames {
                    sources: self.clone(),
                    module: module.clone(),
                    held: Held::default(),
                    queue: OnceLock::new(),
                }))) as Arc<dyn Records>
            })
            .collect()
    }
}
