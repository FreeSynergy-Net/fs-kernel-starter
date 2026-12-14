//! The first-start step: the rule decides, the door looks at `me`, the question asks the person, the door makes `me`, the waiting
//! modules start in the same run. It asks at most once per call, and a call that finds `me` asks nothing (so a second start after a
//! successful create never reopens the question).
//!
//! Pattern: Template Method over ports (the order of the steps is fixed here; the door, the question and the waiting modules are
//! objects handed in).

use fs_components_words::Locale;

use super::ask::Ask;
use super::door::{Anchor, PersonDoor};
use super::outcome::Outcome;
use super::rule::{FirstStartRule, Move, Run, Seat};
use super::waiting::Waiting;

/// What the rule and the look at `me` say: finished, or the person is to be asked.
pub(super) enum Gate {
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

    /// The one rule and the one look at `me`, shared by both ways of asking.
    pub(super) fn gate(&self, run: Run) -> Gate {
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
