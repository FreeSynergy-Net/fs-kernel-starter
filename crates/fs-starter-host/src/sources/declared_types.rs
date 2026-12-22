//! Which module owns which data type of a program: the `[[type]]` rows of its `scaffold.toml` (`name = "Package"`, `module = "packages"`).
//! The only answer to "which module do I ask about a record of this type" is here, from data; no module name is written in code.
//!
//! Pattern: Registry (a type, once, to its one module). Deviation: an ambiguous type (two rows, two modules) is no entry at all: it is
//! refused, never "the first one wins".

use std::collections::HashMap;

use fs_kernel_interfaces::module::TargetType;

use super::admission::{DeclaredModules, ModuleName};

/// The types a package names and the module that owns each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeclaredTypes {
    /// `None` = the type is named by two rows that say different modules.
    owners: HashMap<TargetType, Option<ModuleName>>,
}

impl DeclaredTypes {
    /// The rows of the `type` value of a `scaffold.toml`. A row counts only when it names a type, names a module, and that module is
    /// one the package declares in its `[[module]]` rows (a type cannot open a way to a module the package does not declare). Anything
    /// else declares nothing (fail closed).
    #[must_use]
    pub(crate) fn from_rows(rows: Option<&toml::Value>, modules: &DeclaredModules) -> Self {
        let mut owners: HashMap<TargetType, Option<ModuleName>> = HashMap::new();
        for row in rows.and_then(toml::Value::as_array).into_iter().flatten() {
            let text = |key: &str| row.get(key).and_then(toml::Value::as_str);
            let Some(of) = text("name").and_then(TargetType::parse) else {
                continue;
            };
            let Some(module) = text("module")
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map(ModuleName::of_range)
                .filter(|m| modules.declares(m))
            else {
                continue;
            };
            let held = owners.entry(of).or_insert_with(|| Some(module.clone()));
            if held.as_ref() != Some(&module) {
                *held = None;
            }
        }
        Self { owners }
    }

    /// The module that owns `of`; `None` for a type the package does not name, names twice with two modules, or names for a module it
    /// does not declare.
    #[must_use]
    pub fn module_of(&self, of: &TargetType) -> Option<&ModuleName> {
        self.owners.get(of).and_then(Option::as_ref)
    }

    /// Each module that owns a type, once.
    #[must_use]
    pub(super) fn modules(&self) -> Vec<&ModuleName> {
        let mut all: Vec<&ModuleName> = Vec::new();
        for owner in self.owners.values().flatten() {
            if !all.contains(&owner) {
                all.push(owner);
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn types(text: &str) -> DeclaredTypes {
        let doc: toml::Table = text.parse().unwrap();
        DeclaredTypes::from_rows(
            doc.get("type"),
            &DeclaredModules::from_rows(doc.get("module")),
        )
    }

    fn of(name: &str) -> TargetType {
        TargetType::parse(name).unwrap()
    }

    const MODULES: &str = "[[module]]\nname = \"packages\"\nkind = \"standard\"\n[[module]]\nname = \"catalog\"\nkind = \"standard\"\n";

    #[test]
    fn a_type_belongs_to_the_module_its_row_names() {
        let t = types(&format!(
            "{MODULES}[[type]]\nname = \"Package\"\nmodule = \"packages\"\n"
        ));
        assert_eq!(
            t.module_of(&of("Package")).map(ModuleName::as_str),
            Some("packages")
        );
        assert!(t.module_of(&of("Offer")).is_none(), "not named");
        assert!(t.module_of(&of("package")).is_none(), "no case folding");
    }

    #[test]
    fn a_row_for_a_module_the_package_does_not_declare_declares_nothing() {
        let t = types(&format!(
            "{MODULES}[[type]]\nname = \"Secret\"\nmodule = \"vault\"\n"
        ));
        assert!(t.module_of(&of("Secret")).is_none());
    }

    #[test]
    fn a_type_with_two_different_modules_is_refused_whatever_the_order() {
        for rows in [
            "[[type]]\nname = \"Package\"\nmodule = \"packages\"\n[[type]]\nname = \"Package\"\nmodule = \"catalog\"\n",
            "[[type]]\nname = \"Package\"\nmodule = \"catalog\"\n[[type]]\nname = \"Package\"\nmodule = \"packages\"\n",
            "[[type]]\nname = \"Package\"\nmodule = \"packages\"\n[[type]]\nname = \"Package\"\nmodule = \"catalog\"\n[[type]]\nname = \"Package\"\nmodule = \"packages\"\n",
        ] {
            let t = types(&format!("{MODULES}{rows}"));
            assert!(t.module_of(&of("Package")).is_none(), "{rows}");
        }
        // the same row twice is no conflict
        let same = types(&format!(
            "{MODULES}[[type]]\nname = \"Package\"\nmodule = \"packages\"\n[[type]]\nname = \"Package\"\nmodule = \"packages\"\n"
        ));
        assert!(same.module_of(&of("Package")).is_some());
    }

    #[test]
    fn rows_without_a_name_or_a_module_and_a_missing_value_declare_nothing() {
        let t = types(&format!(
            "{MODULES}[[type]]\nmodule = \"packages\"\n[[type]]\nname = \"\"\nmodule = \"packages\"\n[[type]]\nname = \"A\"\n[[type]]\nname = \"B\"\nmodule = \" \"\n"
        ));
        for no in ["A", "B"] {
            assert!(t.module_of(&of(no)).is_none(), "{no}");
        }
        let none = DeclaredTypes::from_rows(None, &DeclaredModules::default());
        assert!(none.module_of(&of("Package")).is_none());
    }
}
