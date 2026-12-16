//! What a zoom step decides.
//!
//! Pattern: Strategy – the trait [`ZoomStep`]; the objects are one file each beside this one.

use std::fmt;

use fs_kernel_registry::Keyed;

use crate::layout::TickLabel;
use crate::model::Day;

/// Pattern: Strategy – one zoom step. Order rule: the order follows from the data, fine to coarse by `px_per_day`; the key
/// breaks a tie. So finer and coarser are the neighbours in that order.
pub(crate) trait ZoomStep: Keyed + fmt::Debug + Send + Sync {
    /// Pixels per day.
    fn px_per_day(&self) -> f32;
    /// The tick that starts at `day` on an axis that starts at `first`: what it says and how many days it names.
    fn tick(&self, day: Day, first: Day) -> Option<(TickLabel, u16)>;
    /// The axis has a row of months above its ticks.
    fn month_row(&self) -> bool {
        true
    }
}
