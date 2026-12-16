//! The components of a `Measure` field (an amount and the unit it counts in): input with a unit chooser, display, cell.
//!
//! Pattern: Value object (`fs_types::Measure` is the value, never a bare number and a string) + Strategy (`UnitSource`: the list of unit
//! objects the chooser offers) + Adapter over the existing `FieldInput` (the number) and `ChoiceInput` (the unit). Which units a field
//! offers is data of the caller (the dimension of the field, `CUT-units.md` D1); nothing here lists a unit.

mod input;
mod show;
mod units;

pub use input::{MeasureInput, OnMeasure};
pub use show::{measure_cell, measure_display, measure_text, unit_label};
pub use units::{UnitList, UnitSource};
