//! The gate every write of a profile goes through.
//!
//! Pattern: Template Method - (1) who, on the TARGET (`refuse_profile_write`), before anything is read; (2) the subject's
//! shipped profiles must be readable; (3) one writer at a time; (4) not a shipped name, not locked; (5) what is kept is checked,
//! its key included (`keep`), so a record with an older name can still be renamed away and deleted.

use std::sync::{MutexGuard, PoisonError};

use fs_interfaces::module::{Context, Refusal};
use fs_interfaces::object::{Node, refuse_profile_write};

use super::name::{forbidden, same};
use super::store::{Known, ProfileStore};

/// The right to change the subject now; held until the write is done.
pub(super) struct Writing<'a> {
    pub(super) store: &'a ProfileStore,
    pub(super) known: Known<'a>,
    _one: MutexGuard<'a, ()>,
}

impl ProfileStore {
    /// # Errors
    /// `forbidden`: a run or not a person; `not-found`; `unavailable`.
    pub(super) async fn writing<'a>(
        &'a self,
        who: &Context,
        subject: &str,
    ) -> Result<Writing<'a>, Refusal> {
        refuse_profile_write(who)?;
        let known = self.known(subject).await?;
        Ok(Writing {
            store: self,
            known,
            _one: self.writing.lock().unwrap_or_else(PoisonError::into_inner),
        })
    }
}

impl Writing<'_> {
    /// The stored record of `name`, case ignored.
    pub(super) fn stored(&self, name: &str) -> Result<Option<Node>, Refusal> {
        let all = self.store.records.list(self.known.key())?;
        Ok(all.into_iter().find(|n| same(&n.id, name)))
    }

    /// Whether `name` may be written at all: not a shipped one, not locked by the instance.
    pub(super) fn open(&self, name: &str) -> Result<(), Refusal> {
        if self.known.ships(name) {
            return Err(forbidden(
                "a shipped profile is read-only: copy it under a new name",
            ));
        }
        self.unlocked(name)
    }

    pub(super) fn unlocked(&self, name: &str) -> Result<(), Refusal> {
        let held = self.stored(name)?.map_or_else(|| name.to_owned(), |n| n.id);
        match self.store.records.lock_of(self.known.key(), &held)? {
            Some(reason) => Err(forbidden(&format!("locked by the instance: {reason}"))),
            None => Ok(()),
        }
    }

    /// Checks `profile` as the subject wants it and keeps it.
    pub(super) fn keep(&self, profile: Node) -> Result<(), Refusal> {
        self.known.check(&profile)?;
        self.store.records.put(self.known.key(), profile)
    }
}
