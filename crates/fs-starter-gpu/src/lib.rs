//! The graphics preflight and the graphics failure of the window run: the one crate of the starter that holds wgpu. Foreign code (the window
//! toolkit, wgpu) is untouched: this is a wrapper around the one call that opens the window. The host calls [`guarded`] with the person's
//! language and the way to tell a refusal; the crate knows no window, no notice way and no module service.
//!
//! Pattern: Facade; the data (`data/graphics.toml`) says what is needed and which panics mean a graphics failure.

mod adapter;
mod guard;
mod report;
mod rules;
mod survey;
mod words;

mod texts;

pub use guard::guarded;
pub use words::Refusal;
