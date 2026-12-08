//! The contract `settings` in the host: the window of a program is served ONLY its own settings (review A2), fs-settings all of them; the
//! rows of the form are the answer of `app.settings` (`AppSettings`), worded by the given words. The host answers the contract itself, no
//! module is looked up (`StarterSources::with_settings`).
//!
//! Pattern: Characterization test - the port `Sources` of fs-forms-run against the answer of `AppSettings`.

mod support;
use support::install::{no_system, no_system_sources};

use std::path::Path;
use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind};
use fs_forms_run::{Config, SETTINGS_CONTRACT, Sources, Want};
use fs_settings::OwnerKind;
use fs_starter::SystemPlaces;
use fs_starter_host::app_settings::{AppSettings, OwnerAsk};
use fs_starter_host::settings_window::{SETTINGS_PROGRAM, bind, host_for_in, owner_ask};
use fs_starter_host::sources::{Say, SettingsHost, StarterSources};

fn want() -> Want {
    Want {
        n: 1,
        range: format!("{SETTINGS_CONTRACT}@>=0.1, <0.2"),
        data_type: "Setting".to_owned(),
        scope: String::new(),
        forms: Vec::new(),
        follows: None,
        template: None,
    }
}

/// No system place at all (only the scaffold's own file is read); the same two constructors as `tests/app_settings.rs`.
#[cfg(unix)]
fn no_places() -> SystemPlaces {
    SystemPlaces::for_test(vec![], 0)
}
#[cfg(windows)]
fn no_places() -> SystemPlaces {
    SystemPlaces::for_test_as_user(vec![])
}

fn settings() -> Arc<AppSettings> {
    let registry = MemoryRegistry::new(Origin::System).with(ThemeKind::Style, "soft", "css");
    let none: [(OwnerKind, &Path); 0] = [];
    let places = no_places();
    Arc::new(AppSettings::gather(&registry, &places, &none).expect("the scaffold file gathers"))
}

fn words() -> Say {
    Arc::new(|k| (k == "setting-group-ai").then(|| "AI".to_owned()))
}

fn keys(sources: &StarterSources) -> Vec<String> {
    let records = sources
        .connect_wanted(&[want()], None, Path::new(""))
        .expect("the contract settings is answered by the host");
    records
        .forms()
        .iter()
        .flat_map(|f| f.rows.iter().map(|r| r.key.clone()))
        .collect()
}

/// fs-settings (no program): every owner, here the four scaffold entries and more; the words are the given ones.
#[test]
fn without_a_program_every_setting_is_served_worded_by_the_description() {
    let host = SettingsHost::new(OwnerAsk::all(settings()), words());
    let sources = no_system_sources().with_settings(host);
    let k = keys(&sources);
    assert!(k.iter().any(|k| k == "fs.mcp.enabled"), "{k:?}");
    let records = sources
        .connect_wanted(&[want()], None, Path::new(""))
        .unwrap();
    let first = &records.forms()[0].rows[0];
    assert_eq!(first.all("columns")[0], "AI");
}

/// A window of the program `tasks` (A2): the scaffold's `fs.*` are not its own, so the list is empty; never the list of all.
#[test]
fn a_program_window_is_served_only_its_owner() {
    let host = SettingsHost::new(OwnerAsk::program(settings(), "tasks").unwrap(), words());
    let sources = no_system_sources().with_settings(host);
    assert_eq!(keys(&sources), Vec::<String>::new());
}

/// Without `with_settings` the contract is no module: said as unknown, never answered with made-up rows.
#[test]
fn without_the_host_part_the_contract_is_unknown() {
    let sources = no_system_sources();
    assert!(
        sources
            .connect_wanted(&[want()], None, Path::new(""))
            .is_err()
    );
}

/// A6, fail-closed: the owner of a window is the program it says it is; all owners only for fs-settings; with no known owner NOTHING.
#[test]
fn only_fs_settings_is_served_all_and_an_unknown_owner_is_served_nothing() {
    let served = |program: Option<&str>| {
        let sources = no_system_sources()
            .with_settings(SettingsHost::new(owner_ask(settings(), program), words()));
        keys(&sources)
    };
    assert!(
        served(Some(SETTINGS_PROGRAM))
            .iter()
            .any(|k| k == "fs.mcp.enabled")
    );
    assert_eq!(
        served(Some("tasks")),
        Vec::<String>::new(),
        "a program: only its own"
    );
    assert_eq!(
        served(None),
        Vec::<String>::new(),
        "no program: nothing, not all"
    );
    assert_eq!(
        served(Some("Not A Name!")),
        Vec::<String>::new(),
        "no program name: nothing"
    );
}

/// Copy of fs-forms `forms/settings/S-F1-liste.toml` (the description of the settings window; it names the contract `settings`).
const LIST: &str = "tests/data/settings-list-sample.toml";

fn config(description: &str) -> Config {
    Config {
        description: Some(Path::new(env!("CARGO_MANIFEST_DIR")).join(description)),
        ..Config::default()
    }
}

/// `host_for` and `bind` (S4): a description that names `settings` gets the host (owner from the program, not from the file), another
/// description or none gets no host and the sources stay as they are.
#[test]
fn host_for_builds_the_host_only_for_a_description_that_names_settings() {
    assert!(host_for_in(&no_system(), &config(LIST), Some("tasks")).is_some());
    assert!(
        host_for_in(&no_system(), &config(LIST), None).is_some(),
        "no owner: a host that serves nothing, no module search"
    );
    assert!(
        host_for_in(
            &no_system(),
            &config("tests/data/board-sample.toml"),
            Some("tasks")
        )
        .is_none()
    );
    assert!(host_for_in(&no_system(), &Config::default(), Some("tasks")).is_none());
    let none = bind(
        no_system_sources(),
        &config("tests/data/board-sample.toml"),
        Some("tasks"),
    );
    assert!(
        none.connect_wanted(&[want()], None, Path::new("")).is_err(),
        "unbound: the contract is unknown"
    );
    let bound = bind(no_system_sources(), &config(LIST), Some("tasks"));
    assert_eq!(keys(&bound), Vec::<String>::new());
    let loose = bind(no_system_sources(), &config(LIST), None);
    assert_eq!(
        keys(&loose),
        Vec::<String>::new(),
        "a loose description is not fs-settings"
    );
}

/// MW-3: the settings are one more part of a window with a module, whatever source comes first; their rows carry THEIR source.
#[test]
fn the_settings_are_one_part_beside_a_module_that_is_missing() {
    use fs_starter_host::sources::ModuleName;
    let host = SettingsHost::new(OwnerAsk::all(settings()), words());
    let sources = no_system_sources()
        .with_settings(host)
        .declaring([ModuleName::of_range("ghost")].into_iter().collect());
    let mut ghost = want();
    ghost.range = "ghost@>=0.1, <0.2".to_owned();
    let mut own = want();
    own.n = 2;
    let records = sources
        .connect_wanted(&[ghost, own], None, Path::new(""))
        .expect("the settings are there");
    let forms = records.forms();
    assert!(forms.iter().all(|f| f.source == 2) && !forms[0].rows.is_empty());
    let problems = records.source_problems();
    assert_eq!(
        (problems.len(), problems[0].0, problems[0].1.code.as_str()),
        (1, 1, "host-notice-source-unknown")
    );
}
