//! The input of a day, with or without a time: the segments of the field, a small month and (with a time) the list of times.
//!
//! Pattern: Composite + Strategy — three parts that exist are put together; where the day and the time stand in the parts is the
//! [`Layout`] of the kind. The field is the truth (its text is the value); the pickers write into it and follow it.

use std::sync::{Arc, OnceLock};

use blinc_layout::div::{Div, div};
use fs_components_fields::{FieldInput, Kind, Problem};

use crate::Day;
use crate::datepicker::{DatePicker, DateSink};
use crate::input::{WhenFace, WhenSetup};
use crate::month::SmallMonth;
use crate::timepicker::{TimePicker, TimeSink, parse_minute};

/// Strategy: how a kind spreads a day (and a time) over the parts of its field.
pub(super) trait Layout: Send + Sync {
    /// The day as text (`YYYY-MM-DD`, maybe incomplete).
    fn day(&self, parts: &[String]) -> String;
    /// The parts with `day` in them.
    fn with_day(&self, parts: &[String], day: &str) -> Vec<String>;
    /// The time with its offset, when the kind has one.
    fn time(&self, parts: &[String]) -> Option<String>;
}

/// Year, month, day.
pub(super) struct DayOnly;

impl Layout for DayOnly {
    fn day(&self, parts: &[String]) -> String {
        parts.join("-")
    }
    fn with_day(&self, _parts: &[String], day: &str) -> Vec<String> {
        Kind::Date.field().split(day)
    }
    fn time(&self, _parts: &[String]) -> Option<String> {
        None
    }
}

/// The day and the time (with its offset) as one part each.
pub(super) struct DayAndTime;

impl Layout for DayAndTime {
    fn day(&self, parts: &[String]) -> String {
        parts.first().cloned().unwrap_or_default()
    }
    fn with_day(&self, parts: &[String], day: &str) -> Vec<String> {
        vec![day.to_owned(), parts.get(1).cloned().unwrap_or_default()]
    }
    fn time(&self, parts: &[String]) -> Option<String> {
        Some(parts.get(1).cloned().unwrap_or_default())
    }
}

/// The clock text `HH:MM` at the start of a time, and the offset after it (seconds are not kept for a newly chosen time).
fn clock_of(time: &str) -> Option<u16> {
    time.trim().get(..5).and_then(parse_minute)
}

fn offset_of(time: &str) -> &str {
    time.find(['Z', 'z', '+', '-']).map_or("", |at| &time[at..])
}

/// The width of a trigger.
const TRIGGER: f32 = 32.0;

pub(super) struct Stamp<M: SmallMonth> {
    field: FieldInput,
    layout: &'static dyn Layout,
    month: DatePicker<M>,
    list: Option<TimePicker>,
}

/// What the pickers write into: the field, once it exists.
#[derive(Clone)]
struct Target {
    field: Arc<OnceLock<FieldInput>>,
    changed: Arc<dyn Fn() + Send + Sync>,
}

impl Target {
    fn write(&self, edit: impl FnOnce(&[String]) -> Vec<String>) {
        if let Some(field) = self.field.get() {
            let parts = edit(&field.parts());
            field.put(&parts);
            (self.changed)();
        }
    }
}

impl<M: SmallMonth> Stamp<M> {
    pub(super) fn make(
        kind: Kind,
        layout: &'static dyn Layout,
        setup: &WhenSetup,
    ) -> Arc<dyn WhenFace> {
        let parts = if setup.parts.is_empty() {
            kind.field().split(&setup.value)
        } else {
            setup.parts.clone()
        };
        let into = Target {
            field: Arc::new(OnceLock::new()),
            changed: Arc::clone(&setup.changed),
        };
        let day = Day::parse(layout.day(&parts).trim());
        let to = into.clone();
        let day_sink: Arc<dyn DateSink> = Arc::new(move |text: &str| {
            to.write(|parts| layout.with_day(parts, text));
        });
        let month = DatePicker::<M>::new(
            &format!("{}-when-day", setup.id),
            day,
            setup.today,
            setup.look,
            Arc::clone(&setup.say),
            &setup.locale,
            Arc::clone(&setup.dates),
            Some(day_sink),
        );
        let list = layout.time(&parts).map(|time| {
            let to = into.clone();
            let sink: Arc<dyn TimeSink> = Arc::new(move |chosen: &str| {
                to.write(|parts| {
                    let old = layout.time(parts).unwrap_or_default();
                    vec![layout.day(parts), format!("{chosen}{}", offset_of(&old))]
                });
            });
            TimePicker::new(
                &format!("{}-when-time", setup.id),
                clock_of(&time),
                setup.look,
                Arc::clone(&setup.say),
                &setup.locale,
                Some(sink),
            )
        });
        let (follow_month, follow_list) = (month.clone(), list.clone());
        let (slot, changed) = (Arc::clone(&into.field), Arc::clone(&setup.changed));
        let field = FieldInput::new(kind, setup.look, Arc::clone(&setup.field_words))
            .typed(parts)
            .name(&setup.id)
            .on_change(move |_| {
                if let Some(field) = slot.get() {
                    let now = field.parts();
                    follow_month.show(Day::parse(layout.day(&now).trim()));
                    if let Some(list) = &follow_list {
                        list.show(layout.time(&now).as_deref().and_then(clock_of));
                    }
                }
                changed();
            });
        let _ = into.field.set(field.clone());
        Arc::new(Self {
            field,
            layout,
            month,
            list,
        })
    }
}

impl<M: SmallMonth> WhenFace for Stamp<M> {
    fn parts(&self) -> Vec<String> {
        self.field.parts()
    }

    fn text(&self) -> String {
        self.field.text()
    }

    fn problem(&self) -> Option<Problem> {
        self.field.problem()
    }

    fn build(&self) -> Div {
        // the month follows what stands in the field now (it may have been filled while the dialog was not drawn)
        self.month
            .show(Day::parse(self.layout.day(&self.field.parts()).trim()));
        // The triggers stand UNDER the field, at its left: the field keeps the whole width (a start and an end share a row of a
        // dialog), and a popover, which opens under its trigger in the flow and is as wide as what it holds, runs along the field
        // instead of out of the dialog. Each trigger gets a box of its own width (a live area takes all it can).
        let beside = |popup: Div| div().w(TRIGGER).flex_shrink_0().foreground().child(popup);
        let mut triggers = div()
            .flex_row()
            .items_start()
            .gap(1.0)
            .child(beside(self.month.popup()));
        if let Some(list) = &self.list {
            triggers = triggers.child(beside(list.popup()));
        }
        div()
            .w_full()
            .flex_col()
            .child(self.field.build())
            .child(triggers)
    }
}
