//! The frontend of a start without a word: asks the person's stored choice (only for a window of the program itself) and puts the id
//! that [`FrontendChoice`] settles where `package::with_standard_frontend` put the standard one. A word of the command line is never
//! touched: it wins over the stored choice and over the standard frontend.
//!
//! Pattern: Adapter (the words of the start in, the words of the start out).

use fs_forms_run::{Command, Config};

use crate::frontend_choice::FrontendChoice;
use crate::frontend_read::StoredPreference;
use crate::open_setting::SOCKET_PROGRAM;
use crate::package;
use crate::registered::{NoSettings, Registered, SettingsStart};
use crate::sources::StarterSources;

/// The words with the frontend the person chose, and the command they make. `named` says the person's own words named a frontend
/// (then nothing changes); `program` is `Some` only for a window of the program itself (a one-time `--picture` and sample data read
/// no settings). The line of a choice that cannot be followed goes to stderr.
pub(crate) fn apply(
    args: &[String],
    named: bool,
    c: Config,
    sources: &StarterSources,
    registered: &Registered,
    program: Option<&str>,
) -> (Vec<String>, Config) {
    if named || program.is_none() {
        return (args.to_vec(), c);
    }
    let Some(package) = c
        .description
        .as_deref()
        .and_then(|path| package::read(path).ok().flatten())
    else {
        return (args.to_vec(), c);
    };
    // a program without a way to the settings service asks nothing (the start says so once, where the look is read)
    let settings: &dyn SettingsStart = if sources.reaches(SOCKET_PROGRAM).is_ok() {
        registered.settings.as_ref()
    } else {
        &NoSettings
    };
    let choice = FrontendChoice::of(&package);
    let preference = StoredPreference::new(settings, choice.readable());
    let Some(settled) = choice.settle(&preference) else {
        return (args.to_vec(), c);
    };
    if let Some(line) = &settled.notice {
        eprintln!("{line}");
    }
    let words = with_frontend(args, &settled.id);
    match fs_forms_run::parse(&words) {
        Ok(Command::Window(again)) => (words, again),
        // the words the host built do not read back: the standard frontend stays, nothing is guessed
        _ => (args.to_vec(), c),
    }
}

/// The frontend ids of the package the window opens, the standard one first, then the old ids of its aliases: the values the choice
/// `fs.shell.frontend` may hold. Empty without a package.
pub(crate) fn installed(c: &Config) -> Vec<String> {
    c.description
        .as_deref()
        .and_then(|path| package::read(path).ok().flatten())
        .map(|package| FrontendChoice::of(&package).readable())
        .unwrap_or_default()
}

/// The words with the value of their (one) `--frontend` pair replaced by `id`; unchanged without such a pair.
fn with_frontend(args: &[String], id: &str) -> Vec<String> {
    let mut out = args.to_vec();
    if let Some(at) = out.iter().rposition(|a| a == "--frontend")
        && at + 1 < out.len()
    {
        id.clone_into(&mut out[at + 1]);
    }
    out
}

#[cfg(test)]
#[path = "frontend_apply_tests.rs"]
mod tests;
