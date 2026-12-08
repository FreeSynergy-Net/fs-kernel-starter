//! What the host says about a module and its two versions: `version` (the package: shown to people, and what `requires` asks for)
//! and `contract_version` (the module's own contract: what the need of a description is compared with).
//!
//! Pattern: Factory Method (the notice for a module, made by the one that knows its catalog).

use fs_forms_run::Coded;

use super::known::{Known, Modules};
use super::order::Finding;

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
    /// No folder of the module `name` at all: not known and not refused (a refused one IS installed).
    pub(super) fn absent(&self, name: &str) -> bool {
        self.find(name).is_none() && self.refusal(name).is_none()
    }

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

    /// `findings` with every "missing" need whose folder is there but too old said as that: installed is never called missing.
    pub(super) fn outdated(&self, findings: Vec<Finding>) -> Vec<Finding> {
        findings
            .into_iter()
            .map(|f| match f {
                Finding::Missing {
                    module,
                    needs,
                    required,
                } if matches!(self.refusal(&needs), Some(("too-old", _))) => Finding::Outdated {
                    module,
                    needs,
                    required,
                },
                other => other,
            })
            .collect()
    }
}
