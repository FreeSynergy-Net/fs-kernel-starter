//! The contract `settings` in the host: the window of a program is served ONLY its own settings (review A2), fs-settings all of them; the
//! rows of the form are the answer of `app.settings` (`AppSettings`), worded by the given words. The host answers the contract itself, no
//! module is looked up (`StarterSources::with_settings`).
//!
//! Pattern: Characterization test - the port `Sources` of fs-forms-run against the answer of `AppSettings`.

use std::path::Path;
use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind};
use fs_forms_run::{SETTINGS_CONTRACT, Sources, Want};
use fs_settings::OwnerKind;
use fs_starter::SystemPlaces;
use fs_starter_host::app_settings::{AppSettings, OwnerAsk};
use fs_starter_host::sources::{Say, SettingsHost, StarterSources};

fn want() -> Want {
    Want {
        n: 1,
        range: format!("{SETTINGS_CONTRACT}@>=0.1, <0.2"),
        data_type: "Setting".to_owned(),
        scope: String::new(),
        forms: Vec::new(),
        follows: None,
    }
}

fn settings() -> Arc<AppSettings> {
    let registry = MemoryRegistry::new(Origin::System).with(ThemeKind::Style, "soft", "css");
    let none: [(OwnerKind, &Path); 0] = [];
    let places = SystemPlaces::for_test(vec![], 0);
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
#[cfg(unix)]
fn without_a_program_every_setting_is_served_worded_by_the_description() {
    let host = SettingsHost::new(OwnerAsk::all(settings()), words());
    let sources = StarterSources::standard().with_settings(host);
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
#[cfg(unix)]
fn a_program_window_is_served_only_its_owner() {
    let host = SettingsHost::new(OwnerAsk::program(settings(), "tasks").unwrap(), words());
    let sources = StarterSources::standard().with_settings(host);
    assert_eq!(keys(&sources), Vec::<String>::new());
}

/// Without `with_settings` the contract is no module: said as unknown, never answered with made-up rows.
#[test]
#[cfg(unix)]
fn without_the_host_part_the_contract_is_unknown() {
    let sources = StarterSources::standard();
    assert!(
        sources
            .connect_wanted(&[want()], None, Path::new(""))
            .is_err()
    );
}
