//! The views of the grid, one object each: which days, how a step and the arrow keys move, which body is drawn.
//!
//! Pattern: Strategy + Registry – `family` is the interface, one file per view, `mode` the registry and the handle
//! [`Mode`]. A new view is a new file with its object, its handle constant, its `register` line and its text key.

mod agenda;
mod day;
mod family;
mod mode;
mod month;
mod week;

use family::{CalendarView, run};
pub use mode::Mode;
