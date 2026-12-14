//! Proves: a missing `me` hides the waiting modules' noise behind one red line, a present one says nothing, an unnamed seat never looks.
//!
//! Pattern: Fake objects (test doubles for the ports, see `fakes.rs`).
use super::check::MeCheck;
use super::fakes::FakeDoor;
use super::rule::Seat;
use crate::check_report::Report;
use fs_forms_run::Coded;

fn start_failed() -> Coded {
    Coded::new("host-notice-data-unreachable")
        .with("module", "catalog")
        .with("cause", "start")
}

#[test]
fn an_unrelated_error_stays_red_while_me_is_missing() {
    let mut me = MeCheck::of(Seat::Person, &FakeDoor::empty());
    for other in [
        Coded::new("host-notice-data-contract").with("cause", "types"),
        Coded::new("host-notice-data-unreachable").with("cause", "heartbeat"),
        Coded::new("host-notice-data-answer").with("cause", "start"),
    ] {
        assert!(!me.hides("group", &other), "{other:?}");
    }
}

#[test]
fn a_missing_me_hides_the_noise_of_the_waiting_modules_and_says_one_red_line() {
    let mut me = MeCheck::of(Seat::Person, &FakeDoor::empty());
    assert!(me.hides("catalog", &start_failed()));
    assert!(me.hides("event", &start_failed()));
    assert!(
        !me.hides("person", &start_failed()),
        "a down person is not noise"
    );
    let mut r = Report::default();
    me.say(&mut r);
    assert_eq!(r.done().code(), 3);
}

#[test]
fn a_present_me_hides_nothing_and_says_nothing() {
    let door = FakeDoor::empty();
    door.me.set(true);
    let mut me = MeCheck::of(Seat::Person, &door);
    assert!(!me.hides("catalog", &start_failed()));
    let mut r = Report::default();
    me.say(&mut r);
    assert_eq!(r.done().code(), 0);
}

#[test]
fn a_host_without_a_seat_does_not_look() {
    let door = FakeDoor::empty();
    let me = MeCheck::of(Seat::Unnamed, &door);
    assert_eq!(door.reads.get(), 0);
    let mut r = Report::default();
    me.say(&mut r);
    assert_eq!(r.done().code(), 0);
}
