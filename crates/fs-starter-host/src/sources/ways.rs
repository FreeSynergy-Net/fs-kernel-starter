//! Opening the parts of a start by the program's link plan (`fs:link`): the ways this build has, the check that every part has one
//! (before anything is started), and the opening itself. The plan picks, this file never does: no `match` over way words, and no
//! second way after a failed one (contract rule 4).
//!
//! Which ways a build has is decided by cargo features (`process`, `linked`), never by a `cfg` of the system or a setting. A way is
//! registered for a part only if it has that part, so an optional part the build cannot reach is absent like one not installed.
//!
//! Pattern: Strategy in a Registry (`LinkPlan` of the contract over `Registry<dyn Way<T>>`).

use std::sync::Arc;

use fs_forms_run::Coded;
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::{LinkPlan, Registry, Way};
use fs_kernel_registry::Keyed as _;
use fs_rpc::Hold;

use super::opening::Opening;
use super::service::{UNREACHABLE, cause};
use super::starter::StarterSources;

/// The ways to one part. The handle is shared: a way may give the same one to every opening.
pub(super) type Ways = Registry<dyn Way<Arc<Hold>>>;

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

    /// THE place that registers the ways this build has to `part`.
    pub(super) fn ways_for(&self, part: &str, opening: &Arc<Opening>) -> Ways {
        #[allow(unused_mut)] // a build with no way at all
        let mut ways = Ways::new();
        // one key each in an empty registry: it cannot be refused; if it ever were, the part is refused `no-link-way`
        #[cfg(feature = "process")]
        let _ = ways.register(Box::new(super::process_way::ProcessWay {
            sources: self.clone(),
            opening: Arc::clone(opening),
        }));
        #[cfg(feature = "linked")]
        if let Some(linked) = self.registered.linked.as_ref().filter(|l| l.has(part)) {
            let _ = ways.register(Box::new(super::linked::LinkedWay {
                linked: Arc::clone(linked),
                opening: Arc::clone(opening),
                limit: self.limits.time,
            }));
        }
        #[cfg(not(feature = "linked"))]
        let _ = part;
        ways
    }
}

impl StarterSources {
    /// Whether the program's link plan has a way to `part` in this build; nothing is opened.
    ///
    /// # Errors
    /// As [`every_part_has_a_way`].
    pub(crate) fn reaches(&self, part: &str) -> Result<(), Coded> {
        let ways = self.ways_for(part, &Arc::new(Opening::default()));
        every_part_has_a_way(&self.link, [part], &ways)
    }
}

/// A refusal of the plan or of a way as the code of the window; `cause` is the kind of the refusal.
fn refused(part: &str, no: &Refusal) -> Coded {
    cause(UNREACHABLE, part, no.kind().key()).with("status", no.status().code().to_string())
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
