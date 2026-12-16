//! The view `week`.
//!
//! Pattern: Strategy – one object of [`CalendarView`].

use blinc_layout::div::Div;
use fs_kernel_registry::Keyed;

use super::{CalendarView, run};
use crate::Day as Date;
use crate::handle::CalendarGrid;
use crate::layout::week_of;
use crate::model::GridItem;

#[derive(Debug)]
pub(super) struct Week;

impl Keyed for Week {
    fn key(&self) -> &'static str {
        "week"
    }
}

impl CalendarView for Week {
    fn rank(&self) -> u16 {
        20
    }
    fn days(&self, anchor: Date, week_start: u8, _: u16) -> Vec<Date> {
        run(week_of(anchor, week_start), 7)
    }
    fn step(&self, anchor: Date, sign: i32, _: u16) -> Date {
        anchor.add_days(7 * i64::from(sign))
    }
    fn timed(&self) -> bool {
        true
    }
    fn body(&self, grid: &CalendarGrid, items: &[GridItem], width: f32, height: f32) -> Div {
        crate::view::timed::timed(grid, items, width, height)
    }
}
