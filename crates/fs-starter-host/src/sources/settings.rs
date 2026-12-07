//! The contract `settings` of the host: the answer of `app.settings` served as the records of the form `settings` of fs-forms. The
//! contract is no module: it is the scaffold's own (`fs-settings`), so it is answered here and never looked up in the registry.
//!
//! A program window gets ONLY its owner (`program.<name>`, review A2); fs-settings (no program) gets all.
//!
//! Pattern: Adapter (`Sources` of fs-forms-run, contract `settings`) delegating to `SettingsSources` over `OwnerAsk`.

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use fs_forms_run::{
    Coded, Described, Records, SETTINGS_CONTRACT, SettingsSources, Sources, Want, name_of,
};

use super::starter::StarterSources;
use crate::app_settings::OwnerAsk;
use crate::settings_port::InstalledSettings;

/// The words of the rows (MF2 keys of the description, see `description_words`).
pub type Say = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// What answers the contract `settings` in a host.
pub struct SettingsHost {
    sources: SettingsSources<OwnerAsk>,
}

impl fmt::Debug for SettingsHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SettingsHost")
    }
}

impl SettingsHost {
    /// The host for `ask`, worded by `words`; with an owner only that owner's settings are served (the same filter twice: the answer and the list).
    #[must_use]
    pub fn new(ask: OwnerAsk, words: Say) -> Self {
        let filter = ask.filter();
        Self {
            sources: SettingsSources::new(ask, words).only(filter),
        }
    }
}

impl StarterSources {
    /// This host also answers the contract `settings` (the settings window of a program, or of fs-settings).
    #[must_use]
    pub fn with_settings(mut self, host: SettingsHost) -> Self {
        self.settings = Some(Arc::new(host));
        self
    }

    /// This host answers the line `app.settings` through `port`.
    #[must_use]
    pub fn with_settings_port(mut self, port: InstalledSettings) -> Self {
        self.settings_port = Some(Arc::new(port));
        self
    }

    /// The settings host, if `range` names the contract `settings` and one is set.
    pub(super) fn settings_for(&self, range: &str) -> Option<&SettingsHost> {
        self.settings
            .as_deref()
            .filter(|_| name_of(range) == SETTINGS_CONTRACT)
    }
}

impl SettingsHost {
    pub(super) fn connect(
        &self,
        range: &str,
        socket: Option<&Path>,
        running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.sources.connect(range, socket, running)
    }

    pub(super) fn connect_sample(
        &self,
        wants: &[Want],
        described: &Described<'_>,
        socket: Option<&Path>,
        running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.sources
            .connect_sample(wants, described, socket, running)
    }
}
