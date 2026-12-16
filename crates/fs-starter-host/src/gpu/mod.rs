//! The graphics preflight and the graphics failure of the window run. Foreign code (the window toolkit, wgpu) is untouched: this is the
//! host's own wrapper around the one call that opens the window.
//!
//! Pattern: Facade; the data (`data/graphics.toml`) says what is needed and which panics mean a graphics failure.

mod adapter;
mod guard;
mod report;
mod rules;
mod survey;
mod words;

pub(crate) use guard::guarded;
