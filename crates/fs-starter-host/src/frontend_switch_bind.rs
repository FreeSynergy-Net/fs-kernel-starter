//! Binds the frontend switch to the window of a program: the program's own frontends (its package), the program id its layout names, the
//! words the running window was started with, and the choice kept through the registered settings. A program with only one frontend
//! has nothing to switch to: its lines "other frontend" stay locked.
//!
//! Pattern: Factory (builds the `FrontendSwitch` of one window from what the start already knows).

use std::sync::Arc;

use fs_forms_run::{Config, FrontendRef};
use fs_settings::ProgramName;

use crate::frontend_choice::FrontendChoice;
use crate::frontend_switch::{FrontendSwitch, SwitchParts};
use crate::frontend_switch_real::{LeavesOld, ProcessWindows, RegisteredKeeper};
use crate::layouts::Layouts;
use crate::open_setting::SOCKET_PROGRAM;
use crate::package;
use crate::registered::{NoSettings, Registered, SettingsStart};
use crate::sources::StarterSources;

/// `sources` with the switch of this window, when it has one. `acting` is `Some` only for a window of the program itself; `words` are the
/// words the window runs with (a new window of the same program is started with the same words and another frontend).
pub(crate) fn bind(
    sources: StarterSources,
    registered: &Registered,
    layouts: Option<&Layouts>,
    (c, words): (&Config, &[String]),
    acting: Option<&str>,
) -> StarterSources {
    let switch = real_window(c, acting)
        .and_then(|program| switch_of(&sources, registered, layouts, (c, words), program));
    match switch {
        Some(switch) => sources.switching(Arc::new(switch)),
        None => sources,
    }
}

/// The program of a REAL window of the person: only then the lines "other frontend" may switch. A `--picture` (also with `--steps`)
/// and a `--sample-data` run are no window of the person: nothing is spawned and no choice is written, whatever a steps file clicks.
fn real_window<'a>(c: &Config, acting: Option<&'a str>) -> Option<&'a str> {
    let real = c.picture.is_none() && c.steps.is_none() && !c.sample_data;
    acting.filter(|_| real)
}

fn switch_of(
    sources: &StarterSources,
    registered: &Registered,
    layouts: Option<&Layouts>,
    (c, words): (&Config, &[String]),
    program_name: &str,
) -> Option<FrontendSwitch> {
    let package = package::read(c.description.as_deref()?).ok()??;
    // the ids of the package are checked once, here (a frontend id the port cannot read is no frontend to switch to)
    let known: Vec<FrontendRef> = package
        .frontends
        .iter()
        .filter_map(|f| FrontendRef::parse(&f.id).ok())
        .collect();
    if known.len() < 2 {
        return None;
    }
    let program = layouts?.program_ref(&c.extends, &c.frontend)?;
    let settings: Arc<dyn SettingsStart> = if sources.reaches(SOCKET_PROGRAM).is_ok() {
        Arc::clone(&registered.settings)
    } else {
        Arc::new(NoSettings)
    };
    let keeper = RegisteredKeeper::new(
        settings,
        ProgramName::new(program_name).ok()?,
        FrontendChoice::of(&package).readable(),
    );
    let windows = ProcessWindows::new(std::env::current_exe().ok()?, words);
    Some(FrontendSwitch::new(
        program,
        known,
        SwitchParts {
            windows: Box::new(windows),
            old: Box::new(LeavesOld),
            keeper: Box::new(keeper),
        },
    ))
}

#[cfg(all(test, unix))]
#[path = "frontend_switch_bind_tests.rs"]
mod tests;
