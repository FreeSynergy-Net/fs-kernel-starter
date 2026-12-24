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
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, ThreadId};
use std::time::Duration;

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
    /// The way the host tells a graphics failure on the screen; the line on stderr never depends on it.
    tell_failed: TellFailed,
}

/// How the host tells the person of a graphics failure on the screen (set with each run).
type TellFailed = Arc<dyn Fn(&Refusal) + Send + Sync>;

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
    tell_failed: impl Fn(&Refusal) + Send + Sync + 'static,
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
    guarded_after(
        report,
        forced,
        locale,
        tell,
        &(Arc::new(tell_failed) as TellFailed),
        open,
    )
}

/// [`guarded`] with the preflight report and the forcing already known (the seam of the tests: no adapter, no environment, no dialog
/// and no notification).
fn guarded_after(
    report: Report,
    forced: bool,
    locale: &Locale,
    tell: impl FnOnce(&Refusal),
    tell_failed: &TellFailed,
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
            tell_failed: Arc::clone(tell_failed),
        });
        state.windows.insert(me);
        state.report = report;
        state.locale = locale.clone();
        state.tell_failed = Arc::clone(tell_failed);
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
                let tell = Arc::clone(&state.tell_failed);
                drop(held);
                say(&report, &locale, false, &tell, true);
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
                let tell = Arc::clone(&state.tell_failed);
                drop(held); // no lock while the survey runs
                say(&report, &locale, true, &tell, false);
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
fn say(report: &Report, locale: &Locale, survey_all: bool, tell: &TellFailed, in_hook: bool) {
    eprintln!(
        "fs-starter: {}",
        super::words::graphics_failed(report, locale)
    );
    report.print();
    if survey_all && !report.is_empty() {
        eprintln!("gpu: all backends of this build:");
        Report::survey_all().print();
    }
    // after the lines, so the terminal never depends on the screen; a panic of the host's way must not end a panic hook
    let notice = super::words::graphics_failed_notice(report, locale);
    if in_hook {
        tell_apart(tell, notice);
    } else {
        let _ = panic::catch_unwind(AssertUnwindSafe(|| tell(&notice)));
    }
}

/// The longest the hook waits for the screen way (it ends the process right after).
const HOOK_WAIT: Duration = Duration::from_secs(5);

/// Inside a panic hook a panic of the way would abort the process and `catch_unwind` cannot stop that: the way runs on a short-lived thread
/// of its own, waited for at most [`HOOK_WAIT`]. A way that never ends is left behind (the caller ends the process).
fn tell_apart(tell: &TellFailed, notice: Refusal) {
    let tell = Arc::clone(tell);
    let (done, ended) = mpsc::channel();
    let started = thread::Builder::new().spawn(move || {
        tell(&notice);
        let _ = done.send(());
    });
    if started.is_ok() {
        let _ = ended.recv_timeout(HOOK_WAIT);
    }
}

#[cfg(test)]
mod tests;
