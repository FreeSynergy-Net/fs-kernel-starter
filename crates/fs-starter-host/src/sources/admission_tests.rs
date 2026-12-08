//! What the rows of a package declare.
//!
//! Pattern: Characterization test of the one reader of the rows.

use super::*;

fn declared(rows: &str) -> DeclaredModules {
    let doc: toml::Table = rows.parse().unwrap();
    DeclaredModules::from_rows(doc.get("module"))
}

fn name(n: &str) -> ModuleName {
    ModuleName::of_range(n)
}

#[test]
fn only_a_standard_row_with_a_name_declares_a_module() {
    let declared = declared(
        "[[module]]\nname = \"planning\"\nkind = \"standard\"\n\
         [[module]]\nname = \"board\"\nkind = \"component\"\n[[module]]\nkind = \"standard\"\n\
         [[module]]\nname = \"kit\"\nkind = \"toolkit\"\n[[module]]\nname = \"typo\"\nkind = \"standrad\"\n\
         [[module]]\nname = \"bare\"\n[[module]]\nname = \"soft\"\nkind = \"component\"\nrecommended = true",
    );
    let first = name("other");
    assert_eq!(
        declared.admits(&name("planning@>=0.1"), &first),
        Some(Need::Required)
    );
    for no in ["board", "kit", "typo", "bare", "soft", ""] {
        assert_eq!(declared.admits(&name(no), &name(no)), None, "{no}");
    }
    assert_eq!(
        DeclaredModules::from_rows(None).admits(&name("planning"), &name("planning")),
        None
    );
}

#[test]
fn only_the_true_value_recommends_and_a_required_row_of_the_same_module_wins() {
    let row = |name: &str, more: &str| {
        format!("[[module]]\nname = \"{name}\"\nkind = \"standard\"\n{more}\n")
    };
    let declared = declared(
        &[
            row("soft", "recommended = true"),
            row("word", "recommended = \"true\""),
            row("no", "recommended = false"),
            row("both", ""),
            row("both", "recommended = true"),
            row("other", "recommended = true"),
            row("other", ""),
        ]
        .concat(),
    );
    let need = |n: &str| declared.admits(&name(n), &name(n));
    assert_eq!(need("soft"), Some(Need::Recommended));
    for hard in ["word", "no", "both", "other"] {
        assert_eq!(need(hard), Some(Need::Required), "{hard}");
    }
}
