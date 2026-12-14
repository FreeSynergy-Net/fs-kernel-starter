//! The bounded task of `ready_refresh`: one task per module, told once, stops at the deadline with one line.
//!
//! Pattern: Specification (what the wait loop and the registry promise).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fs_forms_run::{ChangeCounter, Repaint};

use super::*;

fn quick(deadline_ms: u64) -> Patience {
    Patience {
        first: Duration::from_millis(5),
        longest: Duration::from_millis(10),
        deadline: Duration::from_millis(deadline_ms),
    }
}

#[derive(Default)]
struct Woken(AtomicUsize);

impl Repaint for Woken {
    fn wake(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_module_that_becomes_ready_ends_the_wait_after_the_questions_it_took() {
    let asked = AtomicUsize::new(0);
    let said = Mutex::new(Vec::new());
    let out = wait(
        &quick(5_000),
        &|l| said.lock().unwrap().push(l),
        "m",
        || asked.fetch_add(1, Ordering::SeqCst) == 2,
    );
    assert_eq!(out, Outcome::Ready);
    assert_eq!(asked.load(Ordering::SeqCst), 3);
    assert!(
        said.lock().unwrap().is_empty(),
        "nothing is said when it is ready"
    );
}

#[test]
fn a_module_that_never_is_ready_stops_at_the_deadline_and_says_the_yellow_line_once() {
    let said = Mutex::new(Vec::new());
    let out = wait(
        &quick(60),
        &|l| said.lock().unwrap().push(l),
        "catalog",
        || false,
    );
    assert_eq!(out, Outcome::GaveUp);
    let said = said.lock().unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        said[0],
        "fs-starter: source-still-waiting module=catalog after=0s"
    );
}

#[test]
fn the_line_names_the_module_and_the_whole_seconds() {
    assert_eq!(
        give_up_line("settings", Duration::from_millis(60_400)),
        "fs-starter: source-still-waiting module=settings after=60s"
    );
}

#[test]
fn the_second_window_of_a_module_joins_the_one_task_and_both_are_told_counted_first_then_woken() {
    let waiters = Waiters::default();
    let (a, b) = (ChangeCounter::new(), ChangeCounter::new());
    let woken = Arc::new(Woken::default());
    let who = |c: &ChangeCounter| Subscriber::with(c, woken.clone());
    assert_eq!(waiters.join("settings", Some(who(&a))), Task::Begin);
    assert_eq!(waiters.join("settings", Some(who(&b))), Task::Join);
    assert_eq!(waiters.join("settings", None), Task::Join);
    assert_eq!(waiters.started(), 1);
    assert!(waiters.is_live("settings"));
    assert_eq!(
        waiters.join("catalog", None),
        Task::Begin,
        "another module has its own task"
    );
    for s in waiters.finish("settings") {
        s.tell();
    }
    assert!(!waiters.is_live("settings"));
    assert_eq!((a.get(), b.get()), (1, 1));
    assert_eq!(woken.0.load(Ordering::SeqCst), 2);
    // after the task a later read starts a new one
    assert_eq!(waiters.join("settings", None), Task::Begin);
    assert_eq!(waiters.started(), 3);
}
