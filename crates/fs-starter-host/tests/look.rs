//! The look of a window (theme, light/dark, icon set): the order word, program, global, `admin`; names only from the registry; an unknown
//! name is never guessed (the next step holds and a `yellow look-unknown` line says which name). Tests with `MemoryRegistry`, no folder.
use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind};
use fs_settings::{MemoryStore, NoSystem, Place, ProgramName, Raw, Scope, Settings, SettingsStore};
use fs_starter::{COLOR_SCHEME, ICON_SET, StarterSettings, THEME};
use fs_starter_host::look::{Layer, Stage, Wanted, hand_over, resolve, style_word, with_style};
use fs_starter_host::look_read::{catalog_with_look, read_layers};

fn registry() -> MemoryRegistry {
    MemoryRegistry::new(Origin::System)
        .with(ThemeKind::Style, "admin", "a")
        .with(ThemeKind::Style, "soft", "s")
        .with(ThemeKind::Style, "mine", "m")
        .with(ThemeKind::IconSet, "lines", "l")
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

/// Step 1: the word beats the program and the global setting.
#[test]
fn the_word_comes_first() {
    let l = resolve(
        &wanted(Some("mine"), Some("soft"), Some("admin")),
        &registry(),
    );
    assert_eq!((l.theme.as_str(), l.theme_from), ("mine", Stage::Word));
    assert!(l.notices.is_empty(), "{:?}", l.notices);
}

/// Step 2: without the word the setting of the program beats the global one.
#[test]
fn the_program_comes_before_global() {
    let l = resolve(&wanted(None, Some("soft"), Some("mine")), &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("soft", Stage::Program));
}

/// Step 3: only the global setting.
#[test]
fn global_holds_when_the_program_says_nothing() {
    let l = resolve(&wanted(None, None, Some("mine")), &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("mine", Stage::Global));
}

/// Step 4: nothing set: `admin`, and it is the fallback, not a choice.
#[test]
fn admin_holds_when_nothing_is_set() {
    let l = resolve(&wanted(None, None, None), &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("admin", Stage::Fallback));
    assert_eq!(l.notices, Vec::<String>::new());
}

/// Counter-test per step: an unknown name is not guessed; the next step holds and a line names the name and the step.
#[test]
fn an_unknown_name_falls_back_with_a_line_never_silently() {
    let l = resolve(&wanted(Some("ghost"), Some("soft"), None), &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("soft", Stage::Program));
    assert_eq!(l.notices.len(), 1);
    assert!(
        l.notices[0].contains("yellow look-unknown")
            && l.notices[0].contains("name=ghost")
            && l.notices[0].contains("stage=word"),
        "{:?}",
        l.notices
    );

    let l = resolve(&wanted(None, Some("ghost"), Some("mine")), &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("mine", Stage::Global));
    assert!(l.notices[0].contains("stage=program"));

    let l = resolve(&wanted(Some("a"), Some("b"), Some("c")), &registry());
    assert_eq!((l.theme.as_str(), l.theme_from), ("admin", Stage::Fallback));
    assert_eq!(
        l.notices.len(),
        3,
        "one line per refused step: {:?}",
        l.notices
    );
}

/// The registry decides what is known: the same name is a choice in one registry and refused in another.
#[test]
fn the_list_is_the_registry_not_the_code() {
    let empty = MemoryRegistry::new(Origin::User);
    assert_eq!(
        resolve(&wanted(None, Some("soft"), None), &empty).theme_from,
        Stage::Fallback
    );
    assert_eq!(
        resolve(&wanted(None, Some("soft"), None), &registry()).theme_from,
        Stage::Program
    );
}

/// Light/dark and icon set: program over global over default; an unknown word is refused with a line.
#[test]
fn scheme_and_icon_set_follow_program_then_global_then_default() {
    let w = Wanted {
        program: Layer {
            scheme: Some("dark".into()),
            icon_set: Some("lines".into()),
            ..Layer::default()
        },
        global: Layer {
            scheme: Some("light".into()),
            icon_set: Some("ghost".into()),
            ..Layer::default()
        },
        ..Wanted::default()
    };
    let l = resolve(&w, &registry());
    assert_eq!((l.scheme.as_str(), l.icon_set.as_str()), ("dark", "lines"));
    let w = Wanted {
        program: Layer {
            scheme: Some("sepia".into()),
            icon_set: Some("ghost".into()),
            ..Layer::default()
        },
        global: Layer {
            scheme: Some("light".into()),
            ..Layer::default()
        },
        ..Wanted::default()
    };
    let l = resolve(&w, &registry());
    assert_eq!((l.scheme.as_str(), l.icon_set.as_str()), ("light", "style"));
    assert_eq!(l.notices.len(), 2, "{:?}", l.notices);
    let d = resolve(&Wanted::default(), &registry());
    assert_eq!(
        (d.scheme.as_str(), d.icon_set.as_str()),
        ("system", "style")
    );
}

#[test]
fn the_word_is_replaced_never_doubled() {
    let args: Vec<String> = ["--program", "tasks", "--style", "ghost", "--sample-data"]
        .map(str::to_owned)
        .to_vec();
    assert_eq!(style_word(&args).as_deref(), Some("ghost"));
    let out = with_style(&args, "soft");
    assert_eq!(out.iter().filter(|a| *a == "--style").count(), 1);
    assert_eq!(style_word(&out).as_deref(), Some("soft"));
    assert_eq!(
        style_word(&with_style(&[], "admin")).as_deref(),
        Some("admin")
    );
}

fn open(store: &MemoryStore, reg: &MemoryRegistry) -> Settings {
    Settings::open(
        ProgramName::new("tasks").expect("program"),
        catalog_with_look(reg).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    )
}

fn put(store: &MemoryStore, scope: &Scope, which: (&str, &str), word: &str) {
    let key = StarterSettings::key(which).expect("key");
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

/// The settings: the name of the program's profile is the program step, the person's general profile is the global step; the choices
/// of the declaration are the names of the registry.
#[test]
fn the_settings_say_which_layer_a_value_came_from() {
    let store = MemoryStore::default();
    let program = Scope::Program(ProgramName::new("tasks").expect("program"));
    put(&store, &Scope::General, THEME, "soft");
    put(&store, &Scope::General, COLOR_SCHEME, "dark");
    put(&store, &program, THEME, "mine");
    let (p, g) = read_layers(&open(&store, &registry()));
    assert_eq!(p.theme.as_deref(), Some("mine"));
    assert_eq!(
        g.theme, None,
        "the program value covers the general one: the effective value is read once"
    );
    assert_eq!(
        (p.scheme.as_deref(), g.scheme.as_deref()),
        (None, Some("dark"))
    );
    assert_eq!(
        (p.icon_set.as_deref(), g.icon_set.as_deref()),
        (None, None),
        "nothing set: no layer speaks"
    );
    let l = resolve(
        &Wanted {
            word: None,
            program: p,
            global: g,
            locked: None,
        },
        &registry(),
    );
    assert_eq!(
        (l.theme.as_str(), l.theme_from, l.scheme.as_str()),
        ("mine", Stage::Program, "dark")
    );
}

/// A stored name that the registry no longer has is not a choice: the layer says nothing and `admin` holds (never a guess).
#[test]
fn a_stored_name_the_registry_lost_falls_back() {
    let store = MemoryStore::default();
    put(&store, &Scope::General, THEME, "gone");
    let (p, g) = read_layers(&open(&store, &registry()));
    let l = resolve(
        &Wanted {
            word: None,
            program: p,
            global: g,
            locked: None,
        },
        &registry(),
    );
    assert_eq!((l.theme.as_str(), l.theme_from), ("admin", Stage::Fallback));
}

/// The declared choices are the registry's names (plus the fallback and the icon set of the style).
#[test]
fn the_declared_choices_come_from_the_registry() {
    let cat = catalog_with_look(&registry()).expect("catalog");
    let key = StarterSettings::key(ICON_SET).expect("key");
    let d = cat.get(&key).expect("declared");
    assert!(format!("{:?}", d.kind).contains("lines"), "{:?}", d.kind);
    let more = registry().with(ThemeKind::IconSet, "filled", "f");
    let d2 = catalog_with_look(&more).expect("catalog");
    assert!(format!("{:?}", d2.get(&key).expect("declared").kind).contains("filled"));
}

/// Without a program value the general profile speaks as the global step.
#[test]
fn the_general_profile_is_the_global_step() {
    let store = MemoryStore::default();
    put(&store, &Scope::General, THEME, "soft");
    let (p, g) = read_layers(&open(&store, &registry()));
    assert_eq!((p.theme, g.theme.as_deref()), (None, Some("soft")));
}

/// ONE adapter serves the five kinds: the source text `resource:<kind>` is the kind of the registry; an unknown kind or source is `None`
/// (an error of the file), a kind without names is an empty list.
#[test]
fn the_host_registry_is_the_choice_source_of_all_five_kinds() {
    use fs_settings::ChoiceSource;
    use fs_starter_host::look_registry::HostRegistry;
    let reg = HostRegistry::over(
        registry()
            .with(ThemeKind::Font, "serif", "f")
            .with(ThemeKind::Motion, "calm", "m")
            .with(ThemeKind::Sound, "bell", "b"),
    );
    let has = |from: &str, name: &str| {
        reg.choices(from)
            .unwrap_or_else(|| panic!("{from} unknown"))
            .contains(&name.to_owned())
    };
    assert!(has("resource:theme", "soft"));
    assert!(has("resource:theme", "admin"), "built-in names too");
    assert!(has("resource:icon-set", "lines"));
    assert!(has("resource:font", "serif"));
    assert!(has("resource:motion", "calm"));
    assert!(has("resource:sound", "bell"));
    assert!(!has("resource:font", "soft"), "no kind mixed with another");
    assert_eq!(reg.choices("resource:wallpaper"), None);
    assert_eq!(reg.choices("installed:theme"), None);
    assert_eq!(reg.choices("theme"), None);
}

/// The one key of light/dark: what the settings program writes (`fs.look.scheme`) is what the host reads, resolves and hands to the REAL
/// window host (its help lists `--color-scheme`), so no `look-not-applied` is said any more.
#[test]
fn the_scheme_the_settings_write_reaches_the_window_host_word() {
    let store = MemoryStore::default();
    put(&store, &Scope::General, COLOR_SCHEME, "dark");
    let key = StarterSettings::key(COLOR_SCHEME).expect("key");
    assert_eq!(
        key.as_str(),
        "fs.look.scheme",
        "the key of the settings side"
    );
    let (program, global) = read_layers(&open(&store, &registry()));
    let look = resolve(
        &Wanted {
            word: None,
            program,
            global,
            locked: None,
        },
        &registry(),
    );
    assert_eq!(look.scheme, "dark");
    let (out, lines) = hand_over(
        &["--sample-data".to_owned()],
        &look,
        &|n| n == "admin",
        &|word| fs_forms_run::HELP.contains(word),
    );
    assert!(
        out.windows(2).any(|w| w == ["--color-scheme", "dark"]),
        "{out:?}"
    );
    assert!(
        lines
            .iter()
            .all(|l| !l.contains("look-not-applied") || l.contains("--icon-set")),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.contains("--color-scheme")),
        "{lines:?}"
    );
}
