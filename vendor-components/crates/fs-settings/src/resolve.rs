//! What the walk of the layers sees and gives, and the old function over it.
//!
//! Pattern: Facade – [`resolve`] is the old call of [`Stack::effective`], which owns the order of the layers.

use fs_types::coded::Coded;

use crate::codes::SettingCode;
use crate::declare::Declaration;
use crate::layer::Layer;
use crate::lock::Lock;
use crate::program_rules::ProgramRules;
use crate::stack::Stack;
use crate::store::{Instance, Snapshot};
use crate::value::{Raw, Value};

/// What the walk sees, already read (the profiles at the key's [`crate::Place`]).
#[derive(Clone, Copy, Debug)]
pub struct Sources<'a> {
    /// The instance layer.
    pub instance: &'a Instance,
    /// The system's value for this key.
    pub system: Option<&'a Raw>,
    /// The general profile.
    pub person: &'a Snapshot,
    /// This program's profile.
    pub program: &'a Snapshot,
    /// The active named profile (general part, part of this program); `None` while the base is active.
    pub named: Option<(&'a Snapshot, &'a Snapshot)>,
}

/// The value a program uses, where it came from, and the lock if one holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effective {
    /// The value.
    pub value: Value,
    /// Its layer.
    pub from: Layer,
    /// The admin's lock, shown with its reason. `Some` means nobody changes the value: `from` is `Layer::Instance`, or
    /// `Layer::Default` when the locked instance value does not fit (the lock fails closed, `lock-refused`).
    pub lock: Option<Lock>,
}

/// The effective value of `d` with no rule of the person (the declaration's floor still holds), and the problems met on
/// the way (each with `key` and `layer`).
#[must_use]
pub fn resolve(d: &Declaration, s: Sources<'_>) -> (Effective, Vec<Coded<SettingCode>>) {
    let (effective, problems) = Stack::new(s, &ProgramRules::default()).effective(d);
    (effective, problems.into_vec())
}
