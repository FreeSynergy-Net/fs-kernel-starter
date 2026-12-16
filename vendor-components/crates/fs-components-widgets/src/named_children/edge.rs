//! The edge of a frame the names stand on (the setting `position`).
//!
//! Pattern: Value Object — what an edge means (which way the names run, whether they come before the child) is in ONE table of
//! words; nothing else asks which word it was.

use crate::roving::Axis;

/// word, the way the row of names runs, the names come before the child.
const EDGES: [(&str, Axis, bool); 4] = [
    ("top", Axis::Horizontal, true),
    ("bottom", Axis::Horizontal, false),
    ("left", Axis::Vertical, true),
    ("right", Axis::Vertical, false),
];

/// The edge the names stand on; the default is `top`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    word: &'static str,
    axis: Axis,
    names_first: bool,
}

impl Edge {
    fn row((word, axis, names_first): (&'static str, Axis, bool)) -> Self {
        Self {
            word,
            axis,
            names_first,
        }
    }

    /// The edge with this word; `None` when there is none (the caller takes the default and says so).
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        EDGES
            .into_iter()
            .find(|e| e.0 == word.trim())
            .map(Self::row)
    }

    /// The word of the setting.
    pub fn word(self) -> &'static str {
        self.word
    }

    /// The way the row of names runs.
    pub fn axis(self) -> Axis {
        self.axis
    }

    /// The names come before the child (above it, or left of it).
    pub fn names_first(self) -> bool {
        self.names_first
    }
}

impl Default for Edge {
    fn default() -> Self {
        Self::row(EDGES[0])
    }
}
