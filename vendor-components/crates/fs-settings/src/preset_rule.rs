//! The rule about writing a stored preset. It is about a preset, not a key, so it is
//! no part of the chain of [`crate::Surface::writable`].
//!
//! Pattern: Adapter (decision standard).

use std::fmt;

use fs_interfaces::object::ProfileRef;
use fs_kernel_decision::{DecideAsync, Deciding, ProblemKind, ReasonCode, Ruling, Why};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use crate::profiles::ProfileStore;
use crate::setting_why::{FORBIDDEN, SHIPPED};

/// Pattern: Value Object – the key of a profile subject.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SubjectKey(String);

impl CheckedName for SubjectKey {
    /// Lower-case words with `-` or `.`, as the keys of the subjects are.
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        let fits = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.';
        if !text.bytes().all(fits) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SubjectKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Parameter Object – a write of a stored preset: which subject, which name.
pub struct PresetAsk<'a> {
    subject: &'a SubjectKey,
    preset: &'a ProfileRef,
}

impl<'a> PresetAsk<'a> {
    /// The question for the preset `preset` of `subject`.
    #[must_use]
    pub fn new(subject: &'a SubjectKey, preset: &'a ProfileRef) -> Self {
        Self { subject, preset }
    }
}

/// Pattern: Value Object – the reason: this name is shipped; it is read only, a copy can be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shipped {
    preset: ProfileRef,
}

impl Shipped {
    /// The shipped name.
    #[must_use]
    pub fn preset(&self) -> &ProfileRef {
        &self.preset
    }
}

impl Why for Shipped {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        SHIPPED
    }
}

/// Pattern: Adapter – the shipped-preset rule of [`ProfileStore`] as a decision. No = [`Shipped`].
pub struct ShippedReadOnly<'a> {
    store: &'a ProfileStore,
}

impl<'a> ShippedReadOnly<'a> {
    /// The rule over the subjects of `store`.
    #[must_use]
    pub fn new(store: &'a ProfileStore) -> Self {
        Self { store }
    }
}

impl<'q> DecideAsync<PresetAsk<'q>> for ShippedReadOnly<'_> {
    type Yes = ();
    type No = Shipped;

    /// An unknown subject, or one whose shipped presets cannot be read: no say (never a yes).
    fn decide_async<'a>(&'a self, given: &'a PresetAsk<'q>) -> Deciding<'a, (), Shipped> {
        Box::pin(async move {
            match self
                .store
                .ships(given.subject.as_str(), given.preset.name())
                .await
            {
                Ok(false) => Ruling::Yes(()),
                Ok(true) => Ruling::No(Shipped {
                    preset: given.preset.clone(),
                }),
                Err(_) => Ruling::Nothing,
            }
        })
    }
}
