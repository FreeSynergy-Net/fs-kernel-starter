//! Which modules a window may connect to (rule 1 of the cut "several modules per window"): exactly the ones its description
//! declares. A description cannot make the window talk to any socket it likes. The whole border is in this file: the host's own
//! contract `settings`, the declared modules with how much the window needs each, and everything else.
//!
//! Pattern: Strategy (one question, "may this window connect to this module", answered by the declaration of a package or, for a
//! description that is no package, by its first source alone).

use std::collections::BTreeMap;
use std::fmt;

use fs_forms_run::name_of;
use fs_settings::{Owner, OwnerKind};

use super::starter::StarterSources;

/// The name of a module as a source or a `[[module]]` row says it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModuleName(String);

impl ModuleName {
    /// The module a range names (`planning@>=0.1.0, <0.2.0` is `planning`; the blank form `groups >=0.1` is `groups`).
    #[must_use]
    pub fn of_range(range: &str) -> Self {
        Self(
            name_of(range)
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_owned(),
        )
    }

    /// The name as a text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModuleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// How much a window needs a module it declares. The order is the strength: of two rows of one module the stronger counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Need {
    /// `recommended = true`: the window works without it and says that it is not installed.
    Recommended,
    /// Every other row: its failure can be the answer of the window.
    Required,
}

/// Who a window may connect to. `first` is the module of its first source.
///
/// Pattern: Strategy.
pub(crate) trait Admission: fmt::Debug + Send + Sync {
    /// How much the window needs `module`; `None`: it may not connect to it.
    fn admits(&self, module: &ModuleName, first: &ModuleName) -> Option<Need>;
}

/// What the border of a window says about one module its sources name.
pub(super) enum Pass {
    /// A module this window may connect to.
    Module(Need),
    /// Not declared: never looked up, never started, never connected.
    Refused,
}

impl StarterSources {
    /// The one answer of the border for `module` (`first` is the one of the first source). The contract `settings` has its own
    /// border (`settings.rs`): a declaration of the window never opens it.
    pub(super) fn admits(&self, module: &ModuleName, first: &ModuleName) -> Option<Need> {
        let border: &dyn Admission = if module.as_str() == crate::open_setting::SOCKET_PROGRAM {
            self.settings.as_ref()
        } else {
            self.admission.as_ref()
        };
        border.admits(module, first)
    }

    pub(super) fn pass(&self, module: &ModuleName, first: &ModuleName) -> Pass {
        self.admits(module, first)
            .map_or(Pass::Refused, Pass::Module)
    }
}

/// The modules a data package declares: the `[[module]]` rows of its `scaffold.toml` of kind `standard`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeclaredModules(BTreeMap<ModuleName, Need>);

impl FromIterator<ModuleName> for DeclaredModules {
    /// Every name as a required module.
    fn from_iter<I: IntoIterator<Item = ModuleName>>(names: I) -> Self {
        Self(names.into_iter().map(|n| (n, Need::Required)).collect())
    }
}

impl DeclaredModules {
    /// The rows of the `module` value of a `scaffold.toml`. Only a row of kind `standard` declares a module (`board` the component
    /// never admits `board` the module; a kind that is misspelt or missing admits nothing); a row without a name declares nothing.
    /// `recommended = true` is the only value that weakens a row.
    pub(crate) fn from_rows(rows: Option<&toml::Value>) -> Self {
        let mut out = BTreeMap::new();
        for row in rows.and_then(toml::Value::as_array).into_iter().flatten() {
            if row.get("kind").and_then(toml::Value::as_str) != Some("standard") {
                continue;
            }
            let Some(name) = row.get("name").and_then(toml::Value::as_str) else {
                continue;
            };
            let need = match row.get("recommended").and_then(toml::Value::as_bool) {
                Some(true) => Need::Recommended,
                _ => Need::Required,
            };
            let held = out.entry(ModuleName(name.to_owned())).or_insert(need);
            *held = need.max(*held);
        }
        Self(out)
    }
}

impl DeclaredModules {
    /// Whether the package declares `module` (a row of kind `standard`, required or recommended).
    #[must_use]
    pub(crate) fn declares(&self, module: &ModuleName) -> bool {
        self.0.contains_key(module)
    }

    /// The declared modules as owners of settings (a name that is no owner adds nothing).
    #[must_use]
    pub fn setting_owners(&self) -> Vec<Owner> {
        self.0
            .keys()
            .filter_map(|name| Owner::new(OwnerKind::Module, name.as_str()).ok())
            .collect()
    }
}

impl Admission for DeclaredModules {
    fn admits(&self, module: &ModuleName, _: &ModuleName) -> Option<Need> {
        self.0.get(module).copied()
    }
}

impl StarterSources {
    /// The modules the data package of this window declares: no other one is connected. Without this (a description that is no
    /// package) a window reaches the module of its first source only.
    #[must_use]
    pub fn declaring(mut self, modules: super::admission::DeclaredModules) -> Self {
        self.admission = std::sync::Arc::new(modules);
        self
    }
}

impl StarterSources {
    /// The types the data package of this window names with their modules (`ReferencedActions` resolves a `ref:` field by them).
    #[must_use]
    pub fn typed(mut self, types: super::declared_types::DeclaredTypes) -> Self {
        self.types = std::sync::Arc::new(types);
        self
    }
}

/// A description that is no package declares nothing: it reaches the module of its first source and no other.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct FirstSourceOnly;

impl Admission for FirstSourceOnly {
    fn admits(&self, module: &ModuleName, first: &ModuleName) -> Option<Need> {
        (module == first).then_some(Need::Required)
    }
}

#[cfg(test)]
#[path = "admission_tests.rs"]
mod tests;
