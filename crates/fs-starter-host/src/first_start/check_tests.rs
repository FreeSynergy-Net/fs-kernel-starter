//! Proves: a missing `me` hides the waiting modules' noise behind one red line, a present one says nothing, an unnamed seat never looks.
//!
//! Pattern: Fake objects (test doubles for the ports, see `fakes.rs`).
use super::check::MeCheck;
use super::fakes::FakeDoor;
use super::rule::Seat;
use crate::check_report::Report;

#[test]
fn a_missing_me_hides_the_noise_of_the_waiting_modules_and_says_one_red_line() {
    let mut me = MeCheck::of(Seat::Person, &FakeDoor::empty());
    assert!(me.hides("catalog"));
    assert!(me.hides("event"));
    assert!(!me.hides("person"), "a down person is not noise");
    let mut r = Report::default();
    me.say(&mut r);
    assert_eq!(r.done().code(), 3);
}

#[test]
fn a_present_me_hides_nothing_and_says_nothing() {
    let door = FakeDoor::empty();
    door.me.set(true);
    let mut me = MeCheck::of(Seat::Person, &door);
    assert!(!me.hides("catalog"));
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
