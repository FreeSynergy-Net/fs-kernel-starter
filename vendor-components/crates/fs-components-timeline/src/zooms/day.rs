//! The zoom step `day`.
//!
//! Pattern: Strategy – one object of [`ZoomStep`].

use fs_kernel_registry::Keyed;

use super::ZoomStep;
use crate::layout::TickLabel;
use crate::model::Day as Date;

#[derive(Debug)]
pub(super) struct Day;

impl Keyed for Day {
    fn key(&self) -> &'static str {
        "day"
    }
}

impl ZoomStep for Day {
    fn px_per_day(&self) -> f32 {
        40.0
    }
    fn tick(&self, day: Date, _: Date) -> Option<(TickLabel, u16)> {
        Some((TickLabel::Day(day.day()), 1))
    }
}
