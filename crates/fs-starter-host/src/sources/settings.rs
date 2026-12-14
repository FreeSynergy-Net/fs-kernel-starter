//! The contract `settings` at the border of a window: it is answered by the settings MODULE (fs-module-setting), connected like every
//! other module. What stays the host's is WHO may open that connection (review A2/A6: the module's door serves every owner and takes
//! changes, so a window's own description never gets it) and HOW FAR a page of the window reaches (`window_settings_reach` of
//! fs-forms-run and the parts of `app.settings`). The rights themselves are the door's.
//!
//! Open: the window of the installed settings program (`settings_writers.rs`) and the page behind `app.settings`
//! (`settings_port.rs`). Closed: every other window. Writing is reached only by the installed settings program.
//!
//! Pattern: Strategy ([`SettingsGrant`]): closed and read only unless the host says otherwise.

use std::path::Path;
use std::sync::Arc;

use fs_forms_run::SettingsReach;
use fs_settings::{Owner, ProgramName};
use fs_starter::SystemPlaces;

use super::admission::{Admission, FirstSourceOnly, ModuleName, Need};
use super::settings_writers::SettingsWriters;
use super::starter::StarterSources;
use crate::settings_port::InstalledSettings;
use crate::{identity, package};

/// Pattern: Strategy - what one window may do with settings: reach the module ([`Admission`]) and change.
pub(crate) trait SettingsGrant: Admission {
    /// A window of its own with a `settings` source: reading only.
    fn window_reach(&self) -> SettingsReach {
        SettingsReach::read_only()
    }

    /// The panel of `app.settings` of `program`, which uses `modules`: its own settings, read only.
    fn panel_reach(&self, program: ProgramName, modules: Vec<Owner>) -> SettingsReach {
        SettingsReach::program(program, modules)
    }
}

/// No window's description reaches the contract `settings`, whatever it declares.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ClosedToDescriptions;

impl Admission for ClosedToDescriptions {
    fn admits(&self, _: &ModuleName, _: &ModuleName) -> Option<Need> {
        None
    }
}

impl SettingsGrant for ClosedToDescriptions {}

/// The page the Scaffold itself opens in a window: it reads.
#[derive(Clone, Copy, Debug)]
struct OpenedForThePage;

impl Admission for OpenedForThePage {
    fn admits(&self, _: &ModuleName, _: &ModuleName) -> Option<Need> {
        Some(Need::Required)
    }
}

impl SettingsGrant for OpenedForThePage {}

/// The installed settings program: it reads and changes everything.
#[derive(Clone, Copy, Debug)]
struct TheSettingsProgram;

impl Admission for TheSettingsProgram {
    fn admits(&self, _: &ModuleName, _: &ModuleName) -> Option<Need> {
        Some(Need::Required)
    }
}

impl SettingsGrant for TheSettingsProgram {
    fn window_reach(&self) -> SettingsReach {
        SettingsReach::everything()
    }

    fn panel_reach(&self, _: ProgramName, _: Vec<Owner>) -> SettingsReach {
        SettingsReach::everything()
    }
}

/// Whether the package at `description` is an installed settings writer: its identity ([`identity::of`]) asked of the list.
fn writes(description: &Path, places: &SystemPlaces) -> bool {
    let Ok(Some(found)) = package::read(description) else {
        return false;
    };
    identity::of(description, &found.program, places)
        .is_ok_and(|who| SettingsWriters::shipped().grants(&who))
}

impl StarterSources {
    /// The window of `description` is told to the border: only the installed settings program gets the contract `settings` and may
    /// change it.
    #[must_use]
    pub fn window_of_description(mut self, description: Option<&Path>) -> Self {
        let places = self.modules.places();
        if description.is_some_and(|d| writes(d, places)) {
            self.settings = Arc::new(TheSettingsProgram);
        }
        self
    }

    /// What this window was granted (for the panel of `app.settings`).
    pub(crate) fn settings_grant(&self) -> Arc<dyn SettingsGrant> {
        Arc::clone(&self.settings)
    }

    /// These sources for the settings page of a window: the contract `settings` and no other module.
    #[must_use]
    pub(crate) fn for_settings_page(&self) -> Self {
        let mut page = self.clone();
        page.settings = Arc::new(OpenedForThePage);
        page.admission = Arc::new(FirstSourceOnly);
        page.settings_port = None;
        page.look_settings = None;
        page
    }

    /// The window of these sources follows the look settings in `settings` while it runs.
    #[must_use]
    pub fn with_look_settings(mut self, settings: Arc<fs_settings::Settings>) -> Self {
        self.look_settings = Some(super::starter::LookSettings(settings));
        self
    }

    /// This host answers the line `app.settings` through `port`.
    #[must_use]
    pub fn with_settings_port(mut self, port: InstalledSettings) -> Self {
        self.settings_port = Some(Arc::new(port));
        self
    }
}

#[cfg(all(test, unix))]
#[path = "settings_tests.rs"]
mod tests;
