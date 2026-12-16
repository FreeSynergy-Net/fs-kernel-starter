//! The marks of the subset, one object each: what a mark accepts, how it is laid out, how its legend looks.
//!
//! Pattern: Strategy + Registry – `family` is the interface, one file per mark, `kind` the registry and the handle
//! [`MarkKind`]. A new mark is a new file with its object, its handle constant and its `register` line.

mod arc;
mod area;
mod bar;
mod family;
mod kind;
mod line;
mod point;

pub(crate) use family::{Mark, Plot};
pub use kind::MarkKind;
