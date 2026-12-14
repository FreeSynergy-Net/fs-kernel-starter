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
use crate::sources::StarterSources;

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
        let mover = FirstStartRule::decide(self.seat, run);
        if mover == Move::Nothing {
            return Outcome::Skipped;
        }
        match self.door.anchor() {
            Err(code) => Outcome::Unreachable(code),
            Ok(Anchor::NoModule) => Outcome::NoModule,
            Ok(Anchor::Present) => Outcome::Present,
            Ok(Anchor::Missing) if mover == Move::Report => Outcome::NotSetUp,
            Ok(Anchor::Missing) => self.birth(ask, locale),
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
