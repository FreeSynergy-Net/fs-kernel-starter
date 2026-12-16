//! The way from an `AskKind` of time to its input: the value kind it is, and the input of that kind (block `when-input`).
//!
//! Pattern: Adapter (Strangler Fig) — the ONE place that turns an `AskKind` into a value kind; every other kind is still drawn by
//! the `AskKind` mapping of `input.rs`, and that list may only shrink.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use fs_components_calendar_grid::CalendarGrid;
use fs_components_form::ask::AskKind;
use fs_components_when::{Day, WhenFace, WhenInput, WhenSetup};
use fs_types::{BasicType, ValueKindName};

use super::input::{Ctx, Hook};
use super::input_parts::quiet;

/// The value kind of a kind of time; `None` for a kind not on the new shape yet.
pub(super) fn value_kind(kind: &AskKind) -> Option<ValueKindName> {
    let basic = match kind {
        AskKind::Date => BasicType::Date,
        AskKind::DateTime => BasicType::DateTime,
        AskKind::Time => BasicType::Time,
        _ => return None,
    };
    ValueKindName::basic(basic)
}

/// Today on the clock of the machine (UTC; the dialog knows no zone yet): where an empty month opens.
fn today() -> Option<Day> {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    i64::try_from(seconds / 86_400).ok().map(Day::from_number)
}

/// The input of `kind`, started by `start` (a value or typed parts), in the words and language of the dialog.
pub(super) fn input(
    kind: &ValueKindName,
    start: impl FnOnce(WhenSetup) -> WhenSetup,
    label: &str,
    id: &str,
    ctx: &Ctx,
    hook: Hook,
) -> Option<Arc<dyn WhenFace>> {
    let mut setup = WhenSetup::new(id, ctx.look)
        .words(quiet(&ctx.say, label, &ctx.words), Arc::clone(&ctx.say))
        .localised(&ctx.words.locale, Arc::clone(&ctx.dates))
        .on_change(move || hook(""));
    if let Some(day) = today() {
        setup = setup.today(day);
    }
    WhenInput::of::<CalendarGrid>(kind, &start(setup))
}
