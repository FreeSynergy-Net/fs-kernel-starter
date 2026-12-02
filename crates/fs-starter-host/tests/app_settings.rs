//! `app.settings` in the host: the gathered catalog as data. `MemoryRegistry`, a temp folder for the installed package files; nothing drawn.
use std::fs;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind};
use fs_forms_run::SettingsAsk;
use fs_settings::{EntryKind, Owner, OwnerKind, SettingCode, SettingsView};
use fs_starter::SystemPlaces;
use fs_starter_host::app_settings::AppSettings;

fn registry() -> MemoryRegistry {
    MemoryRegistry::new(Origin::System).with(ThemeKind::Style, "soft", "css")
}

fn ids(v: &SettingsView) -> Vec<&str> {
    v.groups.iter().map(|g| g.id.as_str()).collect()
}

/// No system place at all (only the scaffold's own file is read).
#[cfg(unix)]
fn no_places() -> SystemPlaces {
    SystemPlaces::for_test(vec![], 0)
}
#[cfg(windows)]
fn no_places() -> SystemPlaces {
    SystemPlaces::for_test_as_user(vec![])
}

/// A temp folder as the one system place (owned by the user who runs the test), and the places that trust it.
#[cfg(unix)]
fn places() -> (tempfile::TempDir, SystemPlaces) {
    use std::os::unix::fs::MetadataExt;
    let top = tempfile::tempdir().unwrap();
    let owner = fs::metadata(top.path()).unwrap().uid();
    let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], owner);
    (top, places)
}
#[cfg(windows)]
fn places() -> (tempfile::TempDir, SystemPlaces) {
    // a folder only Administrators may touch (as `system_windows.rs` of fs-starter does): a plain temp folder is writable by others
    let top = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let out = std::process::Command::new("icacls")
        .arg(top.path())
        .args(["/inheritance:r", "/grant:r", "*S-1-5-32-544:(OI)(CI)F"])
        .output()
        .expect("icacls runs");
    assert!(out.status.success(), "icacls: {out:?}");
    let places = SystemPlaces::for_test_as_user(vec![top.path().to_path_buf()]);
    (top, places)
}

fn scaffold_only() -> AppSettings {
    let none: [(OwnerKind, &std::path::Path); 0] = [];
    let places = no_places();
    AppSettings::gather(&registry(), &places, &none).expect("the scaffold file gathers")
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

fn plan_file(owner: &str) -> String {
    format!(
        "version = \"0.1\"\n[[setting]]\nowner = \"{owner}\"\nkey = \"{owner}.show\"\ngroup = \"look\"\n[setting.schema]\ntype = \"boolean\"\ndefault = true\n"
    )
}

fn write(root: &std::path::Path, name: &str, text: &str) {
    let d = root.join(name).join("catalog");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("settings.toml"), text).unwrap();
}

/// Installed package files: an empty list is valid, a real declaration joins the answer, a missing file is nothing, a foreign owner or a broken file is left out and listed.
#[test]
fn installed_files_join_and_bad_ones_are_listed_not_fatal() {
    let (top, places) = places();
    let modules = tempfile::tempdir_in(top.path()).unwrap();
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
    let a = AppSettings::gather(&registry(), &places, &[(OwnerKind::Module, modules.path())])
        .expect("gathers");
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
        &places,
        &[(OwnerKind::Module, std::path::Path::new("/nonexistent/x"))],
    )
    .unwrap();
    assert_eq!(
        ids(&none.answer("app.settings", None).unwrap()),
        ["ai", "look", "open", "system"]
    );
}

/// A PROGRAM root works like the module root (owner `program.<name>`, prefix `program/`); the same on Windows (the user of the test owns the place).
#[test]
fn a_program_root_joins() {
    let (top, places) = places();
    let programs = top.path().join("programs");
    write(&programs, "board", &plan_file("program.board"));
    let a = AppSettings::gather(&registry(), &places, &[(OwnerKind::Program, &programs)])
        .expect("gathers");
    assert_eq!(a.skipped().len(), 0, "{:?}", a.skipped());
    assert_eq!(
        a.answer("app.settings", Some("program.board.show"))
            .unwrap()
            .groups[0]
            .entries[0]
            .key,
        "program.board.show"
    );
}

/// A file behind a link, a file nobody can read and a folder named like the file are left out WITH a cause (only a missing file is silent).
#[cfg(unix)]
#[test]
fn a_program_root_joins_and_a_linked_or_unreadable_file_is_listed() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let (top, places) = places();
    let programs = top.path().join("programs");
    write(&programs, "board", &plan_file("program.board"));
    // a link: the folder `linked` holds a link to a good file
    let real = top.path().join("elsewhere.toml");
    fs::write(&real, plan_file("program.linked")).unwrap();
    fs::create_dir_all(programs.join("linked/catalog")).unwrap();
    symlink(&real, programs.join("linked/catalog/settings.toml")).unwrap();
    // unreadable (mode 000) and a folder in the place of the file
    write(&programs, "locked", &plan_file("program.locked"));
    let locked = programs.join("locked/catalog/settings.toml");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    fs::create_dir_all(programs.join("dirfile/catalog/settings.toml")).unwrap();
    let a = AppSettings::gather(&registry(), &places, &[(OwnerKind::Program, &programs)])
        .expect("gathers");
    assert_eq!(
        a.answer("app.settings", Some("program.board.show"))
            .unwrap()
            .groups[0]
            .entries[0]
            .key,
        "program.board.show"
    );
    let mut left: Vec<String> = a
        .skipped()
        .iter()
        .map(|(l, c)| {
            format!(
                "{l}:{}",
                match c.clone().erase().param("cause") {
                    Some(fs_types::coded::Param::Text(t)) => t.as_str(),
                    _ => "",
                }
            )
        })
        .collect();
    left.sort_unstable();
    // running as root, mode 000 still reads: then `locked` is simply taken (the assert says which case it is)
    let root = fs::read_to_string(&locked).is_ok();
    let want: Vec<&str> = if root {
        vec!["program/dirfile:read", "program/linked:symlink"]
    } else {
        vec![
            "program/dirfile:read",
            "program/linked:symlink",
            "program/locked:read",
        ]
    };
    assert_eq!(left, want);
}

