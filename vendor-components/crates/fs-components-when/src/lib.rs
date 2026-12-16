//! `fs-components-when`: the INPUT of a point or a place in time (block `when-input`): the value kinds `date`, `dateTime`,
//! `localDateTime` and `time`. The segments and their check are the fields of `fs-components-fields`; beside them sit a small
//! month ([`SmallMonth`], a port: the grid of `fs-components-calendar-grid` is its kind) and a list of times. Not here: showing a
//! value (display, compact line, cell: `fs-components-fields`), the grid, time zone conversion, the all-day rule of a dialog.
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]
#![allow(clippy::cast_precision_loss, clippy::many_single_char_names)]

mod component;
pub mod datepicker;
mod day;
mod input;
mod keys;
mod kinds;
mod month;
mod texts;
pub mod timepicker;

pub use component::WhenComponent;
pub use datepicker::{DatePicker, DateSink};
pub use day::{Day, MINUTES_PER_DAY, Moment};
pub use input::{WhenFace, WhenInput, WhenSetup};
pub use keys::bind_keys;
pub use month::{MonthEvents, MonthSetup, SmallMonth};
pub use texts::{DayWords, TEXTS, WhenTexts, WhenWords};
pub use timepicker::{TimePicker, TimeSink, parse_minute};
