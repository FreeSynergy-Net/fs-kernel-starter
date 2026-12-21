//! `--check-shipped`: the starter checks ITSELF. It runs the existing description check (`--check`, `check_only` of the host) on the
//! description the package installs ([`SETTINGS_DESCRIPTION`], found from the system places, so the same word works on every system),
//! with no path word and no window. Exit 0 when it matches, else the exit of `--check` with its refusal on stderr. It is a check, never
//! a way to open a program: the one file is not chosen by the caller.
//!
//! Pattern: Facade over the check of `--check` (no check of its own; the shipped file is only handed to it).

use std::process::ExitCode;

use fs_components_words::Args;
use fs_forms_run::{Command, session_locale};
use fs_starter::{Exit, SystemPlaces};

use crate::registered::Registered;
use crate::settings_port::SETTINGS_DESCRIPTION;
use crate::sources::outdated_words::told;

/// The word of the command.
pub(crate) const WORD: &str = "--check-shipped";

/// The word id of the sentence said when the package's description is not there (en and de in `texts/`).
const MISSING: &str = "host-check-shipped-missing";

/// The word id of the sentence said when the command was given more words.
const NO_WORDS: &str = "host-check-shipped-no-words";

/// Run `--check-shipped` (`args[0]` is the word itself) over the system places.
pub(crate) fn run(registered: &Registered, places: &SystemPlaces, args: &[String]) -> ExitCode {
    let locale = session_locale();
    if args.len() > 1 {
        let said = told(NO_WORDS, &Args::new().text("word", &args[1]), &locale);
        eprintln!("fs-starter: {said}");
        return ExitCode::from(Exit::USAGE.code());
    }
    let shipped = places
        .programs()
        .and_then(|programs| Some(programs.parent()?.join(SETTINGS_DESCRIPTION)))
        .filter(|file| file.is_file());
    let Some(file) = shipped else {
        let said = told(
            MISSING,
            &Args::new().text("file", SETTINGS_DESCRIPTION),
            &locale,
        );
        eprintln!("fs-starter: {said}");
        return ExitCode::from(Exit::FAILED.code());
    };
    let words = ["--check", "--description", &file.to_string_lossy()].map(String::from);
    match fs_forms_run::parse(&words) {
        Ok(Command::Check(c)) => crate::host::check_only(registered, places, &c),
        _ => ExitCode::from(Exit::FAILED.code()),
    }
}
