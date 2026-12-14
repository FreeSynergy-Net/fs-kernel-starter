//! The real door: the form `me` read and the command `me.create` called through the sources of the host (the roads every read and
//! every call of the host goes; the service stamps who called).
//!
//! Pattern: Adapter (the sources in, the port [`PersonDoor`] out).

use fs_forms_run::Coded;

use super::birth::Birth;
use super::door::{Anchor, Born, PersonDoor};
use super::names::{ME_CREATE, ME_FORM, PERSON_MODULE};
use crate::sources::StarterSources;

/// The door over the sources of one start.
pub(crate) struct ServiceDoor<'a>(pub(crate) &'a StarterSources);

impl PersonDoor for ServiceDoor<'_> {
    fn anchor(&self) -> Result<Anchor, Coded> {
        if !self.0.knows(PERSON_MODULE) {
            return Ok(Anchor::NoModule);
        }
        Ok(match self.0.count_records(PERSON_MODULE, ME_FORM)? {
            0 => Anchor::Missing,
            _ => Anchor::Present,
        })
    }

    fn birth(&self, birth: &Birth) -> Result<Born, Coded> {
        self.0
            .invoke(PERSON_MODULE, ME_CREATE, "", &birth.args())
            .map(|written| Born(written.record))
    }
}
