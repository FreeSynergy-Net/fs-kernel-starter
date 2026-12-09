//! The borders the window tests cannot see from outside: the page sources and the panel's reach.
//!
//! Pattern: Table-driven test.

use fs_forms_run::{SettingsPort, SettingsReach, Sources};
use fs_settings::ProgramName;
use std::sync::Arc;

use super::{SettingsGrant, TheSettingsProgram};
use crate::settings_port::{InstalledSettings, SETTINGS_DESCRIPTION, port_of};
use crate::sources::{Limits, ModuleName, Modules, StarterSources};

fn places_of(top: &std::path::Path) -> fs_starter::SystemPlaces {
    let owner = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(top).unwrap());
    fs_starter::SystemPlaces::for_test(vec![top.to_path_buf()], owner)
}

fn window() -> StarterSources {
    let none = tempfile::tempdir().unwrap();
    let places = places_of(none.path());
    StarterSources::new(Modules::in_places(&places), Limits::default())
        .declaring([ModuleName::of_range("calendars")].into_iter().collect())
}

/// The page keeps none of the window's declared modules: its first source and nothing beside it. It never writes.
#[test]
fn the_settings_page_does_not_keep_the_window_s_modules() {
    let page = window().for_settings_page();
    let (calendars, other) = (
        ModuleName::of_range("calendars"),
        ModuleName::of_range("tasks"),
    );
    let settings = ModuleName::of_range("settings");
    assert!(page.admits(&other, &other).is_some());
    assert!(page.admits(&calendars, &settings).is_none());
    assert!(page.admits(&settings, &settings).is_some());
    assert_eq!(
        said(&page.window_settings_reach()),
        said(&SettingsReach::read_only())
    );
}

fn said(reach: &SettingsReach) -> String {
    format!("{reach:?}")
}

/// The second path (`app.settings`) follows the same grant as the window.
#[test]
fn the_panel_reaches_as_far_as_the_window_was_granted() {
    let tasks = || ProgramName::new("tasks").unwrap();
    let top = tempfile::tempdir().unwrap();
    let file = top.path().join("page.toml");
    std::fs::write(&file, "").unwrap();
    let parts = |grant: Arc<dyn SettingsGrant>| {
        InstalledSettings::new(
            tasks(),
            Vec::new(),
            file.clone(),
            places_of(top.path()),
            Arc::new(fs_forms_run::NoSources),
        )
        .granted(grant)
        .settings()
        .expect("parts")
        .reach
    };
    assert_eq!(
        said(&parts(Arc::new(TheSettingsProgram))),
        said(&SettingsReach::everything())
    );
    assert_eq!(
        said(&parts(window().settings_grant())),
        said(&SettingsReach::program(tasks(), Vec::new()))
    );
}

/// K3: the port `bind` attaches carries the grant of its window: the settings program's panel reaches everything, any other
/// window's panel the program only.
#[test]
fn the_bound_port_is_handed_the_grant_of_its_window() {
    let top = tempfile::tempdir().unwrap();
    let places = places_of(top.path());
    let share = places.programs().unwrap().parent().unwrap().to_path_buf();
    let page = share.join(SETTINGS_DESCRIPTION);
    std::fs::create_dir_all(page.parent().unwrap()).unwrap();
    std::fs::write(&page, "").unwrap();
    let reach = |grant: Option<Arc<dyn SettingsGrant>>| {
        let mut window = StarterSources::new(Modules::in_places(&places), Limits::default());
        if let Some(grant) = grant {
            window.settings = grant;
        }
        let port = port_of(&window, "tasks", Vec::new()).expect("a port");
        said(&port.settings().expect("parts").reach)
    };
    assert_eq!(
        reach(Some(Arc::new(TheSettingsProgram))),
        said(&SettingsReach::everything())
    );
    let tasks = ProgramName::new("tasks").unwrap();
    assert_eq!(
        reach(None),
        said(&SettingsReach::program(tasks, Vec::new()))
    );
}
