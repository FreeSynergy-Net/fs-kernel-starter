//! The host side of the line `app.settings` (Program > Settings, Ctrl+,): fs-forms opens the settings page of the CALLING program and
//! asks here, at every open, for what it covers (the grant of the window, `sources/settings.rs`: inside a program its own settings and
//! those of its modules, read only),
//! the installed description and who connects the contract `settings` (the settings module, `sources/settings.rs`).
//!
//! The description is the ONE file the fs-starter package installs ([`SETTINGS_DESCRIPTION`]); it passes the system check before it is
//! handed on. No frontend places are named: a single file is its own root, fs-forms reads no places beside it.
//!
//! Pattern: Adapter - the port `SettingsPort` of fs-forms-run over the installed description and the sources of the window.

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use fs_forms_run::{Coded, SettingsParts, SettingsPort, SettingsReach, Sources};
use fs_settings::{Owner, ProgramName};
use fs_starter::SystemPlaces;

use crate::sources::{SettingsGrant, StarterSources};

/// Where the package puts the description of the settings window, below the shared folder of the system level (the one that holds
/// `programs/`). Only fs-starter installs below `starter/`.
pub const SETTINGS_DESCRIPTION: &str = "starter/forms/settings/S-F1-liste.toml";

/// Pattern: Adapter - `SettingsPort` for the one program of a window.
pub struct InstalledSettings {
    program: ProgramName,
    modules: Vec<Owner>,
    description: PathBuf,
    places: SystemPlaces,
    sources: Arc<dyn Sources>,
    /// What the window of this port was granted; without it the program reach (read only).
    grant: Option<Arc<dyn SettingsGrant>>,
}

impl fmt::Debug for InstalledSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InstalledSettings")
            .field("program", &self.program)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

impl InstalledSettings {
    /// The port of `program`, which uses `modules`, over the description file `description` (it must pass `places`) and `sources`.
    #[must_use]
    pub fn new(
        program: ProgramName,
        modules: Vec<Owner>,
        description: impl Into<PathBuf>,
        places: SystemPlaces,
        sources: Arc<dyn Sources>,
    ) -> Self {
        Self {
            program,
            modules,
            description: description.into(),
            places,
            sources,
            grant: None,
        }
    }

    /// The port of a window with `grant` (`sources/settings.rs`: the one rule).
    #[must_use]
    pub(crate) fn granted(mut self, grant: Arc<dyn SettingsGrant>) -> Self {
        self.grant = Some(grant);
        self
    }

    /// The port over the given system places; `None` where the system has no places.
    #[must_use]
    pub fn in_places(
        program: ProgramName,
        modules: Vec<Owner>,
        places: &SystemPlaces,
        sources: Arc<dyn Sources>,
    ) -> Option<Self> {
        let share = places.programs()?.parent()?.to_path_buf();
        Some(Self::new(
            program,
            modules,
            share.join(SETTINGS_DESCRIPTION),
            places.clone(),
            sources,
        ))
    }

    /// The description file this port hands on.
    #[must_use]
    pub fn description(&self) -> &std::path::Path {
        &self.description
    }
}

impl SettingsPort for InstalledSettings {
    fn settings(&self) -> Result<SettingsParts, Coded> {
        self.places.check(&self.description).map_err(|why| {
            eprintln!(
                "fs-starter: settings: description {} refused ({why})",
                self.description.display()
            );
            Coded::new("host-notice-frontend-missing")
                .with("extends", "net.freesynergy.Settings")
                .with("frontend", "settings")
        })?;
        let reach = match &self.grant {
            Some(grant) => grant.panel_reach(self.program.clone(), self.modules.clone()),
            None => SettingsReach::program(self.program.clone(), self.modules.iter().cloned()),
        };
        Ok(SettingsParts::new(
            reach,
            self.description.clone(),
            Arc::clone(&self.sources),
        ))
    }
}

/// LOCKED: the one switch for Program > Settings. `false` until the panel ships with its own starter release (P4 + SN-13).
/// Re-enable by setting `true` (and turn `the_host_offers_no_settings_port` in `tests/settings_port.rs` around).
const OFFERED: bool = false;

/// `sources` with the line `app.settings` answered for the window of `program`, which uses `modules`; without a program name, or
/// while not [`OFFERED`], the line stays locked.
#[must_use]
pub fn bind(sources: StarterSources, program: Option<&str>, modules: Vec<Owner>) -> StarterSources {
    let port = program
        .filter(|_| OFFERED)
        .and_then(|p| port_of(&sources, p, modules));
    match port {
        Some(port) => sources.with_settings_port(port),
        None => sources,
    }
}

/// The port [`bind`] attaches once offered: the page sources of the window, and the grant of the window itself.
pub(crate) fn port_of(
    sources: &StarterSources,
    program: &str,
    modules: Vec<Owner>,
) -> Option<InstalledSettings> {
    let program = ProgramName::new(program).ok()?;
    let page: Arc<dyn Sources> = Arc::new(sources.for_settings_page());
    InstalledSettings::in_places(program, modules, sources.modules().places(), page)
        .map(|port| port.granted(sources.settings_grant()))
}
