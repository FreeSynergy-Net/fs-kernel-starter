//! What a calendar view decides.
//!
//! Pattern: Strategy – the trait [`CalendarView`]; the objects are one file each beside this one.

use std::fmt;

use blinc_layout::div::Div;
use fs_kernel_registry::Keyed;

use crate::Day;
use crate::handle::CalendarGrid;
use crate::model::GridItem;

/// Pattern: Strategy – one calendar view. Order rule: the toolbar lists the views by `rank`, the key breaks a tie.
pub(crate) trait CalendarView: Keyed + fmt::Debug + Send + Sync {
    /// Place in the toolbar.
    fn rank(&self) -> u16;
    /// The days shown around `anchor`.
    fn days(&self, anchor: Day, week_start: u8, agenda_days: u16) -> Vec<Day>;
    /// The anchor one step on (`sign` 1) or back (-1).
    fn step(&self, anchor: Day, sign: i32, agenda_days: u16) -> Day;
    /// It has a time axis: slots have a time of day.
    fn timed(&self) -> bool {
        false
    }
    /// How many days the arrows up and down move.
    fn arrow_days(&self) -> i64 {
        0
    }
    /// It has a small form (the variant `compact`).
    fn has_mini(&self) -> bool {
        false
    }
    /// The body under the toolbar.
    fn body(&self, grid: &CalendarGrid, items: &[GridItem], width: f32, height: f32) -> Div;
}

/// `n` days from `first` on.
pub(super) fn run(first: Day, n: i64) -> Vec<Day> {
    (0..n).map(|i| first.add_days(i)).collect()
}
