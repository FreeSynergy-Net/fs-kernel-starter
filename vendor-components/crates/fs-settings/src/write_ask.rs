//! What is asked about a write, and where the write goes.
//!
//! Pattern: Parameter Object ([`WriteAsk`]) + Value Object ([`WriteScope`], [`NewValue`]).

use fs_types::value_kind::Written;

use crate::layer::Layer;
use crate::names::{ProgramName, SettingKey};

/// Pattern: Value Object – what a change does to the key. Closed two, matched only in [`crate::FitsKind`].
#[derive(Clone, Copy, Debug)]
pub enum NewValue<'a> {
    /// This value, as written.
    Set(&'a Written),
    /// Follow the layer below again.
    Reset,
}

/// Pattern: Parameter Object – what is asked: this key, in this scope, and for a write the change.
pub struct WriteAsk<'a> {
    key: &'a SettingKey,
    scope: &'a WriteScope,
    change: Option<NewValue<'a>>,
}

impl<'a> WriteAsk<'a> {
    /// The question for the element state only.
    #[must_use]
    pub fn state(key: &'a SettingKey, scope: &'a WriteScope) -> Self {
        Self {
            key,
            scope,
            change: None,
        }
    }

    /// The question before a write.
    #[must_use]
    pub fn change(key: &'a SettingKey, scope: &'a WriteScope, change: NewValue<'a>) -> Self {
        Self {
            key,
            scope,
            change: Some(change),
        }
    }

    pub(crate) fn key(&self) -> &SettingKey {
        self.key
    }

    pub(crate) fn scope(&self) -> &WriteScope {
        self.scope
    }

    pub(crate) fn new_value(&self) -> Option<&NewValue<'a>> {
        self.change.as_ref()
    }
}

/// Pattern: Value Object – WHERE a change goes; given by the place the form was opened (Tell, don't ask), never chosen
/// by a button in a program. Replaces [`crate::Target`]. `Program(p)` also covers the keys of p's modules.
///
/// Closed by the user's rule; the one match is [`WriteScope::program`].
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WriteScope {
    /// For everything (the settings program).
    Global,
    /// For this program only.
    Program(ProgramName),
}

impl WriteScope {
    /// The program this scope is limited to; `None` for [`WriteScope::Global`].
    #[must_use]
    pub fn program(&self) -> Option<&ProgramName> {
        match self {
            Self::Global => None,
            Self::Program(program) => Some(program),
        }
    }

    /// The layer a write in this scope lands in while the profile `profile` is active (0 = base).
    pub(crate) fn layer(&self, profile: u64) -> Layer {
        match (self.program(), profile) {
            (Some(_), 0) => Layer::Program,
            (None, 0) => Layer::Person,
            (Some(_), _) => Layer::NamedProgram,
            (None, _) => Layer::NamedPerson,
        }
    }
}
