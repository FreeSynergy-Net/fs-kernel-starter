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

pub(crate) use teller::{Notice, Teller, screen_tellers, tellers};

/// Tells the person that the window was refused for graphics (the words come from `fs-starter-gpu`), by every way of this run.
pub(crate) fn tell_refusal(refusal: &fs_starter_gpu::Refusal) {
    let notice = Notice {
        title: refusal.title.clone(),
        beside_lines: refusal.beside_lines.clone(),
        alone: refusal.alone.clone(),
    };
    for way in tellers() {
        way.tell(&notice);
    }
}

/// Tells the person on the screen that the running window stopped for graphics, where nobody reads the terminal: the line on stderr was
/// already written by `fs-starter-gpu` (a terminal way here would say it twice).
///
/// It can run inside the failure path of a panic: the screen way must take no lock the panicking thread may hold (stdio, the shared state of
/// the guard); the bounded wait of the desktop way does not cover a deadlock.
pub(crate) fn tell_failure(refusal: &fs_starter_gpu::Refusal) {
    let notice = Notice {
        title: refusal.title.clone(),
        beside_lines: refusal.beside_lines.clone(),
        alone: refusal.alone.clone(),
    };
    for way in screen_tellers() {
        way.tell(&notice);
    }
}
