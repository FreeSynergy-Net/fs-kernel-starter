//! Before a window is made: has the program's link plan a way to every part of its start? If not, the program does not start: no
//! window and no picture, and the exit is the contract code (3), which `--picture` names for a host error.
//!
//! Pattern: Adapter (the words and the description of a window in, an exit code of the starter out), like `check_one`.

use std::process::ExitCode;

use fs_forms_run::{Config, SETTINGS_CONTRACT, name_of, session_locale};
use fs_starter::Exit;

use crate::layouts::Layouts;
use crate::sources::{StarterSources, line};

/// Ask the plan of `sources` for the module the window of `c` draws from: the one of its first source (`connect_wanted`). Nothing is
/// asked for `--sample-data` and for the settings the host serves itself; a description that does not read is said by the window.
///
/// # Errors
/// The exit code of a refused plan, after its line was said.
pub(crate) fn run(
    sources: &StarterSources,
    c: &Config,
    layouts: Option<&Layouts>,
) -> Result<(), ExitCode> {
    let loaded = layouts.filter(|_| !c.sample_data).and_then(|l| {
        l.link(session_locale().primary())
            .load(&c.extends, &c.frontend)
            .ok()
    });
    let first = loaded.and_then(|l| l.view.wants_or_ranges().into_iter().next());
    let Some(want) = first.filter(|w| name_of(&w.range) != SETTINGS_CONTRACT) else {
        return Ok(());
    };
    sources.plan_reaches(&want.range).map_err(|code| {
        eprintln!("fs-starter: {}", line(&code));
        ExitCode::from(Exit::CONTRACT.code())
    })
}
