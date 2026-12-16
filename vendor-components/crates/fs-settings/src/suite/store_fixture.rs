//! What the store rules need: a fresh store, and a way to break it.
//!
//! Pattern: Strategy (supplied by the provider under test: [`super::StoreBench`] for the memory store, the RPC client of
//! `fs-settings-rpc`, the database adapter of the program `fs-settings`).

use std::sync::Arc;

use crate::admin::InstanceStore;

/// A provider of stores for the rules of [`super::StoreSuite`].
pub trait StoreFixture {
    /// A fresh, empty store (each rule starts here).
    fn fresh(&mut self) -> Arc<dyn InstanceStore>;

    /// Damages the storage under `store` (a file turned to rubbish and reopened) so that it can only serve the built-in
    /// defaults. `false` = this provider cannot (a client over a socket): the rule `store-health-said` is then skipped,
    /// listed, never passed.
    fn break_store(&mut self, store: &dyn InstanceStore) -> bool;

    /// Whether a fresh store of this provider can say the program rules. A client that does not read them yet says
    /// `false`: its stores must then answer "not known".
    fn knows_rules(&self) -> bool {
        true
    }

    /// Makes the storage under `store` unable to say the program rules (a service that stops answering them). `false`
    /// (the default) = this provider cannot: the rule `store-rules-known` is then skipped, listed, never passed.
    fn silence_rules(&mut self, _store: &dyn InstanceStore) -> bool {
        false
    }
}
