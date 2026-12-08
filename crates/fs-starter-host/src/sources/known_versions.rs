//! The two versions of a module's catalog: `version` (the package: shown to people, and what `requires` asks for) and
//! `contract_version` (the module's own contract: what the need of a description is compared with).
//!
//! Pattern: Null Object, nearest fit (a catalog without `contract_version` stands in with its `version`, so no caller asks which it is).

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use fs_forms_run::Coded;

use super::known::Known;
use super::range::Version;

impl Known {
    /// The version a need of a description is compared with: `contract_version`. A catalog without one (an older module) is compared
    /// by its `version` as before, said once per module and process.
    #[must_use]
    pub fn compared(&self) -> &Version {
        static SAID: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
        self.contract_version.as_ref().unwrap_or_else(|| {
            let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
            if said.insert(self.name.clone()) {
                eprintln!(
                    "fs-starter: module={} has no contract_version; needs are compared with its version={}",
                    self.name, self.version
                );
            }
            &self.version
        })
    }

    /// The versions as the words of a line: `0.4.0 contract_version=0.1.1`, without the second part where the catalog has none.
    #[must_use]
    pub fn versions(&self) -> String {
        match &self.contract_version {
            Some(c) => format!("{} contract_version={c}", self.version),
            None => self.version.to_string(),
        }
    }

    /// `notice` with `version` and, where the catalog has one, `contract_version`.
    #[must_use]
    pub fn with_versions(&self, notice: Coded) -> Coded {
        let notice = notice.with("version", self.version.to_string());
        match &self.contract_version {
            Some(c) => notice.with("contract_version", c.to_string()),
            None => notice,
        }
    }
}
