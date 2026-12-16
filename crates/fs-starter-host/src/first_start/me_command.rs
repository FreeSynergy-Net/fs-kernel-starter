//! `fs-starter me [--modules DIR | --only-modules DIR] [--name NAME]`: the same door call as the first start of a window, asked on the
//! terminal (the name of the person, then an explicit yes or no, never a default, never a placeholder `me`). `--name` is the person's
//! own input on their own command line; the question stays at the terminal. Without a terminal it refuses with a coded notice.
//!
//! Pattern: Adapter (the words of the command in, the step over a console and an exit code out).

use std::io::{BufRead, Write};
use std::process::ExitCode;
use std::sync::Arc;

use fs_starter::{Exit, SystemPlaces};

use super::birth::PersonName;
use super::names::FLAG_NAME;
use super::outcome::Outcome;
use super::rule::Run;
use super::service_door::ServiceDoor;
use super::step::FirstStep;
use super::tty::Console;
use super::waiting::ServiceWaiting;
use crate::modules_dir::ModulesDir;
use crate::registered::Registered;
use crate::sources::{Limits, Modules, StarterSources};

/// The words of `fs-starter me`, read.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Words {
    pub(super) modules: Option<ModulesDir>,
    pub(super) name: Option<PersonName>,
}

/// The words after `me` (`args[0]` is `me`): each at most once; a name that is empty, too long or no one line is refused here.
///
/// # Errors
/// The sentence that says what is wrong with the words.
pub(super) fn words(args: &[String]) -> Result<Words, String> {
    let mut w = Words::default();
    let mut it = args.iter().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || {
            it.next()
                .map(String::as_str)
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            word if ModulesDir::is_word(word) && w.modules.is_none() => {
                w.modules = ModulesDir::of(word, value()?);
            }
            FLAG_NAME if w.name.is_none() => {
                w.name = Some(
                    PersonName::parse(value()?)
                        .ok_or_else(|| format!("{FLAG_NAME} needs a name: one line, not empty"))?,
                );
            }
            _ => return Err(format!("me does not take {flag:?}")),
        }
    }
    Ok(w)
}

/// Run `fs-starter me` (`args[0]` is the word itself).
pub(crate) fn run(registered: &Registered, places: &SystemPlaces, args: &[String]) -> ExitCode {
    let w = match words(args) {
        Ok(w) => w,
        Err(why) => {
            eprintln!("fs-starter: {why}\nTry `fs-starter --help`.");
            return ExitCode::from(Exit::USAGE.code());
        }
    };
    let modules = w.modules.as_ref().map_or_else(
        || Modules::in_places(places),
        |named| Modules::in_folders(places, &named.folders(places.modules().as_deref())),
    );
    let sources = Arc::new(StarterSources::new(modules, Limits::default()).registered(registered));
    let step = FirstStep {
        seat: registered.seat,
        door: &ServiceDoor(&sources),
        waiting: &ServiceWaiting(Arc::clone(&sources)),
    };
    let console = Console::standard();
    let mut console = match w.name {
        Some(name) => console.with_name(name),
        None => console,
    };
    let outcome = ask_on(&step, &mut console);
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
