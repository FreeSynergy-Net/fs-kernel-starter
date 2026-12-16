//! The pure part of the date picker: reading typed text and the shown form of a date.
//!
//! Pattern: Value object functions — text and names in, a value out; no Blinc, nothing remembered.

use fs_components_words::{DateNames, Width};

use crate::Day;
use crate::texts::DayWords;

/// What the reader typed in the field, as far as it is a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    /// Nothing is typed: no date.
    Empty,
    /// A date that exists.
    Date(Day),
    /// Not (yet) a date: the picker keeps the last one and waits.
    Partial,
}

/// Read the stored text of the date field (`YYYY-MM-DD`, or empty).
pub fn read_typed(text: &str) -> Typed {
    let text = text.trim();
    if text.is_empty() {
        return Typed::Empty;
    }
    Day::parse(text).map_or(Typed::Partial, Typed::Date)
}

/// `day` in the reader's language ("Dienstag, 10. November 2026"): the weekday and month names are the CLDR names of `dates`, the
/// order of the two parts is the sentence `datepicker-shown` of the catalog. The stored form stays ISO.
pub fn shown(dates: &dyn DateNames, say: &impl DayWords, day: Day) -> String {
    let title = dates.day_title(day.year(), day.month(), day.day(), Width::Long);
    // a language whose title already carries the year (the neutral names write the whole ISO date) gets no second one
    if title.contains(&day.year().to_string()) {
        title
    } else {
        say.shown(&title, day.year())
    }
}
