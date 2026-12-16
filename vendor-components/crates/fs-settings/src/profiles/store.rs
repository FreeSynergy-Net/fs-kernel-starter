//! The ONE store of the kind `Profile`: its parts and its read side.
//!
//! Pattern: Facade - the subjects (a Registry), the records (a Repository) and the rules of the contract. Shipped profiles
//! are read from their subject every time; unreadable shipped profiles close the whole subject (fail closed).

use std::sync::{Arc, Mutex};

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{
    Keyed, Node, Permit, Permits, ProfileRef, ProfileSubject, Registry, Reply,
};

use super::locks::{LockProfiles, NoProfileLocks};
use super::name::{bad, checked, missing, same, unavailable};
use super::records::ProfileRecords;
use super::report::{Offered, ProfileReport, ReportCause};
use super::run::RunSubject;

/// The kind of a stored profile.
pub const KIND: &str = "Profile";

/// The store.
pub struct ProfileStore {
    subjects: Registry<dyn ProfileSubject>,
    pub(super) records: Arc<dyn ProfileRecords>,
    pub(super) locks: Arc<dyn LockProfiles>,
    /// One writer at a time: the checks and the change are one step.
    pub(super) writing: Mutex<()>,
}

/// A subject whose shipped profiles are known: what every read and write starts from.
pub(super) struct Known<'a> {
    pub(super) subject: &'a dyn ProfileSubject,
    pub(super) shipped: Vec<Node>,
}

impl Known<'_> {
    pub(super) fn key(&self) -> &str {
        Keyed::key(self.subject)
    }

    /// Whether `name` is one a shipped profile has, valid or not.
    pub(super) fn ships(&self, name: &str) -> bool {
        self.shipped.iter().any(|n| same(&n.id, name))
    }

    /// Whether `profile` is a valid profile of this subject.
    pub(super) fn check(&self, profile: &Node) -> Result<(), Refusal> {
        checked(&profile.id)?;
        if profile.kind != KIND || !profile.hidden.is_empty() || !profile.more.is_empty() {
            return Err(bad("a profile is a complete node of the kind `Profile`"));
        }
        self.subject.check(profile)
    }

    fn offers_shipped(&self, profile: &Node) -> bool {
        let twice = self.shipped.iter().filter(|n| same(&n.id, &profile.id));
        twice.count() == 1 && self.check(profile).is_ok()
    }
}

impl ProfileStore {
    /// A store over `records` with the subjects `subjects`; nobody may lock until [`Self::with_locks`].
    #[must_use]
    pub fn new(subjects: Registry<dyn ProfileSubject>, records: Arc<dyn ProfileRecords>) -> Self {
        Self {
            subjects,
            records,
            locks: Arc::new(NoProfileLocks),
            writing: Mutex::new(()),
        }
    }

    /// With the instance's rule who may lock.
    #[must_use]
    pub fn with_locks(mut self, locks: Arc<dyn LockProfiles>) -> Self {
        self.locks = locks;
        self
    }

    pub(super) async fn known(&self, subject: &str) -> Result<Known<'_>, Refusal> {
        let subject = self
            .subjects
            .get(subject)
            .ok_or_else(|| missing("no such profile subject"))?;
        let shipped = subject.shipped().await.map_err(|_| {
            unavailable("the shipped profiles of this subject cannot be read: no profile of it is offered or written")
        })?;
        Ok(Known { subject, shipped })
    }

    /// Whether `name` is a shipped one of `subject`: the question of [`crate::ShippedReadOnly`], answered by the same
    /// [`Known::ships`] every write asks.
    pub(crate) async fn ships(&self, subject: &str, name: &str) -> Result<bool, Refusal> {
        Ok(self.known(subject).await?.ships(name))
    }

    /// The profiles of `subject`: shipped beside stored, and what is left out.
    ///
    /// # Errors
    /// `not-found`: no such subject; `unavailable`: its shipped profiles or the records cannot be read.
    pub async fn offered(&self, subject: &str) -> Result<Offered, Refusal> {
        let known = self.known(subject).await?;
        let mut out = Offered::default();
        let report = |name: &str, cause| ProfileReport {
            name: name.to_owned(),
            cause,
        };
        for profile in &known.shipped {
            if known.offers_shipped(profile) {
                out.shipped.push(profile.clone());
            } else {
                out.reports
                    .push(report(&profile.id, ReportCause::ShippedInvalid));
            }
        }
        for profile in self.records.list(known.key())? {
            if known.ships(&profile.id) {
                out.reports.push(report(&profile.id, ReportCause::Shadowed));
            } else if known.check(&profile).is_err() {
                out.reports
                    .push(report(&profile.id, ReportCause::StoredInvalid));
            } else {
                out.stored.push(profile);
            }
        }
        Ok(out)
    }

    /// The offered profile `name` of `subject`.
    ///
    /// # Errors
    /// As [`Self::offered`]; `not-found`: no such profile is offered.
    pub async fn profile(&self, subject: &str, name: &str) -> Result<Node, Refusal> {
        let offered = self.offered(subject).await?;
        // a shipped name that failed its check must not fall back to anything else
        offered
            .shipped
            .into_iter()
            .chain(offered.stored)
            .find(|n| same(&n.id, name))
            .ok_or_else(|| missing("no such profile"))
    }
}

impl Permits for ProfileStore {
    fn permit<'a>(&'a self, profile: &'a ProfileRef) -> Reply<'a, Permit> {
        Box::pin(async move {
            let node = self.profile(RunSubject::KEY, profile.name()).await?;
            RunSubject::permit_of(&node)
        })
    }
}
