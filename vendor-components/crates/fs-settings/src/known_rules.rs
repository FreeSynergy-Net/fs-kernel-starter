//! The person's program rules as far as a store knows them, and why a program change is kept back.
//!
//! Pattern: State – "known" and "not known" answer the same question differently.

use fs_kernel_decision::ReasonCode;

use crate::codes::SettingCode;
use crate::declare::Declaration;
use crate::program_rules::ProgramRules;
use crate::setting_why::{GLOBAL_ONLY, RULES_NOT_KNOWN};

/// Pattern: State – what [`crate::SettingsStore::known_rules`] answers. `NotKnown` closes only the CHANGE a program
/// makes for itself; it never filters a value that is read. No `Default`: neither state is assumed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KnownRules {
    /// The person's answers, all of them (an empty set: the person said nothing).
    Known(ProgramRules),
    /// They cannot be read (a service that does not say, or cannot be asked).
    NotKnown,
}

/// Pattern: Value Object – why a program change is kept back: the reason code and the code of the old save paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeptBack {
    pub(crate) code: ReasonCode,
    pub(crate) old: SettingCode,
}

impl KeptBack {
    const BY_RULE: Self = Self {
        code: GLOBAL_ONLY,
        old: SettingCode::GlobalOnly,
    };
    const UNKNOWN: Self = Self {
        code: RULES_NOT_KNOWN,
        old: SettingCode::RulesNotKnown,
    };
}

impl KnownRules {
    /// May a program change the declared key for itself? The declaration's floor holds in both states and is named as
    /// what it is; beyond it, not knowing is never a yes.
    pub(crate) fn for_programs(&self, d: &Declaration) -> Result<(), KeptBack> {
        match self {
            Self::Known(rules) if rules.for_declaration(d).lets_programs() => Ok(()),
            Self::NotKnown if d.floor().lets_programs() => Err(KeptBack::UNKNOWN),
            Self::Known(_) | Self::NotKnown => Err(KeptBack::BY_RULE),
        }
    }
}
