//! SN-9: an owner kind decides what an installed thing may declare. This is the table of the behaviour BEFORE the kinds
//! became shipped data; it was run against the old code (def314dc) and must stay true.
//! One root changed on purpose since: theme owners are in `themes/styles` (was `themes`), the layout the style reader
//! has (`<root>/styles/<name>/`); beside it are `icons/`, `fonts/`, which are no themes.
use fs_settings::{CatalogFile, CatalogPlace, Owner, OwnerKind, SettingKey};

/// kind, key prefix, installed root, folder of the owner `x`; in the order the kinds sort.
const OLD: [(OwnerKind, &str, &str, &str); 7] = [
    (
        OwnerKind::Framework,
        "fs",
        "/usr/share/freesynergy/scaffold",
        "/usr/share/freesynergy/scaffold",
    ),
    (
        OwnerKind::Module,
        "module",
        "/usr/libexec/freesynergy/modules",
        "/usr/libexec/freesynergy/modules/x",
    ),
    (
        OwnerKind::Theme,
        "theme",
        "/usr/share/freesynergy/themes/styles",
        "/usr/share/freesynergy/themes/styles/x",
    ),
    (
        OwnerKind::Program,
        "program",
        "/usr/share/freesynergy/programs",
        "/usr/share/freesynergy/programs/x",
    ),
    (
        OwnerKind::Frontend,
        "frontend",
        "/usr/share/freesynergy/frontends",
        "/usr/share/freesynergy/frontends/x",
    ),
    (
        OwnerKind::Motion,
        "motion",
        "/usr/share/freesynergy/motion",
        "/usr/share/freesynergy/motion/x",
    ),
    (
        OwnerKind::SoundTheme,
        "sound",
        "/usr/share/freesynergy/sounds",
        "/usr/share/freesynergy/sounds/x",
    ),
];

#[test]
fn every_kind_keeps_its_prefix_root_and_folder() {
    for (kind, prefix, root, folder) in OLD {
        assert_eq!(kind.prefix(), prefix);
        let owner = Owner::new(kind, "x").unwrap();
        let place = CatalogPlace::of(kind);
        assert_eq!(place.root(), root);
        assert_eq!(place.folder(&owner).unwrap(), folder);
        assert_eq!(
            place.installed(&owner).unwrap(),
            format!("{folder}/catalog/settings.toml")
        );
        let key = SettingKey::new(&owner, "y").unwrap();
        assert_eq!(key.as_str(), format!("{prefix}.x.y"));
        assert_eq!(SettingKey::parse(key.as_str()).unwrap(), key);
        // no place answers for an owner of another kind
        for (other, ..) in OLD {
            assert_eq!(
                CatalogPlace::of(other).folder(&owner).is_some(),
                other == kind
            );
        }
    }
}

#[test]
fn the_kinds_sort_as_before() {
    for pair in OLD.windows(2) {
        assert!(pair[0].0 < pair[1].0, "{} before {}", pair[0].1, pair[1].1);
    }
}

/// A file may declare for an owner of a listed prefix and for no other.
#[test]
fn only_the_listed_prefixes_declare_or_parse() {
    let file = |prefix: &str| {
        format!(
            "version = \"0.1\"\n[[setting]]\nowner = \"{prefix}.x\"\nkey = \"{prefix}.x.y\"\nschema = {{ type = \"boolean\", default = true }}\ngroup = \"view\"\n"
        )
    };
    for (_, prefix, ..) in OLD {
        assert!(CatalogFile::parse(&file(prefix), "t").is_ok(), "{prefix}");
    }
    for bad in [
        "",
        "FS",
        "Program",
        "framework",
        "scaffold",
        "programs",
        "sounds",
        "sound-theme",
        "app",
    ] {
        assert!(CatalogFile::parse(&file(bad), "t").is_err(), "{bad}");
        assert!(SettingKey::parse(&format!("{bad}.x.y")).is_err(), "{bad}");
    }
}
