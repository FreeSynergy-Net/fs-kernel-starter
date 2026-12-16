//! Runs the window so that a graphics failure ends with words and its own exit code, never with a Rust panic and 101.
//!
//! Pattern: Decorator around the window run (catch the panic, classify it by the data table, say it, name the exit); every other panic
//! is passed on unchanged (`resume_unwind`: the same output and exit as before).
//!
//! A panic on another thread than the one that runs the window cannot be caught here: the hook says the words and ends the process
//! with the same exit code (the window would hang otherwise). That exit is `process::exit(4)`: no destructors run on any thread.
//!
//! The panic hook is set for the length of one call and the previous hook is put back when the window run ends.

use std::collections::HashSet;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, ThreadId};

use fs_starter::Exit;

use super::report::Report;
use super::rules::rules;

/// What the hook and the run share.
struct Seen {
    /// The threads that run a window (one in the program; a set so that two runs in one test process never take each other's place).
    windows: HashSet<ThreadId>,
    report: Report,
    /// The text of the last panic (message and place), as the hook saw it.
    panic_text: Option<String>,
}

type PanicHook = dyn Fn(&panic::PanicHookInfo<'_>) + Sync + Send + 'static;

static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

fn seen() -> MutexGuard<'static, Option<Seen>> {
    SEEN.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Runs `open` (the window; its exit code is returned). With `survey` the adapters are listed and printed first: a warning, never a refusal.
pub(crate) fn guarded(survey: bool, open: impl FnOnce() -> i32) -> i32 {
    let report = if survey {
        Report::survey()
    } else {
        Report::empty()
    };
    report.print();
    let me = thread::current().id();
    {
        let mut held = seen();
        let state = held.get_or_insert_with(|| Seen {
            windows: HashSet::new(),
            report: Report::empty(),
            panic_text: None,
        });
        state.windows.insert(me);
        state.report = report;
    }
    let before: Arc<PanicHook> = Arc::new(panic::take_hook());
    let previous = Arc::clone(&before);
    panic::set_hook(Box::new(move |info| {
        before(info);
        let text = info.to_string();
        let mut held = seen();
        if let Some(state) = held.as_mut() {
            if rules().is_graphics_panic(&text) && !state.windows.contains(&thread::current().id())
            {
                // copy out and drop the lock first; only the stored report is printed here (no adapter survey inside a panic hook)
                let report = state.report.clone();
                drop(held);
                say(&report, false);
                std::process::exit(i32::from(Exit::GRAPHICS.code()));
            }
            state.panic_text = Some(text);
        }
    }));
    let ended = panic::catch_unwind(AssertUnwindSafe(open));
    // The previous hook is shared with the hook above (an `Arc`, since a hook may run on any thread), so it cannot be moved back as the
    // original `Box`; this wrapper forwards to it and is equivalent.
    panic::set_hook(Box::new(move |info| previous(info)));
    let mut held = seen();
    let state = held.as_mut().expect("set above");
    state.windows.remove(&me);
    match ended {
        Ok(code) => code,
        Err(payload) => {
            let text = state.panic_text.take().unwrap_or_default();
            if rules().is_graphics_panic(&text) {
                let report = state.report.clone();
                drop(held); // no lock while the survey runs
                say(&report, true);
                i32::from(Exit::GRAPHICS.code())
            } else {
                drop(held);
                panic::resume_unwind(payload)
            }
        }
    }
}

/// The words for the person, then the adapter lines again (one output file holds them all).
///
/// `survey_all` starts every backend of the build: only on the window-thread path (hook restored, no lock held), never inside a hook.
fn say(report: &Report, survey_all: bool) {
    eprintln!("fs-starter: {}", super::words::graphics_failed());
    report.print();
    if survey_all && !report.is_empty() {
        eprintln!("gpu: all backends of this build:");
        Report::survey_all().print();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_graphics_panic_ends_with_its_own_code_and_every_other_panic_goes_on() {
        // one test: the hook and the shared state are one per process
        let code = guarded(false, || panic!("Parent device is lost"));
        assert_eq!(code, i32::from(Exit::GRAPHICS.code()));
        assert_eq!(guarded(false, || 7), 7, "an ordinary end is passed on");
        let other = panic::catch_unwind(|| guarded(false, || panic!("index out of bounds")));
        assert!(
            other.is_err(),
            "a panic of another kind is not turned into an exit code"
        );
    }

    #[test]
    fn the_lock_is_free_while_the_words_are_said() {
        // `say` never takes the shared state, so a caller that dropped the guard cannot deadlock on it
        let held = seen();
        drop(held);
        say(&Report::empty(), false);
        assert!(SEEN.try_lock().is_ok(), "the state is not held after say");
    }

    #[test]
    fn the_sentence_names_what_to_report() {
        assert!(super::super::words::graphics_failed().contains("gpu:"));
    }
}
