//! A set of named children, one of them current: what a frame such as `tabs` shows, with no word about how it looks.
//!
//! Pattern: Strategy — [`NamedChildren`] says where the names come from and where the choice is kept; each source of names is one
//! object behind it. [`Named`] is a Value Object.

use std::fmt::Debug;

/// Pattern: Value Object — one named child.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// What [`NamedChildren::choose`] takes back (a child's element name, or the IRI of a record).
    pub key: String,
    /// What the person reads.
    pub label: String,
    /// Cannot be chosen.
    pub disabled: bool,
}

impl Named {
    /// A child that can be chosen.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// The same child, disabled.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// Pattern: Strategy — where the names of a set of children come from and where the choice is kept.
///
/// It holds ONE choice, the current child. Which panels a look keeps open besides that (an accordion) is state of the mounted look,
/// not of this trait.
pub trait NamedChildren: Send + Sync + Debug {
    /// The children, in the order they are shown.
    fn names(&self) -> Vec<Named>;

    /// The key of the current child, `None` when nothing is chosen.
    fn chosen(&self) -> Option<String>;

    /// Make `key` the current child; `None` = nothing open (an accordion that is closed).
    fn choose(&self, key: Option<&str>);
}
