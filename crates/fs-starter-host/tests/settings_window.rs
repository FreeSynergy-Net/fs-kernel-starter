//! Who reaches the settings module through a window (review A2/A6, W-3 F1): only the installed settings program, as the checked
//! system folder of its package. A description that names the contract `settings` anywhere else is refused before anything is looked
//! up, so it reads nothing and writes nothing. The module's door itself still serves every connection of the person (honest limit).
//!
//! Pattern: Contract test - the port `Sources` of fs-forms-run against the border of the host.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use fs_forms_run::{Sources, Want};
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
    let owner = fs::metadata(top.path()).unwrap().uid();
    let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], owner);
    (top, places)
}

/// What the window of `description` gets, with `settings` declared as a module of it.
fn answer(places: &SystemPlaces, description: Option<&Path>) -> String {
    let sources = StarterSources::new(Modules::in_places(places), Limits::default())
        .declaring([ModuleName::of_range("settings")].into_iter().collect())
        .window_of_description(description);
    sources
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
    fs::create_dir_all(&copy).unwrap();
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
