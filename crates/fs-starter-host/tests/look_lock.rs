//! The lock of the administrator over the theme (decision 8e), the registry of the host and the hand-over of the words to the window host.
use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind, ThemeName};
use fs_settings::{MemoryStore, NoSystem, ProgramName, Settings};
use fs_starter::{StarterSettings, THEME};
use fs_starter_host::look::{Layer, Locked, Stage, Wanted, hand_over, resolve};
use fs_starter_host::look_read::{catalog_with_look, read_layers, read_lock};
use fs_starter_host::look_registry::HostRegistry;

fn style_name(word: &str) -> ThemeName {
    ThemeName::parse(word).expect("theme name")
}

fn registry() -> MemoryRegistry {
    MemoryRegistry::new(Origin::System)
        .with(ThemeKind::Style, &style_name("admin"), "a")
        .with(ThemeKind::Style, &style_name("soft"), "s")
        .with(ThemeKind::Style, &style_name("mine"), "m")
        .with(ThemeKind::IconSet, &style_name("lines"), "l")
}

fn theme(name: &str) -> Layer {
    Layer {
        theme: Some(name.to_owned()),
        ..Layer::default()
    }
}

fn wanted(word: Option<&str>, program: Option<&str>, global: Option<&str>) -> Wanted {
    Wanted {
        word: word.map(str::to_owned),
        program: program.map(theme).unwrap_or_default(),
        global: global.map(theme).unwrap_or_default(),
        locked: None,
    }
}

fn open(store: &MemoryStore, reg: &MemoryRegistry) -> Settings {
    Settings::open(
        ProgramName::new("tasks").expect("program"),
        catalog_with_look(reg).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    )
}

fn locked(name: &str) -> Locked {
    Locked {
        theme: name.to_owned(),
        reason: "corporate look".to_owned(),
        by: "admin".to_owned(),
    }
}

/// Decision 8e (1), with a lock: the word is ignored, a visible line says who locked, why and where it is set.
#[test]
fn a_lock_beats_the_word_and_says_so() {
    let mut w = wanted(Some("mine"), Some("soft"), None);
    w.locked = Some(locked("admin"));
    let l = resolve(&w, &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("admin", Stage::Locked));
    assert_eq!(l.notices.len(), 1);
    let n = &l.notices[0];
    assert!(
        n.contains("look-word-ignored")
            && n.contains("word=mine")
            && n.contains("by=admin")
            && n.contains("corporate look")
            && n.contains("fs.look.theme"),
        "{n}"
    );
    // the word that equals the lock needs no line; a lock without a word needs none either
    let mut same = wanted(Some("admin"), None, None);
    same.locked = Some(locked("admin"));
    assert_eq!(resolve(&same, &registry()).notices, Vec::<String>::new());
    let mut none = wanted(None, None, None);
    none.locked = Some(locked("soft"));
    assert_eq!(resolve(&none, &registry()).theme_from, Stage::Locked);
}

/// Decision 8e (1), without a lock: the word stays on top. A lock on a name the registry lacks is not applied, with a line.
#[test]
fn without_a_lock_the_word_stays_on_top_and_a_lost_lock_is_said() {
    assert_eq!(
        resolve(&wanted(Some("mine"), Some("soft"), None), &registry()).theme_from,
        Stage::Word
    );
    let mut w = wanted(Some("mine"), None, None);
    w.locked = Some(locked("ghost"));
    let l = resolve(&w, &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("mine", Stage::Word));
    assert!(l.notices[0].contains("stage=locked"), "{:?}", l.notices);
}

/// The lock as fs-settings holds it (an instance lock set by an admin) is read with its reason and who.
#[test]
fn the_admin_lock_of_fs_settings_is_read() {
    use fs_settings::{Admin, GrantedLockRights, LockGrant, Value, system_clock};
    let store = MemoryStore::new();
    let settings = open(&store, &registry());
    assert_eq!(read_lock(&settings), None);
    let admin = Admin {
        store: Arc::new(store.clone()),
        rights: Arc::new(GrantedLockRights(LockGrant::InstanceAdmin)),
        by: fs_kernel_types::BasicValue::parse("https://example.org/people/admin").expect("iri"),
        catalog: catalog_with_look(&registry()).expect("catalog"),
        clock: system_clock,
    };
    admin
        .lock(
            &StarterSettings::key(THEME).expect("key"),
            &Value::Choice("soft".into()),
            "corporate look",
        )
        .expect("locked");
    settings.refresh();
    let got = read_lock(&settings).expect("locked");
    assert_eq!(
        (got.theme.as_str(), got.reason.as_str()),
        ("soft", "corporate look")
    );
    assert!(got.by.contains("admin"), "{}", got.by);
}

