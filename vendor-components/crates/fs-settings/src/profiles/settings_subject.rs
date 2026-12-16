//! The subject `settings`: a stored profile is a set of setting values.
//!
//! Pattern: Strategy in a Registry (`ProfileSubject`) over the [`Catalog`]: the same kinds and limits as every other
//! setting value. A key nobody declared is refused when STORED.

use std::collections::BTreeSet;
use std::sync::Arc;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{Keyed, Node, ProfileSubject, Reply};

use crate::declare::Catalog;
use crate::layer::Layer;
use crate::names::SettingKey;

use super::name::bad;
use super::shipped::ShippedProfiles;

/// The subject `settings`.
pub struct SettingsSubject {
    catalog: Catalog,
    shipped: Arc<dyn ShippedProfiles>,
}

impl SettingsSubject {
    /// The key.
    pub const KEY: &'static str = "settings";

    /// Values checked against `catalog`; presets come from `shipped`.
    #[must_use]
    pub fn new(catalog: Catalog, shipped: Arc<dyn ShippedProfiles>) -> Self {
        Self { catalog, shipped }
    }
}

impl Keyed for SettingsSubject {
    fn key(&self) -> &str {
        Self::KEY
    }
}

impl ProfileSubject for SettingsSubject {
    fn check(&self, profile: &Node) -> Result<(), Refusal> {
        if !profile.children.is_empty() {
            return Err(bad("a settings profile holds values only"));
        }
        let mut seen = BTreeSet::new();
        for value in &profile.values {
            let key = SettingKey::parse(&value.path).map_err(|_| bad("no setting key"))?;
            let declared = self
                .catalog
                .get(&key)
                .ok_or_else(|| bad("a setting nobody declared"))?;
            let raw = declared.kind.raw_of_text(&value.text);
            let fits = raw.is_some_and(|r| declared.kind.read(&key, Layer::Person, &r).is_ok());
            if !fits || !seen.insert(key) {
                return Err(bad("a value does not fit its setting, or a key is twice"));
            }
        }
        Ok(())
    }

    fn shipped(&self) -> Reply<'_, Vec<Node>> {
        Box::pin(async { self.shipped.read() })
    }
}
