//! What the input does with its parts: read them, put one in, move the keyboard, and the work after a change.
//!
//! Pattern: none — the methods of `Inner` (the state of `FieldInput`) and `FieldInput::put`, kept apart so `input.rs` stays the
//! builder.

use std::sync::atomic::Ordering;

use super::input::{FieldInput, Inner};
use crate::count::Counting;
use crate::field::Entry;
use crate::number_format::NumberFormat;

impl FieldInput {
    /// Start with this stored text (spread over the parts by `split`).
    #[must_use]
    pub fn value(self, text: &str) -> Self {
        let mut parts = self.inner.field.split(text);
        if self.inner.fraction() {
            // the stored text is canonical; the person reads it in the separator of the language
            for part in &mut parts {
                // only a canonical number is rewritten: text that is not one stays as it was typed, never guessed into one
                if fs_types::Decimal::parse(part).is_ok() {
                    *part = self.inner.format.local(part);
                }
            }
        }
        self.typed(parts)
    }

    /// Start with these parts as they were typed (see [`FieldInput::parts`]): nothing is read, composed or converted, so a value
    /// that is not complete yet comes back as the person left it.
    #[must_use]
    pub fn typed(self, parts: Vec<String>) -> Self {
        if let (Entry::Switch, Some(part)) = (self.inner.field.entry(), parts.first()) {
            self.inner.set_part(0, part);
        }
        for (area, part) in self.inner.areas.iter().zip(&parts) {
            area.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .set_value(part);
        }
        for (i, (data, part)) in self.inner.data.iter().zip(parts).enumerate() {
            let part = self.inner.keep_aside(i, &part);
            let mut d = data
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            d.cursor = part.chars().count();
            d.value = part;
        }
        self
    }

    /// Write and read a number with a fraction in this format instead of the one of the `Say` (the language profile of the host).
    /// Without effect on another type.
    #[must_use]
    pub fn number_format(self, format: NumberFormat) -> Self {
        self.edit(|i| i.format = format)
    }

    /// The number typed now as the exact decimal; `Ok(None)` while nothing is typed.
    ///
    /// # Errors
    /// The problem of the number edge ([`NumberFormat::parse`]); [`crate::Problem::NotANumber`] for another type.
    pub fn decimal(&self) -> Result<Option<fs_types::Decimal>, crate::Problem> {
        if !self.inner.fraction() {
            return Err(crate::Problem::NotANumber);
        }
        let parts = self.parts();
        self.inner
            .format
            .parse(parts.first().map_or("", String::as_str))
    }

    /// Put these parts into a field that is already drawn (a picker chose them): the text of each part and what stands under
    /// the fields are drawn again. `on_change` is not called: the caller knows what it put in.
    pub fn put(&self, parts: &[String]) {
        // writes also what no element is bound to yet (the field has not been drawn)
        let _ = self.clone().typed(parts.to_vec());
        for (j, part) in parts.iter().enumerate().take(self.inner.count()) {
            self.inner.set_part(j, part);
        }
        self.inner.live.refresh_now();
    }
}

impl Inner {
    /// Whether the input is a number with a fraction: its text goes through the [`NumberFormat`] edge.
    pub(super) fn fraction(&self) -> bool {
        self.field.counting().is_some_and(Counting::fraction)
    }

    /// How many parts the input has.
    pub(super) fn count(&self) -> usize {
        if self.field.entry() == Entry::Switch {
            return 1;
        }
        self.refs.len().max(self.area_refs.len())
    }

    /// Put `text` into part `j`, as the person would have typed it.
    pub(super) fn set_part(&self, j: usize, text: &str) {
        if self.field.entry() == Entry::Switch {
            let mut flag = self
                .flag
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            text.clone_into(&mut flag);
            return;
        }
        match self.area_refs.get(j) {
            Some(area) => area.set_value(text),
            None => self.refs[j].set_value(self.keep_aside(j, text)),
        }
    }

    /// Keep the aside of `part` for part `j`; gives what goes into the field.
    pub(super) fn keep_aside(&self, j: usize, part: &str) -> String {
        let (typed, aside) = self.field.aside(j, part);
        if let Some(slot) = self
            .asides
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get_mut(j)
        {
            *slot = aside;
        }
        typed
    }

    /// What belongs to part `j` besides `typed`: nothing when nothing is typed or the person typed their own.
    pub(super) fn aside_of(&self, j: usize, typed: &str) -> String {
        if typed.trim().is_empty() || !self.field.aside(j, typed).1.is_empty() {
            return String::new();
        }
        self.asides
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(j)
            .cloned()
            .unwrap_or_default()
    }

    /// The keyboard to part `j`.
    pub(super) fn focus_part(&self, j: usize) {
        if self.field.entry() == Entry::Switch {
            return;
        }
        match self.area_refs.get(j) {
            Some(area) => area.focus(),
            None => self.refs[j].focus(),
        }
    }

    pub(super) fn parts(&self) -> Vec<String> {
        if self.field.entry() == Entry::Switch {
            return vec![
                self.flag
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .clone(),
            ];
        }
        if !self.areas.is_empty() {
            return self
                .areas
                .iter()
                .map(|a| {
                    a.lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .value()
                })
                .collect();
        }
        self.data
            .iter()
            .enumerate()
            .map(|(j, d)| {
                let typed = d
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .value
                    .clone();
                let aside = self.aside_of(j, &typed);
                typed + &aside
            })
            .collect()
    }

    /// Part `i` changed: spread a whole that was typed into it, remember it, ask the question
    /// again, tell the owner.
    pub(super) fn changed(&self, i: usize) {
        let field = self.field;
        let typed = self.parts();
        let settled = field.settle(&typed);
        for (j, part) in settled.iter().enumerate().take(self.count()) {
            if typed.get(j) != Some(part) {
                self.set_part(j, part);
            }
        }
        let mut at = i;
        // Part `i` gave up text to a later one (an `@` typed into the local part): go on there.
        if settled.get(i) != typed.get(i) && i + 1 < self.count() {
            let last = (i + 1..settled.len().min(self.count()))
                .rev()
                .find(|j| typed.get(*j) != settled.get(*j))
                .unwrap_or(i + 1);
            self.focus_part(last);
            at = last;
        }
        self.touched.store(true, Ordering::Relaxed);
        self.last.store(at, Ordering::Relaxed);
        self.live.refresh_now();
        if let Some(f) = &self.on_change {
            f(&field.join(&settled));
        }
    }

    /// The person moved the number in part `i` by `delta` steps (the arrow keys, the arrows): the typed text is the start,
    /// nothing typed starts at 0; text that is not a number is left as it is.
    pub(super) fn step(&self, i: usize, delta: i32) {
        let Some(counting) = self.field.counting() else {
            return;
        };
        let typed = self.parts()[i].clone();
        let fraction = self.fraction();
        let start = if fraction {
            // the arrows count on the canonical text; a typed text the edge refuses is left as it is
            let Ok(canonical) = self.format.canonical(&typed) else {
                return;
            };
            canonical
        } else {
            typed
        };
        if let Some(next) = counting.stepped(&start, delta, &self.steps) {
            let next = if fraction {
                self.format.local(&next)
            } else {
                next
            };
            self.set_part(i, &next);
            self.changed(i);
        }
    }

    /// The switch of a yes/no type was flipped by the person.
    pub(super) fn answered(&self, yes: bool) {
        self.set_part(0, if yes { "true" } else { "false" });
        self.changed(0);
    }
}
