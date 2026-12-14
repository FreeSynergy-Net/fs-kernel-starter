//! A module that waits for its owner and becomes ready a moment after the window opened (the first start after Confirm): the window's first
//! read is the empty page with the notice `not-set-up-yet`; the host asks again by itself and, when the module answers, counts a change on
//! the window's counter, so the host reads the forms again into the window's records first (nothing in a window does it), so the window draws the rows, without being reopened. Two windows of the module share ONE task.
//!
//! Pattern: Specification (what the host does for a waiting module) over the fake module in mode `late` (answers after `FAKE_LATE_MS`).

mod support;
use std::time::Duration;

use fs_forms_run::Records;
use support::waiting::{module, module_name, range, rows_of, waits_within};

const LATE: &[(&str, &str)] = &[("FAKE_LATE_MS", "1500")];

/// One test: the module becomes ready once per service, so the cases share ONE waiting phase (two windows opened while it waits).
#[test]
fn the_windows_are_told_when_the_module_becomes_ready_and_read_the_rows_without_being_reopened() {
    let (_s, sources) = module("late", LATE, 30_000);
    let a = sources.connect_held(&range(), |_| {}).expect("window a");
    let b = sources.connect_held(&range(), |_| {}).expect("window b");
    // the first read is what the waiting door gives: no row, and ONE task asks again for both windows
    assert_eq!(
        (rows_of(&a), rows_of(&b)),
        (0, 0),
        "the first read is the empty page"
    );
    assert!(
        sources.waiters().is_live(&module_name()),
        "a task asks again"
    );
    assert_eq!(sources.waiters().started(), 1, "one task for two windows");
    let (a0, b0) = (a.changed(), b.changed());
    waits_within("both counters grew", Duration::from_secs(20), || {
        a.changed() > a0 && b.changed() > b0
    });
    // nothing in a window reads the counter and reads again (no `ChangeWatch::read_if_grew` in fs-forms-run outside its tests), so the
    // host has read the forms into the records BEFORE it counted: the rows are there without any `reread` of the test
    assert!(
        rows_of(&a) > 0 && rows_of(&b) > 0,
        "the rows of the module are there"
    );
    assert!(
        !sources.waiters().is_live(&module_name()),
        "the task is over"
    );
    assert_eq!(
        sources.waiters().started(),
        1,
        "a read later starts no second task"
    );
}
