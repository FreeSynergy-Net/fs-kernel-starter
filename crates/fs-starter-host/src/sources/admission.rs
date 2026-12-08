//! Which modules a window may connect to (rule 1 of the cut "several modules per window"): exactly the ones its description
//! declares. A description cannot make the window talk to any socket it likes.
//!
//! Pattern: Strategy (one question, "may this window connect to this module", answered by the declaration of a package or, for a
//! description that is no package, by its first source alone).

use std::collections::BTreeSet;
use std::fmt;

use fs_forms_run::name_of;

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

/// Who a window may connect to. `first` is the module of its first source.
///
/// Pattern: Strategy.
pub(super) trait Admission: fmt::Debug + Send + Sync {
    /// `true` when the window may connect to `module`.
    fn admits(&self, module: &ModuleName, first: &ModuleName) -> bool;
}

/// The modules a data package declares: the `[[module]]` rows of its `scaffold.toml` that are no component.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeclaredModules(BTreeSet<ModuleName>);

impl FromIterator<ModuleName> for DeclaredModules {
    fn from_iter<I: IntoIterator<Item = ModuleName>>(names: I) -> Self {
        Self(names.into_iter().collect())
    }
}

impl DeclaredModules {
    /// The rows of the `module` value of a `scaffold.toml`. A row of kind `component` is a part of the frontend, not a module
    /// (`board` the component never admits `board` the module); a row without a name declares nothing.
    pub(crate) fn from_rows(rows: Option<&toml::Value>) -> Self {
        let text = |row: &toml::Value, key: &str| {
            row.get(key)
                .and_then(toml::Value::as_str)
                .map(str::to_owned)
        };
        Self(
            rows.and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter(|row| text(row, "kind").as_deref() != Some("component"))
                .filter_map(|row| text(row, "name"))
                .map(ModuleName)
                .collect(),
        )
    }
}

impl Admission for DeclaredModules {
    fn admits(&self, module: &ModuleName, _: &ModuleName) -> bool {
        self.0.contains(module)
    }
}

impl super::starter::StarterSources {
    /// The modules the data package of this window declares: no other one is connected. Without this (a description that is no
    /// package) a window reaches the module of its first source only.
    #[must_use]
    pub fn declaring(mut self, modules: super::admission::DeclaredModules) -> Self {
        self.admission = std::sync::Arc::new(modules);
        self
    }
}

/// A description that is no package declares nothing: it reaches the module of its first source and no other.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct FirstSourceOnly;

impl Admission for FirstSourceOnly {
    fn admits(&self, module: &ModuleName, first: &ModuleName) -> bool {
        module == first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_component_row_and_a_row_without_a_name_declare_nothing() {
        let doc: toml::Table = "[[module]]\nname = \"planning\"\nkind = \"standard\"\n\
             [[module]]\nname = \"board\"\nkind = \"component\"\n[[module]]\nkind = \"standard\""
            .parse()
            .unwrap();
        let declared = DeclaredModules::from_rows(doc.get("module"));
        let name = |n: &str| ModuleName::of_range(n);
        assert!(declared.admits(&name("planning@>=0.1"), &name("other")));
        assert!(!declared.admits(&name("board"), &name("board")));
        assert!(!declared.admits(&name(""), &name("")));
        assert!(!DeclaredModules::from_rows(None).admits(&name("planning"), &name("planning")));
    }
}
