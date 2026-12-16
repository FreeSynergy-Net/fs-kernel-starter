//! One field of a channel, as a component knows it.
//!
//! Pattern: Value Object – name, building block, word id and referred type of one field.

use super::TargetType;

/// One field of a module that fills a channel, as far as a component needs to know it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldInfo {
    /// The name of the field (the host may show it as a label).
    pub name: String,
    /// The building block of the contract that draws a value of this field's type (`field-email`, `field-text` ...): the host chose it
    /// from the type; the component only draws what it is told.
    pub block: String,
    /// The word id of the field from the type catalog of the module (`person.emails`, ADR 0066); empty = the module names none, the
    /// reader then shows `name`. The head of a column or the label of a fact is `say(label)`, never a guess from the field name.
    pub label: String,
    /// The type this field refers to (`target` of a reference field of the type description); `None` = no reference, or one whose
    /// description names no type.
    pub target: Option<TargetType>,
}

impl FieldInfo {
    /// A field `name` drawn by `block`: no word id, no reference.
    #[must_use]
    pub fn new(name: impl Into<String>, block: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            block: block.into(),
            label: String::new(),
            target: None,
        }
    }

    /// The same field with its word id (`label`; empty = none).
    #[must_use]
    pub fn labelled(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The same field with the type it refers to, as the host read it from the description (`None` = names none).
    #[must_use]
    pub fn referring(mut self, target: Option<TargetType>) -> Self {
        self.target = target;
        self
    }

    /// The words that name the field for a reader: the sentence of its word id (`label`), else the name of the field. The ONE place
    /// that rule lives (heads of columns, labels of a sheet), so no reader guesses a sentence key from the field name.
    #[must_use]
    pub fn shown(&self, say: &dyn Fn(&str) -> String) -> String {
        if self.label.is_empty() {
            self.name.clone()
        } else {
            crate::form_view::said_or(say(&self.label), &self.label, &self.name)
        }
    }
}
