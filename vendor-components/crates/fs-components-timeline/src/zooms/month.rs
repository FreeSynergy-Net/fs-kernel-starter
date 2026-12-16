//! The zoom step `month`.
//!
//! Pattern: Strategy – one object of [`ZoomStep`].

use fs_kernel_registry::Keyed;

use super::ZoomStep;
use crate::layout::TickLabel;
use crate::model::Day as Date;

#[derive(Debug)]
pub(super) struct Month;

impl Keyed for Month {
    fn key(&self) -> &'static str {
        "month"
    }
}

impl ZoomStep for Month {
    fn px_per_day(&self) -> f32 {
        4.0
    }
    fn tick(&self, day: Date, first: Date) -> Option<(TickLabel, u16)> {
        let n = day.day();
        (n == 1 || day == first).then(|| {
            let rest = i64::from(day.days_in_month() - n + 1);
            (
                TickLabel::Month(day.month(), day.year()),
                u16::try_from(rest).unwrap_or(1),
            )
        })
    }
    fn month_row(&self) -> bool {
        false
    }
}
