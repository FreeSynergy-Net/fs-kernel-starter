//! The view `month`.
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
pub(super) struct Month;

impl Keyed for Month {
    fn key(&self) -> &'static str {
        "month"
    }
}

impl CalendarView for Month {
    fn rank(&self) -> u16 {
        10
    }
    fn days(&self, anchor: Date, week_start: u8, _: u16) -> Vec<Date> {
        run(week_of(anchor.first_of_month(), week_start), 42)
    }
    fn step(&self, anchor: Date, sign: i32, _: u16) -> Date {
        anchor.add_months(sign)
    }
    fn arrow_days(&self) -> i64 {
        7
    }
    fn has_mini(&self) -> bool {
        true
    }
    fn body(&self, grid: &CalendarGrid, items: &[GridItem], width: f32, height: f32) -> Div {
        crate::view::month::month(grid, items, width, height)
    }
}
