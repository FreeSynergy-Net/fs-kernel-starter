//! What the host says about a module and its two versions: `version` (the package: shown to people, and what `requires` asks for)
//! and `contract_version` (the module's own contract: what the need of a description is compared with).
//!
//! Pattern: Factory Method (the notice for a module, made by the one that knows its catalog).

use fs_forms_run::Coded;

use super::known::{Known, Modules};

/// The module is installed but its catalog has no `contract_version`: said as a sentence ("module too old").
pub(super) const TOO_OLD: &str = "host-notice-module-too-old";

impl Known {
    /// `notice` with `version` and `contract_version`.
    #[must_use]
    pub fn with_versions(&self, notice: Coded) -> Coded {
        notice
            .with("version", self.version.to_string())
            .with("contract_version", self.contract_version.to_string())
    }
}

impl Modules {
    /// The notice for a module `name` that is not bound: too old, refused for another reason, or not there.
    pub(super) fn unbound(&self, name: &str) -> Coded {
        match self.refusal(name) {
            Some(("too-old", _)) => Coded::new(TOO_OLD)
                .with("contract", name)
                .with("package", format!("fs-module-{name}"))
                .with("action", "update"),
            // the folder is there but the registry refused it (a version like `0.1`, a bad name ...): say THAT, not "unknown"
            Some((cause, reason)) => Coded::new("host-notice-data-contract")
                .with("contract", name)
                .with("cause", cause)
                .with("reason", reason),
            None => Coded::new("host-notice-source-unknown").with("contract", name),
        }
    }
}
