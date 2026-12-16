//! The values of a row as the reader sees them (the keys are in the parent module: `all`, `field`, `get`).
//!
//! Pattern: Value Object (a second face of `FormRow`: every method asks the value to draw itself).

use super::{FieldValue, FormRow};
use crate::referent::{Referent, ShownText};

impl FormRow {
    /// The values of `channel`, in order (none when the record leaves it out).
    #[must_use]
    pub fn values_of(&self, channel: &str) -> &[FieldValue] {
        self.values
            .iter()
            .find(|(c, _)| c == channel)
            .map_or(&[], |(_, v)| v)
    }

    /// The values of the field `path` in `channel`, in the order of the module.
    pub fn field_values<'a>(
        &'a self,
        channel: &'a str,
        path: &'a str,
    ) -> impl Iterator<Item = &'a FieldValue> {
        self.values
            .iter()
            .filter(move |(c, _)| c == channel)
            .flat_map(|(_, v)| v.iter())
            .filter(move |x| x.path == path)
    }

    /// The same row with every value of `channel` a reference that looks like `referent`.
    #[must_use]
    pub fn referring(mut self, channel: &str, referent: &Referent) -> Self {
        for (c, values) in &mut self.values {
            if c == channel {
                for v in values {
                    v.refers = Some(referent.clone());
                }
            }
        }
        self
    }

    /// What is drawn for the values of `channel`, in order ([`FieldValue::shown`]).
    #[must_use]
    pub fn shown(&self, channel: &str, say: &dyn Fn(&str) -> String) -> Vec<ShownText> {
        self.values_of(channel)
            .iter()
            .map(|v| v.shown(say))
            .collect()
    }

    /// What is drawn for the values of the field `path` in `channel` ([`FieldValue::shown`]).
    #[must_use]
    pub fn field_shown(
        &self,
        channel: &str,
        path: &str,
        say: &dyn Fn(&str) -> String,
    ) -> Vec<ShownText> {
        self.field_values(channel, path)
            .map(|v| v.shown(say))
            .collect()
    }

    /// What is drawn for the first value of `channel`; nothing to draw counts as none.
    #[must_use]
    pub fn first_shown(&self, channel: &str, say: &dyn Fn(&str) -> String) -> Option<ShownText> {
        let first = self.values_of(channel).first()?;
        Some(first.shown(say)).filter(|t| !t.as_str().is_empty())
    }

    /// The name of the record as `channel` gives it, else the record's own key.
    #[must_use]
    pub fn label_in(&self, channel: &str, say: &dyn Fn(&str) -> String) -> String {
        self.first_shown(channel, say)
            .map_or_else(|| self.key.clone(), ShownText::into_string)
    }

    /// The first value of `channel` where it is READ as something ([`FieldValue::plain`]); empty counts as none.
    #[must_use]
    pub fn plain(&self, channel: &str) -> Option<&str> {
        self.values_of(channel)
            .first()
            .and_then(FieldValue::plain)
            .filter(|v| !v.is_empty())
    }
}
