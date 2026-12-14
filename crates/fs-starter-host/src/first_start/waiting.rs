//! The modules that wait for the person: after `me` is made they are started in the SAME run, so the person never has to start the
//! program a second time.
//!
//! Pattern: Port (the step says "start them"; which ones and how is behind it) + Adapter over the sources.

use std::sync::Arc;

use fs_forms_run::Coded;

use super::names::PERSON_MODULE;
use crate::sources::StarterSources;

/// One module of the start: up, or the code of why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    /// The module.
    pub module: String,
    /// `Ok` when its service is up and answers.
    pub up: Result<(), Coded>,
}

/// The modules that waited for `me`.
pub trait Waiting {
    /// Start them; one entry for each.
    fn start(&self) -> Vec<Started>;
}

/// The installed modules besides person, in the order they may be started (a module after the ones it requires): the same road as
/// `--check-system` (service up, heartbeat, forms read); a service that was up already stays as it is.
pub(crate) struct ServiceWaiting(pub(crate) Arc<StarterSources>);

impl Waiting for ServiceWaiting {
    fn start(&self) -> Vec<Started> {
        self.0
            .start_order_names()
            .into_iter()
            .filter(|name| name != PERSON_MODULE)
            .map(|module| Started {
                up: self.0.probe(&module).map(|_| ()),
                module,
            })
            .collect()
    }
}
