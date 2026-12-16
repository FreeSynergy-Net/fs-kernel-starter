//! The date picker of the calendar: the one of `fs-components-when`, with the compact month of this crate in its popover.
//! The old paths stay; new code asks `fs-components-when` (deprecation as this note only).
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

use crate::CalendarGrid;

/// A date picker with the compact month of this crate. Cheap to clone; clones share the date.
pub type DatePicker = fs_components_when::DatePicker<CalendarGrid>;

pub use fs_components_when::datepicker::{DateSink, Typed, read_typed, shown};

/// The old path of the handle.
pub mod handle {
    pub use super::DatePicker;
}

/// The old path of the sink.
pub mod port {
    pub use fs_components_when::datepicker::DateSink;
}

/// The old path of the pure part, with the state of the compact month.
pub mod model {
    pub use fs_components_when::datepicker::{Typed, read_typed, shown};

    pub use super::state::{follow, seed};
}

mod month;
mod state;