/// Locked under both keys, `fs.look.style` answers.
#[test]
fn the_lock_of_the_style_comes_before_the_lock_of_the_older_theme_key() {
    use fs_settings::{Admin, GrantedLockRights, LockGrant, STYLE, Value, system_clock};
    let store = MemoryStore::new();
    let settings = open(&store, &registry());
    let admin = Admin {
        store: Arc::new(store.clone()),
        rights: Arc::new(GrantedLockRights(LockGrant::InstanceAdmin)),
        by: fs_kernel_types::BasicValue::parse("https://example.org/people/admin").expect("iri"),
        catalog: catalog_with_look(&registry()).expect("catalog"),
        clock: system_clock,
    };
    for (which, name) in [(THEME, "soft"), (STYLE, "mine")] {
        admin
            .lock(
                &StarterSettings::key(which).expect("key"),
                &Value::Choice(name.into()),
                "corporate look",
            )
            .expect("locked");
    }
    settings.refresh();
    assert_eq!(read_lock(&settings).expect("locked").theme, "mine");
}

/// The host registry has the built-in names without any folder, and the folders' names too.
#[test]
fn the_host_registry_adds_the_builtin_names() {
    use fs_components_styles::theme_registry::ThemeRegistry;
    let r = HostRegistry::over(registry());
    let names = r.names(ThemeKind::Style);
    assert!(
        ["admin", "craft", "soft", "mine"]
            .iter()
            .all(|n| names.contains(&style_name(n))),
        "{names:?}"
    );
    assert_eq!(r.names(ThemeKind::IconSet), [style_name("lines")]);
    assert!(r.load(ThemeKind::Style, &style_name("craft")).is_err());
    assert!(r.load(ThemeKind::Style, &style_name("soft")).is_ok());
}

/// The hand-over: `--style` always; the new words only when the window host knows them; what cannot be handed over is said, never dropped.
#[test]
fn the_words_go_to_the_window_host_when_it_knows_them() {
    let w = Wanted {
        program: Layer {
            theme: Some("soft".into()),
            scheme: Some("dark".into()),
            icon_set: Some("lines".into()),
        },
        ..Wanted::default()
    };
    let look = resolve(&w, &registry());
    let args: Vec<String> = vec!["--sample-data".into()];
    let draws_soft = |n: &str| n == "soft" || n == "admin";
    let (out, lines) = hand_over(&args, &look, &draws_soft, &|_| false);
    assert_eq!(out, ["--sample-data", "--style", "soft"]);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(|l| l.contains("look-not-applied")));
    let (out, lines) = hand_over(&args, &look, &draws_soft, &|_| true);
    assert_eq!(
        out,
        [
            "--sample-data",
            "--style",
            "soft",
            "--color-scheme",
            "dark",
            "--icon-set",
            "lines"
        ]
    );
    assert_eq!(lines, Vec::<String>::new());
    // a theme the window host cannot draw by name: admin and a line
    let (out, lines) = hand_over(&args, &look, &|n| n == "admin", &|_| true);
    assert_eq!(&out[1..3], ["--style", "admin"]);
    assert!(lines[0].contains("look-not-drawable"), "{lines:?}");
    // defaults need no word
    let (out, _) = hand_over(
        &args,
        &resolve(&Wanted::default(), &registry()),
        &draws_soft,
        &|_| true,
    );
    assert_eq!(out, ["--sample-data", "--style", "admin"]);
}

/// `fs.look.style` (what the settings change) wins over a value of the older key `fs.look.theme`.
#[test]
fn the_style_of_the_shell_comes_before_the_older_theme_key() {
    use fs_settings::{Place, Raw, STYLE, Scope, SettingsStore};
    let store = MemoryStore::new();
    for (which, name) in [(THEME, "soft"), (STYLE, "mine")] {
        let key = StarterSettings::key(which).expect("key");
        let value = Raw::Str(name.to_owned());
        store
            .write(&Scope::General, Place::Profile, 0, &key, Some(&value))
            .expect("written");
    }
    let (program, global) = read_layers(&open(&store, &registry()));
    assert_eq!(
        (program.theme, global.theme.as_deref()),
        (None, Some("mine"))
    );
}
