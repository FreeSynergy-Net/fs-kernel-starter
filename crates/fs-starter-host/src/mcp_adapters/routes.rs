//! Where a read command is answered: the module that declared it and the key of the form of its kind (`name@major.minor.0`). Filled by the
//! catalog adapter while it reads the declarations, read by the seat link; one source of truth (a command without a route is never called).
//!
//! Pattern: Value Object (a map per command, shared between the catalog and the link; same shape as [`SecretNames`](super::SecretNames)).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use fs_connection_mcp::CommandKey;

/// The module and the form a read command is answered from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The module name (its socket is `default_socket(module)`).
    pub module: String,
    /// The form key as the contract writes it (`notes@1.0.0`).
    pub form: String,
}

/// The routes of the read commands the catalog offered.
#[derive(Clone, Debug, Default)]
pub struct Routes(Arc<Mutex<BTreeMap<CommandKey, Route>>>);

impl Routes {
    /// An empty set (nothing is routed until a declaration says so).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Routes `command` to `route`.
    pub fn declare(&self, command: &CommandKey, route: Route) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(command.clone(), route);
    }

    /// The route of `command`, if the catalog declared one.
    #[must_use]
    pub fn of(&self, command: &CommandKey) -> Option<Route> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(command)
            .cloned()
    }
}
