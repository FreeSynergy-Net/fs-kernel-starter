//! Keeps the person's frontend choice for a program: the write of `fs.shell.frontend` in the program's own profile through the settings
//! door of the person's own program (`Surface::writable`, then `save_writable`): the lock, the program rules and the kind of the setting
//! are asked first, and the write goes over the connection to the settings module, which decides again from who connects. No file, and
//! not the old `Settings::save`.
//!
//! Pattern: Adapter (the choice in, the settings write path out) - part of the registered [`SettingsService`].

use std::path::Path;

use fs_components_styles::theme_registry::ThemeRegistry;
use fs_forms_run::{Coded, SWITCH_FAILED};
use fs_rpc::SingleTimes;
use fs_settings::{FRONTEND, NewValue, ProgramName, ShellSettings, Surface, WriteAsk, WriteScope};
use fs_types::value_kind::Written;

use crate::look_read::catalog_with_frontends;
use crate::open_setting::{SettingsService, open_settings, system_bin};

/// The coded refusal of a choice that could not be kept (`cause` says why).
#[must_use]
pub fn failed(cause: &str) -> Coded {
    Coded::new(SWITCH_FAILED).with("cause", cause)
}

impl SettingsService {
    /// Keeps `chosen` as the frontend choice of `program` over the settings service on `at.0` (`at.1` is the running program file).
    ///
    /// # Errors
    /// `host-notice-switch-failed` with the cause (no service, not declared, locked, no right, does not fit ...). Nothing changed then.
    pub(crate) fn keep(
        program: &ProgramName,
        installed: &[String],
        chosen: &str,
        at: (&Path, &Path),
        registry: &dyn ThemeRegistry,
    ) -> Result<(), Coded> {
        let because = |e: &dyn std::fmt::Display| failed(&e.to_string());
        let catalog =
            catalog_with_frontends(registry, installed).map_err(|e| because(&e.erase()))?;
        let settings = open_settings(
            program,
            catalog,
            at.0,
            at.1,
            system_bin(),
            &SingleTimes::default(),
        )
        .map_err(|e| because(&e.erase()))?;
        Self::write(&settings, program, chosen)
    }

    /// The write itself, over opened settings: ask the door, then save what it granted.
    pub(crate) fn write(
        settings: &fs_settings::Settings,
        program: &ProgramName,
        chosen: &str,
    ) -> Result<(), Coded> {
        let key = ShellSettings::key(FRONTEND).map_err(|e| failed(&e.erase().to_string()))?;
        let scope = WriteScope::Program(program.clone());
        let written = Written::new(chosen);
        let surface = Surface::own(settings);
        let ruling = surface.writable(&WriteAsk::change(&key, &scope, NewValue::Set(&written)));
        let Some(go) = ruling.granted() else {
            return Err(failed("not-writable"));
        };
        surface
            .save_writable(go)
            .map(|_changes| ())
            .map_err(|e| failed(&e.erase().to_string()))
    }
}

#[cfg(test)]
#[path = "frontend_keep_tests.rs"]
mod tests;
