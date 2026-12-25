//! The names, descriptions and choices of the shell settings (`setting-label-fs-look-zoom`, `setting-about-...`, `setting-choice-...`):
//! the settings crate writes them under derived keys into its two `MessageFormat` files, and the host is the one that puts them behind
//! the words of a module, because no module brings the words of the shell's own settings (a window asking for them got the bare key).
//!
//! Pattern: Adapter (the two files of `fs-settings` as the last words a module's chain asks, for the keys that start with `setting-`).

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Args, Locale, Said, TextId, Words};

/// The files of the settings crate, one per language.
const FILES: &[Source] = &[
    Source {
        language: "en",
        text: fs_settings::TEXT_EN,
    },
    Source {
        language: "de",
        text: fs_settings::TEXT_DE,
    },
];

/// The start of every derived key of the shell settings.
const PREFIX: &str = "setting-";

/// The starts of the derived keys of the shell's own settings (`fs.*`): a module never answers these.
const SHELL_PREFIXES: [&str; 3] = [
    "setting-label-fs-",
    "setting-about-fs-",
    "setting-choice-fs-",
];

/// Whether `id` is a word of a setting of the shell itself (`fs.look.zoom`, `fs.mcp.enabled`, ...), which only the shell says.
pub(super) fn is_shell_key(id: &TextId) -> bool {
    SHELL_PREFIXES.iter().any(|p| id.as_str().starts_with(p))
}

/// The sentence of a derived key in `locale`, or `None` for a key that is not one of the shell settings (or that the files lack).
pub(super) fn say(id: &TextId, args: &Args, locale: &Locale) -> Option<Said> {
    if !id.as_str().starts_with(PREFIX) {
        return None;
    }
    let said = Mf2Texts::new(FILES, locale).say(id, args);
    said.is_found().then_some(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The name of the compact, zoom and font setting is said in both languages (the keys the window of the settings asks).
    #[test]
    fn the_names_of_the_look_settings_resolve_in_both_languages() {
        for key in [
            "setting-label-fs-look-compact",
            "setting-label-fs-look-zoom",
            "setting-label-fs-look-font",
        ] {
            for tag in ["en", "de"] {
                let locale = Locale::parse(tag).unwrap();
                let said = say(&TextId::new(key), &Args::new(), &locale);
                assert!(said.is_some_and(|s| !s.text().is_empty()), "{tag}: {key}");
            }
        }
    }

    /// German is its own file, not the English one.
    #[test]
    fn german_differs_from_english() {
        let id = TextId::new("setting-label-fs-look-zoom");
        let en = say(&id, &Args::new(), &Locale::english()).unwrap();
        let de = say(&id, &Args::new(), &Locale::parse("de").unwrap()).unwrap();
        assert_ne!(en.text(), de.text());
    }

    /// A key of no setting is not answered here, and neither is a setting key the files lack.
    #[test]
    fn other_keys_are_left_to_the_chain() {
        let none = |key: &str| say(&TextId::new(key), &Args::new(), &Locale::english());
        assert!(none("person.emails").is_none());
        assert!(none("setting-label-fs-no-such-key").is_none());
    }
}
