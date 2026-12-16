//! The zoom step `week`.
//!
//! Pattern: Strategy – one object of [`ZoomStep`].

use fs_kernel_registry::Keyed;

use super::ZoomStep;
use crate::layout::TickLabel;
use crate::model::Day as Date;

#[derive(Debug)]
pub(super) struct Week;

impl Keyed for Week {
    fn key(&self) -> &'static str {
        "week"
    }
}

impl ZoomStep for Week {
    fn px_per_day(&self) -> f32 {
        12.0
    }
    fn tick(&self, day: Date, _: Date) -> Option<(TickLabel, u16)> {
        // weeks are named at their Mondays
        (day.weekday() == 0).then_some((TickLabel::Day(day.day()), 7))
    }
}
