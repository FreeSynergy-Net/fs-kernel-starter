//! Proves: `fs-starter me` takes the name from the person only (typed line or `--name`), passes it to `me.create` as the one `name`
//! argument, refuses an empty or too long name, reads the words of the modules folder like the other commands, and never births from
//! a seat that is not the person's.
//!
//! Pattern: Fake objects (test doubles for the ports, see `fakes.rs`).
use std::io::Cursor;

use super::birth::PersonName;
use super::fakes::{FakeDoor, FakeWaiting};
use super::me_command::{ask_on, words};
use super::outcome::Outcome;
use super::rule::Seat;
use super::step::FirstStep;
use super::tty::Console;
use crate::modules_dir::ModulesDir;

fn console(script: &str, terminal: bool) -> Console<Cursor<Vec<u8>>, Vec<u8>> {
    Console::new(
        Cursor::new(script.as_bytes().to_vec()),
        Vec::new(),
        terminal,
    )
}

fn w(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn run_on(seat: Seat, door: &FakeDoor, console: &mut Console<Cursor<Vec<u8>>, Vec<u8>>) -> Outcome {
    let waiting = FakeWaiting::default();
    let step = FirstStep {
        seat,
        door,
        waiting: &waiting,
    };
    ask_on(&step, console)
}

#[test]
fn a_typed_name_and_a_yes_pass_the_name_to_me_create() {
    let door = FakeDoor::empty();
    let out = run_on(
        Seat::Person,
        &door,
        &mut console("  Ada Lovelace \nyes\n", true),
    );
    assert!(matches!(out, Outcome::Born(..)), "{out:?}");
    assert_eq!(
        *door.last_args.borrow(),
        [("name".to_owned(), "Ada Lovelace".to_owned())]
    );
}

#[test]
fn a_name_from_the_command_line_is_not_asked_again_but_the_yes_still_is() {
    let door = FakeDoor::empty();
    let given = PersonName::parse("Ada").unwrap();
    let out = run_on(
        Seat::Person,
        &door,
        &mut console("yes\n", true).with_name(given),
    );
    assert!(matches!(out, Outcome::Born(..)), "{out:?}");
    assert_eq!(
        *door.last_args.borrow(),
        [("name".to_owned(), "Ada".to_owned())]
    );
    // no yes: nobody is made, even with the name given
    let door = FakeDoor::empty();
    let given = PersonName::parse("Ada").unwrap();
    let out = run_on(
        Seat::Person,
        &door,
        &mut console("no\n", true).with_name(given),
    );
    assert_eq!(
        (door.births.get(), out.lines()),
        (0, vec!["yellow first-start-declined".to_owned()])
    );
}

#[test]
fn an_empty_or_unreadable_name_is_refused_and_nobody_is_made() {
    let door = FakeDoor::empty();
    let out = run_on(
        Seat::Person,
        &door,
        &mut console("\n  \n\u{7}\nyes\n", true),
    );
    assert_eq!(door.births.get(), 0);
    assert_eq!(out.lines(), ["yellow first-start-no-name"]);
    // the input ends before a name: no answer
    let out = run_on(Seat::Person, &door, &mut console("", true));
    assert_eq!(out.lines(), ["yellow first-start-no-answer"]);
    assert_eq!(door.births.get(), 0);
}

#[test]
fn a_name_given_on_the_command_line_does_not_open_the_door_without_a_terminal_or_a_person_seat() {
    for (seat, terminal) in [
        (Seat::Person, false),
        (Seat::Bot, true),
        (Seat::Run, true),
        (Seat::Unnamed, true),
    ] {
        let door = FakeDoor::empty();
        let given = PersonName::parse("Ada").unwrap();
        run_on(
            seat,
            &door,
            &mut console("yes\n", terminal).with_name(given),
        );
        assert_eq!(door.births.get(), 0, "{seat:?} terminal={terminal}");
    }
}

#[test]
fn the_name_is_one_line_not_empty_and_not_too_long() {
    assert!(PersonName::parse("").is_none() && PersonName::parse("  \t ").is_none());
    assert!(PersonName::parse("a\nb").is_none());
    assert!(PersonName::parse(&"x".repeat(201)).is_none());
    assert_eq!(PersonName::parse(" Zoë ").unwrap().to_string(), "Zoë");
}

#[test]
fn the_words_of_me_take_the_modules_folder_either_way_and_a_name_once() {
    assert_eq!(
        words(&w(&["me"])).unwrap(),
        super::me_command::Words::default()
    );
    let got = words(&w(&["me", "--only-modules", "/m", "--name", "Ada"])).unwrap();
    assert_eq!(got.modules, Some(ModulesDir::replacing("/m")));
    assert_eq!(got.name, PersonName::parse("Ada"));
    let got = words(&w(&["me", "--modules", "/m"])).unwrap();
    assert_eq!(got.modules, Some(ModulesDir::adding("/m")));
}

#[test]
fn a_wrong_word_a_missing_value_an_empty_name_or_a_repeat_is_refused() {
    for bad in [
        &["me", "--bogus"][..],
        &["me", "--name"],
        &["me", "--name", ""],
        &["me", "--name", "  "],
        &["me", "--name", "a", "--name", "b"],
        &["me", "--only-modules"],
        &["me", "--modules", "a", "--only-modules", "b"],
        &["me", "Ada"],
    ] {
        assert!(words(&w(bad)).is_err(), "{bad:?}");
    }
}
