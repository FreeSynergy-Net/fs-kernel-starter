//! Proves: the terminal question has no default (only an explicit yes counts), refuses without a terminal, and `fs-starter me` makes `me` only after that yes.
//!
//! Pattern: Fake objects (test doubles for the ports, see `fakes.rs`).
use std::io::Cursor;

use fs_components_words::Locale;

use super::ask::Ask;
use super::door::Born;
use super::fakes::{FakeDoor, FakeWaiting};
use super::me_command::ask_on;
use super::outcome::Outcome;
use super::rule::Seat;
use super::step::FirstStep;
use super::tty::Console;

fn console(script: &str, terminal: bool) -> Console<Cursor<Vec<u8>>, Vec<u8>> {
    Console::new(
        Cursor::new(script.as_bytes().to_vec()),
        Vec::new(),
        terminal,
    )
}

fn code_of(c: &mut Console<Cursor<Vec<u8>>, Vec<u8>>) -> String {
    c.ask(&Locale::english()).unwrap_err().code
}

#[test]
fn an_explicit_yes_gives_a_birth_with_the_name_as_the_one_argument() {
    let birth = console("Ada\nYES\n", true).ask(&Locale::english()).unwrap();
    assert_eq!(birth.args(), [("name".to_owned(), "Ada".to_owned())]);
}

#[test]
fn a_no_makes_nobody() {
    assert_eq!(
        code_of(&mut console("Ada\nno\n", true)),
        "first-start-declined"
    );
}

#[test]
fn an_empty_line_is_never_a_default_and_three_unclear_answers_end_it() {
    assert_eq!(
        code_of(&mut console("Ada\n\n\n\n", true)),
        "first-start-no-answer"
    );
    assert_eq!(code_of(&mut console("", true)), "first-start-no-answer");
}

#[test]
fn an_unclear_answer_is_asked_again() {
    assert!(
        console("Ada\nmaybe\ny\n", true)
            .ask(&Locale::english())
            .is_ok()
    );
}

#[test]
fn no_terminal_refuses_with_a_coded_notice_and_reads_nothing() {
    let mut c = console("yes\n", false);
    assert_eq!(code_of(&mut c), "first-start-no-terminal");
}

#[test]
fn me_on_a_terminal_with_a_scripted_yes_makes_me_and_starts_the_waiting_modules() {
    let (door, waiting) = (FakeDoor::empty(), FakeWaiting::default());
    let step = FirstStep {
        seat: Seat::Person,
        door: &door,
        waiting: &waiting,
    };
    let out = ask_on(&step, &mut console("Ada\nyes\n", true));
    assert!(matches!(out, Outcome::Born(Born(_), _)), "{out:?}");
    assert_eq!((door.births.get(), *waiting.0.borrow()), (1, 1));
    assert_eq!(out.exit().code(), 0);
}

#[test]
fn me_without_a_terminal_makes_nobody_and_fails() {
    let (door, waiting) = (FakeDoor::empty(), FakeWaiting::default());
    let step = FirstStep {
        seat: Seat::Person,
        door: &door,
        waiting: &waiting,
    };
    let out = ask_on(&step, &mut console("yes\n", false));
    assert_eq!(door.births.get(), 0);
    assert_eq!(out.lines(), ["yellow first-start-no-terminal"]);
    assert_eq!(out.exit().code(), 1);
}
