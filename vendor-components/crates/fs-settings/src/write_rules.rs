//! The rules about a write of a key as decision objects, with their reasons. The one place they are chained is [`crate::Surface::writable`].
//!
//! Pattern: Specification (decision standard) – one rule is one [`Decide`] object.

use fs_kernel_decision::{Decide, ProblemKind, ReasonCode, Ruling, Why};
use fs_types::TypeProblem;
use fs_types::coded::Coded;

use crate::codes::{SettingCode, keys};
use crate::declare::Declaration;
use crate::declared_kind::DeclaredKind;
use crate::known_rules::{KeptBack, KnownRules};
use crate::lock::Lock;
use crate::names::SettingKey;
use crate::setting_why::{DOES_NOT_FIT, FORBIDDEN, INVALID, LOCKED, Refusing};
use crate::store::Instance;
use crate::writable::Settled;
use crate::write_ask::{NewValue, WriteAsk};

/// Pattern: Specification – the instance lock wins, in every scope. No = [`Locked`].
pub struct LockHolds<'a> {
    instance: &'a Instance,
}

impl<'a> LockHolds<'a> {
    pub(crate) fn new(instance: &'a Instance) -> Self {
        Self { instance }
    }

    /// The rule for `key` alone: the scope does not matter to a lock.
    pub(crate) fn on(&self, key: &SettingKey) -> Ruling<(), Locked> {
        match self.instance.locks.get(key) {
            Some(lock) => Ruling::No(Locked { lock: lock.clone() }),
            None => Ruling::Yes(()),
        }
    }
}

impl Decide<WriteAsk<'_>> for LockHolds<'_> {
    type Yes = ();
    type No = Locked;

    fn decide(&self, given: &WriteAsk<'_>) -> Ruling<(), Locked> {
        self.on(given.key())
    }
}

/// Pattern: Value Object – the reason: the key is locked; carries the lock as it is kept (reason, by, at).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    lock: Lock,
}

impl Locked {
    /// The lock as it is kept.
    #[must_use]
    pub fn lock(&self) -> &Lock {
        &self.lock
    }
}

impl Why for Locked {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        LOCKED
    }
}

/// Pattern: Specification – may programs change this key? Global scope: yes (the rule restricts only program writes).
/// Program scope: the stricter of the declaration's floor and the person's rule; rules that are not known are never a
/// yes ([`KnownRules`]). No = [`GlobalOnly`].
pub struct ProgramMayOverride<'a> {
    rules: &'a KnownRules,
    declared: &'a Declaration,
}

impl<'a> ProgramMayOverride<'a> {
    pub(crate) fn new(rules: &'a KnownRules, declared: &'a Declaration) -> Self {
        Self { rules, declared }
    }
}

impl Decide<WriteAsk<'_>> for ProgramMayOverride<'_> {
    type Yes = ();
    type No = GlobalOnly;

    /// A question about another key than the declared one: no say (never a yes).
    fn decide(&self, given: &WriteAsk<'_>) -> Ruling<(), GlobalOnly> {
        if given.key() != &self.declared.key {
            return Ruling::Nothing;
        }
        if given.scope().program().is_none() {
            return Ruling::Yes(());
        }
        match self.rules.for_programs(self.declared) {
            Ok(()) => Ruling::Yes(()),
            Err(why) => Ruling::No(GlobalOnly {
                key: given.key().clone(),
                why,
            }),
        }
    }
}

/// Pattern: Value Object – the reason: here only the change for all programs is offered, because the key is changed
/// globally only (`settings.global-only`) or the rules are not known (`settings.rules-not-known`). The key is what the
/// "open in settings" action opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalOnly {
    key: SettingKey,
    why: KeptBack,
}

impl GlobalOnly {
    /// The key to open in the settings.
    #[must_use]
    pub fn key(&self) -> &SettingKey {
        &self.key
    }
}

impl Why for GlobalOnly {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        self.why.code.clone()
    }
}

/// Pattern: Specification – the new value fits the declared value kind. Yes = the checked value. No = [`DoesNotFit`].
pub struct FitsKind<'a> {
    /// The declared kind WITH its limits (never a bare leaf looked up by name).
    kind: &'a DeclaredKind,
}

impl<'a> FitsKind<'a> {
    pub(crate) fn new(kind: &'a DeclaredKind) -> Self {
        Self { kind }
    }
}

impl Decide<WriteAsk<'_>> for FitsKind<'_> {
    type Yes = Fit;
    type No = DoesNotFit;

    fn decide(&self, given: &WriteAsk<'_>) -> Ruling<Fit, DoesNotFit> {
        match given.new_value() {
            None => Ruling::Yes(Fit(None)),
            Some(NewValue::Reset) => Ruling::Yes(Fit(Some(Settled::Reset))),
            Some(NewValue::Set(written)) => match self.kind.settle(written) {
                Ok(raw) => Ruling::Yes(Fit(Some(Settled::Set(raw)))),
                Err(misfit) => Ruling::No(DoesNotFit {
                    problem: misfit.problem,
                    code: misfit.code,
                }),
            },
        }
    }
}

/// Pattern: Value Object – what the kind made of the change: set to the canonical value, reset, or nothing to check
/// (state ask). No public constructor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fit(Option<Settled>);

impl Fit {
    /// Two yes of the chain: only one rule makes a change, so the one that has it.
    pub(crate) fn and(self, other: Self) -> Self {
        Self(self.0.or(other.0))
    }

    #[cfg(test)]
    pub(crate) fn of(settled: Settled) -> Self {
        Self(Some(settled))
    }

    pub(crate) fn settled(self) -> Option<Settled> {
        self.0
    }
}

/// A rule that only says yes or no has nothing to carry.
impl From<()> for Fit {
    fn from((): ()) -> Self {
        Self(None)
    }
}

/// Pattern: Value Object – the reason, with the value kind's own problem (its text comes from the kind).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoesNotFit {
    problem: TypeProblem,
    pub(crate) code: SettingCode,
}

impl DoesNotFit {
    /// What the value kind found.
    #[must_use]
    pub fn problem(&self) -> TypeProblem {
        self.problem
    }
}

impl Why for DoesNotFit {
    fn kind(&self) -> &'static dyn ProblemKind {
        &INVALID
    }

    fn code(&self) -> ReasonCode {
        DOES_NOT_FIT
    }
}

impl Refusing for Locked {
    fn refusal(&self, key: &SettingKey) -> Coded<SettingCode> {
        Coded::new(SettingCode::Locked)
            .with_text(keys::KEY, key.as_str())
            .with_text(keys::REASON, self.lock.reason.clone())
            .with_text(keys::BY, self.lock.locked_by.clone())
    }
}

impl Refusing for GlobalOnly {
    fn refusal(&self, key: &SettingKey) -> Coded<SettingCode> {
        Coded::new(self.why.old).with_text(keys::KEY, key.as_str())
    }
}

impl Refusing for DoesNotFit {
    fn refusal(&self, key: &SettingKey) -> Coded<SettingCode> {
        Coded::new(self.code).with_text(keys::KEY, key.as_str())
    }
}
