//! The declarations of the shell as they were written in code, pinned while they move into `catalog/settings.toml`:
//! same keys, order, kinds, limits, defaults, groups and places, so every stored value reads as before.
//!
//! Pattern: Characterization test of a [`Declares`] object.

use fs_components_words::WEEK_START_CHOICES;
use fs_settings::{Declaration, Declares, GroupId, Kind, Pace, SettingKey, ShellSettings, Value};
use fs_types::{BasicValue, Language, TimeZoneName};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

fn decl(key: &str, kind: Kind, default: Value, group: &str) -> Declaration {
    Declaration::new(
        SettingKey::parse(key).unwrap(),
        kind,
        default,
        GroupId::new(group).unwrap(),
    )
}

fn choice(list: &[&str]) -> Kind {
    Kind::Choice { keys: words(list) }
}

fn word(w: &str) -> Value {
    Value::Choice(w.to_owned())
}

/// What the old code wrote of a declaration, without the text names.
fn shape(list: &[Declaration]) -> Vec<impl PartialEq + std::fmt::Debug + '_> {
    list.iter()
        .map(|d| {
            let held = (d.place, d.human_only, d.floor());
            (&d.key, &d.kind, &d.default, &d.group, held)
        })
        .collect()
}

#[test]
fn the_shell_declares_what_it_always_declared() {
    // the default is not the first name: the installed order stays, nothing is moved to the front
    let shell = ShellSettings::new(
        words(&["paper", "calm"]),
        "calm".to_owned(),
        words(&["wide", "narrow"]),
        "narrow".to_owned(),
    );
    let old = vec![
        decl(
            "fs.shell.language",
            Kind::Language,
            Value::Language(Language::parse("en").unwrap()),
            "language",
        ),
        decl(
            "fs.look.style",
            choice(&["paper", "calm"]),
            word("calm"),
            "look",
        ),
        decl(
            "fs.look.scheme",
            choice(&["light", "dark"]),
            word("light"),
            "look",
        ),
        decl("fs.look.compact", Kind::Flag, Value::Flag(false), "look"),
        decl(
            "fs.look.zoom",
            Kind::Whole { min: 50, max: 300 },
            Value::Whole(100),
            "look",
        ),
        decl(
            "fs.look.font",
            choice(&[
                "style",
                "system",
                "inter",
                "noto-sans",
                "dejavu-sans",
                "atkinson",
            ]),
            word("style"),
            "look",
        ),
        decl(
            "fs.shell.frontend",
            choice(&["wide", "narrow"]),
            word("narrow"),
            "look",
        ),
        decl(
            "fs.shell.refresh-ms",
            Kind::Whole {
                min: i64::try_from(Pace::MIN_MS).unwrap(),
                max: i64::try_from(Pace::MAX_MS).unwrap(),
            },
            Value::Whole(i64::try_from(Pace::DEFAULT_MS).unwrap()),
            "system",
        )
        .per_device(),
        decl(
            "fs.shell.week-start",
            choice(&WEEK_START_CHOICES),
            word("auto"),
            "language",
        ),
        decl(
            "fs.time.zone",
            Kind::Zone,
            Value::Zone(TimeZoneName::parse("UTC").unwrap()),
            "time",
        ),
    ];
    // the text names are new (SN-7, `setting_texts.rs`); everything a stored value depends on is as before
    let new = shell.declarations().unwrap();
    assert_eq!(shape(&new), shape(&old));
}

/// The choices of style and frontend as the shell's catalog takes them, with `calm` and `narrow` as own defaults.
fn offered(styles: &[&str], frontends: &[&str]) -> [Declaration; 2] {
    let shell = ShellSettings::new(
        words(styles),
        "calm".to_owned(),
        words(frontends),
        "narrow".to_owned(),
    );
    let all = shell.declarations().unwrap();
    fs_settings::Catalog::of(all.clone()).unwrap();
    ["fs.look.style", "fs.shell.frontend"].map(|key| {
        let key = SettingKey::parse(key).unwrap();
        all.iter().find(|d| d.key == key).unwrap().clone()
    })
}

#[test]
fn an_empty_installed_list_keeps_the_default_as_its_only_choice() {
    let [style, frontend] = offered(&[], &[]);
    assert_eq!(style.kind, choice(&["calm"]));
    assert_eq!(style.default, word("calm"));
    assert_eq!(frontend.kind, choice(&["narrow"]));
    assert_eq!(frontend.default, word("narrow"));
}

#[test]
fn a_default_that_is_not_installed_comes_first_among_the_choices() {
    let [style, frontend] = offered(&["paper", "ink"], &["wide"]);
    assert_eq!(style.kind, choice(&["calm", "paper", "ink"]));
    assert_eq!(style.default, word("calm"));
    assert_eq!(frontend.kind, choice(&["narrow", "wide"]));
    assert_eq!(frontend.default, word("narrow"));
}
