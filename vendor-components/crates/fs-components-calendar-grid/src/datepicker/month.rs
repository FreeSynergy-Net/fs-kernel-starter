//! The compact month of this crate as the small month of the date picker.
//!
//! Pattern: Adapter — [`CalendarGrid`] is the [`SmallMonth`] the picker of `fs-components-when` is made with.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_when::{MonthEvents, MonthSetup, SmallMonth};

use super::state;
use crate::model::{Nav, Slot};
use crate::source::GridEvents;
use crate::{CalendarGrid, Day, VecSource};

/// The grid's events as the events of a small month.
struct Told(Arc<dyn MonthEvents>);

impl GridEvents for Told {
    fn select_slot(&self, slot: Slot) {
        self.0.picked(slot.day);
    }

    fn navigated(&self, _nav: Nav, anchor: Day) {
        self.0.paged(anchor);
    }
}

impl SmallMonth for CalendarGrid {
    const KEYBOARD_ID: &'static str = "cal-root";

    fn open(setup: MonthSetup<'_>, events: Arc<dyn MonthEvents>) -> Self {
        let fallback = setup
            .today
            .or(setup.value)
            .unwrap_or_else(|| Day::from_number(0));
        CalendarGrid::new(
            state::seed(setup.value, setup.today, fallback, setup.dates.as_ref()),
            Arc::new(VecSource::default()),
            setup.say,
            setup.look,
        )
        .localised(setup.locale, setup.dates)
        .events(Arc::new(Told(events)))
    }

    fn go_to(&self, day: Day) {
        state::follow(&mut self.lock(), day);
    }

    fn redraw(&self) {
        self.live.refresh();
    }

    fn element(&self, width: f32, height: f32) -> Div {
        div().child(self.build(width, height))
    }
}
