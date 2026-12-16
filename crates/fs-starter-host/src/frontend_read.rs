//! The person's stored frontend choice (`fs.shell.frontend`) out of the settings of ONE program, as the starter's `Preference`. It is read
//! the way the look is read (`look_read.rs`, `own_keys.rs`): the layers decide (program over person over default); this file only reads the effective value and parses the text once, at the edge, into a [`FrontendId`]. No file, no own storage.
//!
//! Pattern: Adapter (the settings of a program in, the starter's `Preference` out) + Null object (no service: no choice, the standard
//! frontend opens).

use std::path::Path;

use fs_components_styles::theme_registry::ThemeRegistry;
use fs_rpc::SingleTimes;
use fs_settings::{FRONTEND, ProgramName, Settings, ShellSettings, person_choice};
use fs_starter::{FrontendId, Preference};

use crate::look_read::catalog_with_frontends;
use crate::open_setting::{open_store, system_bin};
use crate::own_keys::OwnKeys;
use crate::registered::SettingsStart;

/// The frontend the person chose, as the text of the setting. `None`: nobody chose (the default of the declaration is no choice).
#[must_use]
pub fn stored(settings: &Settings) -> Option<String> {
    let key = ShellSettings::key(FRONTEND).ok()?;
    person_choice(&settings.get(&key)?)
}

/// Reads the settings of `program` over the service on `socket` ([`OwnKeys`]: its own value, else the one for all programs), with `installed` as the offer list of the choice, and reads the choice.
/// Without the service nothing is chosen (the line that says so is the look's and the start's, not repeated here).
#[must_use]
pub fn stored_over_service(
    program: &ProgramName,
    installed: &[String],
    socket: &Path,
    running: &Path,
    registry: &dyn ThemeRegistry,
) -> Option<String> {
    let catalog = catalog_with_frontends(registry, installed).ok()?;
    let store = open_store(
        program,
        socket,
        running,
        system_bin(),
        &SingleTimes::default(),
    )
    .ok()?;
    OwnKeys::of_service(store, socket, program.clone()).frontend(catalog)
}

/// The starter's `Preference` over the registered settings of a build: asks them for the choice of the program, with the frontends the
/// program installed as the offer list.
pub struct StoredPreference<'a> {
    settings: &'a dyn SettingsStart,
    installed: Vec<String>,
}

impl<'a> StoredPreference<'a> {
    /// The preference of a program that installed `installed` frontends.
    #[must_use]
    pub fn new(settings: &'a dyn SettingsStart, installed: Vec<String>) -> Self {
        Self {
            settings,
            installed,
        }
    }
}

impl Preference for StoredPreference<'_> {
    fn frontend(&self, program: &fs_starter::ProgramName) -> Option<FrontendId> {
        let program = ProgramName::new(program.as_str()).ok()?;
        // the one place where the text becomes an object: a text that is no frontend id is no choice
        FrontendId::parse(&self.settings.frontend(&program, &self.installed)?)
    }
}

#[cfg(test)]
#[path = "frontend_read_tests.rs"]
mod tests;
