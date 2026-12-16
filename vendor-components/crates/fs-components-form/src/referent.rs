//! What may be drawn for a value that refers to another record: its name, "not there yet", or the reason there is none.
//! The id of that record stays the key of the value ([`crate::form_read::FieldValue::key`]) and is never drawn.
//!
//! Pattern: Value Object (the look of a reference, a closed set drawn in this one place); the proxy that asks the owner of the
//! record for the name is the host's.

use fs_components_mf2::{Mf2Texts, Source, language_files};
use fs_components_words::Locale;

/// The words this module brings (the placeholder of [`Referent::Waiting`] and the neutral mark).
pub const TEXTS: &[Source] = language_files!("referent/texts/en.mf2", "referent/texts/de.mf2");

/// The word id of the placeholder shown while the name is not there yet.
const WAITING: &str = "ref-waiting";
/// The word id of the mark of a record whose name is not drawn.
const MARK: &str = "ref-mark";

/// The host's sentence for `id`, else the one this module brings.
fn word(say: &dyn Fn(&str) -> String, id: &str) -> String {
    let said = say(id);
    if said == id {
        Mf2Texts::new(TEXTS, &Locale::english()).plain(id)
    } else {
        said
    }
}

/// A text that may be drawn: never the id of a referred record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownText(String);

impl ShownText {
    /// A text that may be drawn.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The text, owned.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }

    /// Is there nothing to draw?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl std::fmt::Display for ShownText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The short sign of a value in a round mark: the initials of a name, or the neutral sign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monogram(String);

impl Monogram {
    /// The initials of `name`: the first letter of the first and of the last word that has a letter or digit, in capitals; one
    /// letter for one word; `?` when there is none. Invisible characters (zero width, direction marks), symbols and emoji are
    /// skipped, because they draw as nothing or as half a sign; a letter keeps the marks that belong to it (accents).
    #[must_use]
    pub fn of_name(name: &str) -> Self {
        let mut words = name.split_whitespace().filter_map(first_letter);
        let first = words.next();
        let last = words.next_back();
        Self(match (first, last) {
            (Some(a), Some(b)) => format!("{a}{b}"),
            (Some(a), None) => a,
            _ => "?".to_owned(),
        })
    }

    /// The letters.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The first letter or digit of `word` with the combining marks after it, in capitals.
fn first_letter(word: &str) -> Option<String> {
    let mut chars = word.chars().skip_while(|c| !c.is_alphanumeric());
    let head = chars.next()?;
    let mut out: String = head.to_uppercase().collect();
    out.extend(chars.take_while(|c| matches!(c, '\u{300}'..='\u{36F}')));
    Some(out)
}

/// The word id of why a name is not drawn (`ref-gone`, `ref-not-shown` ...); the sentence is the host's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReasonWord(String);

impl ReasonWord {
    /// The word id in `text`; `None` when it is not made of `a-z`, `0-9`, `-` and `.` (so an address never passes as a reason).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let ok = !text.is_empty()
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
        ok.then(|| Self(text.to_owned()))
    }

    /// The word id.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether the referred record is the asking person's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AskerMark {
    /// The asker's own record.
    Mine,
    /// Any other record.
    #[default]
    Other,
}

/// The look of one reference.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Referent {
    /// The owner told the name.
    Name {
        /// The name.
        name: ShownText,
        /// A second line the owner gives to tell two records of one name apart.
        detail: Option<ShownText>,
        /// Whether it is the asking person's own record.
        mine: AskerMark,
    },
    /// The answer is not there yet.
    Waiting,
    /// There is no name to draw, for this reason.
    Withheld(ReasonWord),
}

impl Referent {
    /// A name with no second line, of another person's record.
    #[must_use]
    pub fn named(name: impl Into<String>) -> Self {
        Self::Name {
            name: ShownText::new(name),
            detail: None,
            mine: AskerMark::Other,
        }
    }

    /// The text to draw: the name, the placeholder, or the sentence of the reason.
    #[must_use]
    pub fn shown(&self, say: &dyn Fn(&str) -> String) -> ShownText {
        match self {
            Self::Name { name, .. } => name.clone(),
            Self::Waiting => ShownText::new(word(say, WAITING)),
            Self::Withheld(reason) => ShownText::new(say(reason.as_str())),
        }
    }

    /// The sign to draw in a round mark: the initials of the name, else the neutral sign.
    #[must_use]
    pub fn mark(&self, say: &dyn Fn(&str) -> String) -> Monogram {
        match self {
            Self::Name { name, .. } => Monogram::of_name(name.as_str()),
            Self::Waiting | Self::Withheld(_) => Monogram(word(say, MARK)),
        }
    }
}

#[cfg(test)]
mod tests;
