//! The tests of the guard: a graphics panic ends with its own code, an unusable preflight refuses the window, and the screen way never ends a panic hook.
//!
//! Pattern: none - tests of one guard.

use std::cell::RefCell;

use super::*;

fn no_way() -> TellFailed {
    Arc::new(|_: &Refusal| {})
}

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
        |_| {},
        || panic!("Parent device is lost"),
    );
    assert_eq!(code, i32::from(Exit::GRAPHICS.code()));
    assert_eq!(
        guarded(false, &english(), |_| {}, |_| {}, || 7),
        7,
        "an ordinary end is passed on"
    );
    let other = panic::catch_unwind(|| {
        guarded(
            false,
            &english(),
            |_| {},
            |_| {},
            || panic!("index out of bounds"),
        )
    });
    assert!(
        other.is_err(),
        "a panic of another kind is not turned into an exit code"
    );
    // `say` never takes the shared state, so a caller that dropped the guard cannot deadlock on it (no try_lock assert: a parallel
    // test thread may hold the state, and the call returning is the proof)
    say(&Report::empty(), &english(), false, &no_way(), false);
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
    assert_eq!(guarded_after(no(), false, &en, ways, &no_way(), open), code);
    assert_eq!(told.borrow().len(), 1, "refused: the person is told once");
    assert!(told.borrow()[0].alone.contains("FS_STARTER_TRY_WINDOW"));
    assert_eq!(
        opened.get(),
        0,
        "windows, software adapter: refused, usable=no: the window is never opened"
    );
    assert_eq!(guarded_after(no(), true, &en, ways, &no_way(), open), 0);
    assert_eq!(opened.get(), 1, "forced: the window is tried");
    let unknown = Report::of(rules(), "plan9", &[], true);
    assert_eq!(guarded_after(unknown, false, &en, ways, &no_way(), open), 0);
    assert_eq!(opened.get(), 2, "unknown: the window opens (warning only)");
    assert_eq!(
        guarded_after(Report::empty(), false, &en, ways, &no_way(), open),
        0
    );
    assert_eq!(opened.get(), 3, "no survey (--picture): the window opens");
    let on_linux = Adapter {
        backend: "vulkan".into(),
        ..soft.clone()
    };
    let linux = Report::of(rules(), "linux", &[on_linux], true);
    assert_eq!(guarded_after(linux, false, &en, ways, &no_way(), open), 0);
    assert_eq!(
        opened.get(),
        4,
        "linux, software adapter: the window opens (warning only)"
    );
    let macos = Report::of(rules(), "macos", &[], true);
    assert_eq!(guarded_after(macos, false, &en, ways, &no_way(), open), 0);
    assert_eq!(opened.get(), 5, "macos, no adapter: not refused by data");
    assert_eq!(told.borrow().len(), 1, "an opened window is told nothing");
}

#[test]
fn a_graphics_failure_is_told_on_the_screen_once_and_a_panicking_way_ends_nothing() {
    let told = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&told);
    let way: TellFailed = Arc::new(move |r: &Refusal| keep.lock().unwrap().push(r.clone()));
    say(&Report::empty(), &english(), false, &way, false);
    {
        let told = told.lock().unwrap();
        assert_eq!(told.len(), 1, "told once");
        assert!(
            !told[0].alone.contains("gpu:"),
            "no lines stand above on the screen"
        );
        assert!(told[0].beside_lines.contains("gpu:"));
        assert_ne!(told[0].title, String::new());
    }
    let panicking: TellFailed = Arc::new(|_: &Refusal| panic!("the way broke"));
    say(&Report::empty(), &english(), false, &panicking, false); // returns: the stderr line is written, the process ends as before
    // the hook path: the way runs apart, so its panic cannot abort the process
    say(&Report::empty(), &english(), false, &panicking, true);
    say(&Report::empty(), &english(), false, &way, true);
    assert_eq!(
        told.lock().unwrap().len(),
        2,
        "the hook path told once more"
    );
}

#[test]
fn the_sentence_names_what_to_report() {
    let r = Report::empty();
    assert!(super::super::words::graphics_failed(&r, &english()).contains("gpu:"));
    let no = super::super::words::window_not_opened(&r, &english()).beside_lines;
    assert!(no.contains("FS_STARTER_TRY_WINDOW"), "{no}");
    assert!(!no.contains('{'), "every placeholder is filled: {no}");
}
