//! The first-start step: the rule decides, the door looks at `me`, the question asks the person, the door makes `me`, the waiting
//! modules start in the same run. It asks at most once per call, and a call that finds `me` asks nothing (so a second start after a
//! successful create never reopens the question).
//!
//! Pattern: Template Method over ports (the order of the steps is fixed here; the door, the question and the waiting modules are
//! objects handed in).

use fs_components_words::Locale;
use fs_forms_run::Config;

use super::ask::{Ask, WindowPending};
use super::door::{Anchor, PersonDoor};
use super::outcome::Outcome;
use super::rule::{FirstStartRule, Move, Run, Seat};
use super::service_door::ServiceDoor;
use super::waiting::{ServiceWaiting, Waiting};
use super::window_form::MeWindow;
use crate::sources::StarterSources;

/// What the rule and the look at `me` say: finished, or the person is to be asked.
enum Gate {
    Done(Outcome),
    Ask,
}

/// One first-start step over its ports.
pub struct FirstStep<'a> {
    /// Who sits at this start.
    pub seat: Seat,
    /// The door to the module person.
    pub door: &'a dyn PersonDoor,
    /// The modules that wait for `me`.
    pub waiting: &'a dyn Waiting,
}

impl FirstStep<'_> {
    /// Do what `run` is allowed to do about `me`; `ask` is the way the person is asked.
    #[must_use]
    pub fn run(&self, run: Run, ask: &mut dyn Ask, locale: &Locale) -> Outcome {
        match self.gate(run) {
            Gate::Done(outcome) => outcome,
            Gate::Ask => self.birth(ask, locale),
        }
    }

    /// The same step for a real window: the question is the window of the form `me`, opened once; the end of the window is told later
    /// to its observer, which starts the waiting modules after a confirm (this call never births and never starts them).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the window owner is not composed yet: the starter holds no WindowOwner and no Module for it (card in the CHECKLIST); only the tests call it"
        )
    )]
    #[must_use]
    pub fn run_window(&self, run: Run, window: &MeWindow) -> Outcome {
        // a window is only for a real window start: the terminal command and the system check never open one
        if !matches!(run, Run::Window { .. }) {
            return Outcome::Skipped;
        }
        match self.gate(run) {
            Gate::Done(outcome) => outcome,
            Gate::Ask => window.open(),
        }
    }

    /// The one rule and the one look at `me`, shared by both ways of asking.
    fn gate(&self, run: Run) -> Gate {
        let mover = FirstStartRule::decide(self.seat, run);
        if mover == Move::Nothing {
            return Gate::Done(Outcome::Skipped);
        }
        match self.door.anchor() {
            Err(code) => Gate::Done(Outcome::Unreachable(code)),
            Ok(Anchor::NoModule) => Gate::Done(Outcome::NoModule),
            Ok(Anchor::Present) => Gate::Done(Outcome::Present),
            Ok(Anchor::Missing) if mover == Move::Report => Gate::Done(Outcome::NotSetUp),
            Ok(Anchor::Missing) => Gate::Ask,
        }
    }

    fn birth(&self, ask: &mut dyn Ask, locale: &Locale) -> Outcome {
        let birth = match ask.ask(locale) {
            Ok(birth) => birth,
            Err(code) => return Outcome::Unasked(code),
        };
        match self.door.birth(&birth) {
            Ok(born) => Outcome::Born(born, self.waiting.start()),
            Err(code) => Outcome::Failed(code),
        }
    }
}

/// The step of a window start: said on stderr when there is something to say, never an error of the window (the window opens either
/// way). The window cannot ask yet ([`WindowPending`]), so a real window with no `me` says where to answer.
pub(crate) fn window_step(seat: Seat, sources: &StarterSources, c: &Config) {
    let step = FirstStep {
        seat,
        door: &ServiceDoor(sources),
        waiting: &ServiceWaiting(sources),
    };
    let outcome = step.run(
        Run::window(c),
        &mut WindowPending,
        &fs_forms_run::session_locale(),
    );
    if !outcome.is_quiet() {
        for line in outcome.lines() {
            eprintln!("fs-starter: {line}");
        }
    }
}
