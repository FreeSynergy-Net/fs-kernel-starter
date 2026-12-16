//! The view `agenda`.
//!
//! Pattern: Strategy – one object of [`CalendarView`].

use blinc_layout::div::Div;
use fs_kernel_registry::Keyed;

use super::{CalendarView, run};
use crate::Day as Date;
use crate::handle::CalendarGrid;
use crate::model::GridItem;

#[derive(Debug)]
pub(super) struct Agenda;

impl Keyed for Agenda {
    fn key(&self) -> &'static str {
        "agenda"
    }
}

impl CalendarView for Agenda {
    fn rank(&self) -> u16 {
        40
    }
    fn days(&self, anchor: Date, _: u8, agenda_days: u16) -> Vec<Date> {
        run(anchor, i64::from(agenda_days.max(1)))
    }
    fn step(&self, anchor: Date, sign: i32, agenda_days: u16) -> Date {
        anchor.add_days(i64::from(sign) * i64::from(agenda_days.max(1)))
    }
    fn arrow_days(&self) -> i64 {
        1
    }
    fn body(&self, grid: &CalendarGrid, items: &[GridItem], width: f32, height: f32) -> Div {
        crate::view::agenda::agenda(grid, items, width, height)
    }
}
