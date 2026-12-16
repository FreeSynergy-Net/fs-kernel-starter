//! One value of a record and what is drawn for it.
//!
//! Pattern: Value Object – the value draws itself: its key for matching, its shown text for the reader.

use crate::referent::{Monogram, Referent, ShownText};

/// One value of a record with the path of the field it belongs to (RFC 9553 / RFC 6350: a field may repeat, `emails` has one entry
/// per address).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldValue {
    /// The path of the field of the module (`emails`).
    pub path: String,
    /// The text of the value (may be empty). Of a reference this is the id: a KEY ([`FieldValue::key`]), drawn by nobody.
    pub text: String,
    /// What may be drawn for a reference; `None` = a plain value, drawn as its text.
    pub refers: Option<Referent>,
}

impl FieldValue {
    /// A value of the field `path`.
    #[must_use]
    pub fn new(path: &str, text: &str) -> Self {
        Self {
            path: path.to_owned(),
            text: text.to_owned(),
            refers: None,
        }
    }

    /// The same value as a reference that looks like `referent`.
    #[must_use]
    pub fn referring(mut self, referent: Referent) -> Self {
        self.refers = Some(referent);
        self
    }

    /// The value as a key: for matching, lanes, writing and preselecting.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.text
    }

    /// The text to draw (never the id of a reference).
    #[must_use]
    pub fn shown(&self, say: &dyn Fn(&str) -> String) -> ShownText {
        self.refers
            .as_ref()
            .map_or_else(|| ShownText::new(&*self.text), |r| r.shown(say))
    }

    /// The sign to draw in a round mark (never letters of the id of a reference).
    #[must_use]
    pub fn mark(&self, say: &dyn Fn(&str) -> String) -> Monogram {
        self.refers
            .as_ref()
            .map_or_else(|| Monogram::of_name(&self.text), |r| r.mark(say))
    }

    /// The text where it is READ as something (a picture source, a state code): `None` for a reference, whose id is none of these.
    #[must_use]
    pub fn plain(&self) -> Option<&str> {
        self.refers.is_none().then_some(self.text.as_str())
    }

    /// The building block that draws this value: `block` (chosen from the type), but plain text for a reference, whose drawn
    /// text is a name and no value of the type.
    #[must_use]
    pub fn drawing_block<'a>(&self, block: &'a str) -> &'a str {
        self.refers.as_ref().map_or(block, |_| "field-text")
    }

    /// For a value that is a word id of a plain source (a setting's label, a choice): its sentence; a reference is drawn as
    /// [`FieldValue::shown`] and never looked up as a word.
    #[must_use]
    pub fn worded(&self, say: &dyn Fn(&str) -> String) -> ShownText {
        self.plain()
            .map_or_else(|| self.shown(say), |word| ShownText::new(say(word)))
    }
}
