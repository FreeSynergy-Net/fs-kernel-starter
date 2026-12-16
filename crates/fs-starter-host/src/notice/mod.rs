//! Telling the person a sentence when the window does not open: on the terminal, and where nobody reads one, on the screen.
//!
//! Pattern: Strategy - one trait ([`Teller`]), one object per way (terminal, message box, desktop notification); which ones are used is
//! chosen once by the platform and by who reads stderr ([`reader`]), never by the caller. Deviation: not `fs_notification::Outlet`,
//! whose system form masks the values of a text, and the values are what this sentence is about.

#[cfg(all(unix, not(target_os = "macos")))]
mod desktop;
#[cfg(any(windows, target_os = "macos"))]
mod dialog;
mod reader;
#[cfg(all(unix, not(target_os = "macos")))]
mod rules;
mod teller;
mod terminal;

pub(crate) use teller::{Notice, Teller, tellers};
