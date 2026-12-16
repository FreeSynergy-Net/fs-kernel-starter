//! The properties of a select, as the contract names them.
//!
//! Pattern: Builder (a value with one setter per property).

/// The properties of the contract.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Props {
    /// Several records can be chosen.
    pub multiple: bool,
    /// Typing narrows the list (several choices can; one choice cannot yet: state `unsupported`).
    pub filter: bool,
    /// The person types a name (a text field).
    pub suggest: bool,
}

impl Props {
    /// Several records can be chosen.
    #[must_use]
    pub fn multiple(mut self, on: bool) -> Self {
        self.multiple = on;
        self
    }

    /// Typing narrows the list (state `unsupported` for one choice).
    #[must_use]
    pub fn filter(mut self, on: bool) -> Self {
        self.filter = on;
        self
    }

    /// A typed name with suggestions.
    #[must_use]
    pub fn suggest(mut self, on: bool) -> Self {
        self.suggest = on;
        self
    }
}
