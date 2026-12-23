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

use fs_components_words::Locale;
use fs_starter::Exit;

use super::report::Report;
use super::rules::rules;
use super::words::Refusal;

/// What the hook and the run share.
struct Seen {
    /// The threads that run a window (one in the program; a set so that two runs in one test process never take each other's place).
    windows: HashSet<ThreadId>,
    report: Report,
    /// The language of the person, taken when the run starts (a hook may run on any thread).
    locale: Locale,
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
///
/// When the preflight says `usable=no` for a reason the data of this system refuses (`refuse` in `data/graphics.toml`) the window is NOT opened: the words and exit 4 come at once (no white window, no panic), unless
/// the data or the forcing variable named in it says to try (`data/graphics.toml`, `[window]`).
pub fn guarded(
    survey: bool,
    locale: &Locale,
    tell: impl FnOnce(&Refusal),
    open: impl FnOnce() -> i32,
) -> i32 {
    let report = if survey {
        Report::survey()
    } else {
        Report::empty()
    };
    let forced = {
        let name = rules().force_env();
        !name.is_empty() && std::env::var_os(name).is_some_and(|v| !v.is_empty())
    };
    guarded_after(report, forced, locale, tell, open)
}

/// [`guarded`] with the preflight report and the forcing already known (the seam of the tests: no adapter, no environment, no dialog
/// and no notification).
fn guarded_after(
    report: Report,
    forced: bool,
    locale: &Locale,
    tell: impl FnOnce(&Refusal),
    open: impl FnOnce() -> i32,
) -> i32 {
    report.print();
    if report.refuses_window() && !rules().tries_unusable(forced) {
        tell(&super::words::window_not_opened(&report, locale));
        return i32::from(Exit::GRAPHICS.code());
    }
    let me = thread::current().id();
    {
        let mut held = seen();
        let state = held.get_or_insert_with(|| Seen {
            windows: HashSet::new(),
            report: Report::empty(),
            locale: locale.clone(),
            panic_text: None,
        });
        state.windows.insert(me);
        state.report = report;
        state.locale = locale.clone();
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
                let locale = state.locale.clone();
                drop(held);
                say(&report, &locale, false);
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
                let locale = state.locale.clone();
                drop(held); // no lock while the survey runs
                say(&report, &locale, true);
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
fn say(report: &Report, locale: &Locale, survey_all: bool) {
    eprintln!(
        "fs-starter: {}",
        super::words::graphics_failed(report, locale)
    );
    report.print();
    if survey_all && !report.is_empty() {
        eprintln!("gpu: all backends of this build:");
        Report::survey_all().print();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    fn english() -> Locale {
        Locale::parse("en").unwrap()
    }

    #[test]
    fn a_graphics_panic_ends_with_its_own_code_and_every_other_panic_goes_on() {
        // one test: the hook and the shared state are one per process
        let code = guarded(
            false,
            &english(),
            |_| {},
            || panic!("Parent device is lost"),
        );
        assert_eq!(code, i32::from(Exit::GRAPHICS.code()));
        assert_eq!(
            guarded(false, &english(), |_| {}, || 7),
            7,
            "an ordinary end is passed on"
        );
        let other = panic::catch_unwind(|| {
            guarded(false, &english(), |_| {}, || panic!("index out of bounds"))
        });
        assert!(
            other.is_err(),
            "a panic of another kind is not turned into an exit code"
        );
        // `say` never takes the shared state, so a caller that dropped the guard cannot deadlock on it (no try_lock assert: a parallel
        // test thread may hold the state, and the call returning is the proof)
        say(&Report::empty(), &english(), false);
    }

    #[test]
    fn an_unusable_preflight_does_not_open_the_window_unless_forced_and_unknown_does() {
        use super::super::adapter::{Adapter, Kind};
        let soft = Adapter {
            name: "Basic Render".into(),
            backend: "dx12".into(),
            kind: Kind::Software,
            driver: "1".into(),
            meets_limits: true,
        };
        let no = || Report::of(rules(), "windows", std::slice::from_ref(&soft), true);
        let code = i32::from(Exit::GRAPHICS.code());
        let opened = std::cell::Cell::new(0);
        let open = || {
            opened.set(opened.get() + 1);
            0
        };
        // the fake way: no test ever opens a dialog or sends a notification
        let told = RefCell::new(Vec::new());
        let ways = |refusal: &Refusal| told.borrow_mut().push(refusal.clone());
        let en = english();
        assert_eq!(guarded_after(no(), false, &en, ways, open), code);
        assert_eq!(told.borrow().len(), 1, "refused: the person is told once");
        assert!(told.borrow()[0].alone.contains("FS_STARTER_TRY_WINDOW"));
        assert_eq!(
            opened.get(),
            0,
            "windows, software adapter: refused, usable=no: the window is never opened"
        );
        assert_eq!(guarded_after(no(), true, &en, ways, open), 0);
        assert_eq!(opened.get(), 1, "forced: the window is tried");
        let unknown = Report::of(rules(), "plan9", &[], true);
        assert_eq!(guarded_after(unknown, false, &en, ways, open), 0);
        assert_eq!(opened.get(), 2, "unknown: the window opens (warning only)");
        assert_eq!(guarded_after(Report::empty(), false, &en, ways, open), 0);
        assert_eq!(opened.get(), 3, "no survey (--picture): the window opens");
        let on_linux = Adapter {
            backend: "vulkan".into(),
            ..soft.clone()
        };
        let linux = Report::of(rules(), "linux", &[on_linux], true);
        assert_eq!(guarded_after(linux, false, &en, ways, open), 0);
        assert_eq!(
            opened.get(),
            4,
            "linux, software adapter: the window opens (warning only)"
        );
        let macos = Report::of(rules(), "macos", &[], true);
        assert_eq!(guarded_after(macos, false, &en, ways, open), 0);
        assert_eq!(opened.get(), 5, "macos, no adapter: not refused by data");
        assert_eq!(told.borrow().len(), 1, "an opened window is told nothing");
    }

    #[test]
    fn the_sentence_names_what_to_report() {
        let r = Report::empty();
        assert!(super::super::words::graphics_failed(&r, &english()).contains("gpu:"));
        let no = super::super::words::window_not_opened(&r, &english()).beside_lines;
        assert!(no.contains("FS_STARTER_TRY_WINDOW"), "{no}");
        assert!(!no.contains('{'), "every placeholder is filled: {no}");
    }
}
