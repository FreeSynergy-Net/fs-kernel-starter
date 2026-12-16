//! The words of the date and time inputs, English and German, and the chain that asks the host first.
//!
//! Pattern: Chain of Responsibility — the sentence of the host answers first; when it answers with the key itself, the catalog
//! of these inputs (`texts/*.mf2`, ADR 0057) answers; when that has none either, the key stays.

use std::sync::Arc;

use fs_components_fields::Say;
use fs_components_mf2::{Mf2Texts, Source, language_files};
use fs_components_words::{Args, Locale, TextId, Words};

/// The two language files.
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// Strategy: the words that put a day's title and its year in the order of the language.
pub trait DayWords {
    /// `Tuesday, 10 November 2026` from the title of the day and its year.
    fn shown(&self, title: &str, year: i32) -> String;
}

/// The words of the inputs in one language; a language without a file comes in English.
pub struct WhenTexts(Mf2Texts);

impl WhenTexts {
    /// The words in `locale`.
    pub fn new(locale: &Locale) -> Self {
        Self(Mf2Texts::new(TEXTS, locale))
    }
}

impl DayWords for WhenTexts {
    fn shown(&self, title: &str, year: i32) -> String {
        let args = Args::new()
            .text("title", title)
            .text("year", year.to_string());
        self.0
            .say(&TextId::new("datepicker-shown"), &args)
            .text()
            .to_owned()
    }
}

impl Say for WhenTexts {
    fn say(&self, key: &str) -> String {
        self.0.plain(key)
    }
}

/// The host's words first, the catalog second, the key last.
pub struct WhenWords {
    host: Arc<dyn Say>,
    own: WhenTexts,
}

impl WhenWords {
    /// `host` first, then the catalog in `locale`.
    pub fn new(host: Arc<dyn Say>, locale: &Locale) -> Self {
        Self {
            host,
            own: WhenTexts::new(locale),
        }
    }

    /// The words for `key`.
    pub fn say(&self, key: &str) -> String {
        let said = self.host.say(key);
        if said == key { self.own.say(key) } else { said }
    }
}

impl DayWords for WhenWords {
    fn shown(&self, title: &str, year: i32) -> String {
        self.own.shown(title, year)
    }
}
