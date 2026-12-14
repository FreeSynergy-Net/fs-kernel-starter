//! The sentences of the first start for a person, from the texts of the host (`texts/`, ADR 0057): the ids are named in
//! [`super::names::word`].
//!
//! Pattern: Factory over the embedded `.mf2` files (same texts as the other sentences of the host).

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Args, Locale, TextId, Words};

const TEXTS: &[Source] = &[
    Source {
        language: "en",
        text: include_str!("../../texts/en.mf2"),
    },
    Source {
        language: "de",
        text: include_str!("../../texts/de.mf2"),
    },
];

/// The sentence `id` in `locale`. The invisible direction marks of `MessageFormat` are left out: the
/// person types next to the sentence.
#[must_use]
pub(crate) fn said(id: &str, locale: &Locale) -> String {
    let args = Args::new();
    Mf2Texts::new(TEXTS, locale)
        .say(&TextId::new(id), &args)
        .text()
        .chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}
