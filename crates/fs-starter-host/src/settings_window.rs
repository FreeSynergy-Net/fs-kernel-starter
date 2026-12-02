//! The window of the settings: when the description of a window names the contract `settings`, the host answers it with `app.settings`
//! (`AppSettings`, the scaffold's file plus the installed package files) and words the rows from that description.
//!
//! A window of a PROGRAM gets only `program.<name>` (review A2: never `answer(None)` there). All owners are served ONLY to the program
//! [`SETTINGS_PROGRAM`] (fs-settings itself, recognised by its package name); a window with no known owner (a loose description, a name
//! that is no program name) gets an EMPTY list and a line on stderr (review A6: fail-closed, never "no program = all"). Nothing is drawn
//! here, nothing stored.
//!
//! Pattern: Factory (builds the `SettingsHost` for a window from its description) over the adapters of `sources/settings.rs`.

use std::sync::Arc;

use fs_forms_run::{
    Config, FileLink, SETTINGS_CONTRACT, description_words, name_of, session_locale,
};

use crate::app_settings::{AppSettings, OwnerAsk};
use crate::look_registry;
use crate::sources::{SettingsHost, StarterSources};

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

/// `sources` with the contract `settings` answered, if the window `c` asks for it.
#[must_use]
pub fn bind(sources: StarterSources, c: &Config, program: Option<&str>) -> StarterSources {
    match host_for(c, program) {
        Some(host) => sources.with_settings(host),
        None => sources,
    }
}

/// The settings host for the window `c`, or `None` when the description names no `settings` source (or does not read: the window says
/// that itself).
#[must_use]
pub fn host_for(c: &Config, program: Option<&str>) -> Option<SettingsHost> {
    let path = c.description.as_ref()?;
    let lang = session_locale().primary().to_owned();
    let loaded = FileLink::new(path, lang.clone())
        .load(&c.extends, &c.frontend)
        .ok()?;
    let wants = loaded
        .layout
        .doc()
        .sources
        .iter()
        .any(|s| name_of(&s.v.range) == SETTINGS_CONTRACT);
    if !wants {
        return None;
    }
    let settings = match AppSettings::standard(&look_registry::standard()) {
        Ok(s) => Arc::new(s),
        Err(why) => {
            eprintln!("fs-starter: settings: {why:?}");
            return None;
        }
    };
    Some(SettingsHost::new(
        owner_ask(settings, program),
        description_words(&loaded.layout, &lang),
    ))
}
