//! The number format of the reader's language at the text edge of the decimal components.
//!
//! Pattern: Value object + Strategy – see [`NumberFormat`] and [`NumberFormatSource`].

mod format;
mod source;

pub use format::NumberFormat;
pub use source::{CldrNumberFormats, NumberFormatSource};
