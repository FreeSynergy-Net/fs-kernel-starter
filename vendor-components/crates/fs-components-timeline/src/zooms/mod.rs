//! The zoom steps of the axis, one object each: pixels per day, the ticks, the label rows.
//!
//! Pattern: Strategy + Registry – `family` is the interface, one file per step, `zoom` the registry and the handle
//! [`Zoom`]. A new step is a new file with its object, its handle constant, its `register` line and its text key.

mod day;
mod family;
mod month;
mod week;
mod zoom;

use family::ZoomStep;
pub use zoom::Zoom;
