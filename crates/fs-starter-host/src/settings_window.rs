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

use fs_forms_run::{Config, SETTINGS_CONTRACT, description_words, name_of, session_locale};
use fs_starter::SystemPlaces;

use crate::app_settings::{AppSettings, OwnerAsk};
use crate::layouts::Layouts;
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
    let layouts = layouts_of(c, sources.modules().places());
    bind_in(sources, c, program, layouts.as_ref())
}

/// [`bind`] over the one link of the window (the host hands its own in).
pub(crate) fn bind_in(
    sources: StarterSources,
    c: &Config,
    program: Option<&str>,
    layouts: Option<&Layouts>,
) -> StarterSources {
    let places = sources.modules().places();
    match layouts.and_then(|l| host_in(places, l, c, program)) {
        Some(host) => sources.with_settings(host),
        None => sources,
    }
}

/// The link of the description of `c`; a refused frontend place gives none (the host has said it and ended before).
fn layouts_of(c: &Config, places: &SystemPlaces) -> Option<Layouts> {
    Layouts::of(c.description.as_deref()?, places).ok()
}

/// The settings host for the window `c`, or `None` when the description names no `settings` source (or does not read: the window says
/// that itself).
#[must_use]
pub fn host_for(c: &Config, program: Option<&str>) -> Option<SettingsHost> {
    host_for_in(&SystemPlaces::standard(), c, program)
}

/// [`host_for`] over the given system places.
#[must_use]
pub fn host_for_in(
    places: &SystemPlaces,
    c: &Config,
    program: Option<&str>,
) -> Option<SettingsHost> {
    host_in(places, &layouts_of(c, places)?, c, program)
}

fn host_in(
    places: &SystemPlaces,
    layouts: &Layouts,
    c: &Config,
    program: Option<&str>,
) -> Option<SettingsHost> {
    let lang = session_locale().primary().to_owned();
    let loaded = layouts
        .link(lang.clone())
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
    let settings = match AppSettings::in_places(&look_registry::standard(), places) {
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
