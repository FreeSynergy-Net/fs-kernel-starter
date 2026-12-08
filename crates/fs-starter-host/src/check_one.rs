//! `--check`: only fetch the description, say whether it is there, then match its sources.
//!
//! Pattern: Adapter (the words of `--check` in, lines and an exit code of the starter out).

use std::process::ExitCode;

use fs_forms_run::{Config, LayoutLink, SocketLink, session_locale};
use fs_starter::{Exit, SystemPlaces};

use crate::check_sources::check_sources;
use crate::layouts::Layouts;
use crate::registered::Registered;
use crate::sources::{Limits, StarterSources};

/// Fatal (the contract is not there) is the contract code.
pub(crate) fn run(
    registered: &Registered,
    places: &SystemPlaces,
    c: &Config,
    layouts: Option<&Layouts>,
) -> ExitCode {
    let found = match layouts {
        Some(layouts) => layouts.found(&c.extends, &c.frontend),
        None => SocketLink::open(c.forms_socket.as_deref())
            .and_then(|link| link.resolve(&c.extends, &c.frontend)),
    };
    match found {
        Ok(view) => {
            println!(
                "fs-starter: the description of the frontend {} is there",
                view.frontend
            );
            check_sources(
                &view.sources,
                &StarterSources::new(registered.modules.modules(places), Limits::default())
                    .registered(registered),
            )
        }
        Err(e) => {
            eprintln!("fs-starter: {e}");
            if let Some(line) = layouts.and_then(|l| l.no_frontend(&e, &session_locale())) {
                eprintln!("{line}");
            }
            let exit = if e.fatal() {
                Exit::CONTRACT
            } else {
                Exit::FAILED
            };
            ExitCode::from(exit.code())
        }
    }
}
