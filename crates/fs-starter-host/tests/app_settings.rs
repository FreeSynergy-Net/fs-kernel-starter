//! `app.settings` in the host: the gathered catalog as data. `MemoryRegistry`, a temp folder for the installed package files; nothing drawn.

use std::fs;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind};
use fs_settings_answer::{EntryKind, OwnerKind, SettingCode, SettingsView};
use fs_starter_host::app_settings::AppSettings;

fn registry() -> MemoryRegistry {
    MemoryRegistry::new(Origin::System).with(ThemeKind::Style, "soft", "css")
}

fn ids(v: &SettingsView) -> Vec<&str> {
    v.groups.iter().map(|g| g.id.as_str()).collect()
}

fn scaffold_only() -> AppSettings {
    let none: [(OwnerKind, &std::path::Path); 0] = [];
    AppSettings::gather(&registry(), &none).expect("the scaffold file gathers")
}

/// The four groups of the scaffold file, sorted; another command is not this handler's.
#[test]
fn the_answer_has_the_four_scaffold_groups() {
    let a = scaffold_only();
    let v = a
        .answer("app.settings", None)
        .expect("app.settings is answered");
    assert_eq!(ids(&v), ["ai", "look", "open", "system"]);
    assert_eq!(a.answer("app.undo", None), None, "not this command");
    assert_eq!(a.skipped().len(), 0);
}

/// `fill` ran: the theme entry has the registry's names (default first), not only the default. (Mutant "fill not called": `from_files` refuses, the gather is red.)
#[test]
fn the_look_lists_come_from_the_registry_after_fill() {
    let v = scaffold_only()
        .answer("app.settings", Some("fs.look.theme"))
        .expect("answered");
    let e = &v.groups[0].entries[0];
    let EntryKind::Choice { choices } = &e.kind else {
        panic!("theme is a choice: {:?}", e.kind)
    };
    assert!(choices.iter().any(|c| c.key == "soft"), "{choices:?}");
    assert!(
        choices.iter().any(|c| c.key == "admin"),
        "built-in names too: {choices:?}"
    );
}

/// A known key: only its group with only that entry; a group id: that group; unknown: an empty list, no error.
#[test]
fn a_key_a_group_and_an_unknown_one() {
    let a = scaffold_only();
    let one = a.answer("app.settings", Some("fs.mcp.enabled")).unwrap();
    assert_eq!((ids(&one), one.groups[0].entries.len()), (vec!["ai"], 1));
    assert_eq!(one.groups[0].entries[0].key, "fs.mcp.enabled");
    assert_eq!(
        ids(&a.answer("app.settings", Some("look")).unwrap()),
        ["look"]
    );
    assert_eq!(
        a.answer("app.settings", Some("fs.nothing.here"))
            .unwrap()
            .groups
            .len(),
        0
    );
}

fn write(root: &std::path::Path, name: &str, text: &str) {
    let d = root.join(name).join("catalog");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("settings.toml"), text).unwrap();
}

/// Installed package files: an empty list is valid, a real declaration joins the answer, a missing file is nothing, a foreign owner or a broken file is left out and listed.
#[test]
fn installed_files_join_and_bad_ones_are_listed_not_fatal() {
    let modules = tempfile::tempdir().unwrap();
    write(modules.path(), "empty", "version = \"0.1\"\nsetting = []\n");
    write(
        modules.path(),
        "plan",
        "version = \"0.1\"\n[[setting]]\nowner = \"module.plan\"\nkey = \"module.plan.show\"\ngroup = \"look\"\n[setting.schema]\ntype = \"boolean\"\ndefault = true\n",
    );
    write(
        modules.path(),
        "thief",
        "version = \"0.1\"\n[[setting]]\nowner = \"module.plan\"\nkey = \"module.plan.other\"\ngroup = \"look\"\n[setting.schema]\ntype = \"boolean\"\ndefault = true\n",
    );
    write(modules.path(), "broken", "this is not toml [");
    fs::create_dir_all(modules.path().join("nofile")).unwrap();
    let a =
        AppSettings::gather(&registry(), &[(OwnerKind::Module, modules.path())]).expect("gathers");
    let v = a.answer("app.settings", Some("module.plan.show")).unwrap();
    assert_eq!(v.groups[0].entries[0].key, "module.plan.show");
    let mut left: Vec<&str> = a.skipped().iter().map(|(l, _)| l.as_str()).collect();
    left.sort_unstable();
    assert_eq!(left, ["module/broken", "module/thief"]);
    assert!(
        a.skipped()
            .iter()
            .all(|(_, c)| c.code() == SettingCode::CatalogInvalid)
    );
    let none = AppSettings::gather(
        &registry(),
        &[(OwnerKind::Module, std::path::Path::new("/nonexistent/x"))],
    )
    .unwrap();
    assert_eq!(
        ids(&none.answer("app.settings", None).unwrap()),
        ["ai", "look", "open", "system"]
    );
}
