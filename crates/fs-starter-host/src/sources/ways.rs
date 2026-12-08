//! Opening the parts of a start by the program's link plan (`fs:link`): the ways this build has, the check that every part has one
//! (before anything is started), and the opening itself. The plan picks, this file never does: no `match` over way words, and no
//! second way after a failed one (contract rule 4).
//!
//! Pattern: Strategy in a Registry (`LinkPlan` of the contract over `Registry<dyn Way<T>>`).

use std::sync::Arc;

use fs_forms_run::Coded;
use fs_interfaces::module::Refusal;
use fs_interfaces::object::{LinkPlan, Registry, Way};
use fs_rpc::Hold;

use super::process_way::{Opening, ProcessWay};
use super::service::{UNREACHABLE, cause};
use super::starter::StarterSources;

/// The ways of a start.
pub(super) type Ways = Registry<dyn Way<Hold>>;

impl StarterSources {
    /// What the composition root of this build registered; without it no service is checked and nothing is kept.
    #[must_use]
    pub fn registered(mut self, registered: &crate::Registered) -> Self {
        self.registered = registered.clone();
        self
    }

    /// The link plan of the program this host opens (the value `fs:link` of its manifest, already read).
    #[must_use]
    pub fn linked_by(mut self, plan: LinkPlan) -> Self {
        self.link = plan;
        self
    }

    /// THE place that registers the ways this build has: `process` only. A build with the parts linked in registers its own way
    /// here by being handed it, never by a `cfg` or a setting.
    pub(super) fn ways(&self, opening: &Arc<Opening>) -> Ways {
        let mut ways = Ways::new();
        // one key in an empty registry: it cannot be refused; if it ever were, every part is refused `no-link-way`
        let _ = ways.register(Box::new(ProcessWay {
            sources: self.clone(),
            opening: Arc::clone(opening),
        }));
        ways
    }
}

impl StarterSources {
    /// Whether the program's link plan has a way to `part` in this build; nothing is opened.
    ///
    /// # Errors
    /// As [`every_part_has_a_way`].
    pub(crate) fn reaches(&self, part: &str) -> Result<(), Coded> {
        let ways = self.ways(&Arc::new(Opening::default()));
        every_part_has_a_way(&self.link, [part], &ways)
    }
}

/// A refusal of the plan or of a way as the code of the window; `cause` is the kind of the refusal.
fn refused(part: &str, no: &Refusal) -> Coded {
    cause(UNREACHABLE, part, &no.kind).with("status", no.status.to_string())
}

/// Every part has a way in this build; asked for ALL of them before the first is opened.
///
/// # Errors
/// `host-notice-data-unreachable` with cause `no-link-way` and the first part that has none.
pub(super) fn every_part_has_a_way<'a, T: ?Sized + 'static>(
    plan: &LinkPlan,
    parts: impl IntoIterator<Item = &'a str>,
    ways: &Registry<dyn Way<T>>,
) -> Result<(), Coded> {
    for part in parts {
        plan.way_in(part, ways).map_err(|no| refused(part, &no))?;
    }
    Ok(())
}

/// Open `part` by the plan. Blocks; the ways block themselves, so no runtime is needed around them.
///
/// # Errors
/// The code the way left in `opening`, else the refusal of the plan or the way.
pub(super) fn open_part<T: ?Sized + 'static>(
    plan: &LinkPlan,
    part: &str,
    ways: &Registry<dyn Way<T>>,
    opening: &Opening,
) -> Result<Box<T>, Coded> {
    futures::executor::block_on(plan.open(part, ways))
        .map_err(|no| opening.failed(part).unwrap_or_else(|| refused(part, &no)))
}

#[cfg(test)]
#[path = "ways_tests.rs"]
mod tests;
