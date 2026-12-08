//! Who reaches the settings module through a window (review A2/A6, W-3 F1): only the installed settings program, as the checked
//! system folder of its package. A description that names the contract `settings` anywhere else is refused before anything is looked
//! up, so it reads nothing and writes nothing. The module's door itself still serves every connection of the person (honest limit).
//!
//! Pattern: Contract test - the port `Sources` of fs-forms-run against the border of the host.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use fs_forms_run::{SettingsReach, Sources, Want};
use fs_starter::SystemPlaces;
use fs_starter_host::settings_window::{SETTINGS_PROGRAM, owner_ask};
use fs_starter_host::sources::{Limits, ModuleName, Modules, StarterSources};

const NOT_DECLARED: &str = "host-notice-source-module-not-declared";
/// Admitted: the module is looked for (none is installed here).
const LOOKED_FOR: &str = "host-notice-source-unknown";

fn want() -> Want {
    Want {
        n: 1,
        range: "settings@>=0.1, <0.2".to_owned(),
        data_type: "Setting".to_owned(),
        scope: String::new(),
        forms: Vec::new(),
        follows: None,
        template: None,
    }
}

/// A temp folder as the one system place, with the program folders `names`.
fn system(names: &[&str]) -> (tempfile::TempDir, SystemPlaces) {
    let top = tempfile::tempdir().unwrap();
    fs::set_permissions(top.path(), fs::Permissions::from_mode(0o755)).unwrap();
    let programs = top.path().join("programs");
    for folder in std::iter::once(programs.clone()).chain(names.iter().map(|n| programs.join(n))) {
        fs::create_dir_all(&folder).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    }
    for name in names {
        package(&programs.join(name), name);
    }
    let owner = fs::metadata(top.path()).unwrap().uid();
    let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], owner);
    (top, places)
}

/// A data package at `folder` whose file names `program`.
fn package(folder: &Path, program: &str) {
    fs::create_dir_all(folder).unwrap();
    let text = format!("[program]\nname = \"{program}\"\n");
    fs::write(folder.join("scaffold.toml"), text).unwrap();
}

fn window(places: &SystemPlaces, description: Option<&Path>) -> StarterSources {
    StarterSources::new(Modules::in_places(places), Limits::default())
        .declaring([ModuleName::of_range("settings")].into_iter().collect())
        .window_of_description(description)
}

/// What the window of `description` gets, with `settings` declared as a module of it.
fn answer(places: &SystemPlaces, description: Option<&Path>) -> String {
    window(places, description)
        .connect_wanted(&[want()], None, Path::new(""))
        .err()
        .expect("no settings module is installed here")
        .code
}

#[test]
fn only_the_installed_settings_program_reaches_the_settings_module() {
    let (top, places) = system(&[SETTINGS_PROGRAM, "calendars"]);
    let programs: PathBuf = places.programs().expect("a programs folder");
    let own = programs.join(SETTINGS_PROGRAM);
    assert_eq!(answer(&places, Some(&own)), LOOKED_FOR);
    // a foreign description with a `settings` source: another program, a copy that calls itself settings, a file, none
    let copy = top.path().join("copy").join(SETTINGS_PROGRAM);
    package(&copy, SETTINGS_PROGRAM);
    for foreign in [
        Some(programs.join("calendars")),
        Some(copy),
        Some(own.join("forms/x.toml")),
        None,
    ] {
        assert_eq!(
            answer(&places, foreign.as_deref()),
            NOT_DECLARED,
            "{foreign:?}"
        );
    }
}

/// The three rows of the review of W-3 (host side of F1): who the window may change settings for.
#[test]
fn only_the_installed_settings_program_may_change_settings() {
    let (top, places) = system(&[SETTINGS_PROGRAM, "calendars"]);
    let programs = places.programs().expect("a programs folder");
    let reach = |d: Option<&Path>| format!("{:?}", window(&places, d).window_settings_reach());
    let everything = format!("{:?}", SettingsReach::everything());
    let read_only = format!("{:?}", SettingsReach::read_only());
    assert_ne!(everything, read_only);
    // installed settings program
    assert_eq!(reach(Some(&programs.join(SETTINGS_PROGRAM))), everything);
    // a loose `settings` or `fs-settings`, in a folder of either name
    for field in ["settings", "fs-settings", "fs-fs-settings", "Settings"] {
        let loose = top.path().join("loose").join(field);
        package(&loose, field);
        assert_eq!(reach(Some(&loose)), read_only, "{field}");
    }
    // another installed program, and no description
    assert_eq!(reach(Some(&programs.join("calendars"))), read_only);
    assert_eq!(reach(None), read_only);
}

/// D2-b without an installed settings program: the developer's folder keeps its name and gets nothing.
#[test]
fn a_loose_settings_package_gets_nothing_where_none_is_installed() {
    let (top, places) = system(&[]);
    let loose = top.path().join("loose").join(SETTINGS_PROGRAM);
    package(&loose, SETTINGS_PROGRAM);
    assert_eq!(answer(&places, Some(&loose)), NOT_DECLARED);
    assert_eq!(
        format!(
            "{:?}",
            window(&places, Some(&loose)).window_settings_reach()
        ),
        format!("{:?}", SettingsReach::read_only())
    );
}

/// The one-module way (`Sources::connect`) asks the same border.
#[test]
fn the_single_connect_asks_the_settings_border_too() {
    let (_top, places) = system(&[SETTINGS_PROGRAM, "calendars"]);
    let programs = places.programs().expect("a programs folder");
    let ask = |name: &str| {
        window(&places, Some(&programs.join(name)))
            .connect(&want().range, None, Path::new(""))
            .err()
            .expect("no settings module is installed here")
            .code
    };
    assert_eq!(ask("calendars"), NOT_DECLARED);
    assert_eq!(ask(SETTINGS_PROGRAM), LOOKED_FOR);
}

/// The settings folder must pass the system check itself.
#[test]
fn a_settings_folder_others_may_write_is_not_the_settings_program() {
    let (_top, places) = system(&[SETTINGS_PROGRAM]);
    let own = places.programs().unwrap().join(SETTINGS_PROGRAM);
    fs::set_permissions(&own, fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(answer(&places, Some(&own)), NOT_DECLARED);
}

/// The old owner rule of `AppSettings` (kept until SN-15): all owners only for fs-settings, nothing without a known owner.
#[test]
fn the_owner_rule_of_the_old_answer_still_holds() {
    use fs_components_styles::theme_registry::{MemoryRegistry, Origin};
    use fs_settings::{OwnerKind, SettingsView};
    use fs_starter_host::app_settings::AppSettings;
    use std::sync::Arc;

    let (_top, places) = system(&[]);
    let none: [(OwnerKind, &Path); 0] = [];
    let settings = Arc::new(
        AppSettings::gather(&MemoryRegistry::new(Origin::System), &places, &none).unwrap(),
    );
    let all = owner_ask(Arc::clone(&settings), Some(SETTINGS_PROGRAM)).ask();
    assert_ne!(all, SettingsView::default());
    for program in [Some("tasks"), None, Some("Not A Name!")] {
        let view = owner_ask(Arc::clone(&settings), program).ask();
        assert_eq!(view, SettingsView::default(), "{program:?}");
    }
}
