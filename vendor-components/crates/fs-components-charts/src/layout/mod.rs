//! Layout: validated spec and clean data to a [`Scene`](crate::scene::Scene), without a GUI.
//!
//! Pattern: none — this file only declares modules and re-exports; `build` asks the object of the mark (`crate::marks`), which uses the module of its geometry (`bar`, `line`, `point`, `arc`); the
//! axes, legend and notes are shared. Every number in the scene can be tested exactly.

pub(crate) mod arc;
pub(crate) mod axis;
mod axis_items;
pub(crate) mod bar;
pub(crate) mod build;
pub(crate) mod cartesian;
pub(crate) mod cats;
pub(crate) mod ctx;
pub mod dash;
pub mod describe;
pub(crate) mod legend;
pub(crate) mod line;
pub(crate) mod measure;
mod notes;
pub(crate) mod point;
mod sanitize;
mod stack;

pub use axis::{Axis, Scale, Source, Tick, Use};
pub use build::{MAX_SERIES, build, series};
pub use cats::{Cats, categories, key};
pub use measure::{Fixed, Measure, Metrics};
pub use notes::report_lines;
pub use stack::{Entry, stack};
