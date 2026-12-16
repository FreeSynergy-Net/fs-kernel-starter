//! The host's read of one program's own keys, over two memory stores (the connection of `open()` and the one of `manage()`).
//!
//! Pattern: none - tests.

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind, ThemeName};
use fs_settings::{FRONTEND, MemoryStore, STYLE, ShellSettings};
use fs_starter::StarterSettings;

use super::*;
use crate::look_read::catalog_with_frontends;

fn name(text: &str) -> ProgramName {
    ProgramName::new(text).expect("program")
}

fn theme(word: &str) -> ThemeName {
    ThemeName::parse(word).expect("theme name")
}

fn catalog() -> Catalog {
    let registry = MemoryRegistry::new(Origin::System)
        .with(ThemeKind::Style, &theme("soft"), "s")
        .with(ThemeKind::Style, &theme("mine"), "m");
    catalog_with_frontends(&registry, &["core".to_owned(), "sources".to_owned()]).expect("catalog")
}

fn frontend_key() -> SettingKey {
    ShellSettings::key(FRONTEND).expect("key")
}

fn style_key() -> SettingKey {
    StarterSettings::key(STYLE).expect("key")
}

fn put(store: &MemoryStore, scope: &Scope, key: &SettingKey, word: &str) {
    store
        .write(
            scope,
            Place::Profile,
            0,
            key,
            Some(&Raw::Str(word.to_owned())),
        )
        .expect("written");
}

fn keys(general: &MemoryStore, own: &MemoryStore) -> OwnKeys {
    OwnKeys::over(
        Arc::new(general.clone()),
        Arc::new(own.clone()),
        name("installer"),
    )
}

#[test]
fn the_value_of_the_program_wins_over_the_one_for_all_programs() {
    let (general, own) = (MemoryStore::default(), MemoryStore::default());
    let me = Scope::Program(name("installer"));
    put(&general, &Scope::General, &frontend_key(), "core");
    put(&general, &Scope::General, &style_key(), "soft");
    assert_eq!(
        keys(&general, &own).frontend(catalog()).as_deref(),
        Some("core")
    );
    assert_eq!(
        keys(&general, &own).look(catalog()).global.theme.as_deref(),
        Some("soft")
    );
    put(&own, &me, &frontend_key(), "sources");
    put(&own, &me, &style_key(), "mine");
    assert_eq!(
        keys(&general, &own).frontend(catalog()).as_deref(),
        Some("sources")
    );
    // one effective value: the program's, so nothing is left in the layer of all programs
    let look = keys(&general, &own).look(catalog());
    assert_eq!(look.program.theme.as_deref(), Some("mine"));
    assert_eq!(look.global.theme, None);
    assert_eq!(look.unread, None);
}

#[test]
fn the_value_of_another_program_is_never_used() {
    let (general, own) = (MemoryStore::default(), MemoryStore::default());
    let other = Scope::Program(name("tasks"));
    put(&own, &other, &frontend_key(), "sources");
    put(&own, &other, &style_key(), "mine");
    assert_eq!(keys(&general, &own).frontend(catalog()), None);
    assert_eq!(keys(&general, &own).look(catalog()).program.theme, None);
    let kept = keys(&general, &own).0;
    assert_eq!(
        kept.profile(&other, Place::Profile, 0),
        Snapshot::default(),
        "even when asked for it"
    );
}

#[test]
fn a_foreign_key_of_the_same_program_never_comes_out() {
    let (general, own) = (MemoryStore::default(), MemoryStore::default());
    let me = Scope::Program(name("installer"));
    let foreign = SettingKey::parse("fs.installer.token").expect("key");
    put(&own, &me, &foreign, "secret");
    put(&own, &me, &frontend_key(), "sources");
    let got = keys(&general, &own).0.profile(&me, Place::Profile, 0);
    assert_eq!(got.values.keys().collect::<Vec<_>>(), [&frontend_key()]);
    assert_eq!(got.problems.len(), 0);
}

#[test]
fn nothing_is_written_through_it() {
    let (general, own) = (MemoryStore::default(), MemoryStore::default());
    let me = Scope::Program(name("installer"));
    put(&own, &me, &frontend_key(), "sources");
    let before = own.profile(&me, Place::Profile, 0);
    let store = keys(&general, &own).0;
    let word = Raw::Str("core".to_owned());
    for scope in [&me, &Scope::General] {
        assert!(
            store
                .write(scope, Place::Profile, 0, &frontend_key(), Some(&word))
                .is_err()
        );
        assert!(store.clear(scope, 0).is_err());
    }
    assert!(store.update_index(&mut |_| Ok(())).is_err());
    assert_eq!(own.profile(&me, Place::Profile, 0), before);
    assert!(
        general
            .profile(&Scope::General, Place::Profile, 0)
            .values
            .is_empty()
    );
}

#[test]
fn an_unreachable_service_leaves_the_next_layer_and_one_line() {
    let general = MemoryStore::default();
    put(&general, &Scope::General, &style_key(), "soft");
    let dir = tempfile::tempdir().expect("folder");
    let gone = OwnKeys::of_service(
        Arc::new(general),
        &dir.path().join("none.sock"),
        name("installer"),
    );
    let look = gone.look(catalog());
    assert_eq!(look.global.theme.as_deref(), Some("soft"));
    assert_eq!(look.program.theme, None);
    let line = look.unread.expect("said");
    assert!(
        line.contains("own-keys-unread program=installer") && !line.contains('\n'),
        "{line}"
    );
}

#[test]
fn the_shipped_data_owns_the_shell_and_the_look_keys_only() {
    let keys = HostKeys::parse(DATA);
    assert_eq!(keys.0, ["fs.shell.", "fs.look."]);
    assert!(keys.owns(&frontend_key()) && keys.owns(&style_key()));
    assert!(!keys.owns(&SettingKey::parse("fs.open.when-open").expect("key")));
}
