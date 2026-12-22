//! `--list-refusals [--modules DIR | --only-modules DIR]`: every module folder the host refused, with its causes, one line each.
//!
//! The labels are text objects (`host-list-refusals-*` in `texts/`); the module name and the causes are data of the folder, said as they are.
//!
//! Pattern: Adapter (`Modules::refused()` in, lines and an exit code of the starter out).

use std::process::ExitCode;

use fs_components_words::Args;
use fs_starter::{Exit, SystemPlaces};

use crate::modules_dir::ModulesDir;
use crate::sources::Modules;
use crate::sources::outdated_words::told;

/// The word of the command.
pub(crate) const WORD: &str = "--list-refusals";

const LINE: &str = "host-list-refusals-line";
const NONE: &str = "host-list-refusals-none";

/// The lines for the refused folders of `modules` (a folder that could not be read at all has no name: `-`).
pub(crate) fn lines(modules: &Modules, locale: &fs_components_words::Locale) -> Vec<String> {
    if modules.refused().is_empty() {
        return vec![told(NONE, &Args::new(), locale)];
    }
    modules
        .refused()
        .iter()
        .map(|(module, why)| {
            let causes: Vec<String> = why.iter().map(ToString::to_string).collect();
            let args = Args::new()
                .text("module", if module.is_empty() { "-" } else { module })
                .text("causes", causes.join("; "));
            told(LINE, &args, locale)
        })
        .collect()
}

/// `--list-refusals [--modules DIR | --only-modules DIR]`; any other word is a usage error. Exit 0: the list is the answer, not a failure.
pub(crate) fn run(places: &SystemPlaces, args: &[String]) -> ExitCode {
    let modules = match args {
        [_] => Modules::in_places(places),
        [_, flag, dir] => match ModulesDir::of(flag, dir) {
            Some(named) => Modules::in_folders(places, &named.folders(places.modules().as_deref())),
            None => return usage(),
        },
        _ => return usage(),
    };
    let locale = fs_forms_run::session_locale();
    for line in lines(&modules, &locale) {
        println!("{line}");
    }
    ExitCode::from(Exit::DONE.code())
}

fn usage() -> ExitCode {
    eprintln!(
        "fs-starter: {WORD} takes only --modules DIR or --only-modules DIR\nTry `fs-starter --help`."
    );
    ExitCode::from(Exit::USAGE.code())
}
