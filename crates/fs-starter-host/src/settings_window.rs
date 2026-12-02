//! The window of the settings: when the description of a window names the contract `settings`, the host answers it with `app.settings`
//! (`AppSettings`, the scaffold's file plus the installed package files) and words the rows from that description.
//!
//! A window of a PROGRAM gets only `program.<name>` (review A2: never `answer(None)` there); without a program (fs-settings itself) all
//! owners. Nothing is drawn here, nothing stored.
//!
//! Pattern: Factory (builds the `SettingsHost` for a window from its description) over the adapters of `sources/settings.rs`.

use std::sync::Arc;

use fs_forms_run::{
    Config, FileLink, SETTINGS_CONTRACT, description_words, name_of, session_locale,
};

use crate::app_settings::{AppSettings, OwnerAsk};
use crate::look_registry;
use crate::sources::{SettingsHost, StarterSources};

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
    let ask = match program {
        Some(name) => OwnerAsk::program(settings, name).ok()?,
        None => OwnerAsk::all(settings),
    };
    Some(SettingsHost::new(
        ask,
        description_words(&loaded.layout, &lang),
    ))
}
