//! The font of a window follows `fs.look.font`: every declared choice is taken by `FontFollows` and changes the sans family of the
//! tokens, the default (the style's own) leaves them as the style made them, a word that is no choice changes nothing, a family that
//! cannot be loaded keeps the style's own fonts and is said once, the program's value beats the general one and deleting it falls back.
//!
//! One test body: the theme and the font are process wide. The catalog and the reader are held together here (like `look_declared`).

use std::sync::{Arc, Mutex};

use blinc_theme::ThemeState;
use fs_components_render::{
    FontChoice, FontFollows, FontRules, InstalledFonts, STYLE_OWN, current_font, set_style,
    use_font,
};
use fs_components_styles::{StyleId, style};
use fs_settings::{
    Catalog, DeclaredKind, Declares, FONT, Kind, MemoryStore, NoSystem, Place, ProgramName, Raw,
    Scope, Settings, SettingsStore, ShellSettings, Value,
};

/// The families a machine in this test has.
struct Has(Vec<&'static str>);
impl InstalledFonts for Has {
    fn has(&self, name: &str) -> bool {
        self.0.contains(&name)
    }
}

fn sans() -> String {
    ThemeState::get().typography().font_sans.name
}

fn choice(word: &str) -> Value {
    Value::Choice(word.to_owned())
}

fn write(store: &MemoryStore, scope: &Scope, raw: Option<&Raw>) {
    let key = ShellSettings::key(FONT).expect("key");
    store
        .write(scope, Place::Profile, 0, &key, raw)
        .expect("written");
}

/// The declared kind of `fs.look.font`: what the window is given.
fn declared() -> Option<DeclaredKind> {
    let shell = ShellSettings::new(vec![], "admin".to_owned(), vec![], "standard".to_owned());
    let key = ShellSettings::key(FONT).expect("key");
    shell
        .declarations()
        .ok()?
        .into_iter()
        .find(|d| d.key == key)
        .map(|d| d.kind)
}

fn follows(fonts: &[&'static str]) -> (Arc<FontFollows>, Arc<Mutex<Vec<String>>>) {
    let said = Arc::new(Mutex::new(Vec::new()));
    let log = said.clone();
    let follows = FontFollows::with(
        "",
        declared(),
        Box::new(Has(fonts.to_vec())),
        Box::new(move |line| log.lock().unwrap().push(line.to_owned())),
    );
    (Arc::new(follows), said)
}

#[test]
fn the_font_follows_its_setting_and_its_layers() {
    let shell = ShellSettings::new(vec![], "admin".to_owned(), vec![], "standard".to_owned());
    let declared = shell.declarations().expect("declarations");
    let rules = FontRules::shipped();
    let own_family = style(StyleId::Admin).fonts[0].to_owned();

    // the catalog and the reader are one thing: the declared choices are the reader's words, the default is the style's own
    let key = ShellSettings::key(FONT).expect("key");
    let font = declared
        .iter()
        .find(|d| d.key == key)
        .expect("declared")
        .clone();
    let Kind::Choice { keys } = Kind::from(&font.kind) else {
        panic!("a choice");
    };
    let (mut declared_words, mut reader_words) = (
        keys.clone(),
        rules
            .words()
            .iter()
            .map(|w| (*w).to_owned())
            .collect::<Vec<_>>(),
    );
    declared_words.sort();
    reader_words.sort();
    assert_eq!(
        declared_words, reader_words,
        "declared choices = the reader's choices"
    );
    assert_eq!(keys[0], STYLE_OWN, "the default comes first");
    assert_eq!(font.default, choice(STYLE_OWN));
    assert_eq!(rules.choice(STYLE_OWN), Some(FontChoice::Own));

    use_font(FontChoice::Own);
    set_style(StyleId::Admin, false, "");
    assert_eq!(
        sans(),
        own_family,
        "default: the style's own fonts, pictures unchanged"
    );
    let (all, said) = follows(&[
        "sans-serif",
        "Inter",
        "Noto Sans",
        "DejaVu Sans",
        "Atkinson Hyperlegible",
    ]);
    assert!(
        !all.apply("fs.look.font", &choice("style")),
        "the default changes nothing"
    );
    assert_eq!(sans(), own_family);

    // every declared choice is applied
    for word in &keys {
        all.apply("fs.look.font", &choice(word));
        let expected = rules.choice(word).expect("a declared word");
        assert_eq!(current_font(), expected, "{word}");
        assert_eq!(
            sans(),
            expected.family().map_or(own_family.clone(), str::to_owned),
            "{word}"
        );
    }
    assert!(
        said.lock().unwrap().is_empty(),
        "everything was installed: nothing said"
    );

    // not ours / no choice / another kind: nothing changes
    all.apply("fs.look.font", &choice("inter"));
    for (key, value) in [
        ("fs.look.font", choice("comic-sans")),
        ("fs.look.font", choice("")),
        ("fs.look.font", Value::Whole(1)),
        ("fs.look.style", choice("inter")),
    ] {
        assert!(!all.apply(key, &value), "{key} = {value:?} changes nothing");
    }
    assert_eq!(sans(), "Inter");

    // a family that cannot be loaded keeps the style's own fonts and is said once, never an empty family
    let (none, said) = follows(&["DejaVu Sans"]);
    none.apply("fs.look.font", &choice("dejavu-sans"));
    assert_eq!(sans(), "DejaVu Sans");
    assert!(
        none.apply("fs.look.font", &choice("inter")),
        "back to the style's own"
    );
    assert_eq!(sans(), own_family);
    assert!(
        !none.apply("fs.look.font", &choice("inter")),
        "again: nothing new"
    );
    assert_eq!(said.lock().unwrap().len(), 1, "said once");
    assert!(said.lock().unwrap()[0].contains("Inter"));

    layers(declared, all);
    use_font(FontChoice::Own);
    set_style(StyleId::Admin, false, "");
}

/// Layers: the program's value beats the general one, deleting it falls back; the observer is told the effective value
fn layers(declared: Vec<fs_settings::Declaration>, all: Arc<FontFollows>) {
    all.apply("fs.look.font", &choice(STYLE_OWN));
    let store = MemoryStore::default();
    let program = ProgramName::new("tasks").expect("program");
    let settings = Settings::open(
        program.clone(),
        Catalog::of(declared).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    settings.observe(all);
    write(
        &store,
        &Scope::General,
        Some(&Raw::Str("noto-sans".to_owned())),
    );
    settings.refresh();
    assert_eq!(sans(), "Noto Sans", "the general font");
    let mine = Scope::Program(program);
    write(&store, &mine, Some(&Raw::Str("atkinson".to_owned())));
    settings.refresh();
    assert_eq!(
        sans(),
        "Atkinson Hyperlegible",
        "the program's font beats it"
    );
    write(&store, &mine, None);
    settings.refresh();
    assert_eq!(sans(), "Noto Sans", "deleted: back to the general value");
}
