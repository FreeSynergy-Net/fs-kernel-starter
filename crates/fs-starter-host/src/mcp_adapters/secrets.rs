//! The names of the fields a module declared as `secret`: the door adapter marks them [`Field::secret`] so the gate drops them.
//!
//! Pattern: Value Object (a set per command, filled by the catalog adapter, read by the door adapter; one source of truth).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use fs_connection_mcp::{CommandKey, FieldName};

/// Which field names of which command are secret. Shared between the catalog (writes while it reads the declarations) and the door (reads).
#[derive(Clone, Debug, Default)]
pub struct SecretNames(Arc<Mutex<BTreeMap<CommandKey, BTreeSet<FieldName>>>>);

impl SecretNames {
    /// An empty set (nothing is secret until a declaration says so).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares `field` of `command` as secret.
    pub fn declare(&self, command: &CommandKey, field: FieldName) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(command.clone())
            .or_default()
            .insert(field);
    }

    /// Whether `field` of the answer of `command` is secret.
    #[must_use]
    pub fn is_secret(&self, command: &CommandKey, field: &FieldName) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(command)
            .is_some_and(|set| set.contains(field))
    }
}
