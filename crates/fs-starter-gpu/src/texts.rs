//! The sentences of the graphics check from its own texts (`texts/`, ADR 0057).
//!
//! Pattern: Factory over embedded `.mf2` files; the word id is a const in `words.rs`, the sentence lives in the texts.

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Args, Locale, TextId, Words};

const TEXTS: &[Source] = &[
    Source {
        language: "en",
        text: include_str!("../texts/en.mf2"),
    },
    Source {
        language: "de",
        text: include_str!("../texts/de.mf2"),
    },
];

/// The sentence `id` in `locale`; a text that is missing says the id.
pub(super) fn said(id: &str, locale: &Locale) -> String {
    told(id, &Args::new(), locale)
}

/// The sentence `id` in `locale` with the typed `args`, without the invisible direction marks of `MessageFormat`: the person copies what is
/// in it.
pub(super) fn told(id: &str, args: &Args, locale: &Locale) -> String {
    Mf2Texts::new(TEXTS, locale)
        .say(&TextId::new(id), args)
        .text()
        .chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}
