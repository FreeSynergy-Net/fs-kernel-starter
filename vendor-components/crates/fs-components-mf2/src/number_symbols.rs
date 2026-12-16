//! The separators a language writes numbers with, read from the same CLDR data and the same formatter `Mf2Texts` prints numbers
//! with (so what a person reads and what the fields accept can never disagree).
//!
//! Pattern: Adapter – a probe message `{$n :number useGrouping=always}` is formatted for 1234567.5 in the locale (and its
//! fallback chain, then English) and the two symbols are read off the result; no table of our own. A language whose digits are
//! not ASCII, or whose symbols are longer than one character, has no symbols here (the caller keeps its canonical form).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use fs_components_words::{Args, Locale};

use crate::backend::Compiled;
use crate::date_data::registry_for;
use crate::texts::Language;

/// The probe: grouping always, so a language that groups late (es) still shows its group symbol.
const PROBE: &str = "{$n :number useGrouping=always}";

/// The decimal and the grouping symbol of a language (CLDR).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberSymbols {
    /// The decimal separator (`,` in German, `.` in English and in Swiss German).
    pub decimal: char,
    /// The grouping separator (`.` in German, U+202F in French, `’` in Swiss German); none when the language does not group.
    pub grouping: Option<char>,
}

impl NumberSymbols {
    /// The symbols of `locale`: the first tag of its chain (`de-CH`, `de`, then English) the data answers for.
    pub fn of(locale: &Locale) -> Option<Self> {
        let mut tags = locale.chain();
        tags.push(Locale::english());
        tags.iter().find_map(|tag| Self::of_tag(tag.as_str()))
    }

    /// The symbols of one tag, worked out once per process: the probe compiles and formats a message, and the number format is
    /// asked for per cell and per default `Say`.
    fn of_tag(tag: &str) -> Option<Self> {
        static KNOWN: OnceLock<Mutex<HashMap<String, Option<NumberSymbols>>>> = OnceLock::new();
        let known = KNOWN.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(found) = known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(tag)
        {
            return *found;
        }
        let symbols = Self::probe(tag).and_then(|shown| Self::read(&shown));
        known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(tag.to_owned(), symbols);
        symbols
    }

    /// `1234567.5` written by the formatter of `tag`.
    fn probe(tag: &str) -> Option<String> {
        let language = Language {
            tag: tag.to_owned(),
            messages: Box::new(Compiled {
                tag: tag.to_owned(),
                messages: HashMap::from([("n".to_owned(), PROBE.to_owned())]),
                cache: Mutex::new(HashMap::new()),
            }),
            registry: registry_for(false),
        };
        language.say("n", &Args::new().number("n", 1_234_567.5))
    }

    /// The symbols in a written `1234567.5`: the character before the last digit, and the one after the first.
    fn read(shown: &str) -> Option<Self> {
        let chars: Vec<char> = shown.chars().collect();
        let (first, last) = (*chars.first()?, *chars.last()?);
        if !first.is_ascii_digit() || !last.is_ascii_digit() || chars.len() < 3 {
            return None;
        }
        let decimal = chars[chars.len() - 2];
        let grouping = Some(chars[1]).filter(|c| !c.is_ascii_digit());
        // the digits between must be ASCII, and a symbol is one character (a digit where a symbol should be: not this shape)
        let plain = chars
            .iter()
            .all(|c| c.is_ascii_digit() || Some(*c) == grouping || *c == decimal);
        (plain && !decimal.is_ascii_digit()).then_some(Self { decimal, grouping })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(tag: &str) -> NumberSymbols {
        NumberSymbols::of(&Locale::parse(tag).unwrap()).unwrap()
    }

    #[test]
    fn the_symbols_are_the_cldr_ones_of_each_language() {
        assert_eq!(of("en").decimal, '.');
        assert_eq!(of("en").grouping, Some(','));
        assert_eq!((of("de").decimal, of("de").grouping), (',', Some('.')));
        assert_eq!(of("de-CH").decimal, '.');
        assert_eq!(of("fr").decimal, ',');
        assert_eq!(of("fr").grouping, Some('\u{202f}'));
    }
}