/// A root that cannot be read is listed (K3), not silent; a root that is not there is nothing.
#[cfg(unix)]
#[test]
fn an_unreadable_root_is_listed() {
    use std::os::unix::fs::PermissionsExt;
    let (top, places) = places();
    let programs = top.path().join("programs");
    write(&programs, "board", &plan_file("program.board"));
    fs::set_permissions(&programs, fs::Permissions::from_mode(0o000)).unwrap();
    let a = AppSettings::gather(&registry(), &places, &[(OwnerKind::Program, &programs)])
        .expect("gathers");
    let root = fs::read_dir(&programs).is_ok();
    fs::set_permissions(&programs, fs::Permissions::from_mode(0o755)).unwrap();
    // running as root, mode 000 still reads: then there is nothing to list (the assert says which case it is)
    let left: Vec<&str> = a.skipped().iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(left, if root { vec![] } else { vec!["program/"] });
}

/// The owner filter (review A2): the answer for `program.tasks` holds ONLY `program.tasks.*` (no `fs.*`, no `module.*`, no other program);
/// without an owner (fs-settings) everything is there.
#[test]
fn a_program_sees_only_its_own_and_none_sees_all() {
    let (top, places) = places();
    let modules = top.path().join("modules");
    let programs = top.path().join("programs");
    write(&modules, "plan", &plan_file("module.plan"));
    write(&programs, "tasks", &plan_file("program.tasks"));
    write(&programs, "tasks-extra", &plan_file("program.tasks-extra"));
    let a = AppSettings::gather(
        &registry(),
        &places,
        &[
            (OwnerKind::Module, modules.as_path()),
            (OwnerKind::Program, programs.as_path()),
        ],
    )
    .expect("gathers");
    assert_eq!(a.skipped().len(), 0, "{:?}", a.skipped());
    let keys = |v: &SettingsView| -> Vec<String> {
        v.groups
            .iter()
            .flat_map(|g| g.entries.iter().map(|e| e.key.clone()))
            .collect()
    };
    let tasks = Owner::new(OwnerKind::Program, "tasks").unwrap();
    let own = a
        .answer_for(Some(&tasks), "app.settings", None)
        .expect("answered");
    assert_eq!(keys(&own), ["program.tasks.show"]);
    assert_eq!(a.answer_for(Some(&tasks), "app.undo", None), None);
    let all = keys(&a.answer_for(None, "app.settings", None).unwrap());
    for k in [
        "program.tasks.show",
        "program.tasks-extra.show",
        "module.plan.show",
        "fs.mcp.enabled",
    ] {
        assert!(all.iter().any(|x| x == k), "{k} in {all:?}");
    }
    // the port of fs-forms-run: a program window asks with its owner
    let ask =
        fs_starter_host::app_settings::OwnerAsk::program(std::sync::Arc::new(a), "tasks").unwrap();
    assert_eq!(keys(&ask.ask()), ["program.tasks.show"]);
}

/// A6 with installed package files: the window of `tasks` is served exactly `program.tasks.*` (not nobody, not all), fs-settings (package
/// `settings`) everything, a window with no known owner nothing. (Mutants "program -> nobody" and "program -> all" are red.)
#[test]
fn the_owner_of_a_window_decides_what_it_is_served() {
    let (top, places) = places();
    let programs = top.path().join("programs");
    write(&programs, "tasks", &plan_file("program.tasks"));
    write(&programs, "tasks-extra", &plan_file("program.tasks-extra"));
    let a = std::sync::Arc::new(
        AppSettings::gather(
            &registry(),
            &places,
            &[(OwnerKind::Program, programs.as_path())],
        )
        .expect("gathers"),
    );
    let keys = |program: Option<&str>| -> Vec<String> {
        let v = fs_starter_host::settings_window::owner_ask(a.clone(), program).ask();
        let mut k: Vec<String> = v
            .groups
            .iter()
            .flat_map(|g| g.entries.iter().map(|e| e.key.clone()))
            .collect();
        k.sort();
        k
    };
    assert_eq!(keys(Some("tasks")), ["program.tasks.show"]);
    assert_eq!(keys(None), Vec::<String>::new());
    let all = keys(Some("settings"));
    for k in [
        "program.tasks.show",
        "program.tasks-extra.show",
        "fs.mcp.enabled",
    ] {
        assert!(all.iter().any(|x| x == k), "{k} in {all:?}");
    }
}
