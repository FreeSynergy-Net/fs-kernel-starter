//! Reading and validating a Vega-Lite spec (no GUI, no data work).
//!
//! The accepted subset is small and provisional (see `DESIGN.md`): marks `bar`, `line`, `area`,
//! `point`, `arc`; channels `x`, `y`, `color` (nominal), `theta`; inline data; no transforms.
//! Everything else is a [`SpecError`] that names the feature. Nothing is ignored.
//!
//! Pattern: none (declares modules and re-exports only) — [`parse`] is the entry point; `channel`, `mark`, `check` do the parts.

mod aggregate;
mod channel;
pub(crate) mod check;
mod encode;
mod error;
mod field;
mod json;
mod mark;
mod model;
mod parse;

pub use crate::marks::MarkKind;
pub use aggregate::Aggregate;
pub use encode::Channel;
pub use error::{ErrorKind, Result, SpecError};
pub use field::lookup;
pub use model::{
    AxisDef, ChannelDef, Encoding, FieldType, MarkDef, ScaleDef, Sort, Spec, StackMode, Title,
};
pub use parse::{from_value, parse};
