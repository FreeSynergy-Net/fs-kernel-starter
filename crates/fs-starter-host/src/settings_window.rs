//! Whose settings a window is: the package name of the settings program, and the owner rule of the old `app.settings` answer
//! (`AppSettings`). The contract `settings` itself is served by the settings module; who may open it is `sources/settings.rs`.
//!
//! The owner rule (review A6) stays for `AppSettings` until the old code goes (SN-15): all owners only for [`SETTINGS_PROGRAM`], a
//! program only its own, nobody when the owner is not known (fail-closed, never "no program = all").
//!
//! Pattern: Factory (an `OwnerAsk` from the program of a window).

use std::sync::Arc;

use crate::app_settings::{AppSettings, OwnerAsk};

/// The package name of fs-settings, the one program whose window shows the settings of every owner.
pub const SETTINGS_PROGRAM: &str = "settings";

/// Whose settings the window of `program` is served (A6): the program itself, all only for [`SETTINGS_PROGRAM`], nobody when the owner is
/// not known (no package, or a name that is no program name; said on stderr).
#[must_use]
pub fn owner_ask(settings: Arc<AppSettings>, program: Option<&str>) -> OwnerAsk {
    match program {
        Some(SETTINGS_PROGRAM) => OwnerAsk::all(settings),
        Some(name) => OwnerAsk::program(Arc::clone(&settings), name).unwrap_or_else(|why| {
            eprintln!(
                "fs-starter: settings: program {name:?} is no owner ({why:?}); nothing is served"
            );
            OwnerAsk::nobody(settings)
        }),
        None => {
            eprintln!(
                "fs-starter: settings: the window has no program (no scaffold.toml); nothing is served"
            );
            OwnerAsk::nobody(settings)
        }
    }
}
