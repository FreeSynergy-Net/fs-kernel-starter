//! The instance's lock on a profile (the same idea as the lock on a setting: a reason, never silent).
//!
//! Pattern: Strategy ([`LockProfiles`]: who may lock is the instance's rule) + Command.

use fs_interfaces::module::{Context, Refusal};

use super::name::{bad, forbidden, missing};
use super::store::ProfileStore;

/// Who may lock and unlock profiles. Asked only after `refuse_profile_write`: never a run, never a bot.
pub trait LockProfiles: Send + Sync {
    /// Whether this person may.
    fn may_lock(&self, who: &Context) -> bool;
}

/// Nobody may (the default).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoProfileLocks;

impl LockProfiles for NoProfileLocks {
    fn may_lock(&self, _who: &Context) -> bool {
        false
    }
}

impl ProfileStore {
    /// Locks (`Some` reason) or unlocks the stored profile `name`.
    ///
    /// # Errors
    /// `forbidden`: a run, a bot, or no right; `bad-arguments`: a lock without a reason; `not-found`; `unavailable`.
    pub async fn lock(
        &self,
        who: &Context,
        subject: &str,
        name: &str,
        reason: Option<&str>,
    ) -> Result<(), Refusal> {
        let w = self.writing(who, subject).await?;
        if !self.locks.may_lock(who) {
            return Err(forbidden("no right to lock profiles"));
        }
        if reason.is_some_and(|r| r.trim().is_empty()) {
            return Err(bad("a lock says why"));
        }
        let held = w.stored(name)?.ok_or_else(|| missing("no such profile"))?;
        self.records.set_lock(w.known.key(), &held.id, reason)
    }
}
