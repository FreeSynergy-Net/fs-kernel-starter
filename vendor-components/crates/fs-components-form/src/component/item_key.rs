//! The identity of one item of a set.
//!
//! Pattern: Value Object – a closed set of the only two things an item can be.

use fs_types::{BasicValue, Choice, Reference};

/// Pattern: Value Object – a record (its AS2 `id`) or a word of a choice list.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ItemKey {
    /// A record.
    Record(Reference),
    /// A word of a choice list.
    Choice(Choice),
}

impl ItemKey {
    /// The text, for the wire only.
    #[must_use]
    pub fn as_text(&self) -> String {
        match self {
            Self::Record(record) => record.canonical(),
            Self::Choice(word) => word.as_str().to_owned(),
        }
    }

    /// The word of a choice list, read from its canonical text.
    pub(crate) fn word(text: &str) -> Option<Self> {
        Choice::pick(text, &[text.to_owned()])
            .ok()
            .map(Self::Choice)
    }

    /// Which of the two it is, as the tail of a view key.
    pub(crate) fn sort_word(&self) -> &'static str {
        match self {
            Self::Record(_) => "record",
            Self::Choice(_) => "choice",
        }
    }

    /// The item a view entry holds, if its key is one of `prefix`.
    pub(crate) fn kept(prefix: &str, key: &str, text: &str) -> Option<Self> {
        match key.strip_prefix(prefix)?.strip_prefix('-')? {
            "record" => Reference::parse(text).ok().map(Self::Record),
            "choice" => Self::word(text),
            _ => None,
        }
    }
}
