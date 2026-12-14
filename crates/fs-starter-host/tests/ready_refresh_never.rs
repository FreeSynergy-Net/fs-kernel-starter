//! A module that never becomes ready: the task stops at its deadline (it says `source-still-waiting` once, tested at `wait` in
//! `ready_refresh_tests.rs`), the window is open and unaffected all the time, and nothing counts a change.
//!
//! Pattern: Specification over the fake module in mode `never`.

mod support;
use std::time::Duration;

use fs_forms_run::Records;
use support::waiting::{module, module_name, range, rows_of, waits_within};

#[test]
fn a_module_that_never_is_ready_does_not_block_the_window_and_the_task_ends_at_the_deadline() {
    let (_s, sources) = module("never", &[], 600);
    let began = std::time::Instant::now();
    let w = sources
        .connect_held(&range(), |_| {})
        .expect("the window opens");
    assert!(
        began.elapsed() < Duration::from_secs(8),
        "the open is not held back"
    );
    assert!(sources.waiters().is_live(&module_name()));
    waits_within("the task stopped", Duration::from_secs(20), || {
        !sources.waiters().is_live(&module_name())
    });
    assert_eq!(sources.waiters().started(), 1);
    assert_eq!(
        w.changed(),
        0,
        "nothing was counted: the module never answered"
    );
    assert_eq!(rows_of(&w), 0);
    w.reread().expect("the window still reads (the empty page)");
}
