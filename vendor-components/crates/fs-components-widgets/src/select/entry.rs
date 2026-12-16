//! One option of a select.
//!
//! Pattern: Value Object.

use fs_components_core::actor_mark::Mark;

/// One option: a record of the source.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The IRI of the record: the value.
    pub iri: String,
    /// What the person reads (`option-label`).
    pub label: String,
    /// The kind of actor the record is, drawn wherever its name is.
    pub mark: Option<Mark>,
}

impl Entry {
    /// An option.
    pub fn new(iri: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            iri: iri.into(),
            label: label.into(),
            mark: None,
        }
    }

    /// This option with the mark of its actor.
    #[must_use]
    pub fn with_mark(mut self, mark: Option<Mark>) -> Self {
        self.mark = mark;
        self
    }
}
