//! One part of the items of a list.
//!
//! Pattern: Value Object – a part is named, has a value kind and a label (the key of a text object, never the words).

use fs_components_commands::TextKey;
use fs_types::value_kind::{PartName, ValueKindName};

/// Pattern: Value Object – which part of an item is shown and how it is called: a table shows the parts as columns, a list as
/// one line. The label is the KEY of a text (the words come from the text objects in the reader's language).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSpec {
    part: PartName,
    kind: ValueKindName,
    label: TextKey,
}

impl PartSpec {
    /// The part `part` of kind `kind`, called by the text `label`.
    #[must_use]
    pub fn new(part: PartName, kind: ValueKindName, label: TextKey) -> Self {
        Self { part, kind, label }
    }

    /// Its name in the shown whole.
    #[must_use]
    pub fn part(&self) -> &PartName {
        &self.part
    }

    /// The value kind the primitives are asked for.
    #[must_use]
    pub fn kind(&self) -> &ValueKindName {
        &self.kind
    }

    /// The key of the text that names it.
    #[must_use]
    pub fn label(&self) -> &TextKey {
        &self.label
    }
}
