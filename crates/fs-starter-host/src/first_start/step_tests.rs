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
