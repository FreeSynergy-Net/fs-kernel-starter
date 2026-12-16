//! The person's answer per key whether programs may change it.
//!
//! Pattern: Value Object.

use std::collections::BTreeMap;

use crate::declare::Declaration;
use crate::names::SettingKey;

/// Pattern: Value Object – the person's per-key answer "programs may change it" (default: may; data, not code). Built
/// only from the person's rows, never from a program's declaration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProgramRules {
    rules: BTreeMap<SettingKey, ProgramRule>,
}

/// Pattern: Value Object – the answer for one key. Closed two, one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramRule {
    /// A program may change it for itself.
    May,
    /// It is changed globally only.
    GlobalOnly,
}

impl ProgramRule {
    /// The stricter of two answers (`GlobalOnly` wins): the only combination there is, so a floor cannot be weakened.
    #[must_use]
    pub fn stricter(self, other: Self) -> Self {
        match (self, other) {
            (Self::May, Self::May) => Self::May,
            _ => Self::GlobalOnly,
        }
    }

    /// Whether a value of a program counts and may be written.
    pub(crate) fn lets_programs(self) -> bool {
        self == Self::May
    }
}

impl ProgramRules {
    /// The person's answer for `key`; `May` when the person said nothing.
    #[must_use]
    pub fn rule(&self, key: &SettingKey) -> ProgramRule {
        self.rules.get(key).copied().unwrap_or(ProgramRule::May)
    }

    /// The declaration's floor ([`Declaration::floor`]), made stricter by [`Self::rule`]. Used by
    /// [`crate::ProgramMayOverride`] AND by [`crate::Stack`], so both always agree.
    #[must_use]
    pub fn for_declaration(&self, d: &Declaration) -> ProgramRule {
        d.floor().stricter(self.rule(&d.key))
    }

    /// With the answer `rule` for `key` (for the rows adapter, SN-6).
    #[must_use]
    pub fn with(mut self, key: SettingKey, rule: ProgramRule) -> Self {
        self.rules.insert(key, rule);
        self
    }
}

impl FromIterator<(SettingKey, ProgramRule)> for ProgramRules {
    /// Two rows for one key: the stricter one holds.
    fn from_iter<I: IntoIterator<Item = (SettingKey, ProgramRule)>>(rows: I) -> Self {
        rows.into_iter().fold(Self::default(), |all, (key, rule)| {
            let rule = all.rule(&key).stricter(rule);
            all.with(key, rule)
        })
    }
}
