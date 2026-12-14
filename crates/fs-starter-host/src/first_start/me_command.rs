//! `fs-starter me`: the same door call as the first start of a window, asked on the terminal (an explicit yes or no, never a default,
//! never a placeholder `me`). Without a terminal it refuses with a coded notice.
//!
//! Pattern: Adapter (the words of the command in, the step over a console and an exit code out).

use std::io::{BufRead, Write};
use std::process::ExitCode;
use std::sync::Arc;

use fs_starter::{Exit, SystemPlaces};

use super::outcome::Outcome;
use super::rule::Run;
use super::service_door::ServiceDoor;
use super::step::FirstStep;
use super::tty::Console;
use super::waiting::ServiceWaiting;
use crate::registered::Registered;
use crate::sources::{Limits, Modules, StarterSources};

/// Run `fs-starter me` (`args[0]` is the word itself).
pub(crate) fn run(registered: &Registered, places: &SystemPlaces, args: &[String]) -> ExitCode {
    if args.len() != 1 {
        eprintln!("fs-starter: me takes no words\nTry `fs-starter --help`.");
        return ExitCode::from(Exit::USAGE.code());
    }
    let sources = Arc::new(
        StarterSources::new(Modules::in_places(places), Limits::default()).registered(registered),
    );
    let step = FirstStep {
        seat: registered.seat,
        door: &ServiceDoor(&sources),
        waiting: &ServiceWaiting(Arc::clone(&sources)),
    };
    let outcome = ask_on(&step, &mut Console::standard());
    if matches!(outcome, Outcome::Born(..)) {
        println!(
            "{}",
            super::words::said(super::names::word::BORN, &fs_forms_run::session_locale())
        );
    }
    for line in outcome.lines() {
        eprintln!("fs-starter: {line}");
    }
    ExitCode::from(outcome.exit().code())
}

/// The step over `console`.
pub(crate) fn ask_on<R: BufRead, W: Write>(
    step: &FirstStep<'_>,
    console: &mut Console<R, W>,
) -> Outcome {
    step.run(Run::MeCommand, console, &fs_forms_run::session_locale())
}
