//! Why a list model is refused.
//!
//! Pattern: Value Object – a closed set of the faults of a list model, found once when it is made (parse, don't validate).

use std::fmt;

use fs_components_form::component::ItemKey;

/// Pattern: Value Object – what is wrong with the items offered to a [`ListModel`](super::ListModel). A closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListProblem {
    /// Two items carry this key; a key names ONE item (the selection and the window go by key).
    DuplicateKey(ItemKey),
}

impl fmt::Display for ListProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKey(key) => write!(f, "two items have the key {}", key.as_text()),
        }
    }
}

impl std::error::Error for ListProblem {}
