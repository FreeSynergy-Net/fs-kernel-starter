//! The view `day`.
//!
//! Pattern: Strategy – one object of [`CalendarView`].

use blinc_layout::div::Div;
use fs_kernel_registry::Keyed;

use super::{CalendarView, run};
use crate::Day as Date;
use crate::handle::CalendarGrid;
use crate::model::GridItem;

#[derive(Debug)]
pub(super) struct Day;

impl Keyed for Day {
    fn key(&self) -> &'static str {
        "day"
    }
}

impl CalendarView for Day {
    fn rank(&self) -> u16 {
        30
    }
    fn days(&self, anchor: Date, _: u8, _: u16) -> Vec<Date> {
        run(anchor, 1)
    }
    fn step(&self, anchor: Date, sign: i32, _: u16) -> Date {
        anchor.add_days(i64::from(sign))
    }
    fn timed(&self) -> bool {
        true
    }
    fn body(&self, grid: &CalendarGrid, items: &[GridItem], width: f32, height: f32) -> Div {
        crate::view::timed::timed(grid, items, width, height)
    }
}
