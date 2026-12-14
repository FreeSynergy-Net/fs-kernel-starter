//! A page that is empty WITHOUT the notice (a module with no records) starts no task: only the notice `not-set-up-yet` does.
//! Mutant: a task for every empty page makes both tests red.
//!
//! Pattern: Specification over the fake module in mode `empty`.

mod support;

use fs_forms_run::Records;
use support::waiting::{module, module_name, range, rows_of};

#[test]
fn an_empty_page_without_the_notice_starts_no_task_for_a_window() {
    let (_s, sources) = module("empty", &[], 5_000);
    let w = sources.connect_held(&range(), |_| {}).expect("a window");
    assert_eq!(rows_of(&w), 0);
    assert_eq!(sources.waiters().started(), 0);
    assert!(!sources.waiters().is_live(&module_name()));
    assert_eq!(w.changed(), 0);
}

#[test]
fn an_empty_page_without_the_notice_starts_no_task_for_a_probe() {
    let (_s, sources) = module("empty", &[], 5_000);
    sources.probe(&module_name()).expect("the probe reads");
    assert_eq!(sources.waiters().started(), 0);
}
