//! P2 (ENTSCHEID einstellungen-aussehen): the look settings of `catalog/settings.toml`, filled from a source. The test was first written
//! against `LookSettings::with_scaffold()` (equal declarations; mutant default `admin` -> `soft` was red) and holds the fixed expected values since
//! the Rust code is deleted.
use std::collections::BTreeMap;

use fs_settings::{
    ChoiceSource, Declaration, Declares, GroupId, Kind, Owner, OwnerKind, SettingKey, Value,
};
use fs_starter::scaffold_catalog;

/// A fake source: the lists by kind (`resource:theme` ...); a kind not in the map is unknown.
struct Lists(BTreeMap<&'static str, Vec<String>>);

impl ChoiceSource for Lists {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        self.0.get(from).cloned()
    }
}

fn lists() -> Lists {
    let own = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    Lists(BTreeMap::from([
        ("resource:theme", own(&["soft", "admin", "lines"])),
        ("resource:icon-set", own(&["lines", "style"])),
        ("resource:font", own(&["serif"])),
        ("resource:motion", own(&[])),
        ("resource:sound", own(&["bell", "default"])),
    ]))
}

fn look_of_file() -> Vec<Declaration> {
    scaffold_catalog(&lists())
        .expect("filled")
        .declarations()
        .expect("declares")
        .into_iter()
        .filter(|d| d.key.as_str().starts_with("fs.look."))
        .collect()
}

/// The six look settings with the lists of the fake source: the default first, then the names (the default not twice), `color-scheme` fixed.
#[test]
fn the_file_gives_the_expected_look_declarations() {
    let expect = |key: &str, keys: &[&str], default: &str| {
        Declaration::new(
            SettingKey::new(
                &Owner::new(OwnerKind::Framework, "look").expect("owner"),
                key,
            )
            .expect("key"),
            Kind::Choice {
                keys: keys.iter().map(|s| (*s).to_owned()).collect(),
            },
            Value::Choice(default.to_owned()),
            GroupId::new("look").expect("group"),
        )
    };
    assert_eq!(
        look_of_file(),
        vec![
            expect("theme", &["admin", "soft", "lines"], "admin"),
            expect("color-scheme", &["system", "light", "dark"], "system"),
            expect("icon-set", &["style", "lines"], "style"),
            expect("font", &["default", "serif"], "default"),
            expect("motion", &["default"], "default"),
            expect("sound", &["default", "bell"], "default"),
        ]
    );
}

/// The constants the host reads the values with are the defaults of the file.
#[test]
fn the_constants_are_the_defaults_of_the_file() {
    use fs_starter::{
        COLOR_SCHEME, FONT, ICON_SET, ICON_SET_OWN, MOTION, RESOURCE_DEFAULT, SCHEME_SYSTEM, SOUND,
        THEME, THEME_FALLBACK,
    };
    let list = look_of_file();
    for (which, default) in [
        (THEME, THEME_FALLBACK),
        (COLOR_SCHEME, SCHEME_SYSTEM),
        (ICON_SET, ICON_SET_OWN),
        (FONT, RESOURCE_DEFAULT),
        (MOTION, RESOURCE_DEFAULT),
        (SOUND, RESOURCE_DEFAULT),
    ] {
        let key = format!("fs.{}.{}", which.0, which.1);
        let d = list
            .iter()
            .find(|d| d.key.as_str() == key)
            .expect("declared");
        assert_eq!(d.default, Value::Choice(default.to_owned()), "{key}");
    }
}
