//! The person's stored frontend choice (`fs.shell.frontend`) out of the settings of ONE program, as the starter's `Preference`. It is read
//! the way the look is read (`look_read.rs`): `Settings::open` over the settings service, the layers decide (program over person over
//! default); this file only reads the effective value and parses the text once, at the edge, into a [`FrontendId`]. No file, no own storage.
//!
//! Pattern: Adapter (the settings of a program in, the starter's `Preference` out) + Null object (no service: no choice, the standard
//! frontend opens).

use std::path::Path;

use fs_components_styles::theme_registry::ThemeRegistry;
use fs_forms_run::{Coded, SWITCH_FAILED};
use fs_rpc::SingleTimes;
use fs_settings::{FRONTEND, ProgramName, Settings, ShellSettings, Target, Value, person_choice};
use fs_starter::{FrontendId, Preference};

use crate::look_read::catalog_with_frontends;
use crate::open_setting::{open_settings, system_bin};
use crate::registered::SettingsStart;

/// The frontend the person chose, as the text of the setting. `None`: nobody chose (the default of the declaration is no choice).
#[must_use]
pub fn stored(settings: &Settings) -> Option<String> {
    let key = ShellSettings::key(FRONTEND).ok()?;
    person_choice(&settings.get(&key)?)
}

/// Opens the settings of `program` over the service on `socket`, with `installed` as the offer list of the choice, and reads the choice.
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
    let settings = open_settings(
        program,
        catalog,
        socket,
        running,
        system_bin(),
        &SingleTimes::default(),
    )
    .ok()?;
    stored(&settings)
}

/// The coded refusal of a choice that could not be kept (`cause` says why).
#[must_use]
pub fn failed(cause: &str) -> Coded {
    Coded::new(SWITCH_FAILED).with("cause", cause)
}

/// Keeps `chosen` as the frontend choice of `program` in its own profile: the settings write path (`Settings::save`, which asks the
/// rules: lock, right, kind), over the service on `at.0`. Nothing is written to a file.
///
/// # Errors
/// `host-notice-switch-failed` with the cause (no service, not declared, locked, no right ...).
pub fn keep_over_service(
    program: &ProgramName,
    installed: &[String],
    chosen: &str,
    at: (&Path, &Path),
    registry: &dyn ThemeRegistry,
) -> Result<(), Coded> {
    let catalog =
        catalog_with_frontends(registry, installed).map_err(|e| failed(&e.erase().to_string()))?;
    let settings = open_settings(
        program,
        catalog,
        at.0,
        at.1,
        system_bin(),
        &SingleTimes::default(),
    )
    .map_err(|e| failed(&e.erase().to_string()))?;
    let key = ShellSettings::key(FRONTEND).map_err(|e| failed(&e.erase().to_string()))?;
    settings
        .save(
            &key,
            Some(&Value::Choice(chosen.to_owned())),
            Target::ThisProgram,
        )
        .map(|_changes| ())
        .map_err(|e| failed(&e.erase().to_string()))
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
