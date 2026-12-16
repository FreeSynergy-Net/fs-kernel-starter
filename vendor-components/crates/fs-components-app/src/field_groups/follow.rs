//! Fields that follow a flag of the same dialog: a date-time that is a day while "All day" is on (`AskField::date_while`).
//!
//! Pattern: State (the field is shown as a day with a time, or as a day; the entry holds which, and the time not shown) driven by
//! the Observer of `sourced.rs` (a changed value tells the dialog). The day is carried from one input to the other as typed; the
//! time is held as typed, with its offset: nothing is composed, converted or made up.

use std::sync::Arc;

use fs_components_fields::Kind;
use fs_components_form::ask::AskKind;

use super::input::{Ctx, ValueInput};
use super::state::{Entry, lock, marked};

/// Switch every field whose flag changed; true when something is drawn differently now.
pub(super) fn follow(entries: &[Arc<Entry>], ctx: &Ctx) -> bool {
    entries
        .iter()
        .fold(false, |changed, e| follow_one(e, entries, ctx) | changed)
}

/// Is the yes/no field `name` on? A field of another kind never switches anything.
fn is_on(all: &[Arc<Entry>], name: &str) -> bool {
    all.iter()
        .find(|e| e.field.name == name && e.field.kind == AskKind::Flag)
        .and_then(|e| lock(&e.inputs).first().map(|i| i.text() == "true"))
        .unwrap_or(false)
}

fn follow_one(entry: &Arc<Entry>, all: &[Arc<Entry>], ctx: &Ctx) -> bool {
    let field = &entry.field;
    let Some(flag) = field
        .date_while
        .as_deref()
        .filter(|_| field.kind == AskKind::DateTime && field.locked.is_none() && !field.repeats)
    else {
        return false;
    };
    let on = is_on(all, flag);
    let mut held = lock(&entry.held);
    if on == held.is_some() {
        return false;
    }
    let now = lock(&entry.inputs)
        .first()
        .map(ValueInput::parts)
        .unwrap_or_default();
    let part = |n: usize| now.get(n).map_or("", |p| p.trim()).to_owned();
    let input = if on {
        *held = Some(part(1));
        let day = Kind::Date.field().split(&part(0));
        face(entry, &AskKind::Date, day, ctx)
    } else {
        // the three parts of a day back into the one date part, a missing end left out
        let day = [part(0), part(1), part(2)].join("-");
        let time = held.take().unwrap_or_default();
        let day = day.trim_end_matches('-').to_owned();
        face(entry, &AskKind::DateTime, vec![day, time], ctx)
    };
    *lock(&entry.inputs) = vec![input];
    true
}

/// One of the two faces of the field, started with `parts` as typed.
fn face(entry: &Entry, kind: &AskKind, parts: Vec<String>, ctx: &Ctx) -> ValueInput {
    let id = format!("{}-0", entry.id);
    ValueInput::timed(kind, parts, &marked(&entry.field), &id, ctx)
}
