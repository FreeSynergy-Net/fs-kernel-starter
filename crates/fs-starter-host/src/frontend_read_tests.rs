//! The stored frontend choice out of settings over a memory store: per program, no choice means none, the offer list is the installed
//! frontends.
//!
//! Pattern: none - tests.

use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin};
use fs_settings::{MemoryStore, NoSystem, Place, Raw, Scope, SettingsStore};

use super::*;

fn open(store: &MemoryStore, program: &str, installed: &[&str]) -> Settings {
    let installed: Vec<String> = installed.iter().map(|s| (*s).to_owned()).collect();
    Settings::open(
        ProgramName::new(program).expect("program"),
        catalog_with_frontends(&MemoryRegistry::new(Origin::System), &installed).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    )
}

fn put(store: &MemoryStore, scope: &Scope, word: &str) {
    let key = ShellSettings::key(FRONTEND).expect("key");
    store
        .write(
            scope,
            Place::Profile,
            0,
            &key,
            Some(&Raw::Str(word.to_owned())),
        )
        .expect("written");
}

#[test]
fn nothing_chosen_is_no_choice_even_though_the_declaration_has_a_default() {
    let store = MemoryStore::default();
    assert_eq!(
        stored(&open(&store, "calendars", &["calendar", "board"])),
        None
    );
}

#[test]
fn the_choice_of_the_program_is_read() {
    let store = MemoryStore::default();
    put(
        &store,
        &Scope::Program(ProgramName::new("calendars").expect("program")),
        "board",
    );
    let got = stored(&open(&store, "calendars", &["calendar", "board"]));
    assert_eq!(got.as_deref(), Some("board"));
}

/// The installer has no key of its own: `fs.shell.frontend` of the program `installer` is its choice (frontends `installer` and
/// `installer-simple`), the reader is `stored` over the program's settings, and `StoredPreference` turns it into the frontend that opens.
#[test]
fn the_installer_choice_is_read_and_opens_the_simple_frontend() {
    let store = MemoryStore::default();
    let installed = ["installer", "installer-simple"];
    assert_eq!(stored(&open(&store, "installer", &installed)), None);
    put(
        &store,
        &Scope::Program(ProgramName::new("installer").expect("program")),
        "installer-simple",
    );
    let got = stored(&open(&store, "installer", &installed));
    assert_eq!(got.as_deref(), Some("installer-simple"));
    let program = fs_starter::ProgramName::parse("installer").expect("program");
    let fixed = Fixed(Some("installer-simple"));
    let id = StoredPreference::new(&fixed, Vec::new()).frontend(&program);
    assert_eq!(
        id.as_ref().map(FrontendId::as_str),
        Some("installer-simple")
    );
}

#[test]
fn the_choice_of_one_program_is_not_the_choice_of_another() {
    let store = MemoryStore::default();
    put(
        &store,
        &Scope::Program(ProgramName::new("calendars").expect("program")),
        "board",
    );
    assert_eq!(stored(&open(&store, "tasks", &["list", "board"])), None);
}

#[test]
fn an_old_id_is_read_when_the_list_of_readable_ids_names_it() {
    let store = MemoryStore::default();
    put(
        &store,
        &Scope::Program(ProgramName::new("calendars").expect("program")),
        "calendar-week",
    );
    let got = stored(&open(&store, "calendars", &["calendar", "calendar-week"]));
    assert_eq!(got.as_deref(), Some("calendar-week"));
    let refused = stored(&open(&store, "calendars", &["calendar"]));
    assert_eq!(
        refused, None,
        "outside the list the settings hold no choice"
    );
}

#[test]
fn the_installed_frontends_are_the_offer_list() {
    let catalog = catalog_with_frontends(
        &MemoryRegistry::new(Origin::System),
        &["calendar".to_owned(), "board".to_owned()],
    )
    .expect("catalog");
    let key = ShellSettings::key(FRONTEND).expect("key");
    let text = format!("{:?}", catalog.get(&key).expect("declared"));
    assert!(
        text.contains("calendar") && text.contains("board"),
        "{text}"
    );
}

struct Fixed(Option<&'static str>);

impl SettingsStart for Fixed {
    fn open_line(&self, _: &str) -> Option<String> {
        None
    }
    fn wanted(
        &self,
        word: Option<String>,
        _: &ProgramName,
        _: &dyn ThemeRegistry,
    ) -> (crate::look::Wanted, Option<String>) {
        (
            crate::look::Wanted {
                word,
                ..crate::look::Wanted::default()
            },
            None,
        )
    }
    fn frontend(&self, _: &ProgramName, _: &[String]) -> Option<String> {
        self.0.map(str::to_owned)
    }
}

#[test]
fn the_text_becomes_a_frontend_id_once_and_a_bad_text_is_no_choice() {
    let program = fs_starter::ProgramName::parse("calendars").expect("program");
    let ok = Fixed(Some("board"));
    let got = StoredPreference::new(&ok, Vec::new()).frontend(&program);
    assert_eq!(got.as_ref().map(FrontendId::as_str), Some("board"));
    for bad in ["", "Board", "--style", "a b", "../x", "core"] {
        let fixed = Fixed(Some(bad));
        assert_eq!(
            StoredPreference::new(&fixed, Vec::new()).frontend(&program),
            None,
            "{bad:?}"
        );
    }
}
