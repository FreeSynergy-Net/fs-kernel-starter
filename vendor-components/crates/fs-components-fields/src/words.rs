//! The fields' own sentences for the keys they define, so a person never reads a key like `problem.incomplete`, whatever hosts the field.
//!
//! Pattern: Chain of Responsibility (two links) - the host's [`Say`] is asked first; what it says back as the key is answered from the
//! language files of this crate; a key nobody knows stays the key.

use std::collections::BTreeMap;

use fs_components_mf2::{Mf2Texts, Source, language_files};
use fs_components_words::{Locale, Localized};

use crate::kinds::Decimal;
use crate::number_format::{CldrNumberFormats, NumberFormat, NumberFormatSource};
use crate::{BasicField, Entry, Kind, Problem, Say};

/// The two language files of the fields; every key of [`FieldWords::keys`] is in both (`tests/own_words.rs`).
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// The keys the views and kinds write out themselves (notices, words of a value). The test reads the sources for one missing here.
const SAID: &[&str] = &[
    "field.measure",
    "notice.choice.empty",
    "notice.reference.no-source",
    "value.flag.true",
    "value.flag.false",
];

/// The sentences of the field components in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldWords(BTreeMap<String, String>, NumberFormat);

impl FieldWords {
    /// Every key the field components ask [`Say`] for and answer themselves: the problems ([`Problem::KEYS`]), the hint of every
    /// part of every kind that is typed (and of [`Decimal`], which has no kind), the notices and the words of a value.
    pub fn keys() -> Vec<String> {
        let hints = Kind::ALL
            .into_iter()
            .map(Kind::field)
            .chain([&Decimal as &dyn BasicField])
            .filter(|field| field.entry() != Entry::Switch)
            .flat_map(|field| {
                field
                    .segments()
                    .iter()
                    .map(|part| format!("hint.{}.{}", field.key(), part.key))
            });
        Problem::KEYS
            .iter()
            .chain(SAID)
            .map(|key| (*key).to_owned())
            .chain(hints)
            .collect()
    }

    /// What `key` says: the host's sentence, else the fields' own.
    pub fn said(&self, host: &dyn Say, key: &str) -> String {
        let answer = host.say(key);
        if answer == key { self.say(key) } else { answer }
    }
}

impl FieldWords {
    /// How this language writes a number (its part of the language profile).
    pub fn number_format(&self) -> NumberFormat {
        self.1
    }
}

impl Say for FieldWords {
    fn say(&self, key: &str) -> String {
        self.0.get(key).map_or_else(|| key.to_owned(), Clone::clone)
    }

    fn number_format(&self) -> NumberFormat {
        self.1
    }
}

impl Localized for FieldWords {
    fn for_locale(locale: &Locale) -> Self {
        let texts = Mf2Texts::new(TEXTS, locale);
        Self(
            Self::keys()
                .into_iter()
                .map(|key| {
                    let sentence = texts.plain(&key);
                    (key, sentence)
                })
                .collect(),
            CldrNumberFormats.format(locale),
        )
    }
}

impl Default for FieldWords {
    fn default() -> Self {
        Self::for_locale(&Locale::english())
    }
}
