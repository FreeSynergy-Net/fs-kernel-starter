//! Proves: the first act (the form `me` of person) is handed to the run only when the rule says Ask on a real window of the person
//! seat, never on picture, steps, sample-data, check-system, bot, run or an unnamed seat; and that the observer of the form starts the
//! waiting modules once and before it returns (so before forms builds the program), starts nothing after a cancel or a refusal,
//! and cannot confirm anything itself.
//!
//! Pattern: Fake objects (a door over a state, waiting modules that count, a report that keeps the findings).
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_forms_run::{Coded, FormOutcome, NoRecords, Outcome as WindowEnd, Records, WindowId};

use super::fakes::FakeDoor;
use super::outcome::Outcome;
use super::report::Report;
use super::rule::{Run, Seat};
use super::waiting::{Started, Waiting};
use super::window_act::act_over;
use super::window_outcome::MeOutcome;

const REAL: Run = Run::Window {
    picture: false,
    steps: false,
    sample_data: false,
};

#[derive(Default)]
struct Counting(AtomicU32);

impl Waiting for Counting {
    fn start(&self) -> Vec<Started> {
        self.0.fetch_add(1, Ordering::SeqCst);
        vec![Started {
            module: "catalog".to_owned(),
            up: Ok(()),
        }]
    }
}

#[derive(Default)]
struct Kept(Mutex<Vec<Outcome>>);

impl Report for Kept {
    fn report(&self, outcome: &Outcome) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(outcome.clone());
    }
}

/// Is a first act handed out, and was the person asked for records?
fn given(seat: Seat, run: Run, door: &FakeDoor) -> (bool, bool, Arc<Counting>, Arc<Kept>) {
    let (waiting, said) = (Arc::new(Counting::default()), Arc::new(Kept::default()));
    let read = std::cell::Cell::new(false);
    let act = act_over(
        seat,
        run,
        door,
        &(waiting.clone() as _),
        &(said.clone() as _),
        || {
            read.set(true);
            Ok(Arc::new(NoRecords) as Arc<dyn Records>)
        },
    );
    (act.is_some(), read.get(), waiting, said)
}

#[test]
fn an_empty_me_on_a_real_window_of_the_person_gives_the_first_act_and_starts_nothing_yet() {
    let door = FakeDoor::empty();
    let (given, read, waiting, said) = given(Seat::Person, REAL, &door);
    assert!(given && read);
    assert_eq!(waiting.0.load(Ordering::SeqCst), 0);
    assert!(said.0.lock().unwrap().is_empty());
    assert_eq!(door.births.get(), 0, "the step never makes me itself");
}

#[test]
fn no_other_start_gives_a_first_act() {
    let door = FakeDoor::empty();
    let flags = [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ];
    for (picture, steps, sample_data) in flags {
        let run = Run::Window {
            picture,
            steps,
            sample_data,
        };
        assert!(!given(Seat::Person, run, &door).0, "{run:?}");
    }
    for seat in [Seat::Bot, Seat::Run, Seat::Unnamed] {
        assert!(!given(seat, REAL, &door).0, "{seat:?}");
    }
    assert!(!given(Seat::Person, Run::CheckSystem, &door).0);
    assert_eq!(door.births.get(), 0);
}

#[test]
fn a_present_me_gives_no_first_act() {
    let door = FakeDoor::empty();
    door.me.set(true);
    let (given, read, ..) = given(Seat::Person, REAL, &door);
    assert!(!given && !read);
}

#[test]
fn a_bot_seat_only_reports_that_the_person_is_not_set_up() {
    let door = FakeDoor::empty();
    let (given, _, _, said) = given(Seat::Bot, REAL, &door);
    assert!(!given);
    assert_eq!(said.0.lock().unwrap()[0], Outcome::NotSetUp);
}

#[test]
fn person_records_that_cannot_be_had_give_a_coded_line_and_no_act() {
    let door = FakeDoor::empty();
    let (waiting, said) = (Arc::new(Counting::default()), Arc::new(Kept::default()));
    let act = act_over(
        Seat::Person,
        REAL,
        &door,
        &(waiting.clone() as _),
        &(said.clone() as _),
        || Err(Coded::new("host-notice-data-unreachable")),
    );
    assert!(act.is_none());
    assert!(
        matches!(&said.0.lock().unwrap()[0], Outcome::Unasked(c) if c.code == "host-notice-data-unreachable")
    );
    assert_eq!(waiting.0.load(Ordering::SeqCst), 0);
}

fn observer() -> (MeOutcome, Arc<Counting>, Arc<Kept>) {
    let (waiting, said) = (Arc::new(Counting::default()), Arc::new(Kept::default()));
    (MeOutcome::new(waiting.clone(), said.clone()), waiting, said)
}

fn id() -> WindowId {
    WindowId::of("person", "me")
}

#[test]
fn confirmed_starts_the_waiting_modules_once_before_it_returns() {
    let (me, waiting, said) = observer();
    me.done(&id(), WindowEnd::Confirmed);
    // synchronous: when `done` returns (forms builds the program only afterwards) the modules are started
    assert_eq!(waiting.0.load(Ordering::SeqCst), 1);
    me.done(&id(), WindowEnd::Confirmed);
    assert_eq!(waiting.0.load(Ordering::SeqCst), 1);
    let said = said.0.lock().unwrap();
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].lines()[0], "ok first-start-confirmed");
}

#[test]
fn cancelled_starts_nothing_and_keeps_the_pending_line() {
    let (me, waiting, said) = observer();
    me.done(&id(), WindowEnd::Cancelled);
    assert_eq!(waiting.0.load(Ordering::SeqCst), 0);
    assert_eq!(
        said.0.lock().unwrap()[0].lines(),
        ["yellow first-start-pending command=fs-starter me"]
    );
}

#[test]
fn refused_says_its_code_and_starts_nothing() {
    let (me, waiting, said) = observer();
    me.done(
        &id(),
        WindowEnd::Refused(Coded::new("form-source-forbidden")),
    );
    assert_eq!(waiting.0.load(Ordering::SeqCst), 0);
    let lines = said.0.lock().unwrap()[0].lines();
    assert!(
        lines[0].starts_with("red first-start-failed")
            && lines[0].contains("form-source-forbidden"),
        "{lines:?}"
    );
}
