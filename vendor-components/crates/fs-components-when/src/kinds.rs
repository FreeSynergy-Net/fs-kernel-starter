//! The kinds of time value an input exists for, one object each.
//!
//! Pattern: Strategy + Registry — what differs between the kinds (which pickers, where the day and the time stand in the parts)
//! is in the object; a new kind is a new object and one line of the registry.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_fields::{Kind, display};
use fs_kernel_registry::{Keyed, Registry};
use fs_types::{BasicType, ValueKindName};

use crate::input::{WhenFace, WhenSetup};
use crate::month::SmallMonth;

mod clock;
mod stamp;

/// Strategy: one value kind of time and how its input is made.
pub(crate) trait WhenKind<M: SmallMonth>: Keyed + Send + Sync {
    /// The basic type of the kind.
    fn basic(&self) -> BasicType;
    /// Its name as a value kind.
    fn name(&self) -> Option<ValueKindName> {
        ValueKindName::basic(self.basic())
    }
    /// The stored text as it is read: nothing to type into, nothing to pick.
    fn read_only(&self, stored: &str, setup: &WhenSetup) -> Div {
        let look = setup.look;
        div().child(look.text(stored, look.style.text.body, look.palette().text))
    }
    /// A made input.
    fn face(&self, setup: &WhenSetup) -> Arc<dyn WhenFace>;
}

/// A calendar day.
struct Date;
/// A day and a time, with or without an offset.
struct DateTime;
/// A day and a wall-clock time (RFC 8984 `LocalDateTime`).
struct LocalDateTime;
/// A time of day.
struct TimeOfDay;

impl Keyed for Date {
    fn key(&self) -> &'static str {
        "date"
    }
}

impl<M: SmallMonth> WhenKind<M> for Date {
    fn basic(&self) -> BasicType {
        BasicType::Date
    }
    fn read_only(&self, stored: &str, setup: &WhenSetup) -> Div {
        shown_field(Kind::Date, stored, setup)
    }
    fn face(&self, setup: &WhenSetup) -> Arc<dyn WhenFace> {
        stamp::Stamp::<M>::make(Kind::Date, &stamp::DayOnly, setup)
    }
}

impl Keyed for DateTime {
    fn key(&self) -> &'static str {
        "dateTime"
    }
}

impl<M: SmallMonth> WhenKind<M> for DateTime {
    fn basic(&self) -> BasicType {
        BasicType::DateTime
    }
    fn read_only(&self, stored: &str, setup: &WhenSetup) -> Div {
        shown_field(Kind::DateTime, stored, setup)
    }
    fn face(&self, setup: &WhenSetup) -> Arc<dyn WhenFace> {
        stamp::Stamp::<M>::make(Kind::DateTime, &stamp::DayAndTime, setup)
    }
}

impl Keyed for LocalDateTime {
    fn key(&self) -> &'static str {
        "localDateTime"
    }
}

impl<M: SmallMonth> WhenKind<M> for LocalDateTime {
    fn basic(&self) -> BasicType {
        BasicType::LocalDateTime
    }
    fn read_only(&self, stored: &str, setup: &WhenSetup) -> Div {
        <DateTime as WhenKind<M>>::read_only(&DateTime, stored, setup)
    }
    /// A kind of [`DateTime`]: the field keeps a wall-clock text as written, so the input is the same.
    fn face(&self, setup: &WhenSetup) -> Arc<dyn WhenFace> {
        <DateTime as WhenKind<M>>::face(&DateTime, setup)
    }
}

impl Keyed for TimeOfDay {
    fn key(&self) -> &'static str {
        "time"
    }
}

impl<M: SmallMonth> WhenKind<M> for TimeOfDay {
    fn basic(&self) -> BasicType {
        BasicType::Time
    }
    fn face(&self, setup: &WhenSetup) -> Arc<dyn WhenFace> {
        clock::Clock::make(setup)
    }
}

/// The display of a basic field over its stored text.
fn shown_field(kind: Kind, stored: &str, setup: &WhenSetup) -> Div {
    let parts = kind.field().split(stored);
    div().child(display(
        kind,
        &parts,
        &setup.look,
        setup.field_words.as_ref(),
    ))
}

/// Every kind there is.
pub(crate) fn registry<M: SmallMonth>() -> Registry<dyn WhenKind<M>> {
    let mut r: Registry<dyn WhenKind<M>> = Registry::new();
    let all: [Box<dyn WhenKind<M>>; 4] = [
        Box::new(Date),
        Box::new(DateTime),
        Box::new(LocalDateTime),
        Box::new(TimeOfDay),
    ];
    for kind in all {
        let taken = r.register(kind).is_err();
        debug_assert!(!taken, "two kinds under one word");
    }
    r
}
