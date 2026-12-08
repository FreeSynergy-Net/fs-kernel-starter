//! The contract `settings` at the border of a window: it is answered by the settings MODULE (fs-module-setting), connected like every
//! other module. What stays the host's is only WHO may open that connection (review A2/A6): the module's door serves every owner and
//! takes changes, so a window's own description never gets it. The rights themselves are the door's.
//!
//! Open: the window of an installed program the Scaffold names (`settings_writers.rs`; never a name a description gives itself),
//! and the page behind `app.settings` (`settings_port.rs`), which `fs-forms-run` keeps read only. Closed: every other window.
//!
//! Pattern: Strategy ([`Admission`] for the one contract `settings`): closed unless the host says otherwise.

use std::path::Path;
use std::sync::Arc;

use super::admission::{Admission, FirstSourceOnly, ModuleName, Need};
use super::settings_writers::SettingsWriters;
use super::starter::StarterSources;
use crate::settings_port::InstalledSettings;

/// No window's description reaches the contract `settings`, whatever it declares.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ClosedToDescriptions;

impl Admission for ClosedToDescriptions {
    fn admits(&self, _: &ModuleName, _: &ModuleName) -> Option<Need> {
        None
    }
}

/// The Scaffold itself opened it: the settings program, or the settings page of a window.
#[derive(Clone, Copy, Debug)]
struct OpenedByTheHost;

impl Admission for OpenedByTheHost {
    fn admits(&self, _: &ModuleName, _: &ModuleName) -> Option<Need> {
        Some(Need::Required)
    }
}

impl StarterSources {
    /// The window of `description` is told to the border: only an installed program of `SettingsWriters` gets the contract `settings`.
    #[must_use]
    pub fn window_of_description(mut self, description: Option<&Path>) -> Self {
        let places = self.modules.places();
        if description.is_some_and(|d| SettingsWriters::shipped().installed_at(d, places)) {
            self.settings = Arc::new(OpenedByTheHost);
        }
        self
    }

    /// These sources for the settings page of a window: the contract `settings` and no other module.
    #[must_use]
    pub(crate) fn for_settings_page(&self) -> Self {
        let mut page = self.clone();
        page.settings = Arc::new(OpenedByTheHost);
        page.admission = Arc::new(FirstSourceOnly);
        page.settings_port = None;
        page
    }

    /// This host answers the line `app.settings` through `port`.
    #[must_use]
    pub fn with_settings_port(mut self, port: InstalledSettings) -> Self {
        self.settings_port = Some(Arc::new(port));
        self
    }
}
