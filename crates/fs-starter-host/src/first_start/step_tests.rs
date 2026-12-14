//! Proves: the step asks once, starts the waiting modules only after a successful create, never reopens, and never creates without an explicit yes.
//!
//! Pattern: Fake objects (test doubles for the ports, see `fakes.rs`).
use fs_components_words::Locale;

use super::door::Born;
use super::fakes::{FakeDoor, FakeWaiting, YesAsk};
use super::outcome::Outcome;
use super::rule::{Run, Seat};
use super::step::FirstStep;

const REAL: Run = Run::Window {
    picture: false,
    steps: false,
    sample_data: false,
};

fn step<'a>(seat: Seat, door: &'a FakeDoor, waiting: &'a FakeWaiting) -> FirstStep<'a> {
    FirstStep {
        seat,
        door,
        waiting,
    }
}

#[test]
fn an_empty_me_opens_the_question_once_and_a_second_start_does_not_reopen_it() {
    let (door, waiting, mut ask) = (FakeDoor::empty(), FakeWaiting::default(), YesAsk::default());
    let step = step(Seat::Person, &door, &waiting);
    let first = step.run(REAL, &mut ask, &Locale::english());
    assert!(matches!(first, Outcome::Born(Born(_), _)), "{first:?}");
    assert_eq!(ask.0.get(), 1);
    let second = step.run(REAL, &mut ask, &Locale::english());
    assert_eq!(second, Outcome::Present);
    assert_eq!((ask.0.get(), door.births.get()), (1, 1));
}

#[test]
fn a_success_starts_the_waiting_modules_in_the_same_run() {
    let (door, waiting, mut ask) = (FakeDoor::empty(), FakeWaiting::default(), YesAsk::default());
    let out = step(Seat::Person, &door, &waiting).run(REAL, &mut ask, &Locale::english());
    assert_eq!(*waiting.0.borrow(), 1);
    let lines = out.lines().join("\n");
    assert!(
        lines.contains("ok first-start-born record=urn:uuid:me"),
        "{lines}"
    );
    assert!(
        lines.contains("ok first-start-module-up module=catalog"),
        "{lines}"
    );
}

#[test]
fn a_failed_create_keeps_the_modules_waiting_and_says_so() {
    let door = FakeDoor {
        refuse_birth: true,
        ..FakeDoor::empty()
    };
    let (waiting, mut ask) = (FakeWaiting::default(), YesAsk::default());
    let out = step(Seat::Person, &door, &waiting).run(REAL, &mut ask, &Locale::english());
    assert!(matches!(out, Outcome::Failed(_)), "{out:?}");
    assert_eq!(*waiting.0.borrow(), 0);
    assert!(out.lines()[0].starts_with("red first-start-failed form-source-forbidden"));
    assert_eq!(out.exit().code(), 1);
}

#[test]
fn picture_steps_sample_data_and_check_system_never_open_it() {
    for run in [
        Run::Window {
            picture: true,
            steps: false,
            sample_data: false,
        },
        Run::Window {
            picture: false,
            steps: true,
            sample_data: false,
        },
        Run::Window {
            picture: false,
            steps: false,
            sample_data: true,
        },
        Run::CheckSystem,
    ] {
        let (door, waiting, mut ask) =
            (FakeDoor::empty(), FakeWaiting::default(), YesAsk::default());
        let out = step(Seat::Person, &door, &waiting).run(run, &mut ask, &Locale::english());
        assert_eq!(ask.0.get(), 0, "{run:?}");
        assert_eq!(door.births.get(), 0, "{run:?}");
        assert!(!matches!(out, Outcome::Born(..)));
    }
}

#[test]
fn a_bot_or_run_seat_never_asks_and_only_reports_not_set_up_yet() {
    for seat in [Seat::Bot, Seat::Run] {
        let (door, waiting, mut ask) =
            (FakeDoor::empty(), FakeWaiting::default(), YesAsk::default());
        let out = step(seat, &door, &waiting).run(REAL, &mut ask, &Locale::english());
        assert_eq!(out, Outcome::NotSetUp);
        assert_eq!((ask.0.get(), door.births.get()), (0, 0));
        assert!(out.lines()[0].starts_with("yellow person-not-set-up"));
    }
}

#[test]
fn no_person_module_means_nothing_to_do() {
    let door = FakeDoor {
        installed: false,
        ..FakeDoor::empty()
    };
    let (waiting, mut ask) = (FakeWaiting::default(), YesAsk::default());
    let out = step(Seat::Person, &door, &waiting).run(REAL, &mut ask, &Locale::english());
    assert_eq!(out, Outcome::NoModule);
    assert_eq!(ask.0.get(), 0);
}

#[test]
fn the_window_cannot_ask_yet_and_says_where_to_answer() {
    let (door, waiting) = (FakeDoor::empty(), FakeWaiting::default());
    let out = step(Seat::Person, &door, &waiting).run(
        REAL,
        &mut super::ask::WindowPending,
        &Locale::english(),
    );
    assert_eq!(
        out.lines(),
        ["yellow first-start-pending command=fs-starter me"]
    );
    assert_eq!(door.births.get(), 0);
}

/// A question that never gives a birth: each way it can fail.
struct Refusing(fs_forms_run::Coded);

impl super::ask::Ask for Refusing {
    fn ask(&mut self, _: &Locale) -> Result<super::birth::Birth, fs_forms_run::Coded> {
        Err(self.0.clone())
    }
}

#[test]
fn no_path_calls_me_create_without_the_explicit_yes_of_the_ask_object() {
    for why in [
        "first-start-declined",
        "first-start-no-answer",
        "first-start-no-terminal",
        "first-start-pending",
    ] {
        for seat in [Seat::Person, Seat::Bot, Seat::Run, Seat::Unnamed] {
            for run in [REAL, Run::MeCommand, Run::CheckSystem] {
                let (door, waiting) = (FakeDoor::empty(), FakeWaiting::default());
                let mut ask = Refusing(fs_forms_run::Coded::new(why));
                let _ = step(seat, &door, &waiting).run(run, &mut ask, &Locale::english());
                assert_eq!(door.births.get(), 0, "{why} {seat:?} {run:?}");
            }
        }
    }
}

#[test]
fn the_command_and_form_names_are_the_ones_person_ships() {
    use super::names::{ME_CREATE, ME_FORM, PERSON_MODULE};
    let forms: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/data/person-me/forms.json")).unwrap();
    assert_eq!(forms[0]["name"], ME_FORM);
    assert_eq!(forms[0]["map"]["create"], "me.create");
    let commands: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/data/person-me/commands.json")).unwrap();
    let c = &commands["commands"][0];
    assert_eq!(
        format!("{PERSON_MODULE}.{}", c["capability"].as_str().unwrap()),
        ME_CREATE
    );
    assert_eq!(
        c["params"].as_array().unwrap().len(),
        0,
        "me.create takes no argument"
    );
    assert_eq!(c["human_only"], true);
}
